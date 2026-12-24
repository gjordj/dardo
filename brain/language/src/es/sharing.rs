use super::and;
use crate::sharing::{Sent, Texts};

pub const TEXTS: Texts = Texts {
    nobody: "Tu pantalla y tu voz se quedan en este Mac.",
    claude_alone: "Dardo te escucha hasta que lo silencies. Envía a Claude, con tu plan, las palabras que oye e \
                   imágenes de tu pantalla. Tu voz se queda en este Mac.",
    sends,
    updates: "Más o menos cada hora, Dardo pregunta a GitHub si hay una versión nueva, y solo acepta una firmada por \
              su autor.",
};

fn sends(sent: &Sent) -> String {
    let when = match sent.is_live {
        true => "Mientras te escucha",
        false => "Cuando le pides algo",
    };
    let mut what = match sent.only_app {
        Some(app) => vec![format!("las ventanas de {app}"), "el texto que hay en ellas".into()],
        None => vec!["tu pantalla".into(), "el texto que hay en ella".into()],
    };
    if sent.has_voice {
        what.push("tu voz".into());
    }
    if sent.has_memory {
        what.push("lo que pediste antes".into());
    }
    let sends = format!("{when}, Dardo envía a {} {}.", and(sent.to), and(&what));
    match sent.has_voice {
        true => sends,
        false => format!("{sends} Tu voz se queda en este Mac."),
    }
}
