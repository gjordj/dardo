use crate::notices::Texts;
use crate::told::{Failed, Told};

pub const TEXTS: Texts = Texts {
    screen: Told {
        short: "Activa Grabación de pantalla para Dardo",
        full: "Dardo no puede ver la pantalla. En Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla \
               y del audio del sistema, activa Dardo (no tu terminal), y luego cierra Dardo y ábrelo de nuevo. ¿Ya \
               está activado? Quítalo de ahí con - y añade esta copia con +.",
    },
    accessibility: Told {
        short: "Activa Accesibilidad para Dardo",
        full: "Dardo no puede leer ni usar otras apps, así que no envía la pantalla, ni hace clic, ni escribe nada. En \
               Ajustes del Sistema > Privacidad y seguridad > Accesibilidad (desde macOS 27.3: System & App Protection \
               Override), activa Dardo (no tu terminal). ¿Ya está activado? Quítalo de ahí con - y añade esta copia \
               con +.",
    },
    microphone: Told {
        short: "Activa el micrófono para Dardo",
        full: "Dardo no puede oírte. En Ajustes del Sistema > Privacidad y seguridad > Micrófono, activa Dardo.",
    },
    some_apps_only: Told {
        short: "Dardo solo puede usar las apps elegidas",
        full: "macOS solo deja que Dardo use las apps que elegiste, y lo que escribe puede perderse. Dale todo el Mac \
               en Ajustes del Sistema > Privacidad y seguridad > System & App Protection Override, o activa «Trabajar \
               detrás de mis ventanas» en el menú para que trabaje en una de esas apps.",
    },
    cannot_be_stopped: "Dardo no podría parar cuando se lo pidas",
    settings_file: "Tu archivo de ajustes tiene un error",
    model: "El modelo no arranca",
    not_ready: |who| format!("{who} no está listo"),
    sees_nothing: "Dardo no puede ver la pantalla",
    stopped: "Dardo se ha parado",
    stopped_because: |why| match why {
        Some(why) => format!("Dardo se ha parado. {why} Vuelve a arrancar solo."),
        None => "Dardo se ha parado. Vuelve a arrancar solo.".into(),
    },

    lid: Told {
        short: "No te oigo: la tapa está cerrada",
        full: "Con la tapa cerrada, este Mac apaga su propio micrófono. Conecta unos auriculares, elige otro micrófono \
               en Ajustes o abre la tapa.",
    },
    no_microphone: Told {
        short: "Este Mac no tiene micrófono: conecta uno",
        full: "Este Mac no tiene micrófono. Conecta uno, o unos auriculares que lo tengan.",
    },
    no_sound: "No llega sonido del micrófono",
    microphone_stopped: Failed {
        short: "El micrófono se ha parado",
        full: |why| format!("El micrófono se ha parado: {why}."),
    },
    waits_for_microphone: Failed {
        short: "Espero a que vuelva el micrófono",
        full: |why| format!("El micrófono se ha parado: {why}. Te vuelvo a oír en cuanto vuelva."),
    },
    waits_for_speech_model: Told {
        short: "Aún no te oigo: falta el modelo de voz",
        full: "El modelo de voz está en camino. Con él, este Mac pone por escrito lo que dices.",
    },
    speech_model_failed: |why| format!("El modelo de voz no ha llegado: {why}. Lo vuelvo a intentar yo solo."),
    live_stopped: "He dejado de oírte",
    nobody_runs_live: Told {
        short: "Ningún modelo te escucha",
        full: "Pon uno como live_provider en ~/.config/dardo/config.toml, o mantén pulsadas las teclas de hablar \
               mientras hablas.",
    },
    keeps_voice: "Tu voz se queda aquí, así que no te oigo",
    keeps_voice_because: |live, writes_down| {
        format!(
            "Para escucharte siempre, {live} oiría tu voz, y elegiste {writes_down} para que se quede en este Mac. Pon \
             otro live_provider u otro stt en ~/.config/dardo/config.toml."
        )
    },
    on_a_call: |who| format!("{who} está usando el micrófono"),
    hears_after_the_call: |who| format!("{who} está usando el micrófono. Te vuelvo a oír en cuanto acabe."),

    listening: "Te escucho",
    muted: "En silencio. Actívame en el menú de Dardo.",
    muted_with_keys: ["En silencio. Pulsa ", " para que te oiga."],

    paid: "Pagado",
    nothing_goes_out: "Cancelado",
    not_paid: |why| format!("No se ha pagado. {why}"),
    paid_or_not: "No sé si se ha pagado.",

    first_see: "Primero mira qué se envía",
    still_starting: "Aún estoy arrancando",

    settings_not_saved: Failed {
        short: "No he podido guardar tus ajustes",
        full: |why| format!("Dardo no ha podido guardar tus ajustes: {why}."),
    },
    memory_not_saved: Failed {
        short: "No he podido guardar lo que recuerdo",
        full: |why| format!("Dardo no ha podido guardar lo que recuerda: {why}."),
    },
    voice_not_saved: Failed {
        short: "No he podido grabar lo que dices",
        full: |why| format!("Dardo no ha podido grabar lo que dices: {why}."),
    },
    record_not_deleted: Failed {
        short: "No he podido borrar el historial",
        full: |why| format!("Dardo no ha podido borrar el historial: {why}."),
    },
    voice_not_deleted: Failed {
        short: "No he podido borrar las grabaciones",
        full: |why| format!("Dardo no ha podido borrar las grabaciones: {why}."),
    },
    not_all_deleted: "No he podido borrarlo todo",
    notes_not_deleted: |why| format!("Dardo no ha podido borrar sus notas: {why}."),
    diary_not_deleted: |why| format!("Dardo no ha podido borrar su diario: {why}."),
    tasks_not_deleted: |why| format!("Dardo no ha podido borrar la lista de tareas antigua: {why}."),

    report_it: "Reporta esto",

    updated: |version| format!("🎉 Actualizado a la {version}"),
    updated_and_muted: |version| format!("🎉 Actualizado a la {version}. Sigo en silencio: pulsa "),
    to_unmute: " para que te oiga",
    cannot_update: "Dardo no puede actualizarse aquí",
    move_it: |version| {
        format!(
            "Ha salido la versión {version}, y Dardo no puede actualizarse donde está. Ciérralo, llévalo a \
             Aplicaciones y ábrelo ahí."
        )
    },
    move_it_home: |version| {
        format!(
            "Ha salido la versión {version}, y Dardo no puede actualizarse donde está. Ciérralo, cópialo a una carpeta \
             «Applications» en tu carpeta de inicio y ábrelo ahí."
        )
    },
};
