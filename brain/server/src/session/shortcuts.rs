//! Shortcuts of the user's own: what they stand for, and how somebody gets one.
//! The user says so, or a model writes it for them.

use std::future::pending;
use std::rc::Rc;

use dardo_data::End;
use dardo_gate::{AskedFor, Effects};
use dardo_instant::{already_means, is_taken, meaning, named, put, shortcut, taught, why_taken};
use dardo_kernel::config::{SpokenShortcut, SpokenShortcuts};
use dardo_kernel::job::unless;
use dardo_language::{ENGLISH, Texts};
use dardo_lines::quote;
use dardo_live::Ordered;
use dardo_text::text::capital;
use dardo_text::tongue::Tongue;
use tokio::task::spawn_local;

use super::board::Ending;
use super::trace::Trace;
use super::workplace::Workplace;

/// What they stand for, when all of these words are a shortcut.
pub fn means(words: &str, place: &Workplace) -> Option<String> {
    meaning(words, &place.config.shortcuts.list())
}

/// The same, and other words stand for themselves.
pub fn wants(words: &str, place: &Workplace) -> String {
    means(words, place).unwrap_or_else(|| words.into())
}

/// "Cuando diga correo, abre Gmail."
pub struct Lesson {
    new: SpokenShortcut,
    /// They read in it what came of that.
    tongue: Tongue,
}

impl Lesson {
    /// `None`: they want something else.
    pub fn read(words: &str, place: &Workplace) -> Option<Lesson> {
        let new = taught(words, place.tongue())?;
        let tongue = Tongue::of(words);
        Some(Lesson { new, tongue })
    }

    /// Whoever acts goes on. For words that mean something else already they have
    /// to say yes.
    pub async fn keep(self, place: &Workplace, trace: Trace) -> Ordered {
        let new = self.new;
        let tongue = place.tongue().then(self.tongue);
        let (own, texts) = (&place.config.shortcuts, tongue.texts());
        // Theirs can be older than an order with that name, and it still works.
        if means(&new.says, place).is_none() && is_taken(&new.says, tongue) {
            return Ordered::Failed(why_taken(&new.says, texts));
        }
        let before = named(&new.says, &own.list()).cloned();
        if let Some(before) = before.filter(|before| before.means != new.means) {
            let Some(turn) = place.floor.take_for(trace.clone()) else {
                // Whoever acts may ask them something, too.
                return Ordered::Failed(already_means(&before, texts));
            };
            let question = (change_it(&before, texts), tongue);
            let reply = place
                .client
                .asks(None, question, false, None, Effects::new(), pending());
            if !unless(turn.stopped(), reply).await.is_ok_and(|reply| reply.is_a_yes()) {
                return Ordered::Nothing;
            }
        }
        let (told, line) = (got_it(&new, texts), written(&new));
        own.change(|own| put(own, new));
        trace.did_itself(&line);
        place.says(told);
        Ordered::Done(line)
    }

    /// Nobody waits for it here, so that they can also stop it. The app hears of
    /// its end as of any other request. `said`: all of it, in their words.
    pub fn begin(self, said: String, place: Rc<Workplace>, trace: Trace) {
        spawn_local(async move {
            let ending = match self.keep(&place, trace.clone()).await {
                Ordered::Done(_) => {
                    trace.ends(End::Done);
                    Ending::Done
                }
                Ordered::Failed(why) => {
                    trace.fails(&why);
                    place.says(why);
                    Ending::Stopped
                }
                _ => {
                    trace.ends(End::Done);
                    Ending::Stopped
                }
            };
            place.board.did(&said, ending);
        });
    }
}

/// The line with which a model does the same.
fn written(SpokenShortcut { says, means }: &SpokenShortcut) -> String {
    format!("shortcut {} {}", quote(says), quote(means))
}

fn got_it(new: &SpokenShortcut, texts: &Texts) -> String {
    texts.shortcuts.got_it(&texts.writing.quoted(&new.says))
}

fn change_it(before: &SpokenShortcut, texts: &Texts) -> String {
    let [says, means] = [&capital(&before.says), &before.means].map(|words| texts.writing.quoted(words));
    texts.shortcuts.change_it(&means, &says)
}

