//! What the app in front asks goes away, as if the user had said no to it. An
//! Escape is only for a question that is surely there: it stops what runs in a
//! terminal.

use std::process;
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

use dardo_protocol::{Mode, NotDone};
use dardo_system::{Handle, Process, Unanswered};

use super::Runner;
use super::menu::Menu;
use super::send::LOOK;
use crate::brake::Ticket;
use crate::order::{Action, Done, Refusal, Scope, Target};
use crate::plan::{Route, To};
use crate::question::{Question, asked_by};

/// For the app to take it away.
const GOES_WITHIN: Duration = Duration::from_millis(1500);

const SILENT: &str = "the app in front does not say what it shows";
const WRITTEN: &str = "there is something to write in what it asks";

struct Asked {
    app: Process,
    question: Question,
    /// It is a menu.
    menu: Option<Menu>,
}

impl Runner {
    /// `any`: also when there is something to write in it, which is lost then.
    pub(super) fn cancel(&mut self, any: bool, scope: &Scope, ticket: &Ticket) -> Result<Done, Refusal> {
        let app = self.app_in_front(scope).ok_or_else(nothing)?;
        let menu = self.open_menu(app);
        if menu.is_none() && app.pid == process::id() as i32 {
            return self.cancel_ours(scope.mode, ticket);
        }
        let asked = self.asked(app, menu)?;
        if !any && asked.menu.is_none() && asked.question.may_hold_a_text() {
            return Err(Refusal::saying(NotDone::NothingToCancel, WRITTEN));
        }
        let at = Instant::now();
        if scope.mode == Mode::DryRun {
            return Ok(Done::since(at));
        }
        self.say_no(&asked, ticket)?;
        goes(at, ticket, || self.has_gone(&asked))
    }

    /// What a window of Dardo asks stands among all else in it, and nothing there
    /// takes a press of ours. Only the program can take it away, and it does so when
    /// it is asked, so a dry run asks nothing.
    fn cancel_ours(&self, mode: Mode, ticket: &Ticket) -> Result<Done, Refusal> {
        if mode == Mode::DryRun {
            return Err(nothing());
        }
        let at = Instant::now();
        let asked = self.workspace.cancel_ours();
        loop {
            match asked.recv_timeout(LOOK) {
                Ok(true) => return Ok(Done::since(Instant::now())),
                Err(RecvTimeoutError::Timeout) if !ticket.holds() => {
                    return Err(Refusal::new(NotDone::Interrupted).since(at));
                }
                Err(RecvTimeoutError::Timeout) if at.elapsed() < GOES_WITHIN => {}
                _ => return Err(nothing()),
            }
        }
    }

    fn asked(&self, app: Process, menu: Option<(Menu, Handle)>) -> Result<Asked, Refusal> {
        // It lies over all else, and takes every key.
        if let Some((menu, element)) = menu {
            let question = Question { element, button: None };
            return Ok(Asked {
                app,
                question,
                menu: Some(menu),
            });
        }
        match asked_by(&self.desk.elements(app.pid)) {
            Ok(Some(question)) => Ok(Asked {
                app,
                question,
                menu: None,
            }),
            Ok(None) => Err(nothing()),
            Err(_) => Err(Refusal::saying(NotDone::NothingToCancel, SILENT)),
        }
    }

    /// `None`: it is another than the only one to act in.
    fn app_in_front(&self, scope: &Scope) -> Option<Process> {
        let app = self.front()?;
        let is_it = |only: &Target| self.process_of(only) == Some(app);
        scope.app.as_ref().is_none_or(is_it).then_some(app)
    }

    fn say_no(&mut self, asked: &Asked, ticket: &Ticket) -> Result<(), Refusal> {
        if !ticket.holds() {
            return Err(Refusal::new(NotDone::Interrupted));
        }
        let Question { element, button } = &asked.question;
        if let Some(button) = button {
            button.perform("AXPress");
            return Ok(());
        }
        // It may have gone by itself, and what is under it would get the key.
        if element.can("AXCancel") && element.perform("AXCancel") || self.has_gone(asked) {
            return Ok(());
        }
        let escape = self.plan(&Action::Press(vec!["escape"]));
        self.send(&escape, Route::all(To::Process(asked.app.pid)), None, ticket)?;
        Ok(())
    }

    fn has_gone(&self, asked: &Asked) -> bool {
        if let Some(menu) = &asked.menu {
            return self.is_away(menu);
        }
        let role = || asked.question.element.ask(&["AXRole"]).pop();
        let is_silent = |role| matches!(role, Some(Err(Unanswered::NoReply | Unanswered::NotAllowed)));
        match role() {
            // Its app can keep it for the next time. One that has just fallen silent shows none either.
            Some(Ok(Some(_))) => matches!(asked_by(&self.desk.glance(asked.app.pid)), Ok(None)) && !is_silent(role()),
            told => !is_silent(told),
        }
    }
}

/// Waits for that. `at`: when it was told to go.
pub(super) fn goes(at: Instant, ticket: &Ticket, has_gone: impl Fn() -> bool) -> Result<Done, Refusal> {
    let (until, mut not_yet) = (Instant::now() + GOES_WITHIN, at);
    loop {
        let now = Instant::now();
        if has_gone() {
            return Ok(Done::since(not_yet));
        }
        if !ticket.rest(LOOK) {
            return Err(Refusal::new(NotDone::Interrupted).since(at));
        }
        if now >= until {
            return Err(Refusal::new(NotDone::NotClosed).since(at));
        }
        not_yet = now;
    }
}

fn nothing() -> Refusal {
    Refusal::new(NotDone::NothingToCancel)
}
