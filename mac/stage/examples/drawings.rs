//! Paints what Dardo shows into picture files, to look at it. Nothing
//! comes on the screen and nothing of the screen is in them.
//!
//! `cargo run -p dardo-stage --features testing --example drawings -- <folder> [clear | readme | de,ja]`
//!
//! `clear`: they lie on nothing, to lay them on a wallpaper. `readme`: only
//! those that the pictures of the README are made of, on nothing too. Codes of
//! languages: only what Dardo itself says, in each of these.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> std::io::Result<()> {
    pictures::paint()
}

#[cfg(target_os = "macos")]
mod pictures {
    use std::path::Path;
    use std::time::{Duration, Instant};

    use dardo_language::Written;
    use dardo_lines::testing::line;
    use dardo_protocol::Label;
    use dardo_protocol::brain::InkShape;
    use dardo_stage::keys::{Cap, Keys};
    use dardo_stage::testing::{SAY_CANCEL, Shot, press_esc, to_do};
    use dardo_stage::{Asks, Choices, FirstSteps, Landing, Scene, Stage, Stops, Talk, TextSize, Touch, WhatsNew};
    use dardo_system::testing::FakeDesk;
    use dardo_system::{Mapping, Point, Rect};
    use dardo_text::tongue::Tongue;
    use tokio::sync::watch;

    struct World {
        stage: Stage,
        scene: watch::Receiver<Scene>,
        desk: FakeDesk,
        start: Instant,
    }

    fn spanish() -> Written {
        Written::of("es").expect("it is there")
    }

    fn control() -> Cap {
        cap(Some('⌃'), "control")
    }

    fn cap(sign: Option<char>, name: &str) -> Cap {
        Cap {
            sign,
            name: name.into(),
        }
    }

    /// In which the lines count.
    const AREA: Rect = Rect::new(0.0, 0.0, 420.0, 280.0);
    const TALL: f64 = 480.0;

    impl World {
        fn notice(&mut self, about: &str) {
            let stops = Stops {
                how: ["Di ", " para cancelar"],
                by: "«cancela»".into(),
                key: None,
                done: "Parado",
            };
            self.stage.notice(about, stops, Duration::from_secs(3), self.start);
        }

        fn offline(&mut self) {
            self.stage.offline(Some(OFFLINE), self.start);
        }

        fn muted(&mut self, called: &str, keys: Keys) {
            self.stage.mute(true);
            let text = ["Muted. Press ", called, " to unmute."];
            self.stage.say_keys(text, keys, self.start);
        }

        fn failed(&mut self, what: &str, tried: &[&str]) {
            let tried: Vec<String> = tried.iter().map(|&tried| tried.into()).collect();
            let landing = Landing::of_failure(&self.desk, what, &tried);
            self.stage.draw(landing, self.start).expect("it is always told");
        }

        fn read_in(&mut self, text_size: TextSize) {
            self.stage.choose(Choices {
                text_size,
                ..Choices::default()
            });
        }

        /// So many of the parts are done.
        fn plan(&mut self, parts: &[&str], done: usize, text_size: TextSize) {
            self.read_in(text_size);
            self.stage.label(Label::Working, self.start);
            self.plan_at(parts, done, 0);
        }

        fn plan_at(&mut self, parts: &[&str], done: usize, later: u64) {
            let now = self.start + Duration::from_millis(later);
            self.stage.plan(&to_do(parts, done), now);
        }

        /// What the user has to do, and since a moment ago.
        fn theirs(&mut self, before: &[&str], now: &[&str], text_size: TextSize) {
            self.stage.choose(Choices {
                text_size,
                shown_in: Written::of("es"),
                ..Choices::default()
            });
            for (all, later) in [(before, 0), (now, 10)] {
                let all: Vec<String> = all.iter().map(|&one| one.into()).collect();
                self.stage.to_do(&all, self.start + Duration::from_millis(later));
            }
        }

        /// They have closed the card of the agent's steps.
        fn closed(&mut self, parts: &[&str], done: usize) {
            self.stage.label(Label::Working, self.start);
            self.plan_at(parts, done, 0);
            self.stage.touched(&Touch::DismissPlan, self.start);
        }

        /// So much of it they have tried.
        fn whats_new(&mut self, shown_in: Written, tried: usize, text_size: TextSize) {
            self.muted_news(shown_in, tried, None, text_size);
        }

        /// `talk`: how they can talk to it, while nobody hears them.
        fn muted_news(&mut self, shown_in: Written, tried: usize, talk: Option<[&str; 3]>, text_size: TextSize) {
            self.read_in(text_size);
            let texts = &shown_in.texts().whats_new;
            let tries = [
                texts.press_a_button,
                texts.one_window,
                texts.remember,
                texts.press_in_a_menu,
                texts.steps_of_a_note,
            ];
            let new = WhatsNew {
                title: texts.title.into(),
                tries: so_far(&tries, tried),
                talk: talk.map(|text| Talk {
                    text: text.map(String::from),
                    keys: Keys::Twice(control()),
                }),
            };
            self.stage.whats_new(Some(&new), self.start);
        }

        /// The same, of what somebody does first. `waits`: for what.
        fn first_steps(&mut self, waits: Option<&str>, steps: &[&str], done: usize) {
            self.read_in(TextSize::Standard);
            let first = FirstSteps {
                waits: waits.map(String::from),
                tries: so_far(steps, done),
            };
            self.stage.first_steps(Some(&first), self.start);
        }

        /// A line has put a picture of the screen into the clipboard.
        fn copied(&mut self) {
            let screen = include_bytes!("../../../assets/stage-dark.png");
            self.stage.copied(screen, self.start);
        }

        /// Lines of the agent, whose numbers are points here.
        fn draw(&mut self, lines: &[&str]) {
            self.draw_at(lines, 0);
        }

        fn draw_at(&mut self, lines: &[&str], later: u64) {
            let area = Rect::new(0.0, 0.0, AREA.w, TALL);
            let picture = Mapping {
                width: area.w as u32,
                height: area.h as u32,
                display: 1,
                area,
            };
            for text in lines {
                let landing = Landing::find(&self.desk, &line(text), Some(picture), None, None, |_| Vec::new());
                self.stage
                    .draw(landing, self.start + Duration::from_millis(later))
                    .unwrap_or_else(|error| panic!("{text}: {error}"));
            }
        }
    }

