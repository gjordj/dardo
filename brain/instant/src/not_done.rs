//! What the user reads when a line did not run.

use std::borrow::Cow;

use dardo_protocol::NotDone;
use dardo_text::text::prefix;
use dardo_text::tongue::Tongue;

const MAX_TITLE: usize = 80;
const MAX_MESSAGE: usize = 300;

/// Of the line of `title`. `why`: what the app or the safety gate answered,
/// often a code. `tongue`: the one of the user.
pub fn did_not_run(title: &str, why: &str, tongue: Tongue) -> String {
    let title = tongue.quote(prefix(title, MAX_TITLE));
    let did_not = tongue.pick(["did not run", "no ha funcionado"]);
    prefix(&format!("{title} {did_not}: {}", in_words(why, tongue)), MAX_MESSAGE).to_owned()
}

/// No code is for the user, nor what comes after it: that is for a model.
pub fn in_words(why: &str, tongue: Tongue) -> Cow<'_, str> {
    let Some(code) = NotDone::of(why) else {
        return spelled_out(why);
    };
    if let Some(all) = how_many_tabs(why) {
        return tongue
            .pick(match all {
                1 => ["there is only one tab".into(), "solo hay una pestaña".into()],
                all => [format!("there are only {all} tabs"), format!("solo hay {all} pestañas")],
            })
            .into();
    }
    let about = why.split_once(':').map_or("", |(_, about)| about.trim());
    if code == NotDone::BadCommand && !about.is_empty() {
        return about.into();
    }
    tongue.pick(said(code)).into()
}

/// Of a terminal that has no tab with the number that they said.
pub fn how_many_tabs(why: &str) -> Option<usize> {
    let has = why.strip_prefix(NotDone::NoTab.as_str())?.strip_suffix(" tabs")?;
    has.rsplit(' ').next()?.parse().ok()
}

fn said(code: NotDone) -> [&'static str; 2] {
    match code {
        NotDone::AxFocusFailed => ["the field does not take the keys", "ese campo no recibe las teclas"],
        NotDone::Asking => [
            "Claude Code has not reacted to the last answer yet",
            "Claude Code todavía no ha reaccionado a la última respuesta",
        ],
        NotDone::AsksFirst => ["the app asks something first", "la app pregunta algo antes"],
        NotDone::BackgroundFocus => ["it would bring its app to the front", "su app se pondría delante"],
        NotDone::BadCommand => ["this app cannot do that", "esta app no puede hacer eso"],
        NotDone::Compacting => [
            "Claude Code is compacting its conversation",
            "Claude Code está compactando su conversación",
        ],
        NotDone::CopyFailed => ["the clipboard did not take it", "el portapapeles no lo ha cogido"],
        NotDone::DrawLimit => ["there are too many drawings already", "ya hay demasiados dibujos"],
        NotDone::DrawSecureField => [
            "nothing is drawn over a password",
            "encima de una contraseña no se dibuja nada",
        ],
        NotDone::ElementDisabled => ["it is disabled right now", "ahora mismo está desactivado"],
        NotDone::GuideMode => [
            "Guide mode never acts; switch to Background or Drive to run it",
            "en el modo Guide no se hace nada; cambia a Background o a Drive para hacerlo",
        ],
        NotDone::Interrupted => ["interrupted", "se ha interrumpido"],
        NotDone::ModeUnavailable => ["that mode is not available", "ese modo no está disponible"],
        NotDone::NoEcho => ["the terminal does not show the text", "el terminal no muestra el texto"],
        NotDone::NoSuchText => ["nothing there has these words", "no hay nada con esas palabras"],
        NotDone::NoTab => [
            "no tab or window by that name",
            "no hay ninguna pestaña ni ventana con ese nombre",
        ],
        NotDone::NoTargetApp => ["there is no app to do it in", "no hay ninguna app en la que hacerlo"],
        NotDone::NotClosed => ["it is still open", "sigue ahí"],
        NotDone::NotInBackground => [
            "it does not reach an app in the background",
            "no llega a una app que está detrás",
        ],
        NotDone::NotMoved => [
            "the tab is not where it was dropped",
            "la pestaña no está donde la he soltado",
        ],
        NotDone::NotSeen => [
            "nobody can tell whether the text is there",
            "no se puede saber si el texto está ahí",
        ],
        NotDone::NothingToCancel => ["no app asks anything", "ninguna app pregunta nada"],
        NotDone::OffTargetApp | NotDone::OffTargetElement => [
            "this session only acts in its target app",
            "esta sesión solo trabaja en su app",
        ],
        NotDone::OffTargetWindow => [
            "that place is covered, or outside of the app",
            "ese sitio está tapado, o fuera de la app",
        ],
        NotDone::OpenFailed => ["it did not open", "no se ha abierto"],
        NotDone::OpenInvalidUrl => [
            "check the link or mail address",
            "revisa el enlace o la dirección de correo",
        ],
        NotDone::OpenNotFound => [
            "no app or folder by that name",
            "no hay ninguna app ni carpeta con ese nombre",
        ],
        NotDone::OpenSchemeRefused => [
            "only HTTP, HTTPS and mailto drafts are supported",
            "solo se abren enlaces HTTP, HTTPS y mailto",
        ],
        NotDone::OpenTimeout => ["it takes too long to open", "tarda demasiado en abrirse"],
        NotDone::ReplacementUnverified => [
            "the field does not show the new text",
            "el campo no muestra el texto nuevo",
        ],
        NotDone::SelectionUnverified => [
            "the text in the field cannot be selected",
            "el texto del campo no se puede seleccionar",
        ],
        NotDone::StaleTarget | NotDone::NoFrameMapping => [
            "the screen changed; try again",
            "la pantalla ha cambiado; prueba otra vez",
        ],
        NotDone::StillThere => ["the text is still in its field", "el texto sigue en su campo"],
        NotDone::TabFailed => ["it did not come to the front", "no se ha puesto delante"],
        NotDone::TargetChanged => ["another app came to the front", "otra app se ha puesto delante"],
        NotDone::TargetNotFront => ["its app is not in front", "su app no está delante"],
    }
}

/// A code that nobody here knows is of an app of another version. All else is
/// in words, and may name something with an underscore.
fn spelled_out(why: &str) -> Cow<'_, str> {
    let code = why.split(':').next().unwrap_or_default();
    let is_code = code.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'));
    match code.matches('_').count() {
        gaps if gaps > 0 && is_code => why.replacen('_', " ", gaps).into(),
        _ => why.into(),
    }
}
