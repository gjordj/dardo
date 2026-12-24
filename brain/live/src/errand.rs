//! One request, answered as Live answers: the model writes the whole way to
//! what the user wants, and sees the screen again only where it has to.

use dardo_kernel::Conversation;
use dardo_kernel::online::Online;
use dardo_text::tongue::Tongue;
use tokio::sync::SetOnce;
use tokio::sync::mpsc::unbounded_channel;

use crate::finder::Finder;
use crate::history::they_speak;
use crate::mind::{Answer, Mind};
use crate::targets::Targets;
use crate::tools::Tools;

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
}

impl Errand {
    /// Dropping it stops what runs. `about`: what the model should know,
    /// before what the user asks.
    pub async fn run(self, mut about: Vec<String>, asked: &str) -> Answer {
        let (desk, eyes) = (self.finder.desk.clone(), self.finder.eyes.clone());
        // Nobody waits for a task that it hands over.
        let tools = Tools::new(desk, Targets::new(self.finder), unbounded_channel().0);
        let mut mind = Mind::new(self.model, tools, eyes, self.online, self.steps);
        mind.tongue = self.tongue;
        mind.tongue.hears(asked);
        about.push(format!("[the user asks] {asked}{}", they_speak(asked, mind.tongue)));
        mind.history.tell(about.join("\n\n"));
        let first = match self.is_new {
            true => mind.tools.first_step(asked).await,
            false => None,
        };
        let answer = mind.answer(asked, first, true, &SetOnce::new_with(Some(()))).await;
        // Whoever goes on with it has a list of their own.
        mind.tools.end_plan();
        answer
    }
}

#[cfg(test)]
mod tests {
    use dardo_kernel::testing::ScriptedModel;

    use super::*;
    use crate::testing::{World, button};

    #[tokio::test(start_paused = true)]
    async fn goes_the_whole_way_in_one_reply() {
        let world = World::new();
        world
            .desk
            .shows([button("Appearance", 20, 40), button("Dark", 200, 40)]);
        let model = ScriptedModel::new(["click @\"Appearance|Apariencia\"\nclick @\"Dark|Oscuro\"\nDONE Listo."]);
        let errand = Errand {
            model: Box::new(model.clone()),
            finder: world.finder(),
            online: world.online.clone(),
            steps: 8,
            is_new: true,
            tongue: Tongue::default(),
        };
        let ended = errand
            .run(vec!["The user speaks Spanish.".into()], "ponlo oscuro")
            .await;
        assert!(matches!(ended, Answer::Given(words) if words == "Listo."));
        assert_eq!(*world.desk.lines.borrow(), ["click 40 50", "click 220 50"]);
        assert_eq!((model.turns(), model.sent.borrow()[0].images), (1, 1));
        let told = model.prompt(0);
        assert!(told.starts_with("The user speaks Spanish.\n\n[the user asks] ponlo oscuro\n\n[A screenshot"));
    }

    /// It goes on with something, and they had asked for that dialog too.
    #[tokio::test(start_paused = true)]
    async fn a_dialog_they_asked_for_is_no_news_when_it_goes_on() {
        let world = World::new();
        world.desk.first.replace(Some("open \"Mail\"".into()));
        world.desk.bring_up.borrow_mut().push_back(Some("Print"));
        let model = ScriptedModel::new(["press cmd+p\nDONE There it is.", "DONE"]);
        let errand = Errand {
            model: Box::new(model.clone()),
            finder: world.finder(),
            online: world.online.clone(),
            steps: 8,
            is_new: false,
            tongue: Tongue::default(),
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
                model: Box::new(model.clone()),
                finder: world.finder(),
                online: world.online.clone(),
                steps: 8,
                is_new: true,
                tongue: Tongue::Spanish,
            };
            errand.run(vec![], asked).await;
            assert!(model.prompt(0).starts_with(told), "{}", model.prompt(0));
        }
    }
}
