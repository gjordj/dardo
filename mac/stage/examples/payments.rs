//! Paints the card of a payment into picture files: its states, or a film moment by moment.
//! Nothing comes on the screen and nothing of the screen is in them.
//!
//! `cargo run -p dardo-stage --features testing --example payments -- <folder> [stills | films | readme] [NAME] [<shop>]`
//!
//! `readme`: the one of the README, on nothing, for its own shop to be laid under it.
//! `NAME`: only what begins like that. `<shop>`: a folder with pictures of a window to lie on,
//! `shop-asks-dark.png` and so on. Else it is a wallpaper.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> std::io::Result<()> {
    pictures::paint()
}

#[cfg(target_os = "macos")]
mod pictures {
    use std::borrow::Cow;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use dardo_protocol::{Label, Payment};
    use dardo_stage::testing::{Film, FilmLooks};
    use dardo_stage::{Asks, Choices, PayWords, Scene, Stage, Stops, TextSize};
    use dardo_system::{Point, Rect};
    use dardo_text::tongue::Tongue;
    use tokio::sync::watch;

    const WORDS: PayWords = PayWords {
        say: ["Di ", " o ", ""],
        no: "cancela",
        yes: "sí, paga",
        paid: "Pagado",
        cancelled: "Cancelado",
    };
    const STOPS: Stops = Stops {
        how: ["Di ", " para cancelar"],
        by: Cow::Borrowed("«cancela»"),
        key: None,
        done: "Cancelado",
    };
    const SECOND: f64 = 60.0;

    /// Where it is painted: how large the picture is, the display that it is a part of, the shop's
    /// button, and two places for the pointer. One is so far away that the card lies flat.
    #[derive(Clone, Copy)]
    struct Place {
        size: (f64, f64),
        display: Rect,
        button: Point,
        near: Point,
        far: Point,
    }

    const WALLPAPER: Place = Place {
        size: (480.0, 400.0),
        display: Rect::new(0.0, 0.0, 2080.0, 400.0),
        button: Point::new(59.0, 50.0),
        near: Point::new(440.0, 60.0),
        far: Point::new(1900.0, 100.0),
    };
    /// Its window is in the lower right corner of the display.
    const SHOP: Place = Place {
        size: (578.0, 664.0),
        display: Rect::new(-1200.0, -400.0, 1778.0, 1064.0),
        button: Point::new(458.0, 624.0),
        near: Point::new(500.0, 262.0),
        far: Point::new(-1000.0, -300.0),
    };

    struct World {
        stage: Stage,
        scene: watch::Receiver<Scene>,
        button: Point,
        /// Whether the shop has the order.
        has_order: bool,
    }

