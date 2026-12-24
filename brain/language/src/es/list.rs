use crate::list::Texts;

pub const TEXTS: Texts = Texts {
    title: "Mi lista",
    more: |count| format!("{count} más"),
    step: |at, all| format!("{at} de {all}"),
    empty: "No tienes nada en tu lista",

    open: "Ver la lista",
    hide: "Ocultarla hasta que algo cambie",
    close: "Cerrar la lista",

    in_corner: "Mostrar mi lista en la esquina",
};
