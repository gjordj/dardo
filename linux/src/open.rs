//! What this computer can open. Its apps and the pages of its settings are
//! `.desktop` files, by the rules of the Desktop Entry Specification; links and
//! folders are for `xdg-open`. The windows it has open are in `windows`, on X11
//! only: Wayland tells them to no program.

mod entry;
#[cfg(target_os = "linux")]
pub mod windows;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use dardo_console::backend::{Desk, Windows};
use dardo_console::places::{Folder, Place, Places};

use self::entry::{Entry, Here};

/// As their folders are called where the user has named no other.
const FOLDERS: [(&str, Folder, &str); 7] = [
    ("XDG_DESKTOP_DIR", Folder::Desktop, "Desktop"),
    ("XDG_DOCUMENTS_DIR", Folder::Documents, "Documents"),
    ("XDG_DOWNLOAD_DIR", Folder::Downloads, "Downloads"),
    ("XDG_PICTURES_DIR", Folder::Pictures, "Pictures"),
    ("XDG_MUSIC_DIR", Folder::Music, "Music"),
    ("XDG_VIDEOS_DIR", Folder::Videos, "Videos"),
    ("XDG_PUBLICSHARE_DIR", Folder::Public, "Public"),
];

/// How deep the files of apps lie below their folder.
const DEEP: usize = 3;

/// Who tells the windows and brings one to the front.
pub trait Stands {
    fn windows(&self) -> Option<Windows>;
    /// The one that Dardo was started from.
    fn terminal(&self) -> Option<u64>;
    fn bring(&self, window: u64);
}

pub struct LinuxDesk {
    home: PathBuf,
    /// Where the files of the user's folders are named.
    config: PathBuf,
    /// Where apps are, the user's own first.
    data: Vec<PathBuf>,
    here: Here,
    /// What was started and runs, the last one last.
    started: Vec<Child>,
    /// `None`: nobody does.
    stands: Option<Box<dyn Stands>>,
}

impl LinuxDesk {
    /// `var`: what the environment says.
    pub fn new(var: &dyn Fn(&str) -> Option<String>, stands: Option<Box<dyn Stands>>) -> LinuxDesk {
        let set = |name: &str| var(name).filter(|value| !value.is_empty());
        let home = PathBuf::from(set("HOME").unwrap_or("/".into()));
        let own = set("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from);
        let shared = set("XDG_DATA_DIRS").unwrap_or("/usr/local/share:/usr/share".into());
        let all = [own].into_iter().chain(shared.split(':').map(PathBuf::from));
        let language = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(set);
        LinuxDesk {
            config: set("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from),
            home,
            data: all.filter(|folder| folder.is_absolute()).collect(),
            here: Here::new(
                &language.unwrap_or_default(),
                &set("XDG_CURRENT_DESKTOP").unwrap_or_default(),
            ),
            started: vec![],
            stands,
        }
    }

    /// The first one of a name hides the others: so a user changes an app, or
    /// takes it away.
    fn entries(&self) -> Vec<Entry> {
        let mut seen = HashSet::new();
        let mut entries = vec![];
        for folder in &self.data {
            let folder = folder.join("applications");
            for file in files(&folder, DEEP) {
                let id = file
                    .strip_prefix(&folder)
                    .unwrap_or(&file)
                    .to_string_lossy()
                    .replace('/', "-");
                let Some(id) = id.strip_suffix(".desktop") else {
                    continue;
                };
                if seen.insert(id.to_owned())
                    && let Ok(text) = fs::read_to_string(&file)
                {
                    entries.extend(Entry::read(id, &file, &text, &self.here));
                }
            }
        }
        entries
    }

    fn folders(&self) -> Vec<(Folder, PathBuf)> {
        let named = fs::read_to_string(self.config.join("user-dirs.dirs")).unwrap_or_default();
        let folder = |(key, folder, usual): (&str, Folder, &str)| {
            let own = named.lines().find_map(|line| named_folder(line, key, &self.home));
            (folder, own.unwrap_or_else(|| self.home.join(usual)))
        };
        let home = (Folder::Home, self.home.clone());
        FOLDERS.into_iter().map(folder).chain([home]).collect()
    }
}

impl Desk for LinuxDesk {
    fn places(&mut self) -> Places {
        let entries = self.entries();
        let of = |is_wanted: fn(&Entry) -> bool| {
            let wanted = entries.iter().filter(|entry| is_wanted(entry));
            wanted.map(|entry| entry.app.clone()).collect()
        };
        Places {
            folders: self.folders(),
            apps: of(|entry| entry.is_app),
            pages: of(|entry| entry.is_page),
        }
    }

    fn start(&mut self, place: &Place) -> Result<(), String> {
        let words = match place {
            Place::Link(link) => vec!["xdg-open".into(), link.clone()],
            Place::Folder(path) => vec!["xdg-open".into(), path.to_string_lossy().into_owned()],
            Place::App(app) | Place::Page(app) => {
                let text = fs::read_to_string(&app.start).map_err(|why| why.to_string())?;
                entry::command(&text, app).ok_or("its .desktop file says no program")?
            }
        };
        let (program, words) = words.split_first().ok_or("its .desktop file says no program")?;
        let mut command = Command::new(program);
        command.args(words).current_dir(&self.home);
        // It lives on without Dardo, and says nothing in this terminal.
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        self.started.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
        let child = command.spawn().map_err(|why| format!("{program}: {why}"))?;
        self.started.push(child);
        Ok(())
    }

    fn trouble(&mut self) -> Option<String> {
        let ended = self.started.last_mut()?.try_wait().ok()??;
        (!ended.success()).then(|| format!("it ended with {ended}"))
    }

    fn windows(&mut self) -> Option<Windows> {
        self.stands.as_ref()?.windows()
    }

    fn terminal(&mut self) -> Option<u64> {
        self.stands.as_ref()?.terminal()
    }

    fn bring(&mut self, window: u64) {
        if let Some(stands) = &self.stands {
            stands.bring(window);
        }
    }
}

fn files(folder: &Path, deep: usize) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().filter_map(Result::ok);
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    let below = |path: PathBuf| match path.is_dir() {
        true if deep > 1 => files(&path, deep - 1),
        true => vec![],
        false => vec![path],
    };
    paths.into_iter().flat_map(below).collect()
}

/// As xdg-user-dirs writes them: `XDG_MUSIC_DIR="$HOME/Música"`.
fn named_folder(line: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let path = line.trim().strip_prefix(key)?.strip_prefix("=\"")?.strip_suffix('"')?;
    match path.strip_prefix("$HOME") {
        Some(rest) => Some(home.join(rest.trim_start_matches('/'))),
        None => path.starts_with('/').then(|| path.into()),
    }
}

#[cfg(test)]
mod tests {
    use dardo_console::places::App;
    use tempfile::TempDir;

