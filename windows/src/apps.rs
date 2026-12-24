//! What Windows opens, by the names that people use. The names of its apps
//! come from the Start menu, in the language of the user; the pages of the
//! settings have none that a program can read.

use dardo_console::places::{App, Place};

use crate::winlist::{RawWindow, is_shell_window};

/// Each page of the settings after `ms-settings:`, and what people call it in
/// English and in Spanish. One that this Windows does not have opens the
/// settings where they begin.
const PAGES: [(&str, &[&str]); 42] = [
    ("", &["Settings", "Windows settings", "Configuración", "Ajustes"]),
    ("display", &["Display", "Screen", "Pantalla"]),
    ("nightlight", &["Night light", "Luz nocturna"]),
    ("sound", &["Sound", "Audio", "Volume", "Sonido", "Volumen"]),
    ("notifications", &["Notifications", "Notificaciones"]),
    (
        "powersleep",
        &["Power", "Power & sleep", "Power & battery", "Energía", "Suspensión"],
    ),
    ("batterysaver", &["Battery", "Batería"]),
    ("storagesense", &["Storage", "Almacenamiento"]),
    ("multitasking", &["Multitasking", "Multitarea"]),
    ("clipboard", &["Clipboard", "Portapapeles"]),
    ("remotedesktop", &["Remote Desktop", "Escritorio remoto"]),
    ("about", &["About", "Acerca de"]),
    (
        "bluetooth",
        &["Bluetooth", "Bluetooth & devices", "Devices", "Dispositivos"],
    ),
    (
        "printers",
        &[
            "Printers",
            "Printers & scanners",
            "Impresoras",
            "Impresoras y escáneres",
        ],
    ),
    ("mousetouchpad", &["Mouse", "Ratón"]),
    ("devices-touchpad", &["Touchpad", "Panel táctil"]),
    ("typing", &["Keyboard", "Typing", "Teclado", "Escritura"]),
    (
        "network",
        &["Network", "Network & internet", "Internet", "Red", "Red e Internet"],
    ),
    ("network-wifi", &["Wi-Fi"]),
    ("network-vpn", &["VPN"]),
    ("network-airplanemode", &["Airplane mode", "Modo avión"]),
    (
        "network-mobilehotspot",
        &["Mobile hotspot", "Hotspot", "Punto de acceso"],
    ),
    ("network-proxy", &["Proxy"]),
    (
        "personalization",
        &["Personalization", "Appearance", "Personalización", "Apariencia"],
    ),
    (
        "personalization-background",
        &["Background", "Wallpaper", "Fondo", "Fondo de pantalla"],
    ),
    ("colors", &["Colors", "Dark mode", "Colores", "Modo oscuro"]),
    ("themes", &["Themes", "Temas"]),
    ("lockscreen", &["Lock screen", "Pantalla de bloqueo"]),
    ("taskbar", &["Taskbar", "Barra de tareas"]),
    ("fonts", &["Fonts", "Fuentes"]),
    (
        "appsfeatures",
        &["Apps", "Installed apps", "Apps & features", "Aplicaciones"],
    ),
    ("defaultapps", &["Default apps", "Aplicaciones predeterminadas"]),
    ("startupapps", &["Startup", "Startup apps", "Aplicaciones de inicio"]),
    ("yourinfo", &["Accounts", "Account", "Cuentas", "Cuenta"]),
    (
        "signinoptions",
        &[
            "Sign-in options",
            "Password",
            "Opciones de inicio de sesión",
            "Contraseña",
        ],
    ),
    ("dateandtime", &["Date & time", "Date and time", "Fecha y hora"]),
    (
        "regionlanguage",
        &["Language", "Language & region", "Region", "Idioma", "Idioma y región"],
    ),
    ("easeofaccess", &["Accessibility", "Accesibilidad"]),
    (
        "privacy",
        &["Privacy", "Privacy & security", "Privacidad", "Privacidad y seguridad"],
    ),
    ("privacy-webcam", &["Camera", "Cámara"]),
    ("privacy-microphone", &["Microphone", "Micrófono"]),
    ("windowsupdate", &["Windows Update", "Updates", "Actualizaciones"]),
];

pub fn pages() -> Vec<App> {
    let page = |(page, names): &(&str, &[&str])| {
        let names: Vec<String> = names.iter().map(|name| (*name).into()).collect();
        App {
            names,
            also: vec![],
            start: format!("ms-settings:{page}"),
        }
    };
    PAGES.iter().map(page).collect()
}

/// One of the Start menu: the name it shows, and its number there.
pub fn app(name: &str, id: &str) -> App {
    App {
        names: vec![name.into()],
        also: program(id).into_iter().collect(),
        start: format!("shell:AppsFolder\\{id}"),
    }
}

