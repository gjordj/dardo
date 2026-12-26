//! The one page before the first task: what it does, who gets what, and what
//! macOS has to allow for that.

use dardo_app::{Claude, Missing, View, Way, Wish};
use dardo_data::Lack;
use dardo_language::first_steps::Texts;
use dardo_language::texts;

use crate::own::{Own, Todo};
use crate::page::{Mark, Page, Row, bare, dart, line, primary, sentence, title};

/// In the order macOS asks for it.
const NEEDS: [Lack; 3] = [Lack::Microphone, Lack::Accessibility, Lack::Screen];

/// What brings the next thing that is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// It goes on by itself, or they have macOS in front of them.
    Wait,
    Bring(Missing),
    /// They read who gets what, and agree to it. macOS asks them for the rest.
    Agree,
    Allow,
    /// They said no to macOS, which does not ask again.
    OpenSettings,
    /// Only a new start sees what they allowed.
    Restart,
}

impl Step {
    /// On its button, beside what it is for.
    pub fn title(self, texts: &Texts) -> &'static str {
        match self {
            Step::Wait => "",
            Step::Bring(Missing::Program) => texts.install,
            Step::Bring(Missing::SignIn) => texts.sign_in,
            Step::Agree | Step::Allow | Step::OpenSettings => texts.allow,
            Step::Restart => texts.restart,
        }
    }

    pub fn go(self, own: &mut Own) {
        match self {
            Step::Wait => {}
            Step::Bring(_) => own.wish(Wish::Claude),
            Step::Agree | Step::Allow => {
                own.wish(Wish::Agree(true));
                own.wish(Wish::Allow);
            }
            Step::OpenSettings => own.wish(Wish::OpenSystemSettings),
            Step::Restart => own.todo.push(Todo::Restart),
        }
    }
}

/// Nothing can be done before they have been here. Who gets what has to be
/// known: they agree to it here.
pub fn is_needed(view: &View) -> bool {
    view.sharing.is_some() && next(view).is_some()
}

/// The one thing to do now, and what for. `None`: all of it is done.
pub fn next(view: &View) -> Option<(&'static str, Step)> {
    let texts = &texts(view.shown_in).first_steps;
    if let Some(Claude {
        missing: Some(missing),
        comes,
        ..
    }) = view.claude
    {
        // Also while they sign in: they may have closed that page.
        let comes = comes && missing == Missing::Program;
        let step = if comes { Step::Wait } else { Step::Bring(missing) };
        return Some((texts.think, step));
    }
    if let Some((lack, way)) = view.asked {
        let step = match way {
            Way::Asks => Step::Wait,
            Way::Settings => Step::OpenSettings,
            Way::Restart => Step::Restart,
        };
        return Some((what_for(lack, texts), step));
    }
    view.sharing.as_ref()?;
    if view.asks {
        return Some((texts.what_is_sent, Step::Agree));
    }
    let lack = NEEDS.into_iter().find(|lack| view.lacks.contains(lack))?;
    Some((what_for(lack, texts), Step::Allow))
}

fn what_for(lack: Lack, texts: &Texts) -> &'static str {
    match lack {
        Lack::Microphone => texts.hear,
        Lack::Accessibility => texts.act,
        Lack::Screen => texts.see,
    }
}

pub fn page(view: &View) -> Page {
    let all = texts(view.shown_in);
    let texts = &all.first_steps;
    let head = [bare(dart()).leading().loose(), title(texts.title)];
    let claude = view.claude.as_ref();
    let sharing = view.sharing.as_ref();
    let sent = || Some(sharing?.sentence(&view.settings, all));
    let text = claude.and_then(|claude| claude.sentence(&all.claude)).or_else(sent);
    let text = text.map(|text| sentence(text).loose().close());
    let needs = NEEDS.map(|lack| need(view, lack, all));
    let needs = claude.map(|claude| thinks(claude, all)).into_iter().chain(needs);
    let way_on = way_on(view, texts);
    Page(head.into_iter().chain(text).chain(needs).chain(way_on).collect())
}

fn thinks(claude: &Claude, all: &dardo_language::Texts) -> Row {
    let row = line(all.first_steps.think);
    match claude {
        Claude { missing: None, .. } => row.marked(Mark::Done, all),
        Claude { comes: true, .. } => row.marked(Mark::Runs, all),
        Claude { trouble: Some(_), .. } => row.marked(Mark::Failed, all),
        _ => row,
    }
}

fn need(view: &View, lack: Lack, all: &dardo_language::Texts) -> Row {
    let row = line(what_for(lack, &all.first_steps));
    if !view.lacks.contains(&lack) {
        return row.marked(Mark::Done, all);
    }
    match view.asked.filter(|(asked, _)| *asked == lack) {
        Some((_, Way::Asks)) => row.marked(Mark::Runs, all),
        Some((_, Way::Settings | Way::Restart)) => row.marked(Mark::Failed, all),
        None => row,
    }
}

fn way_on(view: &View, texts: &Texts) -> Option<Row> {
    let (_, step) = next(view)?;
    let title = match step {
        // The window stays as high as it is.
        Step::Wait => return Some(line("").loose()),
        // It stands alone, and there is room to say it all.
        Step::Bring(Missing::Program) => texts.install_claude,
        Step::OpenSettings => texts.open_system_settings,
        _ => step.title(texts),
    };
    Some(bare(primary(title, move |own| step.go(own))).loose())
}

#[cfg(test)]
mod tests {
    use dardo_language::Written;

    use super::*;
    use crate::testing::samples::{installed, offline, ready, without_claude};

    fn asked(lack: Lack, way: Way) -> View {
        View {
            asked: Some((lack, way)),
            asks: false,
            ..installed()
        }
    }

