//! Paints what one sees of the arrow from their last word to its first step, and from there to the
//! next one: picture by picture, to make a film of it. Nothing comes on the screen.
//!
//! `cargo run -p dardo-stage --features testing --example thinks -- <folder> <screens> <now | before> <dark | light> [2.5,4.2]`
//!
//! `<screens>`: a folder with pictures of a window to lie on, `trains-1-dark.png` and so on.
//! `before`: while nothing told that the model thinks. The last: only these moments, in seconds.

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() -> std::io::Result<()> {
    pictures::paint()
}

#[cfg(target_os = "macos")]
mod pictures {
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use dardo_protocol::Label;
    use dardo_stage::testing::{Film, FilmLooks};
    use dardo_stage::{Choices, Stage};
    use dardo_system::{Point, Rect};

    const SECOND: f64 = 60.0;
    const LASTS: f64 = 10.5;

    /// All of it is one small display.
    const SIZE: (f64, f64) = (480.0, 320.0);
    const DISPLAY: Rect = Rect::new(0.0, 0.0, SIZE.0, SIZE.1);
    /// Where they have their pointer, and what it presses.
    const POINTER: Point = Point::new(168.0, 190.0);
    const TOMORROW: Point = Point::new(129.0, 112.0);
    const BOOK: Point = Point::new(398.0, 208.0);

    #[derive(Clone, Copy)]
    enum Does {
        Hears(&'static str),
        /// The model writes the next line.
        Thinks,
        /// This is the line.
        Acts(Point),
        Says(&'static str),
    }

    /// Their last sound is at 1.7 s. Half a second later it takes that for finished, and the light
    /// comes a blink after that. The rest is as long as a request usually takes.
    const STORY: [(f64, Does); 9] = [
        (0.5, Does::Hears("Reserva")),
        (0.9, Does::Hears("Reserva mañana")),
        (1.5, Does::Hears("Reserva mañana a las 9:05")),
        (2.35, Does::Thinks),
        (4.1, Does::Acts(TOMORROW)),
        (4.8, Does::Thinks),
        (6.6, Does::Acts(BOOK)),
        (7.3, Does::Thinks),
        (8.4, Does::Says("Reservado, a las 9:05.")),
    ];
    const SPOKEN: f64 = 1.7;
    /// What the window shows from then on.
    const SCREENS: [(f64, u32); 3] = [(0.0, 1), (4.6, 2), (7.1, 3)];

    pub fn paint() -> std::io::Result<()> {
        let given = |n: usize| std::env::args().nth(n);
        let folder = PathBuf::from(given(1).expect("which folder?"));
        let screens = PathBuf::from(given(2).expect("the folder with the window?"));
        let when = given(3).expect("now or before?");
        let look = given(4).expect("dark or light?");
        let only: Option<Vec<f64>> =
            given(5).map(|moments| moments.split(',').map(|at| at.parse().expect("a moment")).collect());
        std::fs::create_dir_all(&folder)?;

        let start = Instant::now();
        let (mut stage, scene) = Stage::new(Choices::default(), start);
        stage.microphone(true, start);
        let looks = FilmLooks {
            is_dark: look == "dark",
            ..FilmLooks::default()
        };
        let mut film = Film::new(SIZE, DISPLAY, 3.0, true, looks, start);
        let frame = |seconds: f64| (seconds * SECOND).round() as u32;
        for n in 0..frame(LASTS) {
            let seconds = f64::from(n) / SECOND;
            let now = start + Duration::from_secs_f64(seconds);
            for (_, state) in SCREENS.iter().filter(|(at, _)| frame(*at) == n) {
                film.lies_on(&std::fs::read(screens.join(format!("trains-{state}-{look}.png")))?);
            }
            for (_, does) in STORY.iter().filter(|(at, _)| frame(*at) == n) {
                let (label, thinks) = match does {
                    Does::Hears(_) | Does::Says(_) => (Label::Listening, false),
                    Does::Thinks => (Label::Listening, when == "now"),
                    Does::Acts(_) => (Label::Working, false),
                };
                stage.label(label, now);
                stage.thinks(thinks, now);
                match does {
                    Does::Hears(words) => stage.transcript(words, now),
                    Does::Thinks => {}
                    Does::Acts(at) => stage.fly(*at, now),
                    Does::Says(words) => stage.say(words, now),
                }
            }
            let voice = 0.45 + 0.35 * (seconds * 9.0).sin() * (seconds * 3.7).cos();
            stage.level(if (0.3..SPOKEN).contains(&seconds) { voice } else { 0.0 });
            let shown = scene.borrow().clone();
            film.show(&shown, POINTER, now);
            let name = match &only {
                None => format!("{when}-{look}-{n:04}.png"),
                Some(moments) if moments.iter().any(|at| frame(*at) == n) => {
                    format!("{when}-{look}-{seconds:.2}.png")
                }
                Some(_) => continue,
            };
            std::fs::write(folder.join(name), film.picture())?;
        }
        Ok(())
    }
}