    /// The first ones are done.
    fn so_far(steps: &[&str], done: usize) -> Vec<(String, bool)> {
        let steps = steps.iter().enumerate();
        steps.map(|(n, &says)| (says.into(), n < done)).collect()
    }

    /// What happens before the picture, and how many milliseconds later it is.
    type Story<'a> = (&'a str, u64, Tell<'a>);
    type Tell<'a> = &'a dyn Fn(&mut World);

    const COMPANION: [Story; 29] = [
        ("idle", 0, &|_| {}),
        ("listening", 100, &|world| {
            world.stage.microphone(true, world.start);
            world.stage.level(0.7);
        }),
        ("heard", 520, &|world| {
            world.stage.microphone(true, world.start);
            world.stage.level(0.5);
            world.stage.transcript("Open the budget", world.start);
            let later = world.start + Duration::from_millis(400);
            world.stage.transcript("Open the budget and send it", later);
        }),
        ("question", 600, &|world| {
            world.stage.microphone(true, world.start);
            world.stage.level(0.5);
            world.stage.transcript("When is my next meeting?", world.start);
        }),
        ("reply", 2000, &|world| {
            let text = "At **four**, with the design team. It takes an hour.";
            world.stage.say(text, world.start);
        }),
        ("thinking", 100, &|world| {
            world.stage.label(Label::Thinking, world.start)
        }),
        ("working", 1600, &|world| {
            world.stage.label(Label::Working, world.start);
            world.stage.say("Opening the budget in Numbers.", world.start);
        }),
        ("said", 300, &|world| {
            world.stage.say("Opening the budget in Numbers.", world.start)
        }),
        ("two-lines", 560, &|world| {
            let text = "I found **three budgets**. The newest one is from **Monday**.";
            world.stage.say(text, world.start);
        }),
        ("long", 3000, &|world| {
            let text = "I found three budgets. The newest one is from **Monday**, and its first sheet has the totals that \
                    you asked for, with the numbers of each team and a chart that nobody has looked at since.";
            world.stage.say(text, world.start);
        }),
        ("asking", 1300, &|world| {
            world.stage.label(Label::Asking, world.start);
            world.stage.ask("Press Send?", Duration::from_secs(5), world.start);
        }),
        ("asking-long", 200, &|world| {
            world.stage.label(Label::Asking, world.start);
            let about = "Move 214 messages from last year to the bin?";
            world.stage.ask(about, Duration::from_secs(5), world.start);
        }),
        ("asking-theirs", 1000, &|world| {
            world.draw(&["circle 300 300 24 @theirs keep"]);
            world.stage.label(Label::Asking, world.start);
            let asks = Asks {
                about: "Marca la casilla «No soy un robot»".into(),
                no: "Déjalo",
                yes: "Ya está",
                is_theirs: true,
            };
            world.stage.ask(asks, Duration::from_secs(180), world.start);
        }),
        ("notice", 1000, &|world| {
            world.stage.label(Label::Working, world.start);
            world.notice("Envío «Llego tarde» a Ana");
        }),
        ("notice-long", 200, &|world| {
            world.stage.label(Label::Working, world.start);
            world.notice("Envío «Llego tarde, el tren está parado y nadie sabe hasta cuándo» a Ana");
        }),
        ("notice-unheard", 1000, &|world| {
            let (about, lasts) = ("Send \"I'll be late\" to Ana", Duration::from_secs(3));
            world.stage.notice(about, press_esc(), lasts, world.start);
        }),
        ("paused", 1000, &|world| world.stage.label(Label::Paused, world.start)),
        ("error", 1000, &|world| {
            world.stage.error("No connection to the brain", world.start)
        }),
        ("done", 160, &|world| world.stage.done(world.start)),
        ("flying", 90, &|world| {
            world.stage.fly(Point::new(320.0, 30.0), world.start)
        }),
        ("landed", 300, &|world| {
            world.stage.fly(Point::new(320.0, 60.0), world.start)
        }),
        ("hint", 1000, &|world| {
            world.stage.hint(Some("Turn on Dardo"), world.start)
        }),
        ("where-it-lives", 1000, &|world| {
            world.stage.point(Point::new(480.0, 24.0), world.start);
            let text = ["I live up here. ", "Control twice", " mutes me."];
            world.stage.say_keys(text, Keys::Twice(control()), world.start);
        }),
        ("muted", 1000, &|world| {
            world.muted("Control twice", Keys::Twice(control()))
        }),
        ("muted-comes", 310, &|world| {
            world.muted("Control twice", Keys::Twice(control()))
        }),
        ("muted-large", 1000, &|world| {
            world.stage.choose(Choices {
                text_size: TextSize::ExtraLarge,
                ..Choices::default()
            });
            world.muted("Control twice", Keys::Twice(control()));
        }),
        ("muted-by-keys", 1000, &|world| {
            let [option, command] = [cap(Some('⌥'), "option"), cap(Some('⌘'), "command")];
            let keys = vec![option, command, cap(None, "space")];
            world.muted("⌥⌘Space", Keys::Together(keys));
        }),
        ("muted-still", 1000, &|world| {
            world.stage.mute(true);
            let text = [
                "🎉 Updated to 1.2.3. Still muted: press ",
                "Control twice",
                " to unmute",
            ];
            world.stage.say_keys(text, Keys::Twice(control()), world.start);
        }),
        ("at-the-edge", 700, &|world| {
            world.stage.fly(Point::new(480.0, 60.0), world.start);
            world.stage.label(Label::Working, world.start);
            world.stage.say("It is in the other window.", world.start);
        }),
    ];

    const OFFLINE: &str = "No internet. I'll go on when it's back.";

    /// It says so for a moment, and then shows it whatever it does.
    const WITHOUT: [Story; 8] = [
        ("offline", 1000, &|world| world.offline()),
        ("offline-still", 9000, &|world| world.offline()),
        ("offline-heard", 9000, &|world| {
            world.offline();
            world.stage.microphone(true, world.start);
            world.stage.level(0.65);
        }),
        ("offline-thinking", 9000, &|world| {
            world.offline();
            world.stage.label(Label::Thinking, world.start);
        }),
        ("offline-working", 9000, &|world| {
            world.offline();
            world.stage.label(Label::Working, world.start);
        }),
        ("offline-muted", 9000, &|world| {
            world.offline();
            world.stage.mute(true);
        }),
        ("offline-paused", 9000, &|world| {
            world.offline();
            world.stage.label(Label::Paused, world.start);
        }),
        ("offline-at-the-bottom", 700, &|world| {
            world.offline();
            world.stage.label(Label::Thinking, world.start - Duration::from_secs(1));
            world.stage.point(Point::new(120.0, 150.0), world.start);
        }),
    ];

