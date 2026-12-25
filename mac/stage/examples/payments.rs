//! Paints the card of a payment into picture files, and its films moment by moment. Nothing
//! comes on the screen and nothing of the screen is in them.
//!
//! `cargo run -p dardo-stage --features testing --example payments -- <folder> [stills | film NAME]`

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

    use dardo_protocol::Payment;
    use dardo_stage::testing::{Film, FilmLooks};
    use dardo_stage::{Choices, PayWords, Scene, Stage, Stops, TextSize, Touch};
    use dardo_system::Point;
    use tokio::sync::watch;

    const WORDS: PayWords = PayWords {
        say: ["Di", "o"],
        no: "«cancela»",
        yes: "«sí, paga»",
        paid: "Pagado",
        cancelled: "Cancelado",
    };
    const STOPS: Stops = Stops {
        how: ["Di", "«cancela»", "para cancelar"],
        key: None,
        done: "Cancelado",
    };
    const ABOUT: &str = "¿Pago 18,40 € a Tostado?";
    /// Of the display, and where the shop's button is on it.
    const SIZE: (f64, f64) = (480.0, 400.0);
    const BUTTON: Point = Point::new(59.0, 50.0);
    const SECOND: u64 = 60;

    struct World {
        stage: Stage,
        scene: watch::Receiver<Scene>,
        start: Instant,
        pointer: Point,
    }

    /// At which frame something happens, and what.
    type Beat<'a> = (u64, &'a dyn Fn(&mut World, Instant));

    impl World {
        fn new(text_size: TextSize) -> World {
            let start = Instant::now();
            let choices = Choices {
                text_size,
                ..Choices::default()
            };
            let (stage, scene) = Stage::new(choices, start);
            World {
                stage,
                scene,
                start,
                // Far enough that the card lies flat.
                pointer: Point::new(-2000.0, -2000.0),
            }
        }

        fn at(&self, frame: u64) -> Instant {
            self.start + Duration::from_secs_f64(frame as f64 / SECOND as f64)
        }
    }

    fn payment(amount: Option<&str>, to: Option<&str>, what: Option<&str>) -> Payment {
        let [amount, to, what] = [amount, to, what].map(|part| part.map(str::to_owned));
        Payment { amount, to, what }
    }

    fn coffee() -> Payment {
        payment(Some("18,40 €"), Some("Tostado"), Some("2 bolsas de café"))
    }

    fn asks(world: &mut World, payment: Payment, now: Instant) {
        world.stage.preview(BUTTON, now);
        world.stage.ask_to_pay(payment, ABOUT.into(), WORDS, now);
    }

    fn counts(world: &mut World, now: Instant) {
        world.stage.preview(BUTTON, now);
        let lasts = Duration::from_secs(3);
        world.stage.pays_soon(coffee(), ABOUT.into(), WORDS, STOPS, lasts, now);
    }

    fn pays(world: &mut World, now: Instant) {
        world.stage.pays(now);
    }

    /// Paints it at each of these frames, or all the way.
    fn shoot(
        folder: &Path,
        name: &str,
        beats: &[Beat],
        frames: Option<&[u64]>,
        until: u64,
        size: (f64, f64),
        looks: FilmLooks,
    ) -> std::io::Result<()> {
        for (is_dark, look) in [(true, "dark"), (false, "light")] {
            let mut world = World::new(looks.text_size);
            let mut film = Film::new(size, 2.0, is_dark, looks, world.start);
            for frame in 0..=until {
                let now = world.at(frame);
                for (_, does) in beats.iter().filter(|(at, _)| *at == frame) {
                    does(&mut world, now);
                }
                film.show(&world.scene.borrow().clone(), world.pointer, now);
                if frames.is_none_or(|frames| frames.contains(&frame)) {
                    let file = match frames {
                        Some([_]) => format!("{name}-{look}.png"),
                        Some(_) => format!("{name}-{:.2}-{look}.png", frame as f64 / SECOND as f64),
                        None => format!("{name}-{look}-{frame:04}.png"),
                    };
                    std::fs::write(folder.join(file), film.picture())?;
                }
            }
        }
        Ok(())
    }

    pub fn paint() -> std::io::Result<()> {
        let folder = std::env::args().nth(1).expect("which folder?");
        let folder = Path::new(&folder);
        std::fs::create_dir_all(folder)?;
        let which = std::env::args().nth(2);
        let film = std::env::args().nth(3);
        match which.as_deref() {
            Some("film") => films(folder, film.as_deref()),
            _ => stills(folder, which.as_deref()),
        }
    }

    fn stills(folder: &Path, only: Option<&str>) -> std::io::Result<()> {
        let usual = FilmLooks::default();
        let take = |name: &str, beats: &[Beat], frames: &[u64], size: (f64, f64), looks: FilmLooks| {
            if only.is_some_and(|only| !name.starts_with(only)) {
                return Ok(());
            }
            let until = frames.iter().copied().max().unwrap_or_default();
            shoot(folder, name, beats, Some(frames), until, size, looks)
        };
        // The whole way, at the moments of the drawing.
        let asked: &dyn Fn(&mut World, Instant) = &|world, now| asks(world, coffee(), now);
        let yes: Beat = (162, &pays);
        let paid: Beat = (294, &|world, now| world.stage.paid(now));
        take(
            "say",
            &[(0, asked), yes, paid],
            &[4, 8, 72, 177, 198, 237, 306, 321, 384, 440],
            SIZE,
            usual,
        )?;
        take("count", &[(0, &counts), (180, &pays)], &[108, 170], SIZE, usual)?;
        let no: Beat = (126, &|world, now| world.stage.not_paid(None, now));
        take("cancel", &[(0, asked), no], &[150, 192], SIZE, usual)?;
        let refused: Beat = (300, &|world, now| {
            world.stage.not_paid(Some("La tienda no acepta esta tarjeta"), now)
        });
        take("refused", &[(0, asked), yes, refused], &[420], SIZE, usual)?;
        let bank: Beat = (300, &|world, now| {
            world.stage.say("Tu banco te pide que lo confirmes", now)
        });
        take("bank", &[(0, asked), yes, bank], &[360], SIZE, usual)?;
        let nods: Beat = (72, &|world, now| world.stage.nods(now));
        take("nod", &[(0, asked), nods], &[76, 80], SIZE, usual)?;
        take("rests", &[(0, asked)], &[1900], SIZE, usual)?;
        let pointed: Beat = (30, &|world, now| {
            world.pointer = Point::new(400.0, 90.0);
            let since = now - Duration::from_millis(500);
            world
                .stage
                .touched(&Touch::Over(Some(dardo_stage::Waits::Question(since))), now);
        });
        take("pointed", &[(0, asked), pointed], &[90], SIZE, usual)?;
        take("pointed-count", &[(0, &counts), pointed], &[120], SIZE, usual)?;

        // What the drawing did not show.
        let long = "La pequeña tienda de café y té de la calle de la estación de tren";
        for (name, payment) in [
            ("no-sum", payment(None, Some("Tostado"), Some("2 bolsas de café"))),
            ("no-sum-long", payment(None, Some(long), Some("2 bolsas de café"))),
            ("no-shop", payment(Some("18,40 €"), None, Some("2 bolsas de café"))),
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
                "greek",
                payment(Some("18,40 €"), Some("Καφεκοπτείο Νόρα"), Some("2 σακούλες καφέ")),
            ),
            (
                "arabic",
                payment(Some("٧٥٫٠٠ د.إ"), Some("محمصة نورا"), Some("كيسان من القهوة")),
            ),
            (
                "japanese",
                payment(Some("¥2,980"), Some("ノラ珈琲焙煎所"), Some("コーヒー豆 2袋")),
            ),
        ] {
            let asked = |world: &mut World, now: Instant| asks(world, payment.clone(), now);
            take(name, &[(0, &asked)], &[72], SIZE, usual)?;
        }
        let arabic = |world: &mut World, now: Instant| {
            let words = PayWords {
                say: ["قل", "أو"],
                no: "“إلغاء”",
                yes: "“نعم، ادفع”",
                paid: "تم الدفع",
                cancelled: "أُلغي",
            };
            let payment = payment(Some("٧٥٫٠٠ د.إ"), Some("محمصة نورا"), Some("كيسان من القهوة"));
            world.stage.preview(BUTTON, now);
            world.stage.ask_to_pay(payment, String::new(), words, now);
        };
        take("arabic-words", &[(0, &arabic), yes, paid], &[72, 384], SIZE, usual)?;
        let german = |world: &mut World, now: Instant| {
            let words = PayWords {
                say: ["Sag", "oder"],
                no: "“stopp”",
                yes: "“ja, bezahlen”",
                paid: "Bezahlt",
                cancelled: "Abgebrochen",
            };
            world.stage.preview(BUTTON, now);
            world.stage.ask_to_pay(coffee(), String::new(), words, now);
        };
        take("german-words", &[(0, &german)], &[72], SIZE, usual)?;

        // How they have set their Mac.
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
        take("strong", &[(0, asked)], &[72], SIZE, strong)?;
        take("opaque", &[(0, asked)], &[72], SIZE, opaque)?;
        take("still", &[(0, asked), yes, paid], &[72, 237, 298, 384], SIZE, still)?;
        take("still-count", &[(0, &counts)], &[108], SIZE, still)?;
        let largest = FilmLooks {
            text_size: TextSize::ExtraLarge,
            ..usual
        };
        take("largest", &[(0, asked)], &[72], (640.0, 520.0), largest)?;
        // On a small screen, by its lower right corner.
        let corner = |world: &mut World, now: Instant| {
            world.stage.preview(Point::new(900.0, 560.0), now);
            world.stage.ask_to_pay(coffee(), ABOUT.into(), WORDS, now);
        };
        take("small-screen", &[(0, &corner)], &[72], (1024.0, 640.0), usual)
    }

    fn films(folder: &Path, only: Option<&str>) -> std::io::Result<()> {
        let asked: &dyn Fn(&mut World, Instant) = &|world, now| asks(world, coffee(), now);
        let beats: [(&str, &[Beat], u64); 3] = [
            (
                "asks",
                &[
                    (20, asked),
                    (150, &|world, now| world.stage.nods(now)),
                    (282, &pays),
                    (330, &|world, now| world.stage.fly(BUTTON, now)),
                    (420, &|world, now| world.stage.paid(now)),
                ],
                600,
            ),
            (
                "counts",
                &[
                    (20, &counts),
                    (200, &pays),
                    (204, &|world, now| world.stage.fly(BUTTON, now)),
                    (300, &|world, now| world.stage.paid(now)),
                ],
                480,
            ),
            (
                "cancels",
                &[(20, asked), (160, &|world, now| world.stage.not_paid(None, now))],
                320,
            ),
        ];
        for (name, beats, until) in beats {
            if only.is_none_or(|only| only == name) {
                shoot(folder, name, beats, None, until, SIZE, FilmLooks::default())?;
            }
        }
        Ok(())
    }
}
