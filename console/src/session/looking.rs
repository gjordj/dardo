//! What the brain is shown: the screen or one app, and the elements of that app.

use std::mem;
use std::time::Duration;

use dardo_picture::Picture;
use dardo_protocol::brain::{AxElement, AxResult, FrameMeta};
use dardo_protocol::{AxPlace, AxQuery, Mode, ev};

use super::{Client, Terms};
use crate::backend::Backends;
use crate::plan::Mapping;
use crate::privacy::{
    AxNode, CapturePlan, can_be_read, element_table, owner_at, plan_capture, pressed_at, told_alone, without_secrets,
};

/// How often the brain sees the screen while it works.
pub(super) const PICTURE_EVERY: Duration = Duration::from_secs(1);

/// How often there is a look at it after something was done, and for how long.
/// A button first shows that it was pressed, and only then what it does: the
/// brain takes the screen for still when it hears of no change for 0.15 s.
pub(super) const LOOK_AGAIN: Duration = Duration::from_millis(100);

const PATIENCE: Duration = Duration::from_millis(1500);

/// Of the JPEG, out of 100: that of the program for the Mac.
const QUALITY: u8 = 70;

/// A picture as it is sent, what it is of, and when it was taken.
struct Look {
    plan: CapturePlan,
    captured: f64,
    picture: Picture,
}

impl Client {
    /// Shows the brain the screen, or the app it is bound to, as it is now.
    pub(super) fn show(&mut self) -> Result<(), String> {
        let look = self.look()?;
        let is_new = look
            .as_ref()
            .is_some_and(|look| self.seen.as_ref() != Some(&look.picture));
        let waits = self.expects.is_some_and(|end| self.link.now() < end);
        match look {
            // Nothing more came of it yet.
            Some(_) if waits && !is_new => {}
            Some(look) => self.send(look)?,
            None => self.say_it_is_hidden(),
        }
        if !waits {
            self.expects = None;
        }
        self.due = self.link.now() + if waits { LOOK_AGAIN } else { PICTURE_EVERY };
        Ok(())
    }

    /// Now, and also when nothing in it has changed.
    pub(super) fn show_at_once(&mut self) -> Result<(), String> {
        self.expects = None;
        self.show()
    }

    fn send(&mut self, look: Look) -> Result<(), String> {
        self.hidden = false;
        let Look {
            plan,
            captured,
            picture,
        } = look;
        let [width, height] = [picture.width as u32, picture.height as u32];
        let mapping = Mapping {
            region: plan.region,
            frame: [width, height],
        };
        // Before it leaves: where a password or a card is, it is black.
        let on_it = self.on_it(&mapping)?;
        let number = self.shown.picture(mapping);
        let details = FrameMeta {
            seq: number.into(),
            display: Some(self.terms.scope.display()),
            region: Some(plan.region),
            changed_rect: None,
            windows: plan.windows,
            captured: Some(captured),
        };
        let shows = without_secrets(&picture, &on_it);
        self.link.wire.show(number, &shows.to_jpeg(QUALITY));
        self.link.wire.tell(ev::FRAME_META, &details);
        self.seen = Some(picture);
        if let Some(elements) = self.listed(&on_it, mapping)
            && let Some(news) = self.shown.table(elements)
        {
            self.link.wire.tell(ev::AX_ELEMENTS, &news);
        }
        Ok(())
    }

    fn say_it_is_hidden(&mut self) {
        if !mem::replace(&mut self.hidden, true) {
            let app = self.terms.scope.app().unwrap_or("the app");
            self.words
                .push(format!("nothing to show: {app} has no visible window on its display"));
        }
    }

    /// Something was done: the brain waits to see what comes of it.
    pub(super) fn expect_a_change(&mut self) {
        self.due = self.link.now() + LOOK_AGAIN;
        self.expects = Some(self.link.now() + PATIENCE);
    }

    /// `None`: nothing of the app it is bound to is on the screen.
    fn look(&mut self) -> Result<Option<Look>, String> {
        let Terms { scope, max_width, .. } = &self.terms;
        let Backends { capture, probe, .. } = &mut self.backends;
        scope.check(probe.as_ref())?;
        // The user may have moved a display since the last one.
        capture.refresh();
        let display = scope.display();
        let displays = capture.displays();
        let bounds = displays.get(display as usize - 1).ok_or("the display is gone")?;
        let Some(plan) = plan_capture(scope, *bounds, &capture.windows()) else {
            return Ok(None);
        };
        // Whatever was done before this moment is in the picture, and nothing
        // is done until it is taken.
        let captured = self.link.wire.clock.now();
        let Some(frame) = capture.grab(display, &plan)? else {
            return Ok(None);
        };
        if frame.owner != scope.binding() {
            return Err("a picture was not of the app you picked, so it was not sent".into());
        }
        scope.check(probe.as_ref())?;
        Ok(Some(Look {
            plan,
            captured,
            picture: frame.picture.shrunk(*max_width),
        }))
    }

