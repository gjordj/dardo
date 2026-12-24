//! A file or a folder to open, by its path.

use dardo_lines::links::file_in;
use dardo_lines::paths::is_path;
use dardo_text::text::{is_space, strip};

use crate::words::quoted;

/// The path in what follows "open", when nothing else stands there. Where one
/// with spaces ends is clear only in quotation marks. Without them it is read as
/// a name.
pub fn path(said: &str) -> Option<String> {
    let said = strip(said.trim_end_matches([' ', '.', '!']));
    let quoted = quoted(said);
    if quoted.is_none() && said.contains(is_space) {
        return None;
    }
    let path = strip(quoted.unwrap_or(said));
    let path = file_in(path).unwrap_or_else(|| path.to_owned());
    is_path(&path).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_of_it_is_the_path() {
        for (said, is) in [
            ("~/notes/plan.pdf.", Some("~/notes/plan.pdf")),
            ("/notes/from-ana_2,v3(b).html", Some("/notes/from-ana_2,v3(b).html")),
            ("\"~/my notes/the plan.pdf\".", Some("~/my notes/the plan.pdf")),
            ("“/my notes”", Some("/my notes")),
            ("file:///my%20notes/a.html", Some("/my notes/a.html")),
            ("~/notes/plan.pdf and read it", None),
            ("~/my notes/plan.pdf", None),
            ("\"notes/plan.pdf\"", None),
            ("file://server/notes", None),
            ("Notes", None),
            ("", None),
        ] {
            assert_eq!(path(said).as_deref(), is, "{said}");
        }
    }
}
