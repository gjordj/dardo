//! The signs of a printed text where a keyboard has none: quotes that open and
//! close, an apostrophe, and three dots that are one sign.

/// Code between backticks stays as it is, and so should all that is typed for
/// the user.
pub fn signs(text: &str) -> String {
    let mut set = String::with_capacity(text.len());
    let mut is_code = false;
    for (at, sign) in text.char_indices() {
        is_code ^= sign == '`';
        if is_code || !matches!(sign, '"' | '\'' | '.') {
            set.push(sign);
            continue;
        }
        let begins = set.chars().rev().find(is_seen).is_none_or(opens);
        let is_name = |next: char| next.is_alphabetic();
        set.push(match sign {
            '"' if begins => '“',
            '"' => '”',
            '\'' if begins && text[at + 1..].chars().find(is_seen).is_some_and(is_name) => '‘',
            '\'' => '’',
            dot => dot,
        });
        if let Some(before) = set.strip_suffix("...") {
            set.truncate(before.len());
            set.push('…');
        }
    }
    set
}

/// Without the quotes that it stands in, of any language.
pub(crate) fn bare(words: &str) -> &str {
    let is_quote = |sign: char| "“”„«»‹›‘’‚「」『』\"".contains(sign);
    words.trim_matches(|sign| is_quote(sign) || sign.is_whitespace())
}

/// The marks of bold and italic words are not.
fn is_seen(sign: &char) -> bool {
    !matches!(sign, '*' | '_')
}

/// Whether a quote after it opens.
fn opens(before: char) -> bool {
    before.is_whitespace() || "([{«“‘—–-/".contains(before)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_to_say_can_stand_without_its_quotes() {
        for (quoted, word) in [
            ("«sí, paga»", "sí, paga"),
            ("“yes, pay”", "yes, pay"),
            ("« oui »", "oui"),
            ("„ja“", "ja"),
            ("“hủy đi”", "hủy đi"),
            ("Esc", "Esc"),
            ("l’addition", "l’addition"),
        ] {
            assert_eq!(bare(quoted), word);
        }
    }

    #[test]
    fn a_text_gets_its_real_signs() {
        for (typed, set) in [
            ("It's \"done\".", "It’s “done”."),
            ("\"Save\" (\"as\")", "“Save” (“as”)"),
            ("Say 'yes' or \"no\"...", "Say ‘yes’ or “no”…"),
            ("the users' files of '25", "the users’ files of ’25"),
            ("Wait....", "Wait…."),
            ("9:30, 4 - 5 and --all", "9:30, 4 - 5 and --all"),
            ("«Sí», dijo", "«Sí», dijo"),
            ("Click **\"Save\"** or '*Send*'", "Click **“Save”** or ‘*Send*’"),
            ("", ""),
        ] {
            assert_eq!(signs(typed), set, "{typed}");
            assert_eq!(signs(set), set, "it is set already");
        }
    }

    #[test]
    fn code_is_left_alone() {
        let text = "Run `echo \"it's...\"`, then \"stop\"";
        assert_eq!(signs(text), "Run `echo \"it's...\"`, then “stop”");
    }
}
