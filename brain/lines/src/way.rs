//! The way to a command in the menus of an app: `File > Export as PDF…`.

const BETWEEN: &str = " > ";

/// The outer menu first, and the command last.
pub fn way(titles: &[String]) -> String {
    titles.join(BETWEEN)
}

/// The titles on it. A model may leave the spaces out.
pub fn titles(way: &str) -> Vec<&str> {
    let titles = way.split(BETWEEN.trim()).map(str::trim);
    titles.filter(|title| !title.is_empty()).collect()
}

/// It names a menu and what is in it, as people never write.
pub(crate) fn is_way(words: &str) -> bool {
    titles(words).len() > 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_is_read_as_it_was_written() {
        let titles_of = |way| titles(way).join("|");
        assert_eq!(
            way(&["File".into(), "Export".into(), "PDF…".into()]),
            "File > Export > PDF…"
        );
        for (way, titles) in [
            ("File > Export > PDF…", "File|Export|PDF…"),
            ("File>Save", "File|Save"),
            (" > Save >", "Save"),
            ("Save", "Save"),
            ("", ""),
        ] {
            assert_eq!(titles_of(way), titles, "{way}");
        }
        assert!(is_way("File > Save") && !is_way("the first of them"));
    }
}