    /// When something happens, in seconds, and what.
    type Beat<'a> = (f64, &'a dyn Fn(&mut World, Instant));

    /// Where the pointer is at some moments.
    type Way<'a> = &'a [(f64, Point)];

    enum Frames<'a> {
        At(&'a [f64]),
        /// All of them, until then.
        Until(f64),
    }

    struct Painter {
        folder: PathBuf,
        only: Option<String>,
        shop: Option<PathBuf>,
        is_for_the_readme: bool,
    }

    fn payment(amount: Option<&str>, to: Option<&str>, what: Option<&str>) -> Payment {
        let [amount, to, what] = [amount, to, what].map(|part| part.map(str::to_owned));
        Payment { amount, to, what }
    }

    fn coffee() -> Payment {
        payment(Some("18,40 €"), Some("Tostado"), Some("2 bolsas de café"))
    }

    /// It goes to the button, and all that it wants now is a word of the user.
    fn waits(world: &mut World, now: Instant) {
        world.stage.preview(world.button, now);
        world.stage.label(Label::Asking, now);
    }

    fn asks_for(world: &mut World, payment: Payment, about: &str, words: PayWords, now: Instant) {
        waits(world, now);
        world.stage.ask_to_pay(payment, about.into(), words, now);
    }

    fn asks(world: &mut World, now: Instant) {
        asks_for(world, coffee(), "¿Pago 18,40 €? Di «sí, paga»", WORDS, now);
    }

    fn counts(world: &mut World, now: Instant) {
        waits(world, now);
        let lasts = Duration::from_secs(3);
        world
            .stage
            .pays_soon(coffee(), "Pago 18,40 €".into(), WORDS, STOPS, lasts, now);
    }

    fn pays(world: &mut World, now: Instant) {
        world.stage.pays(now);
    }

    /// Dardo presses the shop's button.
    fn presses(world: &mut World, now: Instant) {
        world.stage.fly(world.button, now);
    }

    fn orders(world: &mut World, _: Instant) {
        world.has_order = true;
    }

    fn paid(world: &mut World, now: Instant) {
        world.has_order = true;
        world.stage.paid(now);
    }

    fn ends(world: &mut World, now: Instant) {
        world.stage.not_paid(None, now);
    }

    fn nods(world: &mut World, now: Instant) {
        world.stage.nods(now);
    }

    /// Softly from one place to the next.
    fn pointer(way: Way, seconds: f64) -> Point {
        let next = way.iter().position(|(at, _)| *at > seconds);
        let (from, to) = match next {
            Some(0) => return way[0].1,
            Some(next) => (way[next - 1], way[next]),
            None => return way[way.len() - 1].1,
        };
        let share = (seconds - from.0) / (to.0 - from.0);
        from.1.toward(to.1, share * share * (3.0 - 2.0 * share))
    }

    impl Painter {
        /// Dark and light.
        fn shoot(
            &self,
            name: &str,
            place: Place,
            beats: &[Beat],
            way: Way,
            frames: Frames,
            looks: FilmLooks,
        ) -> std::io::Result<()> {
            if self.only.as_ref().is_some_and(|only| !name.starts_with(only)) {
                return Ok(());
            }
            let frame = |seconds: f64| (seconds * SECOND).round() as u32;
            let until = match &frames {
                Frames::At(moments) => moments.iter().copied().fold(0.0, f64::max),
                Frames::Until(until) => *until,
            };
            for (is_dark, look) in [(true, "dark"), (false, "light")] {
                let start = Instant::now();
                let choices = Choices {
                    text_size: looks.text_size,
                    ..Choices::default()
                };
                let (stage, scene) = Stage::new(choices, start);
                let mut world = World {
                    stage,
                    scene,
                    button: place.button,
                    has_order: false,
                };
                let looks = FilmLooks { is_dark, ..looks };
                let on_nothing = self.is_for_the_readme;
                let scale = if on_nothing { 3.0 } else { 2.0 };
                let mut film = Film::new(place.size, place.display, scale, !on_nothing, looks, start);
                let mut behind = None;
                for n in 0..=frame(until) {
                    let seconds = f64::from(n) / SECOND;
                    let now = start + Duration::from_secs_f64(seconds);
                    for (_, does) in beats.iter().filter(|(at, _)| frame(*at) == n) {
                        does(&mut world, now);
                    }
                    if behind != Some(world.has_order)
                        && let Some(shop) = &self.shop
                    {
                        let state = if world.has_order { "paid" } else { "asks" };
                        film.lies_on(&std::fs::read(shop.join(format!("shop-{state}-{look}.png")))?);
                        behind = Some(world.has_order);
                    }
                    let shown = world.scene.borrow().clone();
                    film.show(&shown, pointer(way, seconds), now);
                    let moment = match &frames {
                        Frames::Until(_) => format!("-{look}-{n:04}"),
                        Frames::At(moments) if !moments.iter().any(|at| frame(*at) == n) => continue,
                        Frames::At([_]) => format!("-{look}"),
                        Frames::At(_) => format!("-{seconds:.2}-{look}"),
                    };
                    std::fs::write(self.folder.join(format!("{name}{moment}.png")), film.picture())?;
                }
            }
            Ok(())
        }

        fn place(&self) -> Place {
            if self.shop.is_some() { SHOP } else { WALLPAPER }
        }

        fn still(&self, name: &str, beats: &[Beat], at: &[f64], looks: FilmLooks) -> std::io::Result<()> {
            let place = self.place();
            self.shoot(name, place, beats, &[(0.0, place.far)], Frames::At(at), looks)
        }

        fn stills(&self) -> std::io::Result<()> {
            let usual = FilmLooks::default();
            // The whole way, at the moments of the drawing.
            let yes: Beat = (2.7, &pays);
            let way = [(0.0, &asks as &dyn Fn(&mut World, Instant)), yes, (4.9, &paid)];
            let moments = [0.07, 0.13, 1.2, 2.95, 3.3, 3.95, 5.1, 5.35, 6.4, 7.33];
            self.still("say", &way, &moments, usual)?;
            self.still("count", &[(0.0, &counts), (3.0, &pays)], &[1.8, 2.83, 3.5], usual)?;
            self.still("cancel", &[(0.0, &asks), (2.1, &ends)], &[2.5, 2.9, 3.2], usual)?;
            let refused = |world: &mut World, now: Instant| {
                world.stage.not_paid(Some("La tienda no acepta esta tarjeta"), now);
            };
            self.still("refused", &[(0.0, &asks), yes, (5.0, &refused)], &[7.0], usual)?;
            let bank = |world: &mut World, now: Instant| world.stage.say("Confírmalo en la app de tu banco", now);
            self.still("bank", &[(0.0, &asks), yes, (5.0, &bank)], &[7.0], usual)?;
            let code = |world: &mut World, now: Instant| {
                let asks = Asks {
                    about: "¿Escribo el código del banco?".into(),
                    no: "No",
                    yes: "Sí",
                    is_theirs: false,
                };
                world.stage.ask(asks, Duration::from_secs(9), now);
            };
            self.still("code", &[(0.0, &asks), yes, (5.0, &code)], &[7.0], usual)?;
            self.still("nod", &[(0.0, &asks), (1.2, &nods)], &[1.27, 1.33, 1.7], usual)?;
            self.still("rests", &[(0.0, &asks)], &[31.5], usual)?;
            let near = [(0.0, self.place().near)];
            self.shoot(
                "pointed",
                self.place(),
                &[(0.0, &asks)],
                &near,
                Frames::At(&[1.5]),
                usual,
            )?;
            self.odd(usual)?;
            self.settings(usual)
        }

        /// What is seldom so.
        fn odd(&self, usual: FilmLooks) -> std::io::Result<()> {
            let long = "La pequeña tienda de café y té de la calle de la estación de tren";
            let bags = Some("2 bolsas de café");
            for (name, payment) in [
                ("no-sum", payment(None, Some("Tostado"), bags)),
                ("no-sum-long", payment(None, Some(long), bags)),
                ("no-shop", payment(Some("18,40 €"), None, bags)),
                ("only-sum", payment(Some("18,40 €"), None, None)),
                ("neither", payment(None, None, None)),
                (
                    "large-sum",
                    payment(Some("1.234.567,89 €"), Some("Tostado"), Some("Una casa de café")),
                ),
                ("won", payment(Some("₩1,250,000"), Some("Tostado"), None)),
                (
                    "largest-sum",
                    payment(Some("Rp 123.456.789.012.345,00"), Some("Tostado"), None),
                ),
                (
                    "long-shop",
                    payment(
                        Some("18,40 €"),
                        Some(long),
                        Some("2 bolsas de café de Etiopía y una taza grande"),
                    ),
                ),
                (
                    "changed",
                    payment(
                        Some("22,40 €"),
                        Some("Tostado"),
                        Some("Antes 18,40 €. Claude Code lo pide"),
                    ),
                ),
                (
                    "greek",
                    payment(Some("18,40 €"), Some("Καφεκοπτείο Νόρα"), Some("2 σακούλες καφέ")),
                ),
                (
                    "japanese",
                    payment(Some("¥2,980"), Some("ノラ珈琲焙煎所"), Some("コーヒー豆 2袋")),
                ),
            ] {
                let asked = |world: &mut World, now: Instant| {
                    asks_for(world, payment.clone(), "¿Pulso «Comprar»? Di «sí, paga»", WORDS, now);
                };
                self.still(name, &[(0.0, &asked)], &[1.2], usual)?;
            }
            let plans = "¿Pulso «Empezar» en «7 días gratis, luego 9,99 € al mes o 99,00 € al año»? Di «sí, paga»";
            for (name, shop) in [("question", None), ("question-shop", Some("Tostado"))] {
                let asked = |world: &mut World, now: Instant| {
                    asks_for(world, payment(None, shop, Some("Antes 9,99 €")), plans, WORDS, now);
                };
                self.still(name, &[(0.0, &asked)], &[1.2], usual)?;
            }
            let arabic = |world: &mut World, now: Instant| {
                let words = PayWords {
                    say: ["قل ", " أو ", ""],
                    no: "إلغاء",
                    yes: "نعم، ادفع",
                    paid: "تم الدفع",
                    cancelled: "أُلغي",
                };
                let payment = payment(Some("٧٥٫٠٠ د.إ"), Some("محمصة نورا"), Some("كيسان من القهوة"));
                asks_for(world, payment, "", words, now);
            };
            let way = [
                (0.0, &arabic as &dyn Fn(&mut World, Instant)),
                (2.7, &pays),
                (4.9, &paid),
            ];
            self.still("arabic", &way, &[1.2, 6.4], usual)?;
            let german = |world: &mut World, now: Instant| {
                let words = PayWords {
                    say: ["Sag ", " oder ", ""],
                    no: "stopp",
                    yes: "ja, bezahlen",
                    paid: "Bezahlt",
                    cancelled: "Abgebrochen",
                };
                asks_for(world, coffee(), "", words, now);
            };
            self.still("german", &[(0.0, &german)], &[1.2], usual)
        }

        /// How they have set their Mac.
        fn settings(&self, usual: FilmLooks) -> std::io::Result<()> {
            let strong = FilmLooks {
                is_strong: true,
                ..usual
            };
            let opaque = FilmLooks {
                is_opaque: true,
                ..usual
            };
            let still = FilmLooks {
                is_still: true,
                ..usual
            };
            self.still("strong", &[(0.0, &asks)], &[1.2], strong)?;
            self.still("opaque", &[(0.0, &asks)], &[1.2], opaque)?;
            let way = [(0.0, &asks as &dyn Fn(&mut World, Instant)), (2.7, &pays), (4.9, &paid)];
            self.still("still", &way, &[1.2, 3.95, 4.97, 6.4], still)?;
            self.still("still-count", &[(0.0, &counts)], &[1.8], still)?;
            let largest = FilmLooks {
                text_size: TextSize::ExtraLarge,
                ..usual
            };
            let large = Place {
                size: (640.0, 520.0),
                display: Rect::new(0.0, 0.0, 2240.0, 520.0),
                ..WALLPAPER
            };
            let far = [(0.0, large.far)];
            self.shoot("largest", large, &[(0.0, &asks)], &far, Frames::At(&[1.2]), largest)?;
            // By the lower right corner of a small screen.
            let small = Place {
                size: (1024.0, 640.0),
                display: Rect::new(0.0, 0.0, 1024.0, 640.0),
                button: Point::new(900.0, 560.0),
                ..WALLPAPER
            };
            let near = [(0.0, Point::new(200.0, 200.0))];
            self.shoot("small-screen", small, &[(0.0, &asks)], &near, Frames::At(&[1.2]), usual)
        }

        /// The ink of the README, as they buy it there, in each language that it is in. `name`: what that is called there.
        fn readme(&self) -> std::io::Result<()> {
            for (name, language, amount, shop) in [
                ("en", "en", "€24.90", "Inkwell"),
                ("es", "es", "24,90 €", "El Tintero"),
                ("fr", "fr", "24,90 €", "L’Encrier"),
                ("de", "de", "24,90 €", "Tintenfass"),
                ("it", "it", "24,90 €", "Il Calamaio"),
                ("pt", "pt-BR", "R$ 24,90", "O Tinteiro"),
                ("ja", "ja", "€24.90", "インク屋"),
                ("ko", "ko", "€24.90", "잉크가게"),
                ("zh", "zh-Hans", "€24.90", "墨水铺"),
            ] {
                let tongue = Tongue::chosen(language, &[]);
                let (says, card) = (tongue.to_say(), &tongue.texts().payment);
                let words = PayWords {
                    say: card.say,
                    no: says.cancel,
                    yes: says.pays,
                    paid: card.paid,
                    cancelled: card.canceled,
                };
                let asked = |world: &mut World, now: Instant| {
                    asks_for(world, payment(Some(amount), Some(shop), None), "", words, now);
                };
                self.still(&format!("pay-{name}"), &[(0.0, &asked)], &[1.2], FilmLooks::default())?;
            }
            Ok(())
        }

        fn films(&self) -> std::io::Result<()> {
            let place = self.place();
            let works = |world: &mut World, now: Instant| world.stage.label(Label::Working, now);
            let rests = |world: &mut World, now: Instant| world.stage.label(Label::Listening, now);
            // They look at the card, and their pointer goes over it.
            let way = [
                (1.1, Point::new(170.0, 250.0)),
                (2.0, Point::new(420.0, 340.0)),
                (2.9, Point::new(150.0, 470.0)),
                (4.1, place.near),
            ];
            let beats: [Beat; 8] = [
                (0.0, &works),
                (0.4, &asks),
                (2.9, &nods),
                (4.8, &pays),
                (5.6, &presses),
                (7.0, &orders),
                (7.1, &paid),
                (7.2, &rests),
            ];
            let usual = FilmLooks::default();
            self.shoot("asks", place, &beats, &way, Frames::Until(11.0), usual)?;
            let near = [(0.0, place.near)];
            let beats: [Beat; 7] = [
                (0.0, &works),
                (0.4, &counts),
                (3.4, &pays),
                (3.6, &presses),
                (5.2, &orders),
                (5.3, &paid),
                (5.4, &rests),
            ];
            self.shoot("counts", place, &beats, &near, Frames::Until(9.2), usual)?;
            let beats: [Beat; 3] = [(0.0, &works), (0.4, &asks), (2.6, &ends)];
            self.shoot("cancels", place, &beats, &near, Frames::Until(6.0), usual)
        }
    }

    pub fn paint() -> std::io::Result<()> {
        let given = |n: usize| std::env::args().nth(n).filter(|given| given != "all");
        let painter = Painter {
            folder: given(1).expect("which folder?").into(),
            only: given(3),
            shop: given(4).map(PathBuf::from),
            is_for_the_readme: given(2).is_some_and(|what| what == "readme"),
        };
        std::fs::create_dir_all(&painter.folder)?;
        match given(2).as_deref() {
            Some("films") => painter.films(),
            Some("readme") => painter.readme(),
            _ => painter.stills(),
        }
    }
}
