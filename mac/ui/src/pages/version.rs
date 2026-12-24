//! Which version it is, and whether there is a newer one: small, under the list of the
//! pages.

use dardo_app::{REPOSITORY, Update, View};
use dardo_language::texts;

use crate::own::Todo;
use crate::page::{Page, label};

/// A newer one that does not come by itself is there to be fetched. Otherwise a press
/// leads to where all of them come from.
pub fn foot(view: &View) -> Page {
    let texts = &texts(view.shown_in).window;
    let version = &*view.version;
    let says = match &view.update {
        // Nobody has looked yet.
        None => version.to_owned(),
        Some(Update::UpToDate) => (texts.up_to_date)(version),
        Some(Update::Coming(release)) => (texts.updating)(&release.version.to_string()),
        Some(Update::Out(release)) => (texts.is_out)(&release.version.to_string()),
        Some(Update::NoAnswer) => (texts.not_checked)(version),
    };
    let (page, tip) = match &view.update {
        Some(Update::Out(release)) => (release.page.to_string(), ""),
        _ => (REPOSITORY.to_owned(), texts.home),
    };
    let foot = label(says).loose().hinted(tip);
    Page::from([foot.opens(move |own| own.todo.push(Todo::Browse(page.clone())))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::Own;
    use crate::testing::samples::{ready, release, with_news};

    /// What it says, and where a press leads.
    fn read(view: &View) -> (String, String) {
        let (foot, mut own) = (foot(view), Own::default());
        let says = foot.words()[0].to_owned();
        foot.open(&says, &mut own);
        let [Todo::Browse(page)] = &own.todo[..] else {
            panic!("it leads to a page");
        };
        (says, page.clone())
    }

    #[test]
    fn it_is_the_last_one_until_there_is_a_newer_one() {
        assert_eq!(read(&ready()), ("1.2.3".into(), REPOSITORY.into()));
        for (update, says) in [
            (Update::UpToDate, "1.2.3, up to date"),
            (Update::Coming(release()), "Updating to 9.0.1"),
            (Update::NoAnswer, "1.2.3, could not check"),
        ] {
            assert_eq!(read(&with_news(update)), (says.into(), REPOSITORY.into()));
        }
    }

    #[test]
    fn one_that_does_not_come_by_itself_is_a_press_away() {
        let (says, page) = read(&with_news(Update::Out(release())));
        assert_eq!((&*says, page), ("9.0.1 is out, get it", release().page.to_string()));
    }
}