    /// A text as it is written, picture by picture.
    const TYPED: &str = "Hi Ana, the budget is attached. The totals are on the first sheet, and the numbers of each \
                         team follow. Tell me if anything is missing before Friday, and I will add it.";
    const FRAMES: [u64; 8] = [20, 60, 110, 170, 240, 330, 450, 700];

    /// Of all alphabets, with what reaches far up and down.
    const LETTERS: [&str; 11] = [
        "¿Envío el mensaje a Íñigo? ¡Él dijo que sí!",
        "ÁÉÍÓÚ Ñ Ü Ç À Ê Õ Å Š Ž gjpqy",
        "Naïve façade — “quotes” … 12,50 € 3½ ²",
        "Привет, как дела?",
        "你好，世界",
        "こんにちは",
        "안녕하세요",
        "नमस्ते दुनिया",
        "مرحبا بالعالم",
        "👩\u{200d}👩\u{200d}👧 🇪🇸 👍🏽 e\u{301}",
        "ÁÉÑ gjpqy ÁÉÑ gjpqy ÁÉÑ gjpqy ÁÉÑ gjpqy ÁÉÑ gjpqy ÁÉÑ gjpqy ÁÉÑ gjpqy",
    ];

    const LONG: &str = r###"answer "## Export the search results as a PDF\nYou can do it from this window in four steps:\n1. Type what you want in the **Search** field (it already says `invoice`).\n2. Click **Search**. The results list shows 3 invoices.\n3. Open the one you need, for example *invoice result 1*.\n4. Press `cmd+p`, then choose **Save as PDF** in the print dialog.\n## Good to know\n- The PDF keeps the result's links.\n- Nothing is sent until you click **Send**.\n```\nFile > Print... > PDF > Save as PDF\n```\n---\nIf you do not see **Save as PDF**, update macOS and try again. That is all there is to it, and it works in every other app too.""###;

    const TODAY: &str = r###"answer "## Today\n- **10:00** Review of the budget\n- **13:30** Lunch\n- **16:00** The design team, for an hour\n\nThe evening is free.""###;

    /// On all of a display: the second one takes the place of the first.
    const ROW: [Story; 2] = [
        ("row-first", 1000, &|world| world.draw(&[TODAY])),
        ("row-second", 3000, &|world| {
            world.draw(&[TODAY]);
            world.draw_at(
                &["answer 420 260 \"The **budget** is this file. It is from Monday.\""],
                2000,
            );
        }),
    ];

    const LINES: &str = "answer \"The **budget** is the file from Monday. Its first sheet has the totals of each team, \
                         and the second one says how they were counted. Design has **1,240 €**, less than in October.\"";

