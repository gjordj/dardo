//! What went wrong goes to who makes the app.

use super::App;
use super::did::Did;
use crate::report::sizes;
use crate::show::now;

impl App {
    /// They read all of it on a page of GitHub, and send it there themselves.
    pub(super) fn report(&mut self) {
        self.did(Did::Reported);
        let Some(report) = self.evidence.report(self.orders.all().iter()) else {
            let nothing = [
                "Nothing failed, so I send nothing.",
                "Nada ha fallado, así que no envío nada.",
            ];
            return self.show.stage.say(self.tongue.pick(nothing), now());
        };
        let mac = &self.ports.mac;
        mac.browse(&report.page(self.view.version, &mac.macos(), &self.seen_of_the_screen()));
        // The card has said what is on that page.
        self.show.stage.user_begins();
        let read_it = [
            "It’s public. Read it, then press Create.",
            "Es público. Léelo y pulsa Create.",
        ];
        self.show.stage.say(self.tongue.pick(read_it), now());
    }

    /// The screen that they are at, as long as nothing was seen of any.
    fn seen_of_the_screen(&self) -> String {
        let picture = self.open.as_ref().and_then(|open| open.session.last_picture());
        let picture = picture.or(self.pictured);
        let desk = self.ports.mac.desk();
        let screen = match picture {
            Some(picture) => desk
                .displays()
                .into_iter()
                .find(|display| display.id == picture.display),
            None => desk.display_at(desk.pointer()),
        };
        sizes(screen, picture)
    }
}
