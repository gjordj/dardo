use super::number;
use crate::welcome::Texts;

pub const TEXTS: Texts = Texts {
    open: "Di «abre Notas»",
    write: "Di «escribe una lista de la compra»",
    mute_with_control: "Silénciame con Control dos veces, y otras dos para volver",
    mute: |keys| format!("Silénciame con {keys}, y otra vez para volver"),
    report: "Si algo falla, di «reporta esto»",

    loads: |percent| format!("Me preparo para oírte, {} %", number(percent, 0)),
    not_yet: "Apagada: aún no te oigo",
    click_here: "Activa Dardo",

    home: "Vivo aquí arriba.",
    home_with_keys: ["Vivo aquí arriba. ", " me silencia."],
    no_home: "Mi icono no se ve en la barra de menús.",
    no_home_with_keys: ["Mi icono no se ve en la barra de menús. ", " abre mi menú."],
};