    fn marks(view: &View) -> [Option<Mark>; 3] {
        let (rows, texts) = (page(view).0, &texts(view.shown_in).first_steps);
        NEEDS.map(|lack| {
            let is_it = |row: &&Row| row.words == what_for(lack, texts);
            rows.iter().find(is_it).unwrap().mark
        })
    }

    /// The dart is one of them.
    fn controls(view: &View) -> usize {
        page(view).0.iter().map(|row| row.controls.len()).sum()
    }

    #[test]
    fn one_page_says_it_all_and_one_yes_is_for_all_of_it() {
        let mut own = Own::default();
        let page = page(&installed());
        assert_eq!(
            page.words(),
            [
                "Tell your Mac what to do",
                "Dardo listens until you mute it. It sends the words it hears, what you told it to remember and \
                 pictures of your screen to Claude, on your plan. Your voice stays on this Mac.",
                "Hear you",
                "Click and type for you",
                "See your screen",
            ]
        );
        assert_eq!((marks(&installed()), controls(&installed())), ([None; 3], 2));
        page.press("Allow", &mut own);
        assert!(matches!(own.wishes()[..], [Wish::Agree(true), Wish::Allow]));
    }

    #[test]
    fn who_reads_spanish_agrees_to_it_in_spanish() {
        let view = |view: View| View {
            shown_in: Written::of("es"),
            ..view
        };
        let first = page(&view(installed()));
        assert_eq!(
            first.words(),
            [
                "Dile a tu Mac qué hacer",
                "Dardo te escucha hasta que lo silencies. Envía a Claude, con tu plan, las palabras que oye, lo que le \
                 has pedido que recuerde e imágenes de tu pantalla. Tu voz se queda en este Mac.",
                "Oírte",
                "Hacer clic y escribir por ti",
                "Ver tu pantalla",
            ]
        );
        assert!(first.has("Permitir"));
        let without = page(&view(without_claude(Some(Missing::Program), false)));
        assert!(without.has("Instalar Claude Code"));
    }

    #[test]
    fn while_macos_asks_there_is_nothing_to_press_here() {
        let mut view = asked(Lack::Accessibility, Way::Asks);
        view.lacks.remove(&Lack::Microphone);
        assert_eq!(marks(&view), [Some(Mark::Done), Some(Mark::Runs), None]);
        assert_eq!(controls(&view), 1);
    }

    #[test]
    fn a_no_can_be_changed_in_the_settings_of_macos() {
        let mut own = Own::default();
        let view = asked(Lack::Microphone, Way::Settings);
        assert_eq!((marks(&view), controls(&view)), ([Some(Mark::Failed), None, None], 2));
        page(&view).press("Open System Settings", &mut own);
        assert!(matches!(own.wishes()[..], [Wish::OpenSystemSettings]));
    }

    #[test]
    fn a_yes_that_only_a_new_start_sees_needs_one() {
        let mut own = Own::default();
        let mut view = asked(Lack::Screen, Way::Restart);
        view.lacks = [Lack::Screen].into();
        assert_eq!(marks(&view), [Some(Mark::Done), Some(Mark::Done), Some(Mark::Failed)]);
        page(&view).press("Restart Dardo", &mut own);
        assert!(matches!(own.todo[..], [Todo::Restart]));
    }

    #[test]
    fn whoever_has_no_claude_code_gets_it_first() {
        let (program, sign_in) = (Some(Missing::Program), Some(Missing::SignIn));
        let failed = Some(Mark::Failed);
        for (view, mark, button) in [
            (without_claude(program, false), None, "Install Claude Code"),
            (without_claude(program, true), Some(Mark::Runs), ""),
            (offline(), failed, "Install Claude Code"),
            (without_claude(sign_in, false), None, "Sign in"),
            (without_claude(sign_in, true), Some(Mark::Runs), "Sign in"),
        ] {
            let page = page(&view);
            let claude = view.claude.as_ref().unwrap();
            let text = claude.sentence(&texts(None).claude).unwrap();
            assert_eq!(page.words()[1..3], [&*text, "Think with Claude Code"]);
            assert_eq!((page.0[3].mark, marks(&view)), (mark, [None; 3]), "{text}");
            assert_eq!(controls(&view), if button.is_empty() { 1 } else { 2 }, "{text}");
            if !button.is_empty() {
                let mut own = Own::default();
                page.press(button, &mut own);
                assert!(matches!(own.wishes()[..], [Wish::Claude]));
            }
        }
    }

    #[test]
    fn then_it_goes_on_with_what_goes_where() {
        let view = without_claude(None, false);
        let rows = page(&view).0;
        assert_eq!(
            (&*rows[3].words, rows[3].mark),
            ("Think with Claude Code", Some(Mark::Done))
        );
        assert_eq!(rows[2].words, page(&installed()).0[2].words);
        assert!(page(&view).has("Allow"));
    }

    #[test]
    fn whoever_is_signed_out_later_finds_it_here() {
        let claude = without_claude(Some(Missing::SignIn), false).claude;
        let view = View { claude, ..ready() };
        assert!(is_needed(&view) && page(&view).has("Sign in"));
        assert_eq!(marks(&view), [Some(Mark::Done); 3]);
    }

    #[test]
    fn they_agree_only_to_what_they_can_read() {
        let view = View {
            sharing: None,
            ..installed()
        };
        assert!(!is_needed(&view) && controls(&view) == 1);
    }

    #[test]
    fn afterwards_it_is_only_there_to_read() {
        assert!(!is_needed(&ready()) && controls(&ready()) == 1);
        assert_eq!(marks(&ready()), [Some(Mark::Done); 3]);
        // Somebody new would get it.
        let asks = View { asks: true, ..ready() };
        assert!(is_needed(&asks) && page(&asks).has("Allow"));
    }
}
