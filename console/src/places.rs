//! What the user calls by a name: a link, a folder, an app or a page of the
//! settings. Only what is there and has that name, never the nearest one, by
//! the rules of the app for the Mac. An app wins: "Music" is both, and "Music
//! folder" says which.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use dardo_lines::called::{self, Fit, fit};
use dardo_lines::folders::folder_of;
use dardo_lines::links::{is_link, link_error};
use dardo_lines::quote;
use dardo_lines::settings::page_of;
use dardo_protocol::NotDone;
use dardo_text::text::lower;
use dardo_text::unicode::without_marks;

/// A folder that every system has, wherever that is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    Home,
    Desktop,
    Documents,
    Downloads,
    Pictures,
    Music,
    Videos,
    Public,
}

/// What people call them in English and in Spanish, in small letters without
/// accents.
const FOLDERS: [(&[&str], Folder); 8] = [
    (&["home"], Folder::Home),
    (&["desktop", "escritorio"], Folder::Desktop),
    (&["documents", "documentos"], Folder::Documents),
    (&["downloads", "descargas"], Folder::Downloads),
    (&["pictures", "photos", "imagenes", "fotos"], Folder::Pictures),
    (&["music", "musica"], Folder::Music),
    (&["movies", "videos", "peliculas"], Folder::Videos),
    (&["public", "publica"], Folder::Public),
];

/// When more apps than this are called nearly so, the name says nothing.
const LIKE: usize = 5;

/// Windows takes each for the other.
const SEPARATORS: [char; 2] = ['/', '\\'];

/// Of a file that is there, for the model. It may run something, and nothing here
/// knows which one would.
const ONLY_FOLDERS: &str = "it is a file, and files do not open by their path here yet, only folders do: open an app \
                            by its name, and for anything else go to its folder";

/// What the system starts: an app, or a page of its settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct App {
    /// What people read under its icon. The first one is in their language.
    pub names: Vec<String>,
    /// What else it may be called, as its program is. It never hides what
    /// another one is really called.
    pub also: Vec<String>,
    /// What the system starts it by.
    pub start: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    Link(String),
    Folder(PathBuf),
    App(App),
    Page(App),
}

/// What there is on this computer.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub folders: Vec<(Folder, PathBuf)>,
    pub apps: Vec<App>,
    pub pages: Vec<App>,
}

impl App {
    pub fn name(&self) -> &str {
        self.names.first().map_or("", String::as_str)
    }

    /// By one of its names, in whatever way it is written.
    pub fn is_called(&self, name: &str) -> bool {
        let mut names = self.names.iter().chain(&self.also);
        names.any(|own| plain(own) == plain(name))
    }
}

impl Places {
    /// An error says why nothing opens, as the brain is told it.
    pub fn find(&self, name: &str) -> Result<Place, String> {
        let name = name.trim();
        if is_path(name) {
            return match self.at(name) {
                Some(path) if path.is_dir() => Ok(Place::Folder(path)),
                Some(path) if path.is_file() => Err(NotDone::OpenFailed.saying(ONLY_FOLDERS)),
                _ => Err(unknown()),
            };
        }
        if is_link(name) {
            return link_error(name).map_or_else(|| Ok(Place::Link(name.into())), Err);
        }
        if name.contains(SEPARATORS) || name.contains(char::is_control) {
            return Err(unknown());
        }
        self.called(name).ok_or_else(|| self.not_found(name))
    }

    fn called(&self, name: &str) -> Option<Place> {
        let app = |app: Option<&App>| app.cloned().map(Place::App);
        let page = |about: &str| self.page(about).cloned().map(Place::Page);
        app(first(&self.apps, name))
            .or_else(|| self.folder(&folder_of(name)?))
            .or_else(|| page(&page_of(name)?))
            .or_else(|| app(only(&self.apps, name)))
            .or_else(|| self.folder(name))
            .or_else(|| page(name))
    }

    fn folder(&self, name: &str) -> Option<Place> {
        let name = plain(name);
        let (_, wanted) = FOLDERS.iter().find(|(names, _)| names.contains(&&*name))?;
        let path = self.where_is(*wanted).filter(|path| path.is_dir())?;
        Some(Place::Folder(path.into()))
    }

