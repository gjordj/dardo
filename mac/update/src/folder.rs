//! Where a newer version waits, and what one version leaves for the next: a
//! folder that only the user can read.

use std::fs::{self, DirBuilder};
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

use freefall_kernel::private;
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

use crate::version::Version;

/// With the app that takes the place of this one, and after that with the old
/// one. `start.rs` has all these names too.
const OTHER: &str = "other";
/// With the old one, from when the newer one starts until it has gone well for a
/// while.
const BEFORE: &str = "before";
const SKIPPED: &str = "skipped.json";

#[derive(Debug, Clone)]
pub struct Folder(PathBuf);

/// A version, and what is to be known of it.
#[derive(Serialize, Deserialize)]
struct Note {
    version: String,
    /// Why it is not tried again. Before it starts for the first time: why it
    /// would not be, if it never does.
    why: String,
}

impl Folder {
    pub fn new(path: PathBuf) -> Folder {
        Folder(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn make(&self) -> io::Result<()> {
        DirBuilder::new().recursive(true).mode(0o700).create(&self.0)
    }

    /// A folder in it for what is only on its way. It goes when nobody needs
    /// it any more.
    pub fn parts(&self) -> io::Result<TempDir> {
        tempfile::Builder::new().prefix("part-").tempdir_in(&self.0)
    }

    /// The folder with the version that waits, if one does.
    pub fn other(&self) -> PathBuf {
        self.0.join(OTHER)
    }

    /// What is in this folder waits from now on.
    pub fn wait(&self, ready: &Path) -> io::Result<()> {
        self.drop_other();
        fs::rename(ready, self.other())
    }

    pub fn drop_other(&self) {
        let _ = fs::remove_dir_all(self.other());
    }

    /// For the version that takes the place of this one. It is there until
    /// that one starts.
    pub fn leave(&self, version: Version) -> io::Result<PathBuf> {
        let name = left_for(version);
        self.write(&name, version, "it did not start, or ended at once")?;
        Ok(self.0.join(name))
    }

    /// Whether the version before this one left a note. Only one of those who ask
    /// gets it. Both stay until this one [has settled](Folder::settle).
    pub fn begin(&self, version: Version) -> bool {
        let at = |name: &str| self.0.join(name);
        let is_new = fs::rename(at(&left_for(version)), at(&begun(version))).is_ok();
        if is_new {
            self.drop_before();
            let _ = fs::rename(self.other(), at(BEFORE));
        }
        is_new
    }

    /// This version goes well, and nobody needs the one before it any more.
    pub fn settle(&self, version: Version) {
        let _ = fs::remove_file(self.0.join(begun(version)));
        self.drop_before();
    }

    fn drop_before(&self) {
        let _ = fs::remove_dir_all(self.0.join(BEFORE));
    }

    /// Nothing stays that never came to its end. `version`: the one that runs.
    pub fn tidy(&self, version: Version) {
        let begun = begun(version);
        let mut stays = vec![OTHER, SKIPPED];
        if self.0.join(&begun).exists() {
            stays.extend([&*begun, BEFORE]);
        }
        let there = fs::read_dir(&self.0).into_iter().flatten().flatten();
        for thing in there.filter(|thing| stays.iter().all(|name| thing.file_name() != *name)) {
            let path = thing.path();
            let _ = fs::remove_dir_all(&path).or_else(|_| fs::remove_file(&path));
        }
    }

    /// This version is not for this Mac, and is not fetched again.
    pub fn skip(&self, version: Version, why: &str) -> io::Result<()> {
        self.write(SKIPPED, version, why)
    }

    pub fn skips(&self, version: Version) -> bool {
        let note = fs::read(self.0.join(SKIPPED)).unwrap_or_default();
        let note = serde_json::from_slice::<Note>(&note);
        note.is_ok_and(|note| note.version == version.to_string())
    }

    fn write(&self, name: &str, version: Version, why: &str) -> io::Result<()> {
        let note = Note {
            version: version.to_string(),
            why: why.into(),
        };
        private::replace(&self.0.join(name), &serde_json::to_vec(&note)?)
    }
}

fn left_for(version: Version) -> String {
    format!("installed-{version}.json")
}

fn begun(version: Version) -> String {
    format!("begun-{version}.json")
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn version(text: &str) -> Version {
        Version::read(text).unwrap()
    }

    fn made() -> (TempDir, Folder) {
        let home = tempfile::tempdir().unwrap();
        let folder = Folder::new(home.path().join("app/updates"));
        folder.make().unwrap();
        (home, folder)
    }

    /// What there is in it.
    fn names(folder: &Path) -> Vec<String> {
        let there = fs::read_dir(folder).unwrap();
        let mut names: Vec<_> = there
            .map(|thing| thing.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn comes(folder: &Folder, name: &str) {
        let parts = folder.parts().unwrap();
        let ready = parts.path().join("ready");
        fs::create_dir_all(ready.join(name)).unwrap();
        folder.wait(&ready).unwrap();
    }

    #[test]
    fn only_the_user_can_look_into_it() {
        let (_home, folder) = made();
        let mode = fs::metadata(folder.path()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        drop(folder.parts().unwrap());
        assert_eq!(names(folder.path()), [""; 0], "what is on its way does not stay");
    }

    #[test]
    fn a_newer_one_takes_the_place_of_the_one_that_waits() {
        let (_home, folder) = made();
        comes(&folder, "one");
        comes(&folder, "two");
        assert_eq!(names(&folder.other()), ["two"]);
        folder.drop_other();
        assert!(!folder.other().exists());
    }

    #[test]
    fn a_version_that_did_not_fit_is_known() {
        let (_home, folder) = made();
        assert!(!folder.skips(version("1.2.3")));
        folder.skip(version("1.2.3"), "it needs macOS 99.0").unwrap();
        assert!(folder.skips(version("1.2.3")) && !folder.skips(version("1.2.4")));
        fs::write(folder.path().join(SKIPPED), "not a note").unwrap();
        assert!(!folder.skips(version("1.2.3")));
    }

    #[test]
    fn a_note_is_for_one_version_and_is_there_once() {
        let (_home, folder) = made();
        assert!(!folder.begin(version("1.2.3")));
        folder.leave(version("1.2.3")).unwrap();
        assert!(!folder.begin(version("1.2.2")), "it is for another");
        assert!(folder.begin(version("1.2.3")));
        assert!(!folder.begin(version("1.2.3")));
    }

    #[test]
    fn only_what_waits_and_what_is_known_stays() {
        let (_home, folder) = made();
        folder.skip(version("1.2.2"), "it did not start").unwrap();
        comes(&folder, "Tiny.app");
        folder.leave(version("1.2.3")).unwrap();
        let part = folder.parts().unwrap().keep();
        assert!(part.exists());
        folder.tidy(version("1.2.1"));
        assert_eq!(names(folder.path()), ["other", "skipped.json"]);
    }

    #[test]
    fn the_one_before_stays_until_this_one_has_settled() {
        let (_home, folder) = made();
        comes(&folder, "old");
        folder.leave(version("1.2.3")).unwrap();
        assert!(folder.begin(version("1.2.3")));
        // The next one is here already.
        comes(&folder, "newer");
        let there = ["before", "begun-1.2.3.json", "other"];
        folder.tidy(version("1.2.3"));
        assert_eq!(names(folder.path()), there);
        assert_eq!(names(&folder.path().join(BEFORE)), ["old"]);
        folder.settle(version("1.2.3"));
        assert_eq!(names(folder.path()), ["other"]);
        assert_eq!(names(&folder.other()), ["newer"]);
        // Or it takes the place of one that had not.
        fs::create_dir(folder.path().join(BEFORE)).unwrap();
        fs::write(folder.path().join(BEFORE).join("older"), "").unwrap();
        folder.leave(version("1.2.4")).unwrap();
        assert!(folder.begin(version("1.2.4")));
        assert_eq!(names(&folder.path().join(BEFORE)), ["newer"]);
        folder.tidy(version("1.2.2"));
        assert_eq!(names(folder.path()), [""; 0], "none of these is about that one");
    }
}