    /// The elements of the app it is bound to, and of no other, in the pixels
    /// of a picture; whether there are more.
    pub(super) fn elements(&mut self, picture: Mapping) -> Result<Option<(Vec<AxElement>, bool)>, String> {
        let on_it = self.on_it(&picture)?;
        Ok(self.listed(&on_it, picture))
    }

    /// What the system says is on a picture, in its pixels: all of the app that
    /// it is bound to, and of the whole screen only what has the keys, and the
    /// form that it is in when that can hold a card.
    fn on_it(&mut self, picture: &Mapping) -> Result<Vec<AxNode>, String> {
        let ax = &mut self.backends.ax;
        if let Some(target) = self.terms.scope.binding() {
            return ax.tree(target, picture);
        }
        // An app that refuses to tell is one that does not say.
        let focused = ax.focus(picture).ok().flatten();
        let of_a_form = focused.as_ref().filter(|focused| can_be_read(focused));
        self.form = of_a_form.and_then(|focused| focused.owner).or(self.form);
        let form = self.form.and_then(|app| ax.tree(app, picture).ok());
        // To read an app takes a moment, so it is over with the form.
        if form.as_ref().is_some_and(|form| !form.iter().any(can_be_read)) {
            self.form = None;
        }
        Ok(form.into_iter().flatten().chain(focused).collect())
    }

    fn listed(&self, on_it: &[AxNode], picture: Mapping) -> Option<(Vec<AxElement>, bool)> {
        let target = self.terms.scope.binding()?;
        let (mut rows, more) = element_table(on_it, target, picture.frame);
        let app = self.backends.probe.program(target.pid);
        for row in &mut rows {
            row.app.clone_from(&app);
        }
        Some((rows, more))
    }

    /// What a click there would press, or without a place what has the keys. `None`:
    /// nobody can say.
    fn alone(&mut self, at: Option<AxPlace>) -> Option<AxElement> {
        // Of an app that it is bound to there is the list, and nothing of any
        // other is read.
        if self.terms.scope.app().is_some() {
            return self.listed_at(at?);
        }
        let ax = &mut self.backends.ax;
        let found = match at {
            // In the middle of that pixel, where the click goes.
            Some(AxPlace { x, y, frame_seq }) => {
                let place = [x, y].map(|side| side as f64 + 0.5);
                ax.at(place, self.shown.find(frame_seq)?)
            }
            None => ax.focus(&self.shown.last()?),
        };
        // An app that refuses to tell is one that does not say.
        let found = found.ok().flatten()?;
        let app = found.owner.and_then(|owner| self.backends.probe.program(owner.pid));
        Some(AxElement {
            app,
            ..told_alone(&found)
        })
    }

    /// What a click there would press of the app that it is bound to. `None`: nothing
    /// of its list is there, or the window of another one lies on it.
    fn listed_at(&mut self, AxPlace { x, y, frame_seq }: AxPlace) -> Option<AxElement> {
        let picture = *self.shown.find(frame_seq)?;
        // In the background it does not matter what lies on it.
        if self.terms.mode != Mode::Background {
            let windows = self.backends.capture.windows();
            let owner = owner_at(&windows, picture.to_global((x, y)));
            if owner != self.terms.scope.binding() {
                return None;
            }
        }
        // An app that refuses to tell is one that does not say.
        let (table, _) = self.elements(picture).ok()??;
        pressed_at(table, (x, y))
    }

    /// The app by a name, one element, or all of the app that it is bound to.
    pub(super) fn list(&mut self, query: &AxQuery) -> Result<(), String> {
        let one = |found: Option<AxElement>| (Vec::from_iter(found), false);
        let (elements, more) = match (query, self.shown.last()) {
            (AxQuery { opens: Some(name), .. }, _) => one(self.app_called(name)),
            (AxQuery { at: Some(at), .. }, _) => one(self.alone(Some(*at))),
            (AxQuery { focus: Some(true), .. }, _) => one(self.alone(None)),
            (_, Some(picture)) => self.elements(picture)?.unwrap_or_default(),
            (_, None) => (vec![], true),
        };
        let list = AxResult {
            query_id: query.query_id.clone(),
            elements,
            truncated: more.then_some(true),
            ..AxResult::default()
        };
        self.link.wire.tell(ev::AX_RESULT, &list);
        Ok(())
    }
}