/// A model writes it for them, who speak this `tongue`. `asked`: in their own words,
/// and the shortcut may not ask for more than that. The error is for the model.
pub fn add(own: &SpokenShortcuts, says: &str, means: &str, asked: &AskedFor, tongue: Tongue) -> Result<(), String> {
    let new = shortcut(says, means).ok_or("it takes one to four words, and what they stand for")?;
    if is_taken(says, tongue) {
        return Err(why_taken(says, ENGLISH));
    }
    if let Some(before) = named(says, &own.list()).filter(|before| before.means != new.means) {
        let already = already_means(before, ENGLISH);
        let first = format!("To change it, take it away first: shortcut {}", quote(says));
        return Err(format!("{already} {first}"));
    }
    if !asked.allows(&new.means) {
        return Err("the user did not ask for that in their own words".into());
    }
    own.change(|own| put(own, new));
    Ok(())
}

pub fn remove(own: &SpokenShortcuts, says: &str) -> Result<(), String> {
    let all = own.list();
    let Some(gone) = named(says, &all) else {
        let theirs: Vec<String> = all.iter().map(|one| quote(&one.says)).collect();
        return Err(format!("it is none of theirs, which are: {}", theirs.join(", ")));
    };
    own.change(|own| own.retain(|one| one != gone));
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use dardo_kernel::testing::ScriptedModel;
    use dardo_live::News;
    use serde_json::json;
    use tokio::time::{sleep, timeout};

    use super::*;
    use crate::session::live::testing::{config, desk};
    use crate::session::testing::{World, came, judged_by_words};

    fn one(says: &str, means: &str) -> SpokenShortcut {
        SpokenShortcut {
            says: says.into(),
            means: means.into(),
        }
    }

    /// The user has this one, and nothing is asked of a model.
    fn world(own: Option<SpokenShortcut>) -> World {
        let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), judged_by_words());
        world.place.config.shortcuts.set(own.into_iter().collect(), true);
        world.services.record.keep(true);
        world
    }

    /// How each of their requests ended, for an app.
    fn ended(world: &World) -> Vec<String> {
        let states = world.app.values("task.updated", "state");
        states.into_iter().filter(|state| state != "active").collect()
    }

    async fn says(world: &World, text: &str, spoken: bool) {
        world
            .say("input.text.append", json!({"text": text, "spoken": spoken}))
            .await;
        // The record has the picture of what came of it.
        sleep(Duration::from_secs(3)).await;
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_word_is_what_they_said_that_it_stands_for() {
        for spoken in [false, true] {
            let world = world(None);
            says(&world, "Cuando diga correo, abre Gmail.", spoken).await;
            assert_eq!(
                world.app.values("say", "text"),
                ["Hecho. Di **«correo»** cuando quieras."]
            );
            assert_eq!(world.place.config.shortcuts.list(), [one("correo", "abre Gmail")]);
            assert_eq!(world.app.lines(), [""; 0]);
            assert_eq!(ended(&world), ["done"], "whoever waits for that goes on");
            says(&world, "Correo, por favor.", spoken).await;
            assert_eq!(world.app.lines(), ["open \"Gmail\""]);
            let orders = world.orders();
            let shown: Vec<_> = orders.iter().map(|order| (&*order.said, came(order))).collect();
            let expected = [
                ("Cuando diga correo, abre Gmail.", "shortcut (19 letters): ok"),
                ("Correo, por favor.", "open \"Gmail\": ok"),
            ];
            assert_eq!(shown, expected.map(|(said, did)| (said, vec![did.into()])));
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn what_a_word_stands_for_changes_with_a_yes() {
        for (spoken, answer, means) in [
            (false, "sí", "abre Notas"),
            (true, "Vale.", "abre Notas"),
            (false, "no", "abre Calendar"),
            (true, "Abre Safari.", "abre Calendar"),
        ] {
            let world = world(Some(one("agenda", "abre Calendar")));
            says(&world, "Cuando diga agenda, abre Notas.", spoken).await;
            let asked = &world.app.heard("confirm.request")[0];
            assert_eq!(asked["summary"], "«Agenda» significa «abre Calendar». ¿Lo cambio?");
            assert_eq!(asked.get("by_itself"), None, "it waits for a yes");
            assert_eq!(world.app.values("say", "text"), [""; 0]);
            says(&world, answer, spoken).await;
            assert_eq!(world.place.config.shortcuts.list(), [one("agenda", means)], "{answer}");
            let changed = means == "abre Notas";
            assert_eq!(world.app.heard("say").len(), usize::from(changed), "{answer}");
            assert_eq!(ended(&world)[0], if changed { "done" } else { "stopped" }, "{answer}");
            assert!(!world.place.floor.is_busy(), "{answer}");
        }
    }

    /// They paused in the middle, and the end of it alone is in English.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn the_question_about_a_lesson_says_the_language_of_all_of_it() {
        let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), config());
        world
            .place
            .config
            .shortcuts
            .set(vec![one("mi agenda", "abre Calendar")], true);
        let live = world.session.live.clone();
        let desk = desk(&world, &live).await;
        for words in ["Cuando diga mi agenda,", "open Notes."] {
            desk.tell(News::Heard {
                words: words.into(),
                means: None,
                complete: true,
                goes_on: false,
                stops: false,
            });
        }
        let lesson = desk.order("Cuando diga mi agenda, open Notes.").unwrap();
        let waits = timeout(Duration::from_secs(1), lesson.run).await;
        assert!(waits.is_err(), "{waits:?}");
        let asked = &world.app.heard("confirm.request")[0];
        assert_eq!(asked["summary"], "«Mi agenda» significa «abre Calendar». ¿Lo cambio?");
        assert_eq!(asked["language"], "es");
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn one_that_is_older_than_the_order_of_that_name_changes_too() {
        let world = world(Some(one("clic", "abre Calendar")));
        says(&world, "Cuando diga clic, abre Notas.", false).await;
        says(&world, "sí", false).await;
        assert_eq!(world.place.config.shortcuts.list(), [one("clic", "abre Notas")]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_order_of_its_own_stays_what_it_is() {
        let world = world(None);
        says(&world, "Cuando diga para, cierra Safari.", false).await;
        assert_eq!(
            world.app.values("say", "text"),
            ["«Para» ya hace otra cosa: elige otra palabra."]
        );
        assert_eq!(world.place.config.shortcuts.list(), []);
        assert_eq!(
            (world.orders()[0].ended, ended(&world)),
            (End::Failed, vec!["stopped".into()])
        );
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn whoever_acts_goes_on_beside_a_lesson() {
        let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), config());
        let live = world.session.live.clone();
        let desk = desk(&world, &live).await;
        let acts = world.place.floor.take().unwrap();
        for (said, came) in [
            (
                "When I say mail, open Gmail.",
                Ordered::Done("shortcut \"mail\" \"open Gmail\"".into()),
            ),
            // And it may ask them something itself.
            (
                "When I say mail, open Outlook.",
                Ordered::Failed("“Mail” already means “open Gmail”.".into()),
            ),
        ] {
            let lesson = desk.order(said).unwrap();
            assert!(!lesson.acts, "{said}");
            assert_eq!(lesson.run.await, came, "{said}");
        }
        assert_eq!(acts.stop(), None);
        assert_eq!(desk.means("Mail.").as_deref(), Some("open Gmail"));
        assert_eq!(desk.means("The mail."), None);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_model_writes_what_they_ask_for_and_no_more() {
        let world = World::with(json!({"mode": "drive"}), ScriptedModel::new([""; 0]), config());
        let live = world.session.live.clone();
        let desk = desk(&world, &live).await;
        desk.tell(News::Heard {
            words: "Hazme un atajo para el correo".into(),
            means: None,
            complete: true,
            goes_on: false,
            stops: false,
        });
        assert_eq!(desk.shortcut("correo", Some("abre Gmail")), Ok(()));
        for (says, means, why) in [
            (
                "correo",
                "abre Outlook",
                "“Correo” already means “abre Gmail”. To change it, take it away first: shortcut \"correo\"",
            ),
            (
                "para",
                "abre Gmail",
                "“Para” already does something else, so pick another word.",
            ),
            (
                "uno de los de Ana",
                "abre Gmail",
                "it takes one to four words, and what they stand for",
            ),
            ("informe", "", "it takes one to four words, and what they stand for"),
            (
                "informe",
                "manda el informe a Ana",
                "the user did not ask for that in their own words",
            ),
        ] {
            assert_eq!(desk.shortcut(says, Some(means)), Err(why.into()));
        }
        let none = "it is none of theirs, which are: \"correo\"";
        assert_eq!(desk.shortcut("agenda", None), Err(none.into()));
        assert_eq!(desk.shortcut("Correo", None), Ok(()));
        assert_eq!(world.place.config.shortcuts.list(), []);
    }
}
