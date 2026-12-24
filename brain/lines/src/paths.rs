//! A file or a folder by its path.

use dardo_text::text::strip;

/// It begins at the top of the disk or in the folder of the user. Of
/// "notes/plan.pdf" nobody knows where it begins: that is a name.
pub fn is_path(name: &str) -> bool {
    let name = strip(name);
    name == "~" || name.starts_with('/') || name.starts_with("~/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_says_where_it_begins() {
        for path in ["/", "/notes/plan.pdf", " ~/my notes/plan.pdf", "~", "~/"] {
            assert!(is_path(path), "{path}");
        }
        for name in [
            "",
            "Notes",
            "notes/plan.pdf",
            "~ada/plan.pdf",
            "~tilde",
            "https://example.org/a",
        ] {
            assert!(!is_path(name), "{name}");
        }
    }
}