/// The number is the path of a program, or the package of an app of the Store,
/// which has its English name: "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".
fn program(id: &str) -> Option<String> {
    let last = id.rsplit('\\').next()?;
    if let Some(program) = without_exe(last) {
        return Some(program.into());
    }
    let package = last.split(['_', '!']).next()?;
    let name = package.rsplit('.').next()?;
    let short = ["Microsoft", "Windows"].into_iter().fold(name, |name, maker| {
        name.strip_prefix(maker).filter(|rest| !rest.is_empty()).unwrap_or(name)
    });
    (!short.is_empty()).then(|| short.into())
}

/// As a window says what it is of: the path of its program.
pub fn program_at(path: &str) -> &str {
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    without_exe(file).unwrap_or(file)
}

fn without_exe(file: &str) -> Option<&str> {
    let (name, kind) = file.rsplit_once('.')?;
    kind.eq_ignore_ascii_case("exe").then_some(name)
}

/// What Windows is told to open. A folder ends as one: there can be a program
/// of the same name beside it, and Windows would run that.
pub fn target(place: &Place) -> String {
    match place {
        Place::Link(link) => link.clone(),
        Place::Folder(path) => {
            let path = path.to_string_lossy();
            format!("{}\\", path.trim_end_matches(['\\', '/']))
        }
        Place::App(app) | Place::Page(app) => app.start.clone(),
    }
}

/// One that somebody can work in, also when it is down in the taskbar.
pub fn is_to_work_in(window: &RawWindow) -> bool {
    window.visible && !window.cloaked && !window.tool && !is_shell_window(&window.class)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use dardo_console::places::Places;

    use super::*;

    fn places() -> Places {
        let apps = [
            ("Calculadora", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            ("Fotos", "Microsoft.Windows.Photos_8wekyb3d8bbwe!App"),
            ("Git Bash", "{6D809377-6AF0-444B-8957-A3773F02200E}\\Git\\git-bash.exe"),
            (
                "Notepad++",
                "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Notepad++\\notepad++.EXE",
            ),
            ("Bloc de notas", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"),
            ("Explorador de archivos", "Microsoft.Windows.Explorer"),
            ("Google Chrome", "Chrome"),
        ];
        Places {
            folders: vec![],
            apps: apps.map(|(name, id)| app(name, id)).into(),
            pages: pages(),
        }
    }

    #[test]
    fn an_app_opens_by_its_name_here_and_in_english() {
        let places = places();
        for (name, id) in [
            ("calculadora", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            ("Calculator", "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            ("Photos", "Microsoft.Windows.Photos_8wekyb3d8bbwe!App"),
            ("git-bash", "{6D809377-6AF0-444B-8957-A3773F02200E}\\Git\\git-bash.exe"),
            ("Notepad", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"),
            (
                "notepad++",
                "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Notepad++\\notepad++.EXE",
            ),
            ("Chrome", "Chrome"),
        ] {
            let place = places.find(name).unwrap();
            assert_eq!(target(&place), format!("shell:AppsFolder\\{id}"), "{name}");
        }
    }

    #[test]
    fn a_page_of_the_settings_opens_in_two_languages() {
        let places = places();
        for (name, page) in [
            ("Bluetooth settings", "bluetooth"),
            ("Ajustes de Bluetooth", "bluetooth"),
            ("wifi settings", "network-wifi"),
            ("Date and Time settings", "dateandtime"),
            ("Configuración de pantalla", "display"),
            ("Privacy & Security settings", "privacy"),
            ("Settings", ""),
            ("Configuración", ""),
        ] {
            let place = places.find(name).unwrap();
            assert_eq!(target(&place), format!("ms-settings:{page}"), "{name}");
        }
    }

    #[test]
    fn no_name_stands_for_two_pages() {
        let mut seen = HashSet::new();
        for (page, names) in PAGES {
            for name in names {
                assert!(seen.insert(dardo_lines::called::plain(name)), "{page}: {name}");
            }
        }
    }

    #[test]
    fn a_folder_is_no_program_of_that_name() {
        for (path, told) in [("C:\\Tools\\run", "C:\\Tools\\run\\"), ("C:\\", "C:\\")] {
            assert_eq!(target(&Place::Folder(path.into())), told);
        }
        assert_eq!(
            target(&Place::Link("https://example.com".into())),
            "https://example.com"
        );
    }

    #[test]
    fn a_window_is_of_its_program_and_the_desktop_is_none() {
        assert_eq!(program_at("C:\\Program Files\\Google\\chrome.exe"), "chrome");
        assert_eq!(program_at("odd"), "odd");
        let window = |class: &str, cloaked, tool| RawWindow {
            visible: true,
            iconic: true,
            class: class.into(),
            cloaked,
            tool,
            ..RawWindow::default()
        };
        assert!(is_to_work_in(&window("Notepad", false, false)));
        for (class, cloaked, tool) in [
            ("Progman", false, false),
            ("Notepad", true, false),
            ("Tip", false, true),
        ] {
            assert!(!is_to_work_in(&window(class, cloaked, tool)), "{class}");
        }
    }
}
