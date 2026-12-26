//! What is filled in: `{version}` in "Updated to {version}".

/// A gap begins so whose place has something drawn, such as keys in "{drawn_keys}". The text is
/// in two parts around that.
const DRAWN: &str = "drawn_";
/// The number that says which form the text has.
pub(crate) const COUNT: &str = "count";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part<'a> {
    Words(&'a str),
    Gap(&'a str),
}

pub(crate) fn is_drawn(gap: &str) -> bool {
    gap.starts_with(DRAWN)
}

/// The words of a text and its gaps, one after another.
pub(crate) fn parts(text: &str) -> Result<Vec<Part<'_>>, String> {
    let mut parts = vec![];
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        let (words, from) = rest.split_at(at);
        let gap = from.strip_prefix('{').and_then(|from| from.split_once('}'));
        let (name, after) = gap.ok_or("a { or a } is alone")?;
        if name.is_empty() || !name.chars().all(|letter| letter.is_ascii_lowercase() || letter == '_') {
            return Err(format!("{{{name}}} is no name of a gap"));
        }
        parts.extend((!words.is_empty()).then_some(Part::Words(words)));
        parts.push(Part::Gap(name));
        rest = after;
    }
    parts.extend((!rest.is_empty()).then_some(Part::Words(rest)));
    Ok(parts)
}

/// The names of its gaps. The number comes first and the others by their letters: who
/// writes the text in another order changes nothing for the program.
pub(crate) fn names(text: &str) -> Vec<&str> {
    let parts = parts(text).unwrap_or_default();
    let names = parts.into_iter().filter_map(|part| match part {
        Part::Gap(name) => Some(name),
        Part::Words(_) => None,
    });
    let mut names: Vec<_> = names.collect();
    names.sort_by_key(|name| (*name != COUNT, *name));
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_has_its_words_and_its_gaps() {
        assert_eq!(parts("Quit"), Ok(vec![Part::Words("Quit")]));
        assert_eq!(
            parts("{day} {time}, in {app}"),
            Ok(vec![
                Part::Gap("day"),
                Part::Words(" "),
                Part::Gap("time"),
                Part::Words(", in "),
                Part::Gap("app"),
            ])
        );
        for text in ["{day", "day}", "{the day}", "{}", "{{day}}"] {
            assert!(parts(text).is_err(), "{text}");
        }
    }

    #[test]
    fn the_order_of_the_text_does_not_count() {
        assert_eq!(names("{text} in {into}, {count} times"), ["count", "into", "text"]);
        assert_eq!(names("{into}: {text}, {count}, {text}"), ["count", "into", "text"]);
    }
}