    fn where_is(&self, wanted: Folder) -> Option<&Path> {
        let (_, path) = self.folders.iter().find(|(folder, _)| *folder == wanted)?;
        Some(path)
    }

    /// Without the signs, which nobody says: "Wi-Fi" is "wi fi" and "wifi".
    fn page(&self, about: &str) -> Option<&App> {
        let about = called::plain(about);
        let is_it = |names: &[String]| !about.is_empty() && names.iter().any(|name| called::plain(name) == about);
        let mut pages = self.pages.iter();
        pages
            .find(|page| is_it(&page.names))
            .or_else(|| self.pages.iter().find(|page| is_it(&page.also)))
    }

    /// `None`: on another computer. Only to look there would tell that one who
    /// the user is.
    fn at(&self, path: &str) -> Option<PathBuf> {
        let in_home = path.strip_prefix('~');
        if is_elsewhere(in_home.unwrap_or(path)) {
            return None;
        }
        let Some(rest) = in_home else {
            // "C:" alone would be the folder that this program is in there.
            let root = if is_drive(path) { "\\" } else { "" };
            return Some(format!("{path}{root}").into());
        };
        let home = self.where_is(Folder::Home)?;
        if rest.is_empty() {
            return Some(home.into());
        }
        let path = home.join(rest.strip_prefix(SEPARATORS)?);
        // What begins with a drive takes the place of the home.
        path.starts_with(home).then_some(path)
    }

    /// With what a model can choose from.
    fn not_found(&self, name: &str) -> String {
        let like = self.like(name);
        if like.is_empty() {
            return unknown();
        }
        let names: Vec<String> = like.iter().map(|name| quote(name)).collect();
        NotDone::OpenNotFound.saying(format_args!("but this computer has {}", names.join(", ")))
    }

    /// The apps that are called nearly so. Only those that fit best.
    fn like(&self, name: &str) -> Vec<&str> {
        fn nearly<'a>(app: &'a App, name: &str) -> Option<(Fit, &'a str)> {
            let fits = app.names.iter().filter_map(|own| fit(name, own));
            Some((fits.min()?, app.name()))
        }
        let mut apps: Vec<(Fit, &str)> = self.apps.iter().filter_map(|app| nearly(app, name)).collect();
        apps.sort();
        apps.dedup();
        let best = apps.first().map(|(fit, _)| *fit);
        let names = apps.into_iter().filter(|(fit, _)| Some(*fit) == best);
        let names: Vec<&str> = names.map(|(_, name)| name).collect();
        if names.len() > LIKE { vec![] } else { names }
    }
}

/// By what people read under its icon.
fn first<'a>(apps: &'a [App], name: &str) -> Option<&'a App> {
    let name = plain(name);
    apps.iter().find(|app| app.names.iter().any(|own| plain(own) == name))
}

/// By what else it is called, if that says which one.
fn only<'a>(apps: &'a [App], name: &str) -> Option<&'a App> {
    let mut found = apps.iter().filter(|app| app.is_called(name));
    found.next().filter(|_| found.next().is_none())
}

fn unknown() -> String {
    NotDone::OpenNotFound.as_str().into()
}

/// What lies there opens if it is a folder. A file or a program never does.
fn is_path(name: &str) -> bool {
    let drive = name.split(SEPARATORS).next();
    name.starts_with(SEPARATORS) || name.starts_with('~') || drive.is_some_and(is_drive)
}

/// Windows would look for it on another computer: `\\server\share`,
/// `\\?\UNC\server\share` and `\??\UNC\server\share` are there.
fn is_elsewhere(path: &str) -> bool {
    let rest = path.strip_prefix(SEPARATORS);
    rest.is_some_and(|rest| rest.starts_with(SEPARATORS) || rest.starts_with("??"))
}

/// "C:".
fn is_drive(name: &str) -> bool {
    let letter = name.strip_suffix(':').unwrap_or_default();
    letter.len() == 1 && letter.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// As names are compared: whoever writes "musica" means Música.
fn plain(name: &str) -> String {
    without_marks(&lower(name.trim()))
}
