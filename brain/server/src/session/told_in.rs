//! What the user is told things in while a session goes on.

use std::cell::Cell;

use dardo_kernel::shared::Shared;
use dardo_text::tongue::Tongue;

/// Their words change it, and so does another one that they choose.
pub struct ToldIn {
    /// The app says it when a session begins, and again when they choose another one.
    app: Shared<Tongue>,
    /// What it said at the last look.
    said: Cell<Tongue>,
    now: Cell<Tongue>,
    /// The app has said this one since they last said something that tells one.
    is_newer: Cell<bool>,
}

impl ToldIn {
    pub fn new(app: Shared<Tongue>) -> ToldIn {
        let said = *app.lock();
        ToldIn {
            app,
            said: Cell::new(said),
            now: Cell::new(said),
            is_newer: Cell::default(),
        }
    }

    /// The app writes its own all the time, also when nothing changed. Only another one than at
    /// the last look is news, or it would take back what their words have just told here.
    pub fn now(&self) -> Tongue {
        let says = *self.app.lock();
        if self.said.replace(says) != says && self.now.replace(says) != says {
            self.is_newer.set(true);
        }
        self.now.get()
    }

    /// They said or wrote this.
    pub fn hears(&self, words: &str) {
        let last = Tongue::of(words);
        self.now.set(self.now().then(last));
        if last != Tongue::UNKNOWN {
            self.is_newer.set(false);
        }
    }

    /// For a question about what somebody asked for. The words of that tell it, too, and win
    /// ([`AskedFor::told_in`](dardo_gate::AskedFor::told_in)), but not those from before the app said
    /// another one: they chose it, or answered something in it, which the app alone hears.
    pub fn for_a_question(&self) -> Tongue {
        let now = self.now();
        match self.is_newer.get() {
            true => now.whatever_they_said(),
            false => now,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It does that many times a minute.
    #[test]
    fn what_the_app_says_again_takes_nothing_back() {
        let app = Shared::from(Tongue::ENGLISH);
        let told_in = ToldIn::new(app.clone());
        assert_eq!(told_in.now(), Tongue::ENGLISH);
        told_in.hears("Abre el correo.");
        *app.lock() = Tongue::ENGLISH;
        assert_eq!(told_in.now(), Tongue::SPANISH);
        assert_eq!(*app.lock(), Tongue::ENGLISH, "that one is the app's");

        let german = Tongue::chosen("de", &[]);
        for (chosen, words, then) in [
            (german, "Open the mail.", german),
            (Tongue::SPANISH, "Open the mail.", Tongue::ENGLISH),
            (Tongue::ENGLISH, "Abre el correo.", Tongue::SPANISH),
        ] {
            *app.lock() = chosen;
            assert_eq!(told_in.now(), chosen);
            told_in.hears(words);
            for _ in 0..2 {
                *app.lock() = chosen;
                assert_eq!(told_in.now(), then, "{chosen:?}: {words}");
            }
        }
        // They choose it before anybody has looked, and then they speak.
        *app.lock() = Tongue::ONLY_SPANISH;
        told_in.hears("Open the mail.");
        assert_eq!(told_in.now(), Tongue::ONLY_SPANISH);
    }

    /// What they asked for in English is asked about in Spanish once they chose that, and the
    /// other way round once they said more.
    #[test]
    fn a_question_goes_by_their_words_unless_those_are_older() {
        let app = Shared::from(Tongue::ENGLISH);
        let told_in = ToldIn::new(app.clone());
        let asks = |asked_for: Tongue| told_in.for_a_question().then(asked_for).texts().writing.code;
        assert_eq!([Tongue::ENGLISH, Tongue::SPANISH].map(asks), ["en", "es"]);
        *app.lock() = Tongue::SPANISH;
        assert_eq!([Tongue::ENGLISH, Tongue::SPANISH].map(asks), ["es"; 2]);
        told_in.hears("OK.");
        assert_eq!(asks(Tongue::ENGLISH), "es", "that tells nothing");
        told_in.hears("Open the mail.");
        assert_eq!([Tongue::ENGLISH, Tongue::SPANISH].map(asks), ["en", "es"]);
        // The app has heard that, too: it is no news.
        *app.lock() = Tongue::ENGLISH;
        assert_eq!(asks(Tongue::SPANISH), "es");
    }
}
