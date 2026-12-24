//! What would run something once it is open. None of that opens by its path: an
//! app has its name, and the rest a double click in its folder, which is judged
//! as every click is.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use dardo_protocol::NotDone;
use objc2_foundation::{NSNumber, NSURL, NSURLIsAliasFileKey};

use crate::order::Refusal;

/// Programs and scripts, disks, what installs something or changes how the Mac
/// is set up, and what only leads to something else.
#[rustfmt::skip]
const ENDINGS: [&str; 62] = [
    "action", "app", "command", "ipa", "jar", "jnlp", "shortcut", "terminal", "tool", "wflow", "workflow",
    "bat", "cmd", "com", "exe", "lnk", "msi", "ps1", "vbs",
    "applescript", "bash", "csh", "fish", "js", "ksh", "lua", "mjs", "php", "pl", "py", "pyc", "pyw", "rb", "scpt",
    "scptd", "sh", "tcl", "tcsh", "zsh",
    "cdr", "dmg", "img", "iso", "smi", "sparsebundle", "sparseimage", "toast",
    "configprofile", "mobileconfig", "mpkg", "pkg", "prefpane", "provisionprofile", "saver",
    "afploc", "fileloc", "ftploc", "inetloc", "smbloc", "url", "vncloc", "webloc",
];

/// `path`: of a file, or of a folder that looks like one. No link leads there.
pub fn runs(path: &Path) -> bool {
    let ending = path.extension().map(|ending| ending.to_string_lossy().to_lowercase());
    match ending.as_deref() {
        Some(ending) if ENDINGS.contains(&ending) => return true,
        Some(_) => {}
        // Only then the Mac goes by this mark: on a camera's card every file has it.
        None if is_marked(path) => return true,
        None => {}
    }
    // Apps and parts of apps have it, and documents do not.
    path.join("Contents").is_dir() || is_alias(path)
}

/// As the model hears it.
pub fn refused() -> Refusal {
    let why = "it can run something, so it never opens by its path: open an app by its name, and for anything else go to \
               its folder";
    Refusal::saying(NotDone::OpenFailed, why)
}

/// As one that can be run.
fn is_marked(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}

/// One of the Finder. Nobody sees where it leads.
fn is_alias(path: &Path) -> bool {
    let Some(file) = NSURL::from_file_path(path) else {
        return false;
    };
    let mut told = None;
    // SAFETY: what the Mac tells for this key is a number.
    let is_told = unsafe { file.getResourceValue_forKey_error(&mut told, NSURLIsAliasFileKey) };
    let told = is_told.ok().and(told).and_then(|told| told.downcast::<NSNumber>().ok());
    told.is_some_and(|is_alias| is_alias.as_bool())
}

#[cfg(test)]
mod tests {
    use std::fs::Permissions;
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn a_document_runs_nothing_and_a_program_does() {
        let folder = tempfile::tempdir().unwrap();
        for (name, mode, can_run) in [
            ("plan.pdf", 0o644, false),
            ("a-page.html", 0o644, false),
            ("sums.v2", 0o644, false),
            ("readme", 0o644, false),
            ("readme", 0o744, true),
            // As it comes from a camera's card.
            ("photo.JPG", 0o777, false),
            ("backup.sh", 0o644, true),
            ("Backup.COMMAND", 0o644, true),
            ("sums.py", 0o644, true),
            ("disk.dmg", 0o644, true),
            ("setup.pkg", 0o644, true),
            ("page.webloc", 0o644, true),
        ] {
            let file = folder.path().join(name);
            fs::write(&file, "").unwrap();
            fs::set_permissions(&file, Permissions::from_mode(mode)).unwrap();
            assert_eq!(runs(&file), can_run, "{name} {mode:o}");
        }
    }

    #[test]
    fn what_has_the_inside_of_an_app_runs_whatever_it_is_called() {
        let folder = tempfile::tempdir().unwrap();
        for (inside, can_run) in [("slides.rtfd/pictures", false), ("Reader.plugin/Contents", true)] {
            let inside = folder.path().join(inside);
            fs::create_dir_all(&inside).unwrap();
            assert_eq!(runs(inside.parent().unwrap()), can_run, "{inside:?}");
        }
    }

    /// The Mac calls every link so.
    #[test]
    fn what_leads_to_something_else_is_an_alias() {
        let folder = tempfile::tempdir().unwrap();
        let (file, link) = (folder.path().join("plan.pdf"), folder.path().join("link.pdf"));
        fs::write(&file, "").unwrap();
        symlink(&file, &link).unwrap();
        assert!(is_alias(&link) && !is_alias(&file) && !is_alias(&folder.path().join("missing.pdf")));
    }
}