    /// These two are at the bottom, beside what they are about.
    const ABOUT: [Story; 2] = [
        ("answer", 1000, &|world| {
            world.draw(&["answer 30 60 \"The **Search** box is at the top.\"", "step 1 300 300"]);
        }),
        ("answer-beside", 1000, &|world| {
            let answer = "answer 40 60 \"It is **here**. Press `cmd+f`, or [click it](x).\"";
            world.draw(&["box 60 200 120 34 \"Search\"", "box 60 260 120 34 \"Send it\"", answer]);
        }),
    ];
    const ANSWERS: [Story; 7] = [
        ("answer-line", 1000, &|world| {
            world.draw(&["answer \"The total is **1,240 €**.\""])
        }),
        ("answer-lines", 1000, &|world| world.draw(&[LINES])),
        ("answer-today", 1000, &|world| world.draw(&[TODAY])),
        ("answer-steps", 1000, &|world| {
            world.draw(&[
                r#"answer "1. Open **Settings**, and there the page that says Sound.\n2. Choose *Speakers*.\n3. Say it again.""#,
            ]);
        }),
        ("answer-from-right", 1000, &|world| {
            world.draw(&[
                "answer \"الاجتماع القادم في الساعة **16:00** مع فريق التصميم، في الغرفة الكبيرة، ويستمر ساعة.\"",
            ]);
        }),
        ("answer-code", 1000, &|world| {
            world.draw(&[r#"answer "Run this:\n```\ncargo test\n  --all\n```""#]);
        }),
        ("answer-long", 1000, &|world| world.draw(&[LONG])),
    ];
    /// In larger letters.
    const LARGE: [Story; 4] = [
        ("answer-large", 1000, &|world| {
            world.read_in(TextSize::Large);
            world.draw(&[LINES]);
        }),
        ("answer-largest", 1000, &|world| {
            world.read_in(TextSize::ExtraLarge);
            world.draw(&[LINES]);
        }),
        ("answer-line-largest", 1000, &|world| {
            world.read_in(TextSize::ExtraLarge);
            world.draw(&["answer \"The total is **1,240 €**.\""]);
        }),
        ("failed-largest", 1000, &|world| {
            world.read_in(TextSize::ExtraLarge);
            world.failed("The total is not in the budget yet.", &["Open it: it is locked"]);
        }),
    ];
    const FAILED: [Story; 5] = [
        ("failed", 1000, &|world| {
            world.failed(
                "No he podido copiar los enlaces.",
                &[
                    "Abrir la colección Audio: Instagram dice que no está disponible",
                    "Cargarla otra vez: lo mismo",
                    "Ir desde tu perfil: no sale",
                ],
            );
        }),
        ("failed-english", 1000, &|world| {
            world.failed(
                "The invoice of March is in your downloads, but I could not send it to Ana.",
                &[
                    "Attach it in Mail: Send stays off",
                    "Drag it into the message: nothing happens",
                ],
            );
        }),
        ("failed-short", 1000, &|world| world.failed("No network.", &[])),
        ("failed-from-right", 1000, &|world| {
            world.failed(
                "لم أتمكن من نسخ المجموع إلى الميزانية.",
                &["فتح الميزانية: الملف مقفل", "فتح نسخة يوم الاثنين: لم يتغير شيء"],
            );
        }),
        ("failed-long", 1000, &|world| {
            world.failed(
                "He encontrado las tres facturas de noviembre y las he guardado en la carpeta de Hacienda, pero no he \
                 podido subirlas a la web de la gestoría, que no carga.",
                &[
                    "Abrir la web de la gestoría: el servidor no responde y la página se queda en blanco",
                    "Abrirla en Safari en lugar de en Chrome: tampoco carga",
                    "Entrar por el enlace del último correo de la gestoría: lleva a la misma página, que sigue en blanco",
                    "Subirlas desde la carpeta que compartes con ellos en Drive: no tienes permiso para añadir nada",
                    "Esperar un minuto y volver a cargarla: lo mismo",
                ],
            );
        }),
    ];

    /// In its middle, and at its end.
    const SCROLLED: [Story; 2] = [
        ("answer-middle", 1000, &|world| world.draw(&[LONG])),
        ("answer-end", 1000, &|world| world.draw(&[LONG])),
    ];

    /// What the agent goes through.
    const LISTS: [Story; 21] = [
        ("list", 1000, &|world| world.plan(&PARTS, 1, TextSize::Standard)),
        ("list-begins", 1000, &|world| world.plan(&PARTS, 0, TextSize::Standard)),
        ("list-done", 1000, &|world| world.plan(&PARTS, 3, TextSize::Standard)),
        ("list-one", 1000, &|world| {
            world.plan(&PARTS[..1], 0, TextSize::Standard)
        }),
        ("list-nine", 1000, &|world| {
            world.plan(&LONG_PARTS, 4, TextSize::Standard)
        }),
        // What a note says, step by step, and one that they do not want.
        ("list-of-seventeen", 1000, &|world| {
            let steps = [
                "1. Dark mode",
                "2. Do not disturb",
                "3. Stop the music",
                "4. Sound off",
                "5. Half as bright",
                "6. Bluetooth off",
                "-7. Move the Dock to the left",
                "8. Hide the Dock",
                "9. Display off after 5 minutes",
                "10. Night Shift from sunset to sunrise",
                "11. Take the music app out of Login Items",
                "12. New folder “Closing” in Downloads",
                "13. Note: count the till",
                "14. Note: take the rubbish out",
                "15. Archive the newsletter",
                "16. Tell Theo that the shop is closed",
                "17. Open the note again",
            ];
            world.plan(&steps, 9, TextSize::Standard);
        }),
        // They say yes to the words that they see here.
        ("list-of-messages", 1000, &|world| {
            let messages = [
                "Nora: Loved your talk on small shops. Could we talk for ten minutes next week?",
                "Theo: What a photo! Where did you take it?",
                "Ada: See you on Friday at eight",
            ];
            world.plan(&messages, 0, TextSize::Standard);
        }),
        ("list-large", 1000, &|world| world.plan(&PARTS, 1, TextSize::Large)),
        ("list-largest", 1000, &|world| {
            world.plan(&LONG_PARTS, 4, TextSize::ExtraLarge)
        }),
        ("list-from-right", 1000, &|world| {
            let parts = [
                "افتح الميزانية",
                "انسخ المجموع من الورقة الأولى إلى الرسالة",
                "أرسلها إلى Ana",
            ];
            world.plan(&parts, 1, TextSize::Standard);
        }),
        ("list-answer", 1000, &|world| {
            world.plan(&PARTS, 1, TextSize::Standard);
            world.draw(&["answer \"The total is **1,240 €**. It is on the second page.\""]);
        }),
        ("list-new", 1000, &|world| {
            world.whats_new(Written::ENGLISH, 0, TextSize::Standard)
        }),
        ("list-new-tried", 1000, &|world| {
            world.whats_new(Written::ENGLISH, 1, TextSize::Standard)
        }),
        ("list-new-spanish", 1000, &|world| {
            world.whats_new(spanish(), 1, TextSize::Standard)
        }),
        ("list-new-largest", 1000, &|world| {
            world.whats_new(spanish(), 1, TextSize::ExtraLarge)
        }),
        ("list-new-muted", 1000, &|world| {
            world.muted_news(
                Written::ENGLISH,
                0,
                Some(["Press ", "Control twice", " to talk"]),
                TextSize::Standard,
            )
        }),
        ("list-first-waits", 1000, &|world| {
            world.first_steps(Some("Getting ready to hear you, 62%"), &FIRST, 0)
        }),
        ("list-first", 1000, &|world| world.first_steps(None, &FIRST, 0)),
        ("list-first-begun", 1000, &|world| world.first_steps(None, &FIRST, 2)),
        ("list-first-spanish", 1000, &|world| {
            world.first_steps(None, &FIRST_IN_SPANISH, 1)
        }),
        ("list-failed", 1000, &|world| {
            world.plan(&PARTS, 1, TextSize::Standard);
            world.failed(
                "I found the invoice, but I could not copy its total.",
                &[
                    "Open the budget: Numbers says that it is damaged",
                    "Open the copy of Monday: the same",
                ],
            );
        }),
    ];
    /// What the user has to do, on its card.
    const THEIRS: [Story; 8] = [
        ("theirs", 1000, &|world| {
            world.theirs(&TO_DO, &TO_DO, TextSize::Standard);
            world.stage.show_to_do(world.start);
        }),
        ("theirs-new", 1000, &|world| {
            world.theirs(&TO_DO[..3], &TO_DO, TextSize::Standard)
        }),
        ("theirs-done", 1000, &|world| {
            world.theirs(&TO_DO, &TO_DO[1..], TextSize::Standard)
        }),
        ("theirs-long", 1000, &|world| {
            world.theirs(&LONG_TO_DO[..11], &LONG_TO_DO, TextSize::Standard)
        }),
        ("theirs-largest", 1000, &|world| {
            world.theirs(&LONG_TO_DO[..11], &LONG_TO_DO, TextSize::ExtraLarge)
        }),
        ("theirs-from-right", 1000, &|world| {
            world.theirs(&["اشتر الحليب"], &["اشتر الحليب", "اتصل بأمي"], TextSize::Standard)
        }),
        ("theirs-below-the-steps", 1000, &|world| {
            world.theirs(&TO_DO[..3], &TO_DO, TextSize::Standard);
            world.stage.label(Label::Working, world.start);
            world.plan_at(&PARTS, 1, 0);
        }),
        ("theirs-over-an-answer", 1000, &|world| {
            world.theirs(&TO_DO[..3], &TO_DO, TextSize::Standard);
            world.draw(&["answer \"Apuntado.\""]);
        }),
    ];
    /// What is small while its card is not there.
    const SMALL: [Story; 7] = [
        ("small", 1000, &|world| world.theirs(&TO_DO, &TO_DO, TextSize::Standard)),
        ("small-one", 1000, &|world| {
            world.theirs(&TO_DO[..1], &TO_DO[..1], TextSize::Standard)
        }),
        ("small-long", 1000, &|world| {
            world.theirs(&LONG_TO_DO[2..], &LONG_TO_DO[2..], TextSize::Standard)
        }),
        ("small-largest", 1000, &|world| {
            world.theirs(&TO_DO, &TO_DO, TextSize::ExtraLarge)
        }),
        ("small-from-right", 1000, &|world| {
            world.theirs(
                &["اشتر الحليب", "اتصل بأمي"],
                &["اشتر الحليب", "اتصل بأمي"],
                TextSize::Standard,
            )
        }),
        ("small-steps", 1000, &|world| {
            world.theirs(&TO_DO, &TO_DO, TextSize::Standard);
            world.closed(&LONG_PARTS, 1);
        }),
        ("small-steps-alone", 1000, &|world| world.closed(&LONG_PARTS, 4)),
    ];
    const TO_DO: [&str; 4] = [
        "Comprar leche",
        "Llamar al dentista",
        "Mirar la factura",
        "Reservar la pista",
    ];
    const LONG_TO_DO: [&str; 12] = [
        "Comprar leche",
        "Llamar al dentista",
        "Mirar la factura de la luz y preguntar por qué ha subido tanto en noviembre",
        "Reservar la pista",
        "Escribir a Ana",
        "Pagar el seguro",
        "Cambiar la bombilla",
        "Llevar el coche al taller",
        "Regar las plantas",
        "Recoger el paquete",
        "Comprar los billetes de tren",
        "Pedir cita para el DNI",
    ];
    const COPIED: [Story; 2] = [
        ("copied", 1000, &|world| world.copied()),
        ("copied-list", 1000, &|world| {
            world.copied();
            world.plan(&LONG_PARTS, 4, TextSize::ExtraLarge);
        }),
    ];
    /// What they ask for while the agent is at something else.
    const WAITS: [Story; 10] = [
        ("waits", 1000, &|world| world.plan(&COURT, 0, TextSize::Standard)),
        ("waits-two", 1000, &|world| {
            let parts = [&COURT[..], &["+Buscar la factura de marzo"]].concat();
            world.plan(&parts, 0, TextSize::Standard);
        }),
        ("waits-now", 1000, &|world| world.plan(&COURT, 1, TextSize::Standard)),
        ("waits-one-done", 1000, &|world| {
            let parts = [&COURT[..], &["+Buscar la factura de marzo"]].concat();
            world.plan(&parts, 2, TextSize::Standard);
        }),
        ("waits-done", 1000, &|world| world.plan(&COURT, 2, TextSize::Standard)),
        ("waits-long", 1000, &|world| {
            let long = "+Buscar en el correo la factura de la luz de noviembre y apuntar el total en la hoja";
            world.plan(&[COURT[0], long, COURT[1]], 0, TextSize::Standard);
        }),
        ("waits-largest", 1000, &|world| {
            world.plan(&COURT, 0, TextSize::ExtraLarge)
        }),
        ("waits-from-right", 1000, &|world| {
            world.plan(&["افتح الميزانية", "+أرسلها إلى Ana"], 0, TextSize::Standard);
        }),
        ("waits-answer", 1000, &|world| {
            world.plan(&COURT, 0, TextSize::Standard);
            world.draw(&["answer \"Escrito a Ana, **sin enviar**. ¿Lo envío?\""]);
        }),
        ("waits-on-a-list", 1000, &|world| {
            let parts = ["Buscar el presupuesto", "Escribir a Ana", "Enviar el correo", COURT[1]];
            world.plan(&parts, 1, TextSize::Standard);
        }),
    ];
    const COURT: [&str; 2] = ["Escribir a Ana", "+Reservar la pista de las siete"];
    /// A part is crossed off, picture by picture.
    const CROSSED: [u64; 9] = [0, 40, 80, 125, 170, 210, 250, 310, 375];
    const PARTS: [&str; 3] = [
        "Find the invoice of November",
        "Copy the total to the budget",
        "Write it to Ana",
    ];
    const FIRST: [&str; 4] = [
        "Say “open Notes”",
        "Say “write a shopping list”",
        "Mute me with Control twice, and twice again",
        "If something fails, say “report this”",
    ];
    const FIRST_IN_SPANISH: [&str; 4] = [
        "Di «abre Notas»",
        "Di «escribe una lista de la compra»",
        "Silénciame con Control dos veces, y otras dos para volver",
        "Si algo falla, di «reporta esto»",
    ];
    const LONG_PARTS: [&str; 9] = [
        "Find the invoice of November",
        "Look for the mails that Ana has sent since Monday, and open the newest one",
        "Save its attachment to the folder of the project",
        "Open the budget in Numbers",
        "Copy the total of the invoice to the second sheet, below the one of October",
        "Check that the sum at the end is still right",
        "Export the first sheet as a PDF",
        "Write to Ana that all of it is done, with the PDF and the new sum in the mail",
        "Close Numbers",
    ];

    const DRAWINGS: [Story; 7] = [
        ("shapes", 1000, &|world| {
            world.draw(&[
                "box 40 40 90 28 \"Search\"",
                "ellipse 40 102 90 36 \"This one\"",
                "arrow 260 60 380 130 \"Send it\"",
                "line 260 170 390 170",
                "highlight 40 170 90 24",
            ]);
        }),
        ("steps", 1000, &|world| {
            world.draw(&[
                "step 1 60 40 \"Type the name\"",
                "step 2 300 90 \"Press Search\"",
                "step 12 300 140",
                "label 100 200 \"Drag this\" icon=hand.draw.fill",
                "label 300 200 \"Bright\" color=yellow",
                "text 40 250 \"Look here\"",
                "text 240 250 \"And here\" color=blue",
            ]);
        }),
        ("strokes", 7000, &|world| {
            world.draw(&[
                "stroke 40 60 100 40 160 80 220 60 keep",
                "pen 40 140 40 -30 40 40 40 -40 40 40 keep",
                "marker 40 220 180 0 color=yellow keep",
            ]);
        }),
        ("notes", 1000, &|world| {
            world.draw(&[
            "card 40 60 \"Sends to the whole team.\"",
            "card 400 130 \"The totals of this sheet come from the other three. Change them there and they follow.\"",
            "card 290 30 \"Dark\" icon=moon.fill color=purple",
        ]);
        }),
        ("halfway", 150, &|world| {
            world.draw(&[
                "box 40 40 90 28 \"Search\"",
                "ellipse 40 102 90 36 \"This one\"",
                "arrow 260 60 380 130 \"Send it\"",
                "step 1 60 220 \"Type the name\"",
                "stroke 240 220 390 220",
            ]);
        }),
        ("hovered", 1000, &|world| {
            world.draw(&["box 24 36 90 28 \"Search\"", "step 1 200 150 \"Type\""])
        }),
        ("looked", 400, &|world| {
            world.desk.open_app(7, "Mail", "com.apple.mail");
            world.desk.open_window(1, 7, Rect::new(0.0, 200.0, 180.0, 80.0));
            let look =
                |shape: InkShape, area: Rect, only| Landing::of_look(&world.desk, shape, area, Duration::ZERO, only);
            let looks = [
                look(InkShape::Circle, Rect::new(40.0, 60.0, 90.0, 60.0), None),
                look(InkShape::Rect, Rect::new(200.0, 60.0, 120.0, 60.0), None),
                look(InkShape::Rect, Rect::new(100.0, 180.0, 120.0, 60.0), Some(7)),
            ];
            for look in looks {
                world.stage.draw(look, world.start).unwrap();
            }
        }),
    ];

    /// What the README shows of it before it sends something.
    const COUNTDOWN: Story = ("countdown", 1100, &|world| {
        world.stage.label(Label::Asking, world.start);
        let about = "Send \"Ten minutes late, order without me\" to Ana";
        world
            .stage
            .notice(about, SAY_CANCEL, Duration::from_secs(3), world.start);
    });

    /// A long job, as the README shows it: what happens, and how many
    /// milliseconds after its start.
    const TRIP: [(u64, Tell); 18] = [
        (0, &|world| {
            world.stage.label(Label::Working, world.start);
            world.plan_at(&TRIP_PARTS, 0, 0);
        }),
        (1450, &|world| world.stage.fly(Point::new(446.0, 338.0), world.start)),
        (1670, &|world| {
            world.stage.say("Lunch with Marta is at one.", world.start)
        }),
        (2550, &|world| world.plan_at(&TRIP_PARTS, 1, 0)),
        (2930, &|world| world.stage.say("", world.start)),
        (3150, &|world| world.stage.fly(Point::new(332.0, 264.0), world.start)),
        (3380, &|world| {
            world.stage.say("The 9:05 gets in at 11:38.", world.start)
        }),
        (4300, &|world| world.plan_at(&TRIP_PARTS, 2, 0)),
        (4680, &|world| world.stage.say("", world.start)),
        (4900, &|world| world.stage.fly(Point::new(430.0, 262.0), world.start)),
        (5130, &|world| {
            world.stage.say("On Thursday, from 9:05 to 11:38.", world.start)
        }),
        (6150, &|world| world.plan_at(&TRIP_PARTS, 3, 0)),
        (6530, &|world| world.stage.say("", world.start)),
        (6750, &|world| world.stage.fly(Point::new(352.0, 318.0), world.start)),
        (6980, &|world| {
            world
                .stage
                .typing("My train gets in at 11:38. See you at one!", world.start)
        }),
        (7800, &|world| {
            world.plan_at(&TRIP_PARTS, 4, 0);
            world.stage.done(world.start);
        }),
        (8380, &|world| world.stage.say("", world.start)),
        (8450, &|world| world.stage.preview(TRIP_BEGINS, world.start)),
    ];
    const TRIP_PARTS: [&str; 4] = [
        "Check when lunch with Marta is",
        "Find a train that gets there in time",
        "Put the train in the calendar",
        "Tell Marta when I arrive",
    ];
    /// Where the companion is before it does anything, and in the end.
    const TRIP_BEGINS: Point = Point::new(190.0, 352.0);
    /// One sees so many seconds of it, after the first one.
    const TRIP_LASTS: u64 = 9;

    /// Stories in an area of that size, with the pointer there.
    struct Scenes<'a> {
        stories: &'a [Story<'a>],
        /// After the names of their pictures.
        ending: &'a str,
        area: Rect,
        pointer: Point,
        /// How much of a long answer is above what shows.
        scrolled: f64,
        /// Without the companion one sees the drawings better.
        companion: bool,
        shown_in: Option<Written>,
    }

