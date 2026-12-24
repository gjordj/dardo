//! What the user asked for lately and what came of it, for as long as they want
//! that kept. It never leaves this computer.

use std::cell::RefCell;
use std::convert::Infallible;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use dardo_kernel::Job;

use crate::dated::Dated;
use crate::lately::each_hour;
use crate::{Entry, Lately, complain};

const DAYS: u32 = 14;

/// `record.jsonl`, with a line for each order, and beside it a folder with small
/// pictures of what was opened for them. While it is off, nothing is written
/// there.
pub struct Record {
    file: Lately,
    pictures: Dated,
    /// Drops what is too old. `None`: it is off.
    tidies: RefCell<Option<Job<Infallible>>>,
}

impl Record {
    /// It is off.
    pub fn in_folder(data_dir: &Path) -> Record {
        Record {
            file: Lately::new(data_dir.join("record.jsonl"), DAYS.into()),
            pictures: Dated::in_folder(data_dir.join("pictures"), ".jpg"),
            tidies: RefCell::default(),
        }
    }

    pub fn path(&self) -> &Path {
        self.file.path()
    }

    pub fn is_on(&self) -> bool {
        self.tidies.borrow().is_some()
    }

    /// The user wants it, or not any more: then what is there goes, too.
    pub fn keep(&self, on: bool) {
        let mut tidies = self.tidies.borrow_mut();
        if on {
            let (file, pictures) = (self.file.clone(), self.pictures.clone());
            let tidy = move || {
                let now = SystemTime::now();
                if let Err(e) = file.drop_the_old(&now.into()) {
                    complain(file.path(), &e);
                }
                if let Err(e) = pictures.of_the_last(DAYS, now) {
                    complain(pictures.folder(), &e);
                }
            };
            tidies.get_or_insert_with(|| Job::spawn(each_hour(tidy)));
            return;
        }
        *tidies = None;
        if let Err(e) = self.delete() {
            complain(self.path(), &e);
        }
    }

    /// It goes on after that, if it is on.
    pub fn delete(&self) -> io::Result<()> {
        self.file.delete().and(self.pictures.delete_all())
    }

    /// Keeps a picture, which is a JPEG. The answer is the path that its order is to
    /// have. `None`: it is off, or nobody can write there.
    pub fn picture(&self, jpeg: &[u8]) -> Option<String> {
        if !self.is_on() {
            return None;
        }
        let kept = self.pictures.add(SystemTime::now(), jpeg);
        let (_, name) = kept.inspect_err(|e| complain(self.pictures.folder(), e)).ok()?;
        self.pictures.folder().join(name).into_os_string().into_string().ok()
    }

    /// The one place that writes there. An order that cannot be written is
    /// lost, and the user has what they asked for all the same.
    pub fn add(&self, entry: Entry) {
        if self.is_on()
            && let Err(e) = self.file.add(&entry.tidied())
        {
            complain(self.path(), &e);
        }
    }

