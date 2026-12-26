//! Pictures of the windows, without a window on the user's screen, and with
//! made-up data. What is behind a window shines through its picture. Those
//! that end in "1x" are as on a display with one pixel for each point, and what
//! stands before "light" or "dark" is the language.
//!
//! `cargo run -p dardo-ui --example shots -- <folder> [en,es]`: in all languages, or in these.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::sync::Arc;

    use dardo_app::{Before, Missing, Settings, Update, View};
    use dardo_language::Written;
    use dardo_protocol::Label;
    use dardo_protocol::brain::Tokens;
    use dardo_ui::testing::host::Display;
    use dardo_ui::testing::{Act, Draft, OffScreen, Own, Shown, Window, Windows, in_the_menu_bar, samples};
    use objc2::MainThreadMarker;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSAccessibility, NSView};
    use objc2_foundation::{NSPoint, NSRect, NSSize};

    let folder = PathBuf::from(std::env::args().nth(1).expect("the folder for the pictures"));
    let mtm = MainThreadMarker::new().expect("a program begins on its main thread");
    let act: Act = Rc::new(|_| {});
    let save = |name: String, window: OffScreen| {
        for (dark, light) in [(false, "light"), (true, "dark")] {
            for (pixels, at) in [(2.0, ""), (1.0, "-1x")] {
                window.is_dark(dark);
                window.has_pixels(pixels);
                window.save(&folder.join(format!("{name}-{light}{at}.png")));
            }
        }
    };

    let screen = NSRect::new(NSPoint::ZERO, NSSize::new(1512.0, 945.0));
    let display = Display {
        frame: screen,
        visible: screen,
        notch: None,
    };
    let codes = std::env::args().nth(2);
    let is_asked = |language: &Written| {
        let codes = codes.as_deref();
        codes.is_none_or(|codes| codes.split(',').any(|code| code == language.code()))
    };
    // `lit`: so many rows down is the one under the pointer.
    let shoot_box = |name: &str, view: &View, own: &mut Own, lit: usize| {
        for language in Written::all().filter(is_asked) {
            let view = View {
                shown_in: Some(language),
                ..view.clone()
            };
            own.clock.language = view.shown_in;
            let windows = Windows::new(act.clone(), Rc::new(|| {}), mtm);
            windows.show(Shown::Box.content(&view, own), true);
            let panel = OffScreen::instead_of(windows.menu_box.open(None, display), mtm);
            (0..lit).for_each(|_| windows.menu_box.step(1));
            save(format!("box-{name}-{}", language.code()), panel);
        }
    };
    let mut own = samples::own();
    let mut taken = samples::own();
    taken.keyboard.dictates = true;
    let mut records = samples::own();
    records.is_recording = true;
    let mut refused = samples::own();
    refused.is_recording = true;
    refused.pressed("cmd+space".parse().expect("a shortcut"), &Settings::default());
    let asks = View {
        doing: Some(Label::Asking),
        ..samples::working()
    };
    // As much as a day can take.
    let used = Tokens {
        input: 888_000_000,
        output: 888_000,
        microdollars: 8_888_000_000,
        ..Tokens::default()
    };
    let used = View {
        tokens: Some((used, samples::NOW)),
        ..samples::behind()
    };
    let listening = View {
        tokens: samples::recorded().tokens,
        ..samples::ready()
    };
    let nothing_yet = View {
        orders: Arc::default(),
        ..samples::ready()
    };
    let with_keys = |keys: &str| View {
        settings: samples::with_keys(keys).settings,
        ..asks.clone()
    };
    let (program, sign_in) = (Some(Missing::Program), Some(Missing::SignIn));
    for (name, view, lit) in [
        ("listening", listening, 0),
        ("nothing-yet", nothing_yet, 0),
        ("muted", samples::muted(), 0),
        ("on-a-call", samples::on_a_call(), 0),
        ("broken", samples::broken(), 0),
        ("loading", samples::loading(), 0),
        ("no-internet", samples::without_internet(), 0),
        ("behind", used, 0),
        ("limits", samples::used_up(94), 0),
        ("working", samples::working(), 3),
        ("asks", asks.clone(), 0),
        ("starting", View::default(), 0),
        ("records-voice", samples::recorded(), 0),
        ("keys-two", with_keys("cmd+k"), 0),
        ("keys-three", with_keys("option+cmd+k"), 0),
        ("keys-most", with_keys("control+option+shift+cmd+space"), 0),
        ("no-claude", samples::without_claude(program, false), 0),
        ("signed-out", samples::without_claude(sign_in, false), 0),
        ("installed", samples::installed(), 0),
        ("allowing", samples::allowing(), 0),
        ("refused", samples::refused(), 0),
        ("blind", samples::blind(), 0),
        ("stale", samples::stale(), 0),
    ] {
        shoot_box(name, &view, &mut own, lit);
    }
    for (name, own) in [
        ("keys", &mut records),
        ("keys-refused", &mut refused),
        ("keys-taken", &mut taken),
    ] {
        shoot_box(name, &samples::ready(), own, 0);
    }

    // The piece of the menu bar.
    for (name, view) in [
        ("alone", samples::ready()),
        ("5", samples::used_up(5)),
        ("94", samples::used_up(94)),
        ("100", samples::used_up(100)),
    ] {
        let (button, size) = in_the_menu_bar(&view, &own, mtm);
        save(format!("icon-{name}"), OffScreen::new(&button, size, mtm));
    }

    /// The first row that can be tried.
    fn tried(view: &NSView, title: &str) -> Option<Retained<NSView>> {
        let name = view.accessibilityLabel();
        if name.is_some_and(|name| name.to_string().ends_with(title)) {
            return Some(view.into());
        }
        view.subviews().iter().find_map(|view| tried(&view, title))
    }
    let shoot = |name: &str, window: Window, view: &View, mut own: Own| {
        for language in Written::all().filter(is_asked) {
            let view = View {
                shown_in: Some(language),
                ..view.clone()
            };
            own.clock.language = view.shown_in;
            let windows = Windows::new(act.clone(), Rc::new(|| {}), mtm);
            let frame = windows.turn_to(window);
            windows.show(Shown::Window(window).content(&view, &own), true);
            let window = OffScreen::instead_of(&frame.window, mtm);
            let page = window.window.contentView().expect("a window has one");
            if let Some(row) = tried(&page, language.texts().learn.try_it) {
                // It looks as it does under the pointer.
                window.window.makeFirstResponder(Some(&row));
            }
            save(format!("{name}-{}", language.code()), window);
        }
    };
    let ready = samples::ready();
    let with = |change: fn(&mut Settings)| samples::with(samples::ready(), change);
    let release = samples::release;

    let looks_for = |say: &str| Own {
        say: say.into(),
        ..samples::own()
    };
    shoot("say", Window::Say, &ready, samples::own());
    shoot("say-found", Window::Say, &ready, looks_for("tab"));
    shoot("say-none", Window::Say, &ready, looks_for("xyz"));
    // Two days later the last versions are there.
    let mut later = samples::own();
    later.clock.now += 2.0 * 86_400.0;
    shoot("news", Window::News, &ready, later);

    let words = samples::with_words(&["Siobhan", "Zaragoza", "Kubernetes", "Ada Byron"]);
    shoot("my-words", Window::MyWords, &words, samples::own());
    shoot("my-words-none", Window::MyWords, &ready, samples::own());

    let shortcuts = samples::with_shortcuts(&[
        ("guarda", "pulsa ⌘S"),
        ("mi dirección", "escribe «Calle Mayor 1, Madrid»"),
        ("agenda", "abre Calendar"),
        ("buenos días", "abre Gmail, Calendar y Notas"),
    ]);
    let writes = |text: &str| Own {
        shortcut: Draft {
            text: text.into(),
            of: None,
            is_entered: true,
        },
        ..samples::own()
    };
    for (name, view, own) in [
        ("shortcuts", &shortcuts, samples::own()),
        ("shortcuts-none", &ready, samples::own()),
        ("shortcuts-there", &shortcuts, writes("Cuando diga agenda, abre Notas")),
        ("shortcuts-taken", &shortcuts, writes("Cuando diga para, cierra Safari")),
        ("shortcuts-unclear", &shortcuts, writes("correo")),
    ] {
        shoot(name, Window::Shortcuts, view, own);
    }

    for (name, view) in [
        ("general", ready.clone()),
        ("general-programs", with(|settings| settings.programs_ask = true)),
        ("general-limits", samples::used_up(94)),
        ("general-up-to-date", samples::with_news(Update::UpToDate)),
        ("general-updating", samples::with_news(Update::Coming(release()))),
        ("general-out", samples::with_news(Update::Out(release()))),
        ("general-no-answer", samples::with_news(Update::NoAnswer)),
    ] {
        shoot(name, Window::General, &view, samples::own());
    }
    for (name, view) in [
        ("before-counts-down", ready.clone()),
        ("before-asks", with(|settings| settings.act(Before::Asks))),
        ("before-at-once", with(|settings| settings.act(Before::AtOnce))),
        ("before-pays", with(|settings| settings.pays = true)),
    ] {
        shoot(name, Window::BeforeItActs, &view, samples::own());
    }
    shoot("privacy", Window::Privacy, &ready, samples::own());
    shoot(
        "privacy-records-voice",
        Window::Privacy,
        &samples::recorded(),
        samples::own(),
    );

    // As if the last one had opened the settings, of which there is a picture by now.
    let mut opened = samples::busy(200);
    let settings = folder.join("general-en-light.png");
    Arc::make_mut(&mut opened.orders)[0].did[0].seen = settings.to_str().map(String::from);
    let looks_at = |view: &View, place: usize| Own {
        order: view.orders.get(place).map(|order| order.at),
        ..samples::own()
    };
    let asks = Own {
        forgets: true,
        ..samples::own()
    };
    for (name, view, own) in [
        ("history", &samples::busy(200), samples::own()),
        ("history-asks", &ready, asks),
        ("history-none", &samples::new(), samples::own()),
        ("history-one", &opened, looks_at(&opened, 0)),
        // Its words are long.
        ("history-failed", &ready, looks_at(&ready, 2)),
    ] {
        shoot(name, Window::History, view, own);
    }

    let without_claude = samples::without_claude;
    for (name, view) in [
        ("no-claude", without_claude(program, false)),
        ("claude-comes", without_claude(program, true)),
        ("claude-offline", samples::offline()),
        ("signed-out", without_claude(sign_in, false)),
        ("signs-in", without_claude(sign_in, true)),
        ("claude-is-here", without_claude(None, false)),
        ("asks", samples::installed()),
        ("allowing", samples::allowing()),
        ("refused", samples::refused()),
        ("stale", samples::stale()),
        ("done", samples::ready()),
    ] {
        shoot(&format!("first-{name}"), Window::FirstSteps, &view, samples::own());
    }
}