    /// Cards, which have buttons only while the pointer is on them.
    const READ: Point = Point::new(8.0, 470.0);
    const POINTED: Point = Point::new(300.0, 60.0);
    const LARGE_AREA: Rect = Rect::new(0.0, 0.0, 640.0, 560.0);

    /// What Dardo itself says beside the pointer and on its cards.
    fn paint_in(language: Written, folder: &Path) -> std::io::Result<()> {
        let (texts, to_say) = (language.texts(), Tongue::chosen(language.code(), &[]).to_say());
        let (asks, says, first) = (&texts.asks, &texts.meanwhile, &texts.welcome);
        let quoted = |words| texts.writing.quoted(words);
        let asked = |world: &mut World, about: String| {
            let (no, yes) = (to_say.no, to_say.yes);
            world.stage.label(Label::Asking, world.start);
            let asks = Asks {
                about,
                no,
                yes,
                is_theirs: false,
            };
            world.stage.ask(asks, Duration::from_secs(5), world.start);
        };
        let sends = |world: &mut World, stops: Stops| {
            let (about, lasts) = (asks.send_message_to("Ana"), Duration::from_secs(3));
            world.stage.notice(&about, stops, lasts, world.start);
        };
        let twice = || Keys::Twice(control());
        let beside: [Story; 14] = [
            ("asks", 1300, &|world| {
                asked(world, asks.asked(&asks.send_message_to("Ana")))
            }),
            ("asks-to-pay", 1300, &|world| {
                let question = asks.asked(&asks.pay_to("41.20 €", "Ana"));
                asked(world, asks.pay_first(&quoted(to_say.pays), &question));
            }),
            ("asks-theirs", 1000, &|world| {
                // The model writes what they have to do.
                let asks = Asks {
                    about: quoted("I'm not a robot"),
                    no: texts.theirs.leave,
                    yes: texts.theirs.done,
                    is_theirs: true,
                };
                world.stage.label(Label::Asking, world.start);
                world.stage.ask(asks, Duration::from_secs(180), world.start);
            }),
            ("notice", 1000, &|world| {
                let stops = Stops {
                    how: says.say_to_cancel,
                    by: quoted(to_say.cancel).into(),
                    key: None,
                    done: says.stopped,
                };
                sends(world, stops);
            }),
            ("notice-unheard", 1000, &|world| {
                let stops = Stops {
                    how: says.press_to_cancel,
                    done: says.stopped,
                    ..press_esc()
                };
                sends(world, stops);
            }),
            ("muted", 1000, &|world| {
                let [before, after] = texts.notices.muted_with_keys;
                world.stage.mute(true);
                let text = [before, texts.keys.control_twice, after];
                world.stage.say_keys(text, twice(), world.start);
            }),
            ("muted-still", 1000, &|world| {
                let [before, after] = texts.notices.updated_and_muted("1.2.3");
                world.stage.mute(true);
                let text = [&*before, texts.keys.control_twice, &after];
                world.stage.say_keys(text, twice(), world.start);
            }),
            ("where-it-lives", 1000, &|world| {
                let [before, after] = first.home_with_keys;
                world.stage.point(Point::new(480.0, 24.0), world.start);
                let text = [before, texts.keys.control_twice, after];
                world.stage.say_keys(text, twice(), world.start);
            }),
            ("offline", 1000, &|world| {
                world.stage.offline(Some(says.offline), world.start)
            }),
            ("error", 1000, &|world| {
                world.stage.error(texts.went_wrong.same_step, world.start)
            }),
            ("error-access", 1000, &|world| {
                world.stage.error(texts.notices.screen.short, world.start)
            }),
            ("says", 4000, &|world| {
                world.stage.say(texts.not_done.no_pointer, world.start)
            }),
            ("says-what-it-heard", 2000, &|world| {
                let which = asks.yes_or_no(to_say.no, to_say.yes);
                world.stage.say(&asks.heard(&quoted("ok"), &which), world.start);
            }),
            ("hint", 1000, &|world| {
                world.stage.hint(Some(first.click_here), world.start)
            }),
        ];
        let list = [asks.empty_trash, asks.send_mail, asks.delete_selected, asks.buy_it];
        let theirs = |world: &mut World| world.stage.to_do(&list.map(String::from), world.start);
        let cards: [Story; 7] = [
            ("new", 1000, &|world| {
                let new = &texts.whats_new;
                let tries = [
                    new.press_a_button,
                    new.one_window,
                    new.remember,
                    new.press_in_a_menu,
                    new.steps_of_a_note,
                ];
                let [before, after] = new.to_talk;
                let card = WhatsNew {
                    title: new.title.into(),
                    tries: so_far(&tries, 1),
                    talk: Some(Talk {
                        text: [before, texts.keys.control_twice, after].map(String::from),
                        keys: twice(),
                    }),
                };
                world.stage.whats_new(Some(&card), world.start);
            }),
            ("first", 1000, &|world| {
                let tries = [first.open, first.write, first.mute_with_control, first.report];
                let card = FirstSteps {
                    waits: Some(first.loads("62")),
                    tries: so_far(&tries, 1),
                };
                world.stage.first_steps(Some(&card), world.start);
            }),
            ("failed", 1000, &|world| {
                world.failed(asks.nothing_paid, &[texts.went_wrong.many_steps, says.copied_a_picture]);
            }),
            ("list", 1000, &|world| {
                theirs(world);
                world.stage.show_to_do(world.start);
            }),
            ("steps", 1000, &|world| {
                world.stage.label(Label::Working, world.start);
                world.plan_at(&[&list[..], &["+Ana"]].concat(), 1, 0);
            }),
            ("small", 1000, &theirs),
            ("small-steps", 1000, &|world| {
                theirs(world);
                world.closed(&list, 1);
            }),
        ];
        let ending = format!("-{}", language.code());
        let beside = Scenes {
            stories: &beside,
            ending: &ending,
            shown_in: Some(language),
            ..Scenes::told(&[])
        };
        let ending = format!("-{}-pointed", language.code());
        let cards = |pointer, ending| Scenes {
            stories: &cards,
            ending,
            area: LARGE_AREA,
            pointer,
            companion: false,
            ..beside
        };
        for scenes in [cards(READ, beside.ending), cards(POINTED, &ending), beside] {
            for story in scenes.stories {
                scenes.paint(folder, story)?;
            }
        }
        Ok(())
    }

