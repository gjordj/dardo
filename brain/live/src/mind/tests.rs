mod acting;
mod breaking_off;
mod early;
mod ending;
mod internet;
mod list;
mod messages;
mod procedure;
mod screen;
mod signs_in;
mod theirs;

use super::*;
use crate::desk::News;
use crate::errand::Errand;
use crate::history::Past;
use crate::plan::{Plan, plan};
use crate::reply::MAX_COMMANDS;
use crate::testing::{World, button, marked, view};
use dardo_kernel::testing::{Reply as Script, ScriptedModel};
use dardo_language::ENGLISH;
use dardo_lines::{Area, Element, Point, quote};
use dardo_planner::{How, Posted};
use dardo_protocol::brain::Unread;
use futures_util::future::join;
use std::future::pending;
use std::time::Duration;
use tokio::time::{Instant, sleep, timeout};

const STEPS: usize = 3;
const LOOK: &str = "[A screenshot of the screen as it is now is attached; it is 320x240 pixels.]";
const NO_LOOK: &str = "[No screenshot is attached. Reply LOOK if you need to see the screen.]";
const KNOWN: &str =
    "[The screen still looks as in the last screenshot, which counts as attached; it is 320x240 pixels.]";
const OPEN: &str = "open \"Safari\"";

fn mind(world: &World, model: &Rc<ScriptedModel>) -> Mind {
    let tools = world.tools(unbounded_channel().0);
    Mind::new(
        Box::new(model.clone()),
        tools,
        world.eyes(),
        world.online.clone(),
        Thinking::new(world.desk.clone()),
        STEPS,
    )
}

/// The user said `words`, and has finished.
async fn answer(world: &World, model: &Rc<ScriptedModel>, words: &str, look: bool) -> Answer {
    let mut mind = mind(world, model);
    mind.history.tell(words);
    let first = mind.tools.first_step(words).await;
    mind.answer(words, first, look, &SetOnce::new_with(Some(()))).await
}

fn says(words: &str) -> News {
    News::Says(words.into())
}

fn list(steps: &[&str], done: usize) -> News {
    News::Plan(plan(steps, done))
}

/// The lists that they saw, one after another.
fn lists(world: &World) -> Vec<Plan> {
    let news = world.desk.news.borrow();
    let list = |news: &News| match news {
        News::Plan(plan) => Some(plan.clone()),
        _ => None,
    };
    news.iter().filter_map(list).collect()
}

/// When so many steps of the last one are over, from the first one.
async fn is_at(world: &World, over: usize) {
    while lists(world).last().is_none_or(|list| list.over() < over) {
        sleep(Duration::from_millis(10)).await;
    }
}

/// Typed, and it goes on from what was left open before.
fn errand(world: &World, model: &Rc<ScriptedModel>, past: &Past) -> Errand {
    Errand {
        model: Box::new(model.clone()),
        finder: world.finder(),
        online: world.online.clone(),
        steps: 40,
        is_new: true,
        tongue: Tongue::default(),
        more: unbounded_channel().1,
        past: past.clone(),
    }
}

/// Does it on a screen that shows something new 100 ms later, or nothing.
async fn done(first: &str, changes: bool) -> (Vec<News>, Vec<String>, Duration) {
    let world = World::new();
    world.desk.posted.set(Some(Posted {
        at: 0.0,
        client_at: None,
    }));
    let model = ScriptedModel::new([first, "DONE It is dead."]);
    let start = Instant::now();
    let reacts = async {
        sleep(Duration::from_millis(100)).await;
        if changes {
            world.show_another();
        }
        pending::<()>().await;
    };
    tokio::select! {
        _ = answer(&world, &model, "download it", true) => {}
        () = reacts => unreachable!(),
    }
    let told = (1..model.turns()).map(|n| model.prompt(n)).collect();
    (world.desk.news.take(), told, start.elapsed())
}
