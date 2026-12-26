//! The tabs of a terminal that the brain watches: how each stands, and never what is written there.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use dardo_hands::Watched;
use dardo_kernel::job::off_thread;
use dardo_lines::{Grammar, Tab, Verb};
use dardo_protocol::brain::{self, AxResult, Stands};
use dardo_protocol::{Mode, NotDone, Watch};

use super::Session;

impl Session {
    /// `None`: there is nothing to answer, or the app of that tab does not say.
    pub(super) async fn watch(&self, asked: Watch) -> Option<AxResult> {
        let Watch {
            id,
            starts,
            holds,
            ends,
        } = asked;
        if ends == Some(true) {
            self.watched.borrow_mut().retain(|(its, _)| *its != id);
            return None;
        }
        let id = match starts {
            None => id,
            Some(line) => match self.begins_to_watch(id, &line).await {
                Ok(id) => id,
                Err(why) => {
                    return Some(AxResult {
                        unwatched: Some(why),
                        ..AxResult::default()
                    });
                }
            },
        };
        let watched = self.look(id, holds).await?;
        Some(AxResult {
            watched: Some(watched),
            ..AxResult::default()
        })
    }

    /// The name that it has here: an older one, when it is watched already.
    async fn begins_to_watch(&self, id: String, line: &str) -> Result<String, String> {
        let wanted = match line {
            "" => None,
            line => Some(tab_in(line).ok_or_else(|| NotDone::BadCommand.as_str().to_owned())?),
        };
        let new = self.worker.watch(wanted).await;
        let new = new.map_err(|refused| refused.error.into_owned())?;
        let mut all = self.watched.borrow_mut();
        if let Some((id, _)) = all.iter().find(|(_, one)| lock(one).is(&new)) {
            return Ok(id.clone());
        }
        all.push((id.clone(), Arc::new(Mutex::new(new))));
        Ok(id)
    }

    async fn look(&self, id: String, holds: Option<String>) -> Option<brain::Watched> {
        let one = self.watched.borrow().iter().find(|(its, _)| *its == id).cloned();
        let Some((_, one)) = one else {
            return Some(brain::Watched {
                id,
                stands: Stands::Gone,
                ..brain::Watched::default()
            });
        };
        let pid = lock(&one).pid();
        let desk = self.devices.desk.clone();
        // A terminal gives all that it has to show, and that can take a while.
        let look = off_thread(move || lock(&one).look(&*desk, holds.as_deref())).await?;
        // Behind their windows the keys go to its app, whatever is in front.
        let gets_keys = || match self.worker.mode.get() {
            Mode::Background => true,
            _ => self.devices.desk.front().is_some_and(|app| app.pid == pid),
        };
        Some(brain::Watched {
            id,
            name: look.name,
            stands: look.stands,
            changed: look.changed.then_some(true),
            has_keys: (look.has_keys && gets_keys()).then_some(true),
            holds: look.holds,
        })
    }
}

fn lock(one: &Mutex<Watched>) -> MutexGuard<'_, Watched> {
    one.lock().unwrap_or_else(PoisonError::into_inner)
}

fn tab_in(line: &str) -> Option<Tab> {
    match Grammar::default().read(line)?.ok()?.verb {
        Verb::Tab(tab) => Some(tab),
        _ => None,
    }
}