    pub fn paint() -> std::io::Result<()> {
        let folder = std::env::args().nth(1).expect("the folder for the pictures");
        let which = std::env::args().nth(2);
        if let Some(codes) = which.filter(|which| !["clear", "readme"].contains(&which.as_str())) {
            let mut asked = Written::all().filter(|language| codes.split(',').any(|code| code == language.code()));
            return asked.try_for_each(|language| paint_in(language, Path::new(&folder)));
        }
        let typing = |world: &mut World| world.stage.typing(TYPED, world.start);
        let names = FRAMES.map(|later| format!("typing-{later:03}"));
        let frames: Vec<Story> = FRAMES
            .iter()
            .zip(&names)
            .map(|(later, name)| (&**name, *later, &typing as Tell))
            .collect();
        let crossing = |world: &mut World| {
            world.plan(&PARTS, 1, TextSize::Standard);
            world.plan_at(&PARTS, 2, 1000);
        };
        let names = CROSSED.map(|later| format!("list-crossed-{later:03}"));
        let crossed: Vec<Story> = CROSSED
            .iter()
            .zip(&names)
            .map(|(later, name)| (&**name, 1000 + *later, &crossing as Tell))
            .collect();
        let told = Scenes::told;
        let drawn = |stories, area| Scenes {
            area,
            pointer: Point::new(24.0, 50.0),
            companion: false,
            ..told(stories)
        };
        let whole = |stories| Scenes {
            area: Rect::new(0.0, 0.0, 960.0, 600.0),
            pointer: Point::new(380.0, 300.0),
            ..told(stories)
        };
        if std::env::args().nth(2).is_some_and(|which| which == "readme") {
            told(&[]).paint(Path::new(&folder), &COUNTDOWN)?;
            return film(Path::new(&folder));
        }
        let tall = Rect::new(0.0, 0.0, AREA.w, TALL);
        let large = LARGE_AREA;
        let read = |stories, area| Scenes {
            pointer: READ,
            ..drawn(stories, area)
        };
        let pointed = |stories, area| Scenes {
            ending: "-pointed",
            pointer: POINTED,
            ..drawn(stories, area)
        };
        for (n, text) in LETTERS.iter().enumerate() {
            let typed = |world: &mut World| world.stage.typing(text, world.start);
            let said = |world: &mut World| world.stage.say(text, world.start);
            let asked = |world: &mut World| {
                world.stage.label(Label::Asking, world.start);
                world.stage.ask(*text, Duration::from_secs(5), world.start);
            };
            let ways: [Story; 4] = [
                ("typed", 900, &typed),
                ("coming", 180, &typed),
                ("said", 1300, &said),
                ("asked", 900, &asked),
            ];
            for (how, later, tell) in ways {
                let name = format!("letters-{how}-{n:02}");
                told(&[]).paint(Path::new(&folder), &(&name, later, tell))?;
            }
        }
        // A line that draws takes neither a quote nor what joins people.
        let letters = LETTERS.map(|text| text.replace(['“', '”', '\u{200d}'], ""));
        let answer = format!("answer \"## {}\\n{}\"", letters[0], letters[1..10].join("\\n"));
        let list = format!("answer \"1. {}\"", letters[..10].join("\\n- "));
        let answered = |world: &mut World| world.draw(&[&answer]);
        let listed = |world: &mut World| world.draw(&[&list]);
        for scenes in [
            told(&frames),
            told(&COMPANION),
            told(&WITHOUT),
            whole(&ROW),
            whole(&COPIED),
            drawn(&DRAWINGS, AREA),
            read(&ABOUT, tall),
            read(&ANSWERS, tall),
            pointed(&ANSWERS, tall),
            read(&LARGE, large),
            pointed(&LARGE, large),
            read(&FAILED, tall),
            pointed(&FAILED, tall),
            read(&LISTS, large),
            pointed(&LISTS, large),
            read(&WAITS, tall),
            pointed(&WAITS, tall),
            read(&THEIRS, large),
            pointed(&THEIRS, large),
            read(&SMALL, large),
            Scenes {
                pointer: Point::new(600.0, 528.0),
                ..pointed(&SMALL, large)
            },
            read(&crossed, Rect::new(0.0, 0.0, 440.0, 170.0)),
            Scenes {
                scrolled: 90.0,
                ..pointed(&SCROLLED[..1], tall)
            },
            Scenes {
                scrolled: 9000.0,
                ..read(&SCROLLED[1..], tall)
            },
            read(
                &[("letters-card", 1000, &answered), ("letters-list", 1000, &listed)],
                tall,
            ),
        ] {
            for story in scenes.stories {
                scenes.paint(Path::new(&folder), story)?;
            }
        }
        Ok(())
    }