    use super::*;

    /// A home whose folders are in Spanish, and two places for apps.
    fn computer() -> (TempDir, LinuxDesk) {
        let root = tempfile::tempdir().unwrap();
        let at = |path: &str| root.path().join(path).to_string_lossy().into_owned();
        let vars = [
            ("HOME", at("home")),
            ("XDG_DATA_DIRS", format!("{}:{}:relative", at("local"), at("usr"))),
            ("LANG", "es_ES.UTF-8".into()),
            ("XDG_CURRENT_DESKTOP", "ubuntu:GNOME".into()),
        ];
        fs::create_dir_all(at("home/Descargas")).unwrap();
        fs::create_dir_all(at("home/Music")).unwrap();
        fs::create_dir_all(at("home/.config")).unwrap();
        let named = "# written by a program\nXDG_DOWNLOAD_DIR=\"$HOME/Descargas\"\n";
        fs::write(at("home/.config/user-dirs.dirs"), named).unwrap();
        let var = move |name: &str| {
            vars.iter()
                .find(|(known, _)| *known == name)
                .map(|(_, value)| value.clone())
        };
        let desk = LinuxDesk::new(&var, None);
        (root, desk)
    }

    fn install(root: &TempDir, path: &str, text: &str) {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, format!("[Desktop Entry]\nType=Application\n{text}\n")).unwrap();
    }

    #[test]
    fn what_opens_is_read_from_the_files_of_the_desktop() {
        let (root, mut desk) = computer();
        install(
            &root,
            "usr/applications/org.gnome.Nautilus.desktop",
            "Name=Files\nName[es]=Archivos\nExec=nautilus",
        );
        install(
            &root,
            "usr/applications/kde/okular.desktop",
            "Name=Okular\nExec=okular %U",
        );
        // The user has changed one app and taken away another.
        install(&root, "usr/applications/mail.desktop", "Name=Mail\nExec=mail");
        install(
            &root,
            "home/.local/share/applications/mail.desktop",
            "Name=Mail\nHidden=true\nExec=mail",
        );
        install(&root, "usr/applications/kde-notes.desktop", "Name=Notes\nExec=notes");
        install(
            &root,
            "local/applications/kde/notes.desktop",
            "Name=My notes\nExec=notes",
        );
        let sound =
            "Name=Sound\nName[es]=Sonido\nExec=gnome-control-center sound\nNoDisplay=true\nCategories=GNOME;Settings;";
        install(&root, "usr/applications/gnome-sound-panel.desktop", sound);

        let places = desk.places();
        let mut names: Vec<&str> = places.apps.iter().map(App::name).collect();
        names.sort();
        assert_eq!(names, ["Archivos", "My notes", "Okular"]);
        let opens = |name: &str| match places.find(name) {
            Ok(Place::App(app) | Place::Page(app)) => app.name().to_owned(),
            Ok(Place::Folder(path)) => path.file_name().unwrap().to_string_lossy().into_owned(),
            other => format!("{other:?}"),
        };
        for (name, what) in [
            ("Files", "Archivos"),
            ("nautilus", "Archivos"),
            ("Sound settings", "Sonido"),
            ("Ajustes de sonido", "Sonido"),
            ("Downloads", "Descargas"),
            ("la carpeta música", "Music"),
        ] {
            assert_eq!(opens(name), what, "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn an_app_starts_as_its_file_says_and_tells_how_it_ended() {
        let (root, mut desk) = computer();
        let made = root.path().join("home/made here");
        install(
            &root,
            "usr/applications/a.desktop",
            "Name=Good\nExec=touch \"made here\" %f",
        );
        install(&root, "usr/applications/b.desktop", "Name=Bad\nExec=sh -c \"exit 3\"");
        install(&root, "usr/applications/c.desktop", "Name=Gone\nExec=/no/such/program");
        let places = desk.places();
        let mut start = |name: &str| {
            let started = desk.start(&places.find(name).unwrap());
            started.map(|()| {
                let ended = desk.started.last_mut().unwrap().wait().unwrap();
                (ended.code(), desk.trouble())
            })
        };
        assert_eq!(start("Good"), Ok((Some(0), None)));
        assert!(made.exists());
        let (code, why) = start("Bad").unwrap();
        assert_eq!(code, Some(3));
        assert!(why.unwrap().starts_with("it ended with"));
        assert!(start("Gone").unwrap_err().starts_with("/no/such/program: "));
    }
}
