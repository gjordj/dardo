use super::and;
use crate::keys::{Does, Names, Texts};

pub const TEXTS: Texts = Texts {
    names: Names {
        control: "Control",
        option: "Opción",
        shift: "Mayúsculas",
        command: "Comando",
        space: "Espacio",
        returns: "Retorno",
        tab: "Tabulador",
        esc: "Esc",
        delete: "Suprimir",
        forward_delete: "Suprimir adelante",
        home: "Inicio",
        end: "Fin",
        page_up: "Página arriba",
        page_down: "Página abajo",
        caps_lock: "Bloqueo de mayúsculas",
        help: "Ayuda",
        mute: "Silenciar",
        volume_up: "Subir volumen",
        volume_down: "Bajar volumen",
        brightness_up: "Subir brillo",
        brightness_down: "Bajar brillo",
        play: "Reproducir o pausar",
        next_track: "Pista siguiente",
        previous_track: "Pista anterior",
        numbered: |number| format!("Tecla {number}"),
    },
    together: and,
    control_twice: "Control dos veces",
    esc_twice: "Esc dos veces",

    mutes: "Silenciar y volver a oír",
    others: "Otras teclas…",
    cancel: "Cancelar",
    how_with_control: "Pulsa Control dos veces para silenciarlo, y otras dos para que vuelva a oírte. Para decir una \
                       sola cosa en silencio, mantenla pulsada la segunda vez.",
    how: |keys| {
        format!(
            "Pulsa {keys} para silenciarlo, y otra vez para que vuelva a oírte. Para decir una sola cosa en silencio, \
             mantenlas pulsadas."
        )
    },

    one_alone: "Pulsa otra tecla con ellas, como Espacio o una letra.",
    stops: "Esc sirve para parar: Esc dos veces siempre lo para todo.",
    are_ours: |keys| format!("{keys} ya es un atajo de Dardo. Cada uno necesita sus propias teclas."),
    would_type: "Añade ⌃, ⌥ o ⌘ para que no salte mientras escribes.",
    are_of_macos: |keys, does| format!("macOS usa {keys} para {}.", what(does)),
    dictates: "Con Control dos veces, macOS abre su propio dictado. Elige otras teclas, o quítalo en Ajustes del \
               Sistema > Teclado.",
    are_taken: |keys| format!("Otra app usa {keys}. Elige otras teclas."),
};

fn what(does: Does) -> &'static str {
    match does {
        Does::Spotlight => "abrir Spotlight",
        Does::SwitchesTheKeyboard => "cambiar de teclado",
        Does::SearchesInFinder => "buscar en el Finder",
        Does::Emoji => "poner emojis y símbolos",
        Does::SwitchesTheApp => "cambiar de app",
        Does::SwitchesTheWindow => "cambiar de ventana",
        Does::Quits => "salir de la app",
        Does::LogsOut => "cerrar la sesión",
        Does::LocksTheScreen => "bloquear la pantalla",
        Does::ClosesTheWindow => "cerrar la ventana",
        Does::Hides => "ocultar la app",
        Does::HidesTheOthers => "ocultar las demás apps",
        Does::Minimizes => "minimizar la ventana",
        Does::OpensTheSettings => "abrir los ajustes de cada app",
        Does::FillsTheScreen => "usar la pantalla completa",
        Does::Copies => "copiar",
        Does::Pastes => "pegar",
        Does::Cuts => "cortar",
        Does::Undoes => "deshacer",
        Does::Redoes => "rehacer",
        Does::SelectsAll => "seleccionar todo",
        Does::Saves => "guardar",
        Does::Prints => "imprimir",
        Does::MakesANewOne => "crear algo nuevo",
        Does::Opens => "abrir un archivo",
        Does::Finds => "buscar",
        Does::OpensATab => "abrir una pestaña",
        Does::TakesAScreenshot => "capturar la pantalla",
        Does::Helps => "abrir la ayuda",
        Does::MissionControl => "abrir Mission Control",
        Does::AppExpose => "abrir App Exposé",
        Does::SwitchesTheSpace => "cambiar de espacio",
    }
}
