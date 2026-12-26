//! The password rules on this Mac: who asks accessibility what, and on which
//! thread.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use dardo_system::{Answer, Desk, Facts, Handle, Process, Rect, root_of};
use dispatch2::{DispatchQoS, DispatchQueue, GlobalQueueIdentifier};
use objc2::rc::autoreleasepool;
use objc2_application_services::AXIsProcessTrusted;

use super::focus::{self, Focus, Keys, Scope};
use super::probe::Probe;
use super::shown::Shown;
use super::trees::{self, Trees};
use super::{Errand, Found, Look, Looker, behind, busy, front, page, scan};
use crate::budget::{Budget, after};
use crate::hold::Hold;

/// How long a picture waits to know what has the keys. An app that is late is
/// asked with the next picture again, and one that always needs longer than
/// this would hold them all: on a busy Mac a tenth of a second was too short.
const WAIT: Duration = Duration::from_millis(500);
/// How long one answer of an app may take. `BUSY` in `tabs.rs` has to be less.
const PATIENCE: Duration = Duration::from_millis(400);
/// How long an app is looked through for its password fields.
const LOOK: Duration = Duration::from_millis(300);
/// How long an answer about the permission holds.
const TRUST: Duration = Duration::from_secs(1);

/// Of all that look: what one switches on in an app, the next one finds on.
static TREES: Mutex<Trees> = Mutex::new(Trees::new());

/// What one of them found, the list of elements knows, too.
pub(super) static SHOWN: Shown = Shown::new();

pub(crate) struct Accessibility {
    keys: Probe<Scope, (Focus, Vec<Rect>)>,
    trust: Option<(bool, Instant)>,
    desk: Arc<dyn Desk>,
    found: Arc<dyn Fn(Found) + Send + Sync>,
}

impl Accessibility {
    /// `note`: the file for what [`undo_a_crash`] would have to undo.
    pub fn new(
        desk: Arc<dyn Desk>,
        note: Option<PathBuf>,
        found: impl Fn(Found) + Send + Sync + 'static,
    ) -> Accessibility {
        trees().open(note);
        let keys = MacKeys(desk.clone());
        let find = move |scope: Scope| {
            let show = |app, insist| trees().show(&quick(app), insist, &*keys.0, Instant::now());
            if let Some(app) = scope.app() {
                show(app, false);
            }
            let focus = focus::find(scope, &keys);
            if let Focus::HiddenPage(app) = focus {
                show(app, true);
            }
            busy::with_open(focus, scope, &keys, &SHOWN)
        };
        Accessibility {
            keys: Probe::new(find),
            trust: None,
            desk,
            found: Arc::new(found),
        }
    }

    fn is_allowed(&mut self, now: Instant) -> bool {
        let known = self.trust.filter(|(_, at)| now.duration_since(*at) < TRUST);
        // SAFETY: it takes nothing.
        let (is_allowed, _) = *self
            .trust
            .insert(known.unwrap_or_else(|| (unsafe { AXIsProcessTrusted() }, now)));
        is_allowed
    }
}

impl Looker for Accessibility {
    fn look(&mut self, scope: Scope) -> Look {
        if !self.is_allowed(Instant::now()) {
            return Look {
                focus: Focus::Unsure(Hold::NoAccess),
                open: vec![],
                took: Duration::ZERO,
            };
        }
        let (answer, took) = self.keys.time(scope, WAIT);
        let late = || busy::late(scope, &SHOWN, self.desk.types_in_secret());
        let (focus, open) = answer.unwrap_or_else(late);
        Look { focus, open, took }
    }

    fn send(&mut self, errand: Errand) {
        let priority = match errand {
            // No picture leaves before its answer, and the user waits for one.
            Errand::Check(_) => DispatchQoS::UserInitiated,
            Errand::Scan { .. } => DispatchQoS::Utility,
        };
        let (desk, found) = (self.desk.clone(), self.found.clone());
        let queue = DispatchQueue::global_queue(GlobalQueueIdentifier::QualityOfService(priority));
        queue.exec_async(move || autoreleasepool(|_| run(errand, &*desk, &*found)));
    }
}

impl Drop for Accessibility {
    fn drop(&mut self) {
        trees().close(&*self.desk, quick);
    }
}

/// For when Dardo starts: what it left switched on in other apps when it
/// did not get to end.
pub(crate) fn undo_a_crash(note: &Path, desk: &dyn Desk) {
    trees::undo_a_crash(note, desk, quick);
}

fn run(errand: Errand, desk: &dyn Desk, found: &dyn Fn(Found)) {
    match errand {
        Errand::Scan { front, behind } => {
            let look = |app: &Handle| scan::scan(app, Budget::new(scan::ELEMENTS, &after(LOOK)), &SHOWN);
            if let Some(app) = front.map(quick) {
                trees().show(&app, false, desk, Instant::now());
                let (with_dots, is_new) = look(&app);
                found(Found::Fields {
                    app: app.pid(),
                    with_dots,
                    is_new,
                });
            }
            // Nothing is switched on in these: it costs such an app memory and work all the time, and a form in one is rare.
            for app in behind {
                found(behind::look(&quick(app), desk, &SHOWN, |app| look(app).0));
            }
        }
        Errand::Check(page) => {
            let is_clean = page::check(&page, Budget::new(page::ELEMENTS, &after(LOOK)));
            found(Found::InPage(page, is_clean));
        }
    }
}

/// What an element is, and what it was found to hide it still hides.
pub(crate) fn as_it_was(element: &Handle, facts: Facts) -> Facts {
    SHOWN.as_it_was(element, facts)
}

/// Whether it is on a page that Dardo does not look into.
pub(crate) fn is_on_a_closed_page(element: &Handle) -> bool {
    SHOWN.is_on_a_closed_page(element)
}

struct MacKeys(Arc<dyn Desk>);

/// The app that gets what is typed, as far as anybody can tell. It asks
/// accessibility, which may take a moment.
pub fn typing(desk: &Arc<dyn Desk>, scope: Scope) -> Option<i32> {
    focus::typing(scope, &MacKeys(desk.clone()))
}

impl Keys for MacKeys {
    fn app(&self) -> Answer<Handle> {
        Ok(self.0.typing()?.map(quick))
    }

    fn app_of(&self, pid: i32) -> Handle {
        quick(pid)
    }

    fn are_with(&self, front: i32) -> bool {
        front::has_the_keys(front, &self.0.windows(), Process::program)
    }

    fn are_secret(&self) -> bool {
        self.0.types_in_secret()
    }

    fn as_it_was(&self, element: &Handle, facts: Facts) -> Facts {
        as_it_was(element, facts)
    }
}

fn quick(pid: i32) -> Handle {
    root_of(pid, PATIENCE)
}

fn trees() -> MutexGuard<'static, Trees> {
    TREES.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use dardo_system::testing::{FakeDesk, FakeElement};

    use super::super::ask::WEB_AREA;
    use super::*;
    use crate::hurried::testing::is_hurried;

    /// On a busy Mac quiet work can take seconds, and the user would wait for
    /// a picture that long.
    #[test]
    fn what_a_picture_waits_for_is_no_quiet_work() {
        let (tell, told) = channel();
        let found = move |_| tell.send(is_hurried()).unwrap();
        let mut looker = Accessibility::new(Arc::new(FakeDesk::new()), None, found);
        looker.send(Errand::Check(FakeElement::new(WEB_AREA)));
        assert!(told.recv_timeout(Duration::from_secs(20)).unwrap());
    }
}
