use super::number;
use crate::menu_box::Texts;

pub const TEXTS: Texts = Texts {
    starting: "Arrancando",
    loading: |percent| format!("Cargando, {} %", number(percent, 0)),
    needs_you: "Te necesita",
    offline: "Sin internet",
    muted: "En silencio",
    unheard: "No te oye",
    listening: "Escuchando",
    thinking: "Pensando",
    working: "Trabajando",
    waits_for_you: "Esperándote",
    paused: "En pausa",

    live: "Escuchar",
    press_the_keys: "Pulsa las teclas",
    try_again: "Reintentar",
    read: "Leer",
    say_something: "Di «abre Notas»",
    works_behind: "Trabajar detrás de mis ventanas",
    records: "Grabando tu voz",
    settings: "Ajustes",
    open_the_settings: "Abrir los ajustes",
    quit: "Salir",
};