    /// The oldest one first.
    pub fn all(&self) -> io::Result<Vec<Entry>> {
        self.file.all()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::Duration;

    use tempfile::TempDir;
    use tokio::time::sleep;

    use super::*;
    use crate::{By, Did, End, Moment, Times};

    fn entry(at: Moment, said: &str) -> Entry {
        Entry {
            at,
            said: said.into(),
            by: By::Typed,
            who: None,
            app: None,
            did: vec![Did::ran("type \"hunter2\"", None, 700)],
            ended: End::Done,
            why: None,
            ms: Times::default(),
            talk_ms: None,
            changed: None,
        }
    }

    fn record() -> (TempDir, Record) {
        let home = tempfile::tempdir().unwrap();
        let record = Record::in_folder(&home.path().join("data"));
        (home, record)
    }

    fn said(record: &Record) -> Vec<String> {
        record.all().unwrap().into_iter().map(|entry| entry.said).collect()
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn nothing_is_written_while_it_is_off_and_what_is_there_goes_then() {
        let (_home, record) = record();
        record.add(entry(Moment::now(), "before"));
        assert!(!record.path().exists());
        record.keep(true);
        record.add(entry(Moment::now(), " one "));
        record.keep(true);
        record.add(entry(Moment::now(), "two"));
        assert_eq!(said(&record), ["one", "two"]);
        record.keep(false);
        assert!(!record.path().exists());
        record.add(entry(Moment::now(), "after"));
        assert!(!record.path().exists());
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn somebody_else_can_delete_it_while_it_is_on() {
        let (_home, record) = record();
        record.keep(true);
        record.add(entry(Moment::now(), "one"));
        Record::in_folder(record.path().parent().unwrap()).delete().unwrap();
        record.add(entry(Moment::now(), "two"));
        assert_eq!(said(&record), ["two"]);
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_order_goes_after_two_weeks() {
        let (_home, record) = record();
        record.keep(true);
        for at in ["2001-01-01T00:00:00.000+00:00".parse().unwrap(), Moment::now()] {
            record.add(entry(at, "it"));
        }
        assert_eq!(said(&record), ["it", "it"]);
        sleep(Duration::from_millis(1)).await;
        assert_eq!(said(&record), ["it"]);
    }

    /// Whoever turns it off, and whoever deletes it while it is on.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn its_pictures_come_and_go_with_it() {
        let (_home, record) = record();
        let folder = record.path().with_file_name("pictures");
        assert_eq!(record.picture(b"a mail"), None);
        assert!(!folder.exists());
        record.keep(true);
        let deletes: [fn(&Record); 2] = [
            |record| record.keep(false),
            |record| {
                Record::in_folder(record.path().parent().unwrap()).delete().unwrap();
            },
        ];
        for delete in deletes {
            record.keep(true);
            let paths = ["a mail", "a page"].map(|shown| record.picture(shown.as_bytes()).unwrap());
            for (path, shown) in paths.iter().zip(["a mail", "a page"]) {
                assert!(Path::new(path).starts_with(&folder) && path.ends_with(".jpg"), "{path}");
                assert_eq!(fs::read_to_string(path).unwrap(), shown);
            }
            delete(&record);
            assert!(!folder.exists());
        }
    }

    #[tokio::test(flavor = "local", start_paused = true)]
    async fn a_picture_goes_after_two_weeks() {
        let (_home, record) = record();
        record.keep(true);
        let young = record.picture(b"a mail").unwrap();
        let folder = record.path().with_file_name("pictures");
        let [old, theirs] = ["2001-01-01 00.00.00.000.jpg", "holidays.jpg"].map(|name| folder.join(name));
        for path in [&old, &theirs] {
            fs::write(path, "a beach").unwrap();
        }
        sleep(Duration::from_millis(1)).await;
        assert!(!old.exists() && Path::new(&young).exists());
        record.keep(false);
        assert!(!Path::new(&young).exists() && theirs.exists(), "only ours go");
    }

    /// The disk is full, or somebody else owns the folder.
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn an_order_that_cannot_be_written_stops_nobody() {
        let (_home, record) = record();
        record.keep(true);
        fs::create_dir_all(record.path()).unwrap();
        record.add(entry(Moment::now(), "one"));
        fs::remove_dir(record.path()).unwrap();
        let folder = record.path().with_file_name("pictures");
        fs::write(&folder, "a file in its place").unwrap();
        assert_eq!(record.picture(b"a mail"), None);
        record.add(entry(Moment::now(), "two"));
        assert_eq!(said(&record), ["two"]);
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "local", start_paused = true)]
    async fn only_the_user_can_read_it_and_no_password_is_in_it() {
        use std::os::unix::fs::PermissionsExt;
        let (_home, record) = record();
        record.keep(true);
        record.add(entry(Moment::now(), "log me in"));
        let picture = record.picture(b"a mail").unwrap();
        for path in [record.path(), Path::new(&picture)] {
            let mode = fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let text = fs::read_to_string(record.path()).unwrap();
        assert!(text.contains("type (7 letters)") && !text.contains("hunter2"), "{text}");
    }
}
