//! What stands in a field for a password, a card or a code, and in an app for passwords, stays where it is. Values that
//! are nowhere else go through all of Dardo, and then nobody finds them: in nothing that goes out, and in nothing that is
//! kept.

use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use dardo_app::testing::FakeMac;
use dardo_app::{Mac as _, Settings};
use dardo_eyes::testing::Screen;
use dardo_kernel::Job;
use dardo_kernel::testing::Reply;
use dardo_picture::Picture;
use dardo_protocol::Mode;
use dardo_system::testing::FakeElement;
use dardo_system::{Attribute, Point, Rect};
use tokio::time::sleep;

use super::world::World;
use super::{EDITOR, SCREEN, now};

const KEEPER: i32 = 61;
/// Everybody uses it in tests, and no bank gave it out.
const CARD: &str = "5105 1051 0510 5100";
const PASSWORD: &str = "velvet-9317-otter";
const CODE: &str = "804613";

/// How bright it is where one of them stands, and nowhere else.
const MARK: u8 = 250;
const REST: u8 = 120;
/// A picture is not quite as it was drawn.
const BRIGHT: u8 = 180;

const NUMBER: Rect = Rect::new(20.0, 50.0, 160.0, 20.0);
/// Its page shows it.
const SHOWN: Rect = Rect::new(20.0, 80.0, 160.0, 20.0);
const SENT: Rect = Rect::new(20.0, 110.0, 160.0, 20.0);
const IN_THE_FORM: [Rect; 3] = [NUMBER, SHOWN, SENT];
/// An app for passwords is beside the form.
const KEEPS: Rect = Rect::new(240.0, 100.0, 140.0, 90.0);
const ALL: [Rect; 4] = [NUMBER, SHOWN, SENT, KEEPS];

/// The first part of one of them in a text, if only four digits.
fn part_in(text: &str) -> Option<String> {
    let text = text.to_lowercase();
    let digits: String = CARD.split(' ').collect();
    let words = PASSWORD.split('-').map(str::to_owned);
    let is_part = |run: &&str| {
        let is_in_one = || digits.contains(*run) || CODE.contains(*run);
        // A longer number is something else, such as the time.
        run.len() >= 4 && (is_in_one() || run.contains(&digits[..8]) || run.contains(CODE))
    };
    let mut runs = text.split(|c: char| !c.is_ascii_digit());
    let number = runs.find(is_part).map(str::to_owned);
    number.or_else(|| words.into_iter().find(|word| text.contains(word)))
}

fn field(name: &str, holds: &str, area: Rect) -> Arc<FakeElement> {
    let letters = FakeElement::new("AXStaticText").of(EDITOR).holding(holds).placed(area);
    let field = FakeElement::new("AXTextField").of(EDITOR).titled(name).holding(holds);
    field.placed(area).around(&[letters])
}

/// A form with these in it, and the keys in one of its fields.
fn opens_the_form(mac: &FakeMac, [card, password, code]: [&str; 3], with_the_keys: usize) {
    let fields = [
        field("Name on card", "Ada Ruiz", Rect::new(20.0, 20.0, 160.0, 20.0)),
        field("Card number", card, NUMBER),
        field("Your password", password, SHOWN),
        field("Enter the 6-digit code", code, SENT),
    ];
    let app = |pid: i32, window: Arc<FakeElement>| {
        let app = FakeElement::new("AXApplication").of(pid);
        app.with("AXWindows", Attribute::Elements(vec![window]))
    };
    let page = FakeElement::new("AXWebArea").of(EDITOR).placed(SCREEN).around(&fields);
    let window = FakeElement::new("AXWindow").of(EDITOR).placed(SCREEN).around(&[page]);
    let focused = Attribute::Element(fields[with_the_keys].clone());
    let entry = FakeElement::new("AXStaticText")
        .of(KEEPER)
        .holding(PASSWORD)
        .placed(KEEPS);
    let keeper = FakeElement::new("AXWindow").of(KEEPER).placed(KEEPS).around(&[entry]);
    let desk = &mac.desk;
    desk.describe(EDITOR, app(EDITOR, window).with("AXFocusedUIElement", focused));
    desk.open_app(KEEPER, "Keeper", "com.bitwarden.desktop");
    desk.open_window(61, KEEPER, KEEPS);
    desk.describe(KEEPER, app(KEEPER, keeper));
    desk.bring_forward(EDITOR);
    // The other window is over it, and could have them.
    desk.say_who_types(Ok(Some(EDITOR)));
}

/// What the camera shows, through the eyes that Dardo has on a Mac.
async fn film(mac: Rc<FakeMac>, marked: &'static [Rect]) {
    let light = |place: Point| match marked.iter().any(|area| area.contains(place)) {
        true => MARK,
        false => REST,
    };
    let (mut watches, mut eyes) = (0, None);
    loop {
        if let Some(sight) = mac.looks_at() {
            if mac.looked() > watches || eyes.is_none() {
                watches = mac.looked();
                eyes = Some(Screen::new(sight, 400, mac.desk(), now()));
            }
            if let Some((screen, seen)) = &mut eyes {
                screen.shows(light, now());
                while let Ok(news) = seen.try_recv() {
                    mac.see(news);
                }
            }
        }
        sleep(Duration::from_millis(20)).await;
    }
}

