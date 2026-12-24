//! A folder with files that have a moment for a name, such as
//! `2026-12-23 00.41.07.123.wav`, so that the old ones can go. What the user has
//! put beside them stays.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use dardo_kernel::private;

use crate::Moment;

const A_DAY: Duration = Duration::from_secs(24 * 3600);
/// The moment in a name, with any digit for each 0. No colon: Finder shows it as
/// a slash.
const NAME: &str = "0000-00-00 00.00.00.000";
/// Of a file that is not whole yet.
const PART: &str = ".tmp";

#[derive(Debug, Clone)]
pub struct Dated {
    folder: PathBuf,
    /// As `.wav`.
    ending: &'static str,
}

impl Dated {
    pub fn in_folder(folder: PathBuf, ending: &'static str) -> Dated {
        Dated { folder, ending }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Of something that `began` then. The answer is that moment, and its name.
    /// Two never have the same one, unless somebody sets the clock.
    pub fn add(&self, mut began: SystemTime, bytes: &[u8]) -> io::Result<(Moment, String)> {
        loop {
            let at = Moment::from(began);
            let name = self.name(&at);
            let path = self.folder.join(&name);
            if !path.exists() {
                private::replace(&path, bytes)?;
                return Ok((at, name));
            }
            began += Duration::from_millis(1);
        }
    }

    /// Those of the last `days`: how big each is, by name, which is by age. The
    /// older ones go.
    pub fn of_the_last(&self, days: u32, now: SystemTime) -> io::Result<BTreeMap<String, u64>> {
        let oldest = self.name(&now.checked_sub(days * A_DAY).unwrap_or(UNIX_EPOCH).into());
        let mut files = self.files()?;
        // Nobody writes one now: a program ended before it was whole.
        let goes = |name: &str| name.ends_with(PART) || *name < *oldest;
        for name in files.keys().filter(|name| goes(name)) {
            self.delete(name)?;
        }
        files.retain(|name, _| !goes(name));
        Ok(files)
    }

    pub fn delete(&self, name: &str) -> io::Result<()> {
        private::delete(&self.folder.join(name))
    }

    pub fn delete_all(&self) -> io::Result<()> {
        for name in self.files()?.keys() {
            self.delete(name)?;
        }
        // It may not be empty.
        let _ = fs::remove_dir(&self.folder);
        Ok(())
    }

    /// Also those that are not whole.
    fn files(&self) -> io::Result<BTreeMap<String, u64>> {
        let files = match fs::read_dir(&self.folder) {
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            files => files?,
        };
        let files = files.flatten().filter_map(|file| {
            let name = file.file_name().into_string().ok().filter(|name| self.is_ours(name))?;
            Some((name, file.metadata().ok()?.len()))
        });
        Ok(files.collect())
    }

    fn name(&self, at: &Moment) -> String {
        let at = at.to_string().replace('T', " ").replace(':', ".");
        format!("{}{}", &at[..NAME.len()], self.ending)
    }

    /// One of them, or a part of one.
    fn is_ours(&self, file: &str) -> bool {
        let is_like = |(is, like): (u8, u8)| match like {
            b'0' => is.is_ascii_digit(),
            _ => is == like,
        };
        let long = NAME.len() + self.ending.len();
        let name = NAME.bytes().chain(self.ending.bytes());
        let is_named = file.len() >= long && file.bytes().zip(name).all(is_like);
        is_named && (file.len() == long || file.ends_with(PART))
    }
}
