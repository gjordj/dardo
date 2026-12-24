use crate::unseen::Texts;

pub const TEXTS: Texts = Texts {
    none_came: "macOS deja que Dardo vea tu pantalla, pero no ha llegado ninguna imagen.",
    cannot_be_read: "macOS manda imágenes de tu pantalla que Dardo no puede leer.",
    still_works: "Lo que no necesita verla funciona igual, como abrir una app.",

    asked: "He pedido una imagen",
    asked_for: |picture, screen| format!("He pedido una imagen de {picture} de una pantalla de {screen}"),
    none_in: |asked, seconds| format!("{asked}: no ha llegado ninguna en {seconds} segundos"),
    came_unreadable: |asked| format!("{asked}: la que ha llegado no se puede leer"),
    asked_again: "macOS no ha podido grabar la pantalla, y se lo he vuelto a pedir",

    sees_now: "Ya veo tu pantalla.",

    needs_accessibility: "Permite Accesibilidad para compartir la pantalla",
    something_asks: "Algo pide una contraseña, así que Dardo no mira la pantalla. Ciérralo para seguir, o di \
                     «escape».",
    in_a_password_field: "Pantalla en pausa: estás en un campo de contraseña",
    page_unknown: "Dardo no puede ver si esta página pide una contraseña. Haz clic en la página para seguir.",
    page_too_large: "Esta página es demasiado grande para ver si pide una contraseña. Haz clic en un campo para seguir.",
    page_hidden: "Dardo no ve el contenido de esta página, así que no sabe si pide una contraseña.",
    cannot_follow: "Dardo no ha podido seguir a la app a otro sitio y lo intenta otra vez. Si no lo consigue, cierra \
                    Dardo y ábrelo de nuevo.",
};
