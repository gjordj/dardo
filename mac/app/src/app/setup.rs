//! What the user changes: the settings, and what is kept of them.

use std::sync::Arc;

use dardo_data::{Notes, Record};
use dardo_kernel::job::off_thread;
use dardo_kernel::private::{self, reason};
use futures_util::stream::once;

use super::did::Did;
use super::{App, Errand, choices, memory_file, settings_file, tasks_file, then};
use crate::memory::Memory;
use crate::notice::Notice;
use crate::orders::Orders;
use crate::settings::Settings;

impl App {
    pub(super) fn change(&mut self, change: impl FnOnce(&mut Settings)) {
        let before = self.view.settings.clone();
        let settings = Arc::make_mut(&mut self.view.settings);
        change(settings);
        settings.tidy();
        if self.view.settings == before {
            return;
        }
        if self.view.settings.shown_in != before.shown_in {
            self.follow_language();
            // They are answered in it, too, until they speak another one.
            if let Some(thinker) = &self.thinker {
                self.tongue = self.knows_tongue(&thinker.config);
            }
        }
        self.saved(
            self.shown().notices.settings_not_saved,
            self.view.settings.save(&settings_file(&self.ports.places)),
        );
        self.show_as_chosen();
        let settings = self.view.settings.clone();
        if let Some(open) = &self.open {
            open.heed(&settings);
        }
        if settings.memory != before.memory {
            self.tell_memory();
        }
        if settings.record != before.record {
            // With the record goes what came from it.
            if !settings.record {
                self.forget_orders();
            }
            self.tell_record();
        }
        if settings.programs_ask != before.programs_ask {
            self.let_programs_ask();
        }
        if settings.speaks != before.speaks {
            self.end_live();
        }
        if settings.microphone != before.microphone {
            self.microphone.take_if(|microphone| microphone.is_live());
        }
    }

    pub(super) fn show_as_chosen(&mut self) {
        self.show.stage.choose(choices(&self.view));
        self.show.stage.mute(!self.view.settings.live);
    }

    /// Which of them work now.
    pub(super) fn look_at_models(&mut self) {
        self.view.speech = self.ports.brains.speech_models();
        let Some(thinker) = &self.thinker else { return };
        let providers = self.ports.brains.providers(thinker.config.clone());
        let news = async move {
            let providers = providers.await;
            then(move |app| app.view.providers = providers)
        };
        self.errands.start(Errand::Providers, once(news));
    }

    /// Without its notes where they cannot be read, as a task goes on.
    pub(super) fn look_at_what_it_knows(&mut self) {
        let notes = self.notes().and_then(|notes| notes.all().ok());
        let has_notes = notes.is_some_and(|notes| !notes.is_empty());
        self.view.knows_them = has_notes || !self.memory.is_empty();
    }

    /// `None`: nobody knows yet where they are.
    fn notes(&self) -> Option<Notes> {
        let thinker = self.thinker.as_ref()?;
        Some(Notes::in_folder(&thinker.config.data_dir))
    }

    /// What they asked for before the app began, when they want a record of it.
    /// It may be long. Without them where it cannot be read.
    pub(super) fn read_orders(&mut self) {
        let Some(thinker) = self.thinker.as_ref().filter(|_| self.view.settings.record) else {
            return;
        };
        let folder = thinker.config.data_dir.clone();
        let kept = async move {
            let kept = off_thread(move || Orders::of(&Record::in_folder(&folder))).await;
            then(move |app| {
                app.orders.join(kept.unwrap_or_default());
                app.hears_of_before();
            })
        };
        self.errands.start(Errand::Orders, once(kept));
    }

    /// They go on in the language that they asked for most of the last ones in.
    fn hears_of_before(&mut self) {
        let orders = self.orders.all();
        let theirs = orders.iter().filter(|order| order.who.is_none());
        let said: Vec<&str> = theirs.take(20).map(|order| &*order.said).collect();
        self.tongue.hears(&said.join(" "));
    }

    /// Those too that are on their way from the record, and what failed.
    fn forget_orders(&mut self) {
        self.errands.cancel(&Errand::Orders);
        self.orders = Orders::default();
        self.evidence.forget();
    }

    /// Also when no session is there that could do it.
    fn delete_record(&self) -> Result<(), String> {
        let Some(thinker) = &self.thinker else { return Ok(()) };
        let deleted = Record::in_folder(&thinker.config.data_dir).delete();
        deleted.map_err(|why| reason(&why))
    }

    pub(super) fn tell_record(&mut self) {
        let on = self.view.settings.record;
        if let Some(open) = &self.open {
            open.session.record(on);
        }
        if !on && let Err(why) = self.delete_record() {
            self.notify(&Notice::failed(self.shown().notices.record_not_deleted, &why));
        }
    }

    /// An older version of the app kept them in a file.
    fn delete_old_tasks(&mut self) -> Result<(), String> {
        let deleted = private::delete(&tasks_file(&self.ports.places));
        self.view.has_old_tasks = deleted.is_err();
        deleted.map_err(|why| reason(&why))
    }

    pub(super) fn forget(&mut self) {
        self.forget_orders();
        self.mind.forget();
        self.memory = Memory::default();
        self.save_memory();
        self.delete_recordings();
        let notices = &self.shown().notices;
        let notes = self.notes().map_or(Ok(()), |notes| notes.clear());
        let notes = notes.map_err(|why| notices.notes_not_deleted(&why.to_string()));
        let diary = self.ports.diary.delete();
        let diary = diary.map_err(|why| notices.diary_not_deleted(&reason(&why)));
        let record = self
            .delete_record()
            .map_err(|why| notices.record_not_deleted.full(&why));
        let tasks = self.delete_old_tasks().map_err(|why| notices.tasks_not_deleted(&why));
        if let Err(why) = notes.and(diary).and(record).and(tasks) {
            self.notify(&Notice::new(notices.not_all_deleted, why));
        }
        self.look_at_what_it_knows();
    }

    pub(super) fn remember(&mut self, task: &str) {
        if self.view.settings.memory {
            self.memory.remember(task);
            self.save_memory();
        }
    }

    /// An order is over, and this is what may be kept of its words.
    pub(super) fn forget_what_it_hides(&mut self, said: &str) {
        if self.memory.is_over(said) {
            self.save_memory();
        }
    }

    /// All that they told the brain to remember. It has that already.
    pub(super) fn keep(&mut self, all: Option<Vec<String>>) {
        let all = all.filter(|all| self.view.settings.memory && *all != self.memory.kept());
        if let Some(all) = all {
            if all.len() > self.memory.kept().len() {
                self.did(Did::ToldItMore);
            }
            let before = self.memory.context();
            self.memory.keep(all);
            self.write_memory();
            if self.memory.context() != before {
                self.tell_memory();
            }
            self.look_at_what_it_knows();
        }
    }

    fn save_memory(&mut self) {
        self.write_memory();
        self.tell_memory();
    }

    fn write_memory(&mut self) {
        self.saved(
            self.shown().notices.memory_not_saved,
            self.memory.save(&memory_file(&self.ports.places)),
        );
    }

    pub(super) fn tell_memory(&mut self) {
        self.look_at_what_it_knows();
        let known = match self.view.settings.memory {
            true => self.memory.context(),
            false => String::new(),
        };
        if let Some(open) = &self.open {
            open.session.remember(known);
        }
    }
}
