use crate::orders::{Did, Ended, Texts, Why};

pub const TEXTS: Texts = Texts {
    not_understood: "No se entendió",
    without_words: "Sin palabras",
    who_said: |who, said| format!("{who}: {said}"),
    hidden: |letters| match letters {
        "1" => "1 letra oculta".into(),
        _ => format!("{letters} letras ocultas"),
    },

    ended: Ended {
        done: "Hecho",
        answered_you: "Te respondió",
        answered: "Respondió",
        asked_you: "Te preguntó algo",
        asked: "Preguntó algo",
        for_somebody_else: "Era para otra persona",
        went_on: "Seguiste antes de que acabara",
        failed: "No funcionó",
        by_esc: "Lo paraste con Esc",
        by_voice: "Lo paraste con la voz",
        by_hand: "Lo paraste",
        stopped: "Se paró",
    },

    did: Did {
        clicked: |it| to_it("Hizo clic", " en", it),
        double_clicked: |it| to_it("Hizo doble clic", " en", it),
        went_to: |it| to_it("Fue a", "", it.or(Some("algo"))),
        typed: |text, into| into_it("Escribió", text, into),

        pressed: "Pulsó",
        held: "Mantuvo pulsado",
        let_go: "Soltó",
        there: |it| format!("en {it}"),

        pressed_hidden: |keys, into| into_it("Pulsó", keys, into),
        held_it: |it| format!("Mantuvo pulsado {it}"),
        let_go_of_it: |it| format!("Soltó {it}"),
        everything: "todo",
        mouse_button: "el botón del ratón",

        last_tab: "Fue a la última pestaña del terminal",
        numbered_tab: |number| format!("Fue a la pestaña {number} del terminal"),
        chose: |command| format!("Eligió {command}"),
        looked_at: |page| format!("Miró {page}"),
        opened: |it| format!("Abrió {it}"),
        cancelled: "Canceló lo que preguntaba una app",
        dragged: "Arrastró algo",
        moved: "Movió el puntero",
        scrolled: "Se desplazó por la página",
        copied: "Copió una imagen",
        waited: "Esperó",
        looked_closer: "Miró más de cerca",
        gave_time: "Te dio tiempo para mirar",
        stopped: "Paró lo que estaba haciendo",
        looked_at_your_list: "Miró tu lista",
        made_a_list: |of| format!("Hizo una lista de {of}"),
        crossed_off: "Tachó algo de la lista",
        skipped_one: "Se saltó algo de la lista",
        one_did_not_work: "No pudo con algo de la lista",
        told_you: |what| format!("Te dijo algo: {what}"),
        said_done: |what| format!("Dijo que ya estaba: {what}"),
        noted: |what| format!("Tomó nota: {what}"),
        put_on_your_list: |what| format!("Lo apuntó en tu lista: {what}"),
        took_off_your_list: |what| format!("Lo quitó de tu lista: {what}"),
        remembered: |what| format!("Lo recordará: {what}"),
        forgot_it: |what| format!("Lo olvidó: {what}"),
        began_a_task: |what| format!("Empezó una tarea en segundo plano: {what}"),
        learned: |word| format!("Aprendió una palabra: {word}"),
        forgot: |word| format!("Olvidó una palabra: {word}"),
        changed_your_shortcuts: "Cambió tus atajos",
        answered: "Respondió",

        pointed_at: |it| to_it("Señaló", "", it.or(Some("algo"))),
        highlighted: |it| to_it("Resaltó", "", it.or(Some("algo"))),
        circled: |it| to_it("Rodeó", "", it.or(Some("algo"))),
        wrote: "Escribió algo en la pantalla",
        drew: "Dibujó algo en la pantalla",
        erased: "Borró un dibujo",
        cleared: "Borró los dibujos",
        reported: "Escribió un aviso en GitHub, para que lo envíes tú",

        no_command: |line| format!("Escribió algo que no es una orden: {line}"),
    },

    why: Why {
        you_said_no: "dijiste que no",
        you_stopped_it: "lo paraste tú",
        you_did_not_answer: "te preguntó, y no respondiste",
        you_said_something_else: "te preguntó, y dijiste otra cosa",
        may_not: |why| format!("no puede hacer eso: {why}"),
    },
};

/// `before`: what stands before the thing, where there is one.
fn to_it(did: &str, before: &str, it: Option<&str>) -> String {
    it.map_or_else(|| did.to_owned(), |it| format!("{did}{before} {it}"))
}

fn into_it(did: &str, what: &str, it: Option<&str>) -> String {
    it.map_or_else(|| format!("{did} {what}"), |it| format!("{did} {what} en {it}"))
}