    /// The long job, thirty pictures a second. The name of each has its
    /// milliseconds.
    fn film(folder: &Path) -> std::io::Result<()> {
        let start = Instant::now();
        let later = |ms: u64| start + Duration::from_millis(ms);
        let choices = Choices {
            follows_pointer: false,
            ..Choices::default()
        };
        let (stage, scene) = Stage::new(choices, start);
        let mut world = World {
            stage,
            scene,
            desk: FakeDesk::new(),
            start,
        };
        // It flies from where it was. In a picture it always begins beside the
        // pointer.
        let mut there = TRIP_BEGINS;
        let mut pointer = there;
        let mut to_come = &TRIP[..];
        for ms in (0..30 * TRIP_LASTS).map(|frame| 1000 + frame * 1000 / 30) {
            while let Some(((at, tell), others)) = to_come.split_first().filter(|((at, _), _)| *at <= ms) {
                world.start = later(*at);
                tell(&mut world);
                let goes_to = world.scene.borrow().read(world.start).goes_to.unwrap_or(there);
                if goes_to != there {
                    (pointer, there) = (there, goes_to);
                }
                to_come = others;
            }
            for (look, is_dark) in [("light", false), ("dark", true)] {
                let shot = Shot {
                    area: Rect::new(0.0, 0.0, 1060.0, 640.0),
                    pointer: pointer.moved(-24.0, -20.0),
                    is_dark,
                    is_strong: false,
                    scale: 2.0,
                    scrolled: 0.0,
                    goes_on: Duration::from_millis(ms),
                    has_desk: false,
                    has_companion: true,
                };
                let picture = shot.paint(&world.scene.borrow(), later(ms));
                std::fs::write(folder.join(format!("trip-{ms:05}-{look}.png")), picture)?;
            }
        }
        Ok(())
    }

