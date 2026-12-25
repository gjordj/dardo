//! One request, answered as Live answers: the model writes the whole way to
//! what the user wants, and sees the screen again only where it has to.

use std::future::pending;

use dardo_kernel::Conversation;
use dardo_kernel::job::unless;
use dardo_kernel::online::Online;
use dardo_text::tongue::Tongue;
use tokio::sync::SetOnce;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::finder::Finder;
use crate::history::{Past, they_speak};
use crate::mind::{Answer, INTERRUPTED, Mind};
use crate::targets::Targets;
use crate::thinking::Thinking;
use crate::tools::Tools;

/// Before the words of a request.
const ASKS: &str = "[the user asks]";

pub struct Errand {
    /// It was told the [`crate::instructions`].
    pub model: Box<dyn Conversation>,
    pub finder: Finder,
    /// Whether the model can be reached.
    pub online: Online,
    /// Replies that it may write.
    pub steps: usize,
    /// Nothing was done for it yet.
    pub is_new: bool,
    /// What the user was told things in before they asked that.
    pub tongue: Tongue,
    /// What they add to it while it is at work.
    pub more: UnboundedReceiver<String>,
    /// Where a procedure is that was broken off, and where this one leaves its own.
    pub past: Past,
}

impl Errand {
    /// Dropping it stops what runs. `about`: what the model should know,
    /// before what the user asks.
    pub async fn run(self, mut about: Vec<String>, asked: &str) -> Answer {
        let (desk, eyes) = (self.finder.desk.clone(), self.finder.eyes.clone());
        // Nobody waits for a task that it hands over.
        let tools = Tools::new(desk.clone(), Targets::new(self.finder), unbounded_channel().0);
        let tools = tools.goes_on_from(self.past);
        // It never begins: a job has a label of its own that says it.
        let thinking = Thinking::new(desk.clone());
        let mut mind = Mind::new(self.model, tools, eyes, self.online, thinking, self.steps);
        mind.tongue = self.tongue;
        mind.tongue.hears(asked);
        about.push(format!("{ASKS} {asked}{}", they_speak(asked, mind.tongue)));
        mind.history.tell(about.join("\n\n"));
        mind.tools.hears(asked);
        mind.tells_what_is_left(asked);
        let mut first = match self.is_new {
            true => mind.tools.first_step(asked).await,
            false => None,
        };
        let (mut asked, mut more) = (asked.to_owned(), self.more);
        let sure = SetOnce::new_with(Some(()));
        let answer = loop {
            let added = async {
                match more.recv().await {
                    // A question goes with the work that asks it.
                    Some(words) => (words, desk.question().is_some()),
                    // Nobody is there any more who could add to it.
                    None => pending().await,
                }
            };
            let (words, was_asked) = match unless(added, mind.answer(&asked, first.take(), true, &sure)).await {
                Ok(answer) => break answer,
                Err(added) => added,
            };
            let (was_waiting, only_waited) = (was_asked && mind.was_acting(), mind.waits());
            mind.break_off("not run: they added something first", was_waiting);
            mind.tongue.hears(&words);
            mind.history.tell(format!("{ASKS} {words}"));
            mind.tools.hears(&words);
            asked = format!("{asked}\n{words}");
            // Nothing was under way while it only waited.
            if !only_waited {
                mind.history.tell(INTERRUPTED);
                mind.tells_what_is_left(&asked);
            }
        };
        // Whoever goes on with it has a list of their own.
        mind.tools.end_plan();
        answer
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::time::Duration;

    use dardo_kernel::testing::{Reply, ScriptedModel};
    use futures_util::future::join;
    use tokio::time::sleep;

    use super::*;
    use crate::desk::News;
    use crate::testing::{World, button};

    /// A new one, to which nobody adds anything.
    fn errand(world: &World, model: &Rc<ScriptedModel>) -> Errand {
        Errand {
            model: Box::new(model.clone()),
            finder: world.finder(),
            online: world.online.clone(),
            steps: 8,
            is_new: true,
            tongue: Tongue::default(),
            more: unbounded_channel().1,
            past: Past::default(),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn goes_the_whole_way_in_one_reply() {
        let world = World::new();
        world
            .desk
            .shows([button("Appearance", 20, 40), button("Dark", 200, 40)]);
        let model = ScriptedModel::new(["click @\"Appearance|Apariencia\"\nclick @\"Dark|Oscuro\"\nDONE Listo."]);
        let ended = errand(&world, &model)
            .run(vec!["The user speaks Spanish.".into()], "ponlo oscuro")
            .await;
        assert!(matches!(ended, Answer::Given(words) if words == "Listo."));
        assert_eq!(*world.desk.lines.borrow(), ["click 40 50", "click 220 50"]);
        assert_eq!((model.turns(), model.sent.borrow()[0].images), (1, 1));
        let told = model.prompt(0);
        assert!(told.starts_with("The user speaks Spanish.\n\n[the user asks] ponlo oscuro\n\n[A screenshot"));
    }

    /// The label of the job does.
    #[tokio::test(start_paused = true)]
    async fn says_nothing_of_the_time_that_the_model_takes() {
        let (world, reply) = (World::new(), Reply::from("press tab\nDONE"));
        let slow = Reply {
            before_first: Duration::from_secs(5),
            ..reply
        };
        errand(&world, &ScriptedModel::new([slow]))
            .run(vec![], "look in the mail")
            .await;
        assert_eq!((world.desk.lines.borrow().len(), world.desk.thinks.take()), (1, vec![]));
    }

    /// It goes on with something, and they had asked for that dialog too.
    #[tokio::test(start_paused = true)]
    async fn a_dialog_they_asked_for_is_no_news_when_it_goes_on() {
        let world = World::new();
        world.desk.first.replace(Some("open \"Mail\"".into()));
        world.desk.bring_up.borrow_mut().push_back(Some("Print"));
        let model = ScriptedModel::new(["press cmd+p\nDONE There it is.", "DONE"]);
        let errand = Errand {
            is_new: false,
            ..errand(&world, &model)
        };
        errand.run(vec![], "open Mail and bring up the print dialog").await;
        assert_eq!(*world.desk.lines.borrow(), ["press cmd+p"], "Mail is open already");
        assert_eq!(model.turns(), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn what_they_ask_comes_with_what_they_speak() {
        for (asked, told) in [
            ("Safari", "[the user asks] Safari\n[they speak Spanish]\n"),
            ("open the mail", "[the user asks] open the mail\n[they speak English]\n"),
        ] {
            let (world, model) = (World::new(), ScriptedModel::new(["DONE"]));
            let errand = Errand {
                tongue: Tongue::Spanish,
                ..errand(&world, &model)
            };
            errand.run(vec![], asked).await;
            assert!(model.prompt(0).starts_with(told), "{}", model.prompt(0));
        }
    }

    /// It goes on from there: what is done stays done, and the list on the screen says
    /// what they added.
    #[tokio::test(start_paused = true)]
    async fn what_they_add_comes_on_top_of_what_it_does() {
        let world = World::new();
        world.desk.takes.set(Duration::from_secs(1));
        let model = ScriptedModel::new([
            "plan \"Read the mail\" \"Write it down\"\npress cmd+1\ntick\npress cmd+2\ntick\nDONE Both.",
            "plan \"Write it down\" \"+Look in the calendar\"\npress cmd+2\ntick\npress cmd+3\ntick\nDONE All three.",
        ]);
        let (adds, more) = unbounded_channel();
        let errand = Errand {
            more,
            ..errand(&world, &model)
        };
        let they_add = async {
            sleep(Duration::from_millis(1500)).await;
            adds.send("look in the calendar, too".to_owned()).unwrap();
        };
        let (ended, ()) = join(errand.run(vec![], "read the mail and write it down"), they_add).await;
        assert!(matches!(ended, Answer::Given(words) if words == "All three."));
        assert_eq!(
            *world.desk.lines.borrow(),
            ["press cmd+1", "press cmd+2", "press cmd+2", "press cmd+3"]
        );
        let told = model.prompt(1);
        for part in [
            "press cmd+1 (ok)",
            "[the user asks] look in the calendar, too",
            INTERRUPTED,
            "Still on the list: \"Write it down\".",
        ] {
            assert!(told.contains(part), "{part}: {told}");
        }
        let news = world.desk.news.borrow();
        let is_marked = |news: &News| matches!(news, News::Plan(plan) if plan.steps.iter().any(|step| step.is_added));
        assert!(news.iter().any(is_marked), "{news:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn what_they_add_waits_with_the_rest_for_the_internet() {
        let (world, model) = (World::new(), ScriptedModel::new(["press tab\nDONE"]));
        world.online.set(false);
        let (adds, more) = unbounded_channel();
        let errand = Errand {
            more,
            ..errand(&world, &model)
        };
        let they_add = async {
            sleep(Duration::from_secs(9)).await;
            adds.send("and in the calendar".to_owned()).unwrap();
            sleep(Duration::from_secs(9)).await;
            world.online.set(true);
        };
        join(errand.run(vec![], "look in the mail"), they_add).await;
        assert_eq!((model.turns(), world.desk.lines.borrow().len()), (1, 1));
        let told = model.prompt(0);
        assert!(
            told.contains("[the user asks] look in the mail") && told.contains("[the user asks] and in the calendar")
        );
        assert!(!told.contains(INTERRUPTED), "nothing was under way: {told}");
    }
}