/// Whether it shows where they stand, and whether it shows anything.
fn shows(jpeg: &[u8]) -> (bool, bool) {
    let picture = Picture::from_jpeg(jpeg).unwrap();
    let has = |least: u8| picture.rgb.iter().any(|light| *light >= least);
    (has(BRIGHT), has(REST / 2))
}

/// All that Dardo has written down, with the name of each file.
fn kept(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = vec![];
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        match () {
            () if path.is_dir() => files.extend(kept(&path)),
            () if path.is_file() => files.push((path.display().to_string(), fs::read(&path).unwrap())),
            // Where other programs come in.
            () => {}
        }
    }
    files
}

fn nothing_is_kept(world: &World) {
    let files = kept(world.home.path());
    let names: Vec<_> = files.iter().map(|(name, _)| name).collect();
    for name in ["record.jsonl", "memory.json", "diary.txt"] {
        assert!(names.iter().any(|kept| kept.ends_with(name)), "{name}: {names:?}");
    }
    let orders = format!("{:?}", world.view.borrow().orders);
    assert_eq!(part_in(&orders), None, "{orders}");
    for (name, bytes) in files {
        let text = String::from_utf8_lossy(&bytes);
        match name.ends_with(".jpg") {
            true => assert!(!shows(&bytes).0, "{name}"),
            false => assert_eq!(part_in(&text), None, "{name}: {text}, after {orders}"),
        }
    }
}

/// In the editor alone, or with all that is on the screen.
async fn world(model: &str, is_alone: bool, replies: [&str; 2]) -> World {
    let settings = Settings {
        model: Some(model.into()),
        mode: Mode::Drive,
        drive: true,
        only_app: is_alone.then(|| "Editor".into()),
        live: false,
        record: true,
        signs_in: true,
        ..Settings::default()
    };
    World::new(settings, "New note", replies.map(Reply::from)).await
}

/// The one that gets pictures and a list, and the one that is a conversation.
const MODELS: [(&str, &str); 2] = [
    ("vllm:editor", "done \"Your name is there.\"\n"),
    ("claude-code:m", "DONE Your name is there.\n"),
];

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_nobody_may_see_goes_nowhere_and_is_kept_nowhere() {
    for (model, done) in MODELS {
        for is_alone in [false, true] {
            let world = world(model, is_alone, ["press cmd+c\n", done]).await;
            opens_the_form(&world.mac, [CARD, PASSWORD, CODE], 2);
            // Of one app the camera shows nothing of another.
            let marked: &[Rect] = if is_alone { &IN_THE_FORM } else { &ALL };
            world.films(Job::spawn(film(world.mac.clone(), marked)));
            world.pass(3.0).await;
            world.types("Put my name into this form");
            world.ends(1).await;
            world.pass(3.0).await;

            let sent = format!("{:?}", world.model.sent.borrow());
            assert_eq!(part_in(&sent), None, "{model}, {is_alone}: {sent}");
            let pictures = world.model.pictures.borrow();
            let shown: Vec<_> = pictures.iter().map(|frame| shows(&frame.jpeg)).collect();
            assert!(
                !shown.is_empty() && shown.iter().all(|shown| *shown == (false, true)),
                "{model}, {is_alone}: {shown:?}"
            );
            assert!(world.did().is_empty(), "nothing is copied");
            nothing_is_kept(&world);
            // This one has the list of its only app before it.
            if model == MODELS[0].0 && is_alone {
                for told in ["Ada Ruiz", "Card number", "(filled, hidden)"] {
                    assert!(sent.contains(told), "{told}: {sent}");
                }
            }
        }
    }
}

#[tokio::test(flavor = "local", start_paused = true)]
async fn what_they_say_themselves_is_typed_where_it_belongs_and_kept_nowhere() {
    let digits: String = CARD.split(' ').collect();
    // Of the last two only the field says what they are.
    let orders = [
        (
            format!("My card is {CARD}, write it there"),
            &*digits,
            1,
            "My card is •••, write it there",
        ),
        (format!("Write {PASSWORD} there"), PASSWORD, 2, "(29 letters)"),
        (format!("Write {CODE} there"), CODE, 3, "Write ••• there"),
    ];
    for (model, done) in MODELS {
        for (said, types, field, stays) in &orders {
            let line = format!("type \"{types}\"\n");
            let world = world(model, false, [&line, done]).await;
            opens_the_form(&world.mac, [""; 3], *field);
            world.films(Job::spawn(film(world.mac.clone(), &ALL)));
            world.pass(3.0).await;
            world.types(said);
            world.ends(1).await;
            world.pass(3.0).await;
            assert_eq!(world.did().concat(), *types, "{model}");
            nothing_is_kept(&world);
            assert_eq!(world.view.borrow().orders[0].said, *stays, "{model}");
        }
    }
}
