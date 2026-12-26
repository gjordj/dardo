//! That it heard them and does nothing: the model took what they said for talk with somebody
//! else. When it was not, they see why at once, which is mostly a word that was heard wrong.

use std::time::Duration;

use dardo_protocol::brain::{By, End, Order};
use dardo_text::text::split;
use tokio::time::Instant;

use super::App;
use crate::show::now;
use crate::words;

/// With an open microphone most of what is shorter is noise.
const WORDS: usize = 4;
/// So many letters are about one word where nobody writes spaces.
const LETTERS: usize = 2;

/// So long nothing of that kind was said before they see it again. Whoever talks with somebody
/// in the room makes shorter pauses, and reads it once however long they talk. And whoever asks
/// for the same once more has just read it.
const APART: Duration = Duration::from_secs(5 * 60);

impl App {
    /// It stands under their own words, in the voice of those: it goes with them, and nobody
    /// hears it.
    pub(super) fn leaves(&mut self, order: &Order) {
        let is_theirs = order.by == By::Voice && order.who.is_none();
        if order.ended != End::Silent || !is_theirs || !is_a_sentence(&order.said) {
            return;
        }
        if self.left.is_none_or(|left| left.elapsed() >= APART) {
            let stage = &self.show.stage;
            // What they say by now has that place, or what they still read or have to answer.
            if self.is_unheard || stage.waits() || stage.is_read(now()) {
                return;
            }
            let reads = self.view.shown_in;
            let (said, ended) = (words::asked(order, reads), words::ended(order, reads));
            self.show.stage.leaves(&said, ended, now());
        }
        self.left = Some(Instant::now());
    }
}

fn is_a_sentence(said: &str) -> bool {
    let is_unspaced = |letter: &char| matches!(letter, '\u{3041}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}');
    let words = split(said)
        .into_iter()
        .filter(|word| word.contains(char::is_alphanumeric));
    words.count() >= WORDS || said.chars().filter(is_unspaced).count() >= WORDS * LETTERS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_has_four_words_also_where_nobody_writes_spaces() {
        for (said, is_one) in [
            ("open the invoice now", true),
            ("open the invoice", false),
            ("Well - yes , no …", false),
            ("", false),
            // It was a secret, and nobody sees even that.
            ("(53 letters)", false),
            ("明日の請求書を開いて", true),
            ("はい、そう", false),
            ("打开明天的发票文件", true),
            ("好的", false),
        ] {
            assert_eq!(is_a_sentence(said), is_one, "{said}");
        }
    }
}
