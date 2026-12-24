//! "Replace the file?" can come up a moment after the last words of an errand.
//! Then a model goes on with it, unless anything else has begun by then.

use std::rc::Rc;
use std::time::Duration;

use freefall_data::By;
use freefall_kernel::job::unless;
use freefall_live::is_meant;
use tokio::task::spawn_local;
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
        spawn_local(async move {
            let client = &planning.place.client;
            // Its last words can be one, too: a card.
            let last = client.last_line();
            let next = client.app_questions.next(|| client.last_line() == last);
            if let Ok(asks) = unless(sleep(COMES_WITHIN), next).await
                && !is_meant(&about)
                // It is on the picture of whoever works there.
                && !planning.place.floor.is_busy()
            {
                planning.goes_on(task, asks);
            }
        });
    }

    fn goes_on(self: &Rc<Self>, task: u64, asks: String) {
        let place = &self.place;
        let wanted = Wanted {
            asks: Some(asks),
            trace: place.orders(&self.title(task), By::Again, Came::now(place.clock)),
            ..Wanted::again(task)
        };
        // Nobody ordered it, so nobody hears why not.
        let _ = self.start(wanted);
    }
}

#[cfg(test)]
mod tests {
    use freefall_gate::AskedFor;
    use freefall_kernel::testing::ScriptedModel;
    use freefall_protocol::Origin;
    use serde_json::json;

    use super::*;
    use crate::session::testing::{World, came};

    /// Its model writes this reply for an errand, and one more.
    fn world(reply: &str) -> (World, Rc<ScriptedModel>) {
        let (world, _) = World::planning(json!({"mode": "drive"}), [""; 0]);
        let model = ScriptedModel::new([reply, "press space\nDONE It is saved."]);
        world.services.kept.replace(Some(model.clone()));
        world.services.record.keep(true);
        (world, model)
    }

    async fn done(words: &str, reply: &str) -> (World, Rc<ScriptedModel>) {
        does(Wanted::new(words, Origin::User), reply).await
    }

    async fn does(wanted: Wanted, reply: &str) -> (World, Rc<ScriptedModel>) {
        let (world, model) = world(reply);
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
    async fn an_errand_does_not_say_that_it_is_done_while_an_app_asks_something() {
        let (world, model) = world(CLOSED);
        world.app.takes.set(Duration::from_secs(1));
        let work = world.session.planning.start(Wanted::new("close it", Origin::User));
        asks(&world, 500, "Save the changes?").await;
        work.unwrap().work.await.unwrap();
        assert_eq!(world.app.values("say", "text"), ["It is saved."]);
        let told = model.prompt(1);
        assert!(told.contains("an app asks this: \"Save the changes?\"."), "{told}");
    }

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
        // They see what was done for it.
        let orders = world.orders();
        assert_eq!((orders.len(), orders[0].by), (1, By::Again));
        assert_eq!(came(&orders[0]), ["press space: ok"]);
    }

    /// Nobody goes on with it. `then`: what happens before the app asks.
    async fn is_over(words: &str, reply: &str, after: u64, then: impl AsyncFn(&World)) {
        let (world, model) = done(words, reply).await;
        then(&world).await;
        asks(&world, after, "Save the changes?").await;
        assert_eq!((model.turns(), world.orders().len()), (1, 0), "{words}: {reply}");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_is_over_when_that_was_meant_or_comes_late() {
        is_over(
            "print it",
            "press tab\nDONE The print dialog is open.",
            400,
            async |_| {},
        )
        .await;
        is_over("close it", "press tab\nDONE Do you want to save it?", 400, async |_| {}).await;
        is_over("close it", CLOSED, 4000, async |_| {}).await;
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_another_program_asked_for_is_over_with_its_last_words() {
        let wanted = Wanted {
            asked: Some(AskedFor::by_a_program("Claude Code")),
            ..Wanted::new("close it", Origin::Model)
        };
        let (world, model) = does(wanted, CLOSED).await;
        asks(&world, 400, "Save the changes?").await;
        assert_eq!((model.turns(), world.app.lines()), (1, vec!["press tab".into()]));
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn it_is_over_when_they_stop_it_or_anything_else_begins() {
        is_over("close it", CLOSED, 400, async |world| {
            let stop = json!({"scope": "escape", "cmd_ids": [], "released": []});
            world.say("computer.input.nack", stop).await;
        })
        .await;
        is_over("close it", CLOSED, 400, async |world| {
            let turn = world.place.floor.take().unwrap();
            spawn_local(async move {
                sleep(Duration::from_secs(2)).await;
                drop(turn);
            });
        })
        .await;
    }
}
