//! "Replace the file?" can come up a moment after the last words of an errand.
//! Then a model goes on with it, unless anything else has begun by then.

use std::rc::Rc;
use std::time::Duration;

use freefall_data::By;
use freefall_kernel::job::{Job, unless};
use freefall_live::is_meant;
use tokio::time::sleep;

use super::{Planning, Wanted};
use crate::session::trace::Came;

/// The app looks for two seconds after the last line, and tells it at once.
const COMES_WITHIN: Duration = Duration::from_millis(2500);

impl Planning {
    /// An errand is done. `about`: what it was for, and its last words. It holds the
    /// turn until whoever calls this waits for something.
    pub(super) fn looks_after(self: &Rc<Self>, task: u64, about: String) {
        let planning = self.clone();
        let look = Job::spawn(async move {
            let client = &planning.place.client;
            // Its last words can be one, too: a card.
            let last = client.last_line();
            let next = client.app_questions.next(|| client.last_line() == last);
            if let Ok(asks) = unless(sleep(COMES_WITHIN), next).await
                && !is_meant(&about)
            {
                planning.goes_on(task, asks);
            }
        });
        self.after.replace(Some(look));
    }

    fn goes_on(self: &Rc<Self>, task: u64, asks: String) {
        let place = &self.place;
        let wanted = Wanted {
            asks: Some(asks),
            trace: place.orders(&self.title(task), By::Again, Came::now(place.clock)),
            ..Wanted::again(task)
        };
        // Somebody else has the turn, and what is asked is on their picture.
        let _ = self.start(wanted);
    }
}

#[cfg(test)]
mod tests {
    use freefall_kernel::testing::ScriptedModel;
    use freefall_protocol::Origin;
    use serde_json::json;

    use super::*;
    use crate::session::calls::Call;
    use crate::session::testing::World;

    /// The model has done this errand, and writes one more reply.
    async fn done(words: &str, reply: &str) -> (World, Rc<ScriptedModel>) {
        let (world, _) = World::planning(json!({"mode": "drive"}), [""; 0]);
        let model = ScriptedModel::new([reply, "press space\nDONE It is saved."]);
        world.services.kept.replace(Some(model.clone()));
        let wanted = Wanted::new(words, Origin::User);
        world.session.planning.start(wanted).unwrap().work.await.unwrap();
        (world, model)
    }

    /// So many ms after that an app asks this.
    async fn asks(world: &World, after: u64, what: &str) {
        sleep(Duration::from_millis(after)).await;
        let state = json!({"held": [], "pointer": {"x": 0, "y": 0}, "drive_consent": true, "app_asks": what});
        world.say("client.state", state).await;
        sleep(Duration::from_secs(1)).await;
    }

    const CLOSED: &str = "press tab\nDONE It is closed.";

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_errand_goes_on_when_an_app_asks_something_after_its_last_words() {
        let (world, model) = done("close it and save it", CLOSED).await;
        asks(&world, 400, "Save the changes?").await;
        assert_eq!(world.app.lines(), ["press tab", "press space"]);
        assert_eq!(world.app.values("say", "text"), ["It is closed.", "It is saved."]);
        let told = model.prompt(1);
        let news =
            told.find("they were told so: do none of it again. But now an app asks this: \"Save the changes?\".");
        let request = told.find("[the user asks] close it and save it");
        assert!(news.is_some() && news < request, "{told}");
        asks(&world, 400, "Are you sure?").await;
        assert_eq!(model.turns(), 2, "once is enough");
        assert!(!world.place.floor.is_busy());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_is_over_when_that_was_meant_or_comes_late_or_anything_else_began() {
        for (words, reply) in [
            ("print it", "press tab\nDONE The print dialog is open."),
            ("close it", "press tab\nDONE Do you want to save it?"),
        ] {
            let (world, model) = done(words, reply).await;
            asks(&world, 400, "Save the changes?").await;
            assert_eq!(model.turns(), 1, "{words}");
        }
        let (world, model) = done("close it", CLOSED).await;
        asks(&world, 4000, "Save the changes?").await;
        assert_eq!(model.turns(), 1, "that came of something else");
        let (world, model) = done("close it", CLOSED).await;
        world
            .say(
                "computer.input.nack",
                json!({"scope": "escape", "cmd_ids": [], "released": []}),
            )
            .await;
        asks(&world, 400, "Save the changes?").await;
        assert_eq!(model.turns(), 1, "they stopped it");
        let (world, model) = done("close it", CLOSED).await;
        let lines = vec!["press cmd+t".into()];
        world.session.call(Call::Act { lines }).await.unwrap();
        asks(&world, 400, "Save the changes?").await;
        assert_eq!(model.turns(), 1, "another program works there");
        let (world, model) = done("close it", CLOSED).await;
        let next = Wanted::new("next tab", Origin::User);
        world.session.planning.start(next).unwrap().work.await.unwrap();
        asks(&world, 400, "Save the changes?").await;
        assert_eq!(model.turns(), 1, "they asked for something else");
    }
}
