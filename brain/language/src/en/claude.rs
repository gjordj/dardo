use crate::claude::Texts;

pub const TEXTS: Texts = Texts {
    is_missing: "Claude Code is not here yet",
    is_signed_out: "Sign in to Claude Code",
    was_not_told: "Could not add Dardo to Claude Code",

    needs_it: "Dardo thinks with Claude Code, which is not on this Mac yet. It needs a paid Claude plan.",
    comes: "Claude Code comes from Anthropic. When it is here, your browser opens so that you can sign in.",
    did_not_come: |why| format!("Claude Code is not here yet. {why}"),
    needs_an_account: "Dardo thinks with Claude Code. Sign in with your Claude plan.",
    did_not_sign_in: |why| {
        format!("{why} Dardo thinks with Claude Code, which needs a paid Claude plan. Sign in again.")
    },
};
