use crate::claude::Texts;

pub const TEXTS: Texts = Texts {
    is_missing: "Falta Claude Code",
    is_signed_out: "Inicia sesión en Claude Code",
    was_not_told: "No he podido añadirme a Claude Code",

    needs_it: "Dardo piensa con Claude Code, que aún no está en este Mac. Necesita un plan de pago de Claude.",
    comes: "Claude Code viene de Anthropic. Cuando esté aquí, se abrirá tu navegador para que inicies sesión.",
    did_not_come: |why| format!("Claude Code aún no está aquí. {why}"),
    needs_an_account: "Dardo piensa con Claude Code. Inicia sesión con tu plan de Claude.",
    did_not_sign_in: |why| {
        format!("{why} Dardo piensa con Claude Code, que necesita un plan de pago de Claude. Vuelve a iniciar sesión.")
    },
};
