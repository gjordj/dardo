//! How much the models have read and written today, and about what that would
//! cost, in one line.

use dardo_app::{Sharing, View};
use dardo_language::{Texts, texts};
use dardo_protocol::brain::Tokens;

use crate::clock::Day;
use crate::own::Own;
use crate::page::{Row, line};

/// `None`: nothing yet, or it was yesterday that somebody counted.
pub fn used_today(view: &View, own: &Own) -> Option<Row> {
    let (tokens, at) = view.tokens?;
    if tokens.input + tokens.output == 0 || own.clock.day(at) != Day::Today {
        return None;
    }
    let texts = texts(view.shown_in);
    let says = &texts.menu_box;
    let [read, written, cached] = [tokens.input, tokens.output, tokens.cached].map(|count| short(count, texts));
    let from_the_cache = (tokens.cached > 0).then(|| says.tokens_cached(&cached));
    let (used, price) = match cost(&tokens, texts) {
        None => (says.tokens_used(&read, &written), None),
        Some(cost) => {
            let is_on_a_plan = view.sharing.as_ref().is_some_and(Sharing::is_on_their_plan);
            let price = match is_on_a_plan {
                true => says.tokens_price_on_a_plan,
                false => says.tokens_price,
            };
            let used = says.tokens_used_and_cost(&cost, &read, &written);
            (used, Some(price.to_owned()))
        }
    };
    let more: Vec<String> = from_the_cache.into_iter().chain(price).collect();
    Some(line(says.tokens).noted(used).hinted(more.join("\n")))
}

/// `None`: less than a cent, or nobody knows what some of it costs.
fn cost(tokens: &Tokens, texts: &Texts) -> Option<String> {
    let dollars = tokens.microdollars as f64 / 1e6;
    // What rounds up to ten dollars is said as those are.
    let digits = if dollars < 9.995 { 2 } else { 0 };
    let is_known = tokens.unpriced == 0 && dollars >= 0.01;
    let Texts { menu_box, writing, .. } = texts;
    is_known.then(|| menu_box.tokens_cost(&writing.number(dollars, digits)))
}

/// In two digits or three, whatever it is: 940, 4.1k, 12k, 1.2M.
fn short(count: u64, texts: &Texts) -> String {
    let (count, unit) = match count {
        0..1000 => return count.to_string(),
        // What rounds up to the next unit is said in it.
        1000..999_500 => (count as f64 / 1e3, "k"),
        _ => (count as f64 / 1e6, "M"),
    };
    let writing = &texts.writing;
    let number = writing.number(count, usize::from(count < 9.95));
    // ".0" or ",0" says nothing.
    let nothing = writing.number(0.0, 1);
    let number = number.trim_end_matches(nothing.trim_start_matches('0'));
    format!("{number}{unit}")
}

#[cfg(test)]
mod tests {
    use dardo_kernel::Config;
    use dardo_language::{ENGLISH, Written};

    use super::*;
    use crate::testing::samples::{NOW, own, ready};

    const USED: Tokens = Tokens {
        input: 1_234_000,
        cached: 1_100_000,
        output: 34_000,
        microdollars: 986_000,
        unpriced: 0,
    };

    /// What it says, and under the pointer.
    fn used(tokens: Tokens, at: f64, view: View) -> Option<(String, String)> {
        let view = View {
            tokens: Some((tokens, at)),
            ..view
        };
        let row = used_today(&view, &own())?;
        assert_eq!(row.words, "Tokens today");
        Some((row.note, row.tip))
    }

    #[test]
    fn it_says_what_went_in_and_out_and_what_that_would_cost() {
        let (note, tip) = used(USED, NOW, ready()).unwrap();
        assert_eq!(note, "1.2M in, 34k out, about $0.99");
        assert_eq!(
            tip,
            "1.1M of what it read came from the cache.\nAt API prices. Your plan covers it."
        );
        let spanish = View {
            shown_in: Written::of("es"),
            tokens: Some((USED, NOW)),
            ..ready()
        };
        let row = used_today(&spanish, &own()).unwrap();
        assert_eq!(row.note, "1,2M leídos, 34k escritos, unos 0,99 $");
        // Not every model tells what came from a cache, and not all have a price.
        let plain = Tokens {
            cached: 0,
            unpriced: 1,
            ..USED
        };
        let plain = used(plain, NOW, ready());
        assert_eq!(plain, Some(("1.2M in, 34k out".into(), String::new())));
    }

    #[test]
    fn who_has_a_key_pays_for_it() {
        let config = Config {
            provider: "anthropic:claude-haiku-5-5".into(),
            ..Config::default()
        };
        let view = View {
            sharing: Some(Sharing::of(&config, false)),
            ..ready()
        };
        let tokens = Tokens { cached: 0, ..USED };
        assert_eq!(used(tokens, NOW, view).unwrap().1, "At API prices.");
    }

    #[test]
    fn it_is_there_from_the_first_one_until_midnight() {
        assert!(used_today(&ready(), &own()).is_none(), "an older brain never says it");
        assert_eq!(used(Tokens::default(), NOW, ready()), None);
        // It is four minutes past three in the afternoon.
        let midnight = NOW - 15.0 * 3600.0 - 4.0 * 60.0;
        assert!(used(USED, midnight, ready()).is_some());
        assert_eq!(used(USED, midnight - 1.0, ready()), None);
    }

    #[test]
    fn money_has_cents_as_long_as_they_matter() {
        for (microdollars, says) in [
            (0, None),
            (9_999, None),
            (10_000, Some("$0.01")),
            (2_099_000, Some("$2.10")),
            (9_994_000, Some("$9.99")),
            (9_995_000, Some("$10")),
            (12_400_000, Some("$12")),
            (1_234_567_890, Some("$1235")),
        ] {
            let tokens = Tokens { microdollars, ..USED };
            assert_eq!(cost(&tokens, ENGLISH).as_deref(), says, "{microdollars}");
        }
    }

    #[test]
    fn numbers_are_short() {
        for (count, says) in [
            (0, "0"),
            (999, "999"),
            (1000, "1k"),
            (4140, "4.1k"),
            (9949, "9.9k"),
            (9950, "10k"),
            (12_345, "12k"),
            (999_499, "999k"),
            (999_500, "1M"),
            (1_234_000, "1.2M"),
            (20_000_000, "20M"),
            (123_456_789, "123M"),
        ] {
            assert_eq!(short(count, ENGLISH), says);
        }
        let spanish = Written::of("es").unwrap().texts();
        assert_eq!([1000, 4140].map(|count| short(count, spanish)), ["1k", "4,1k"]);
    }
}