    impl<'a> Scenes<'a> {
        /// Beside the companion.
        fn told(stories: &'a [Story<'a>]) -> Scenes<'a> {
            Scenes {
                stories,
                ending: "",
                area: Rect::new(0.0, 0.0, 540.0, 232.0),
                pointer: Point::new(10.0, 10.0),
                scrolled: 0.0,
                companion: true,
                shown_in: None,
            }
        }

        fn paint(&self, folder: &Path, (name, later, tell): &Story) -> std::io::Result<()> {
            let start = Instant::now();
            let choices = Choices {
                shown_in: self.shown_in,
                ..Choices::default()
            };
            let (stage, scene) = Stage::new(choices, start);
            let mut world = World {
                stage,
                scene,
                desk: FakeDesk::new(),
                start,
            };
            tell(&mut world);
            let is_strong = [
                "working", "asking", "muted", "shapes", "notes", "answer", "failed", "list",
            ]
            .contains(name);
            let looks = [("light", false, false), ("dark", true, false), ("strong", false, true)];
            for (look, is_dark, is_strong) in &looks[..if is_strong { 3 } else { 2 }] {
                // As on a screen of today, and as on one with larger pixels.
                for (scale, pixels) in [(2.0, ""), (1.0, "-1x")] {
                    let shot = Shot {
                        area: self.area,
                        pointer: self.pointer,
                        is_dark: *is_dark,
                        is_strong: *is_strong,
                        scale,
                        scrolled: self.scrolled,
                        goes_on: Duration::from_millis(400),
                        has_desk: !matches!(std::env::args().nth(2).as_deref(), Some("clear" | "readme")),
                        has_companion: self.companion,
                    };
                    let picture = shot.paint(&world.scene.borrow(), start + Duration::from_millis(*later));
                    let ending = self.ending;
                    std::fs::write(folder.join(format!("{name}{ending}-{look}{pixels}.png")), picture)?;
                }
            }
            Ok(())
        }
    }
}
