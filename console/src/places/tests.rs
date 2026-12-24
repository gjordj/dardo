use std::fs;

use tempfile::TempDir;

use super::*;

pub fn app(names: &[&str], also: &[&str]) -> App {
    let all = |names: &[&str]| names.iter().map(|name| (*name).into()).collect();
    App {
        names: all(names),
        also: all(also),
        start: format!("start {}", names[0]),
    }
}

/// A home whose folders have the names of its language.
fn computer() -> (TempDir, Places) {
    let home = tempfile::tempdir().unwrap();
    let at = |name: &str| home.path().join(name);
    for name in ["Descargas", "Música", "Projects"] {
        fs::create_dir(at(name)).unwrap();
    }
    fs::write(at("run.sh"), "").unwrap();
    let places = Places {
        folders: vec![
            (Folder::Home, home.path().into()),
            (Folder::Downloads, at("Descargas")),
            (Folder::Music, at("Música")),
            // Their settings name it, and it is gone.
            (Folder::Videos, at("Vídeos")),
        ],
        apps: vec![
            app(&["Archivos", "Files"], &["Nautilus", "File Manager"]),
            app(&["Firefox"], &["Web Browser", "firefox"]),
            app(&["Google Chrome"], &["Web Browser", "google-chrome-stable"]),
            app(&["Notepad++"], &["notepad++"]),
            app(&["Bloc de notas"], &["Notepad"]),
            app(&["Música"], &[]),
            app(&["Sonidos"], &["Sound"]),
        ],
        pages: vec![
            app(&["Wi-Fi"], &["Red inalámbrica"]),
            app(&["Sonido", "Sound"], &[]),
            app(&["Fecha y hora", "Date & Time"], &["Date and time"]),
        ],
    };
    (home, places)
}

fn start(places: &Places, name: &str) -> String {
    match places.find(name) {
        Ok(Place::App(app)) => app.start,
        Ok(Place::Page(page)) => format!("page {}", page.name()),
        Ok(Place::Folder(path)) => format!("folder {}", path.file_name().unwrap().to_string_lossy()),
        Ok(Place::Link(link)) => format!("link {link}"),
        Err(why) => why,
    }
}

#[test]
fn an_app_opens_by_each_of_its_names() {
    let (_home, places) = computer();
    for (name, opens) in [
        ("Files", "start Archivos"),
        ("archivos", "start Archivos"),
        (" NAUTILUS ", "start Archivos"),
        ("file manager", "start Archivos"),
        ("firefox", "start Firefox"),
        // Both have a name of it, and only one is really called so.
        ("Notepad", "start Bloc de notas"),
        ("notepad++", "start Notepad++"),
        ("musica", "start Música"),
    ] {
        assert_eq!(start(&places, name), opens, "{name}");
    }
}

#[test]
fn a_folder_opens_wherever_it_is() {
    let (home, places) = computer();
    for (name, opens) in [
        ("Downloads", "folder Descargas"),
        ("descargas", "folder Descargas"),
        ("Downloads folder", "folder Descargas"),
        ("la carpeta Música", "folder Música"),
        ("~/Projects", "folder Projects"),
        ("~\\Projects", "folder Projects"),
        // It is not there any more.
        ("Videos", "open_not_found"),
        ("~root", "open_not_found"),
        ("Projects/run", "open_not_found"),
        ("C:\\no such folder", "open_not_found"),
        // It is there on Windows, but not in the home.
        ("~/C:\\Windows", "open_not_found"),
        ("", "open_not_found"),
    ] {
        assert_eq!(start(&places, name), opens, "{name}");
    }
    let whole = home.path().to_string_lossy().into_owned();
    assert_eq!(places.find(&whole), Ok(Place::Folder(home.path().into())));
    assert_eq!(places.find("~"), Ok(Place::Folder(home.path().into())));
    // All of it, and not only the folder that a program is in there.
    let has_drives = cfg!(windows).then(|| Place::Folder("C:\\".into()));
    assert_eq!(places.find("C:"), has_drives.ok_or_else(unknown));
}

/// The model goes another way to what is there, and looks again for what is not.
#[test]
fn a_file_is_there_and_does_not_open_by_its_path() {
    let (home, places) = computer();
    fs::write(home.path().join("Descargas/plan.pdf"), "").unwrap();
    let is_there = NotDone::OpenFailed.saying(ONLY_FOLDERS);
    for (path, says) in [
        ("~/Descargas", "folder Descargas"),
        ("~/Descargas/plan.pdf", &*is_there),
        ("~/run.sh", &*is_there),
        ("~/Descargas/plan2.pdf", "open_not_found"),
        ("~/Descargas/plan.pdf/more", "open_not_found"),
        // Without where it lies it is the name of an app.
        ("plan.pdf", "open_not_found"),
    ] {
        assert_eq!(start(&places, path), says, "{path}");
    }
}

/// Windows would sign the user in there, only to look.
#[test]
fn a_folder_of_another_computer_is_not_even_looked_for() {
    let (_home, places) = computer();
    for path in [
        r"\\server\share",
        "//server/share",
        r"/\server\share",
        r"\/server/share",
        r"\\\server\share",
        r"\\server@SSL\DavWWWRoot",
        r"\\127.0.0.1\c$",
        r"\\?\UNC\server\share",
        "//?/unc/server/share",
        r"\\.\UNC\server\share",
        r"\\?\GLOBALROOT\Device\Mup\server\share",
        r"\??\UNC\server\share",
        "/??/UNC/server/share",
        r"~\\server\share",
        "~//server/share",
        r"~/\server\share",
        r"~/\\server\share",
        r"~\\\server\share",
        r"~\??\UNC\server\share",
        r"~/\??\UNC\server\share",
    ] {
        assert_eq!(places.at(path), None, "{path}");
        assert_eq!(start(&places, &format!(" {path} ")), "open_not_found", "{path}");
    }
}

#[test]
fn a_page_of_the_settings_opens_by_what_it_is_about() {
    let (_home, places) = computer();
    for (name, opens) in [
        ("Wi-Fi settings", "page Wi-Fi"),
        ("wifi settings", "page Wi-Fi"),
        ("Ajustes de Wi-Fi", "page Wi-Fi"),
        ("Date and Time settings", "page Fecha y hora"),
        // It is an app too, by another of its names.
        ("Sound settings", "page Sonido"),
        ("Sound", "start Sonidos"),
        ("Sonido", "page Sonido"),
    ] {
        assert_eq!(start(&places, name), opens, "{name}");
    }
}

#[test]
fn a_link_is_checked_as_everywhere() {
    let (_home, places) = computer();
    assert_eq!(start(&places, "https://example.com/a"), "link https://example.com/a");
    for (link, why) in [
        ("file:///etc", "open_scheme_refused"),
        ("ms-settings:bluetooth", "open_scheme_refused"),
        ("https://", "open_invalid_url"),
    ] {
        assert!(start(&places, link).starts_with(why), "{link}");
    }
}

#[test]
fn what_is_not_there_comes_with_what_is_called_nearly_so() {
    let (_home, places) = computer();
    for (name, says) in [
        ("Chrome", "open_not_found: but this computer has \"Google Chrome\""),
        ("Fierfox", "open_not_found"),
        ("Firefix", "open_not_found: but this computer has \"Firefox\""),
        // It fits two, and says neither.
        ("web browser", "open_not_found"),
        ("Photoshop", "open_not_found"),
    ] {
        assert_eq!(start(&places, name), says, "{name}");
    }
}
