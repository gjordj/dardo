//! The pages of System Settings. The Mac says itself which there are: each has
//! an id for its link, and a name in every language. So has each of those inside
//! of the one for privacy, where the user says what apps may do.

use std::collections::BTreeMap;
use std::fs;
use std::iter::once;
use std::path::Path;

use dardo_text::unicode::lower_without_marks;
use objc2::rc::autoreleasepool;
use objc2_foundation::{NSString, ns_string};

use crate::bundle::{self, Table};

const EXTENSIONS: &str = "/System/Library/ExtensionKit/Extensions";
/// What an extension that is such a page extends.
const SETTINGS: &str = "com.apple.Settings.extension.ui";
/// Between the halves of a name: "Date and Time", "Fecha y hora".
const AND: [&str; 5] = ["and", "y", "e", "et", "und"];

/// The pages inside of the one for privacy, in a file of that one.
const SERVICES: &str = "TCCServiceList";
/// Of these the file has neither where they are nor the keys of their names. They
/// are only in the program.
const IN_THE_PROGRAM: [(&str, &[&str]); 13] = [
    ("Privacy_Accessibility", &["ACCESSIBILITY"]),
    ("Privacy_Advertising", &["ADVERTISING"]),
    ("Privacy_Analytics", &["ANALYTICS"]),
    ("Privacy_Automation", &["AUTOMATION"]),
    ("Privacy_Calendars", &["CALENDARS"]),
    ("Privacy_Camera", &["CAMERA"]),
    ("Privacy_DevTools", &["DEV_TOOLS"]),
    ("Privacy_FilesAndFolders", &["FILE_ACCESS_COMBINED"]),
    ("Privacy_LocationServices", &["LOCATION_SERVICES"]),
    ("Privacy_Microphone", &["MICROPHONE"]),
    ("Privacy_Pasteboard", &["PASTEBOARD_ACCESS"]),
    ("Privacy_Photos", &["PHOTOS"]),
    // The window has the long one, and people say the short one.
    ("Privacy_ScreenCapture", &["SCREENANDAUDIOCAPTURE", "SCREEN_CAPTURE"]),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    id: String,
    /// In every language, each in its [`halves`].
    names: Vec<Vec<String>>,
}

impl Page {
    pub fn link(&self) -> String {
        format!("x-apple.systempreferences:{}", self.id)
    }

    /// In whatever language and spelling: "wifi" is "Wi-Fi".
    pub fn is_called(&self, name: &str) -> bool {
        let wanted = halves(name).concat();
        self.names.iter().any(|name| name.concat() == wanted)
    }

    /// One of its halves is what somebody wants to set: "display" for
    /// "Displays", "dock" for "Desktop & Dock".
    fn is_about(&self, subject: &str) -> bool {
        let wanted = halves(subject).concat();
        let is_it = |half: &String| is_plural(half, &wanted) || is_plural(&wanted, half);
        self.names.iter().flatten().any(is_it)
    }

    /// Whether the other one is inside of it.
    pub fn holds(&self, other: &Page) -> bool {
        other.id.split_once('?').is_some_and(|(holder, _)| holder == self.id)
    }

    /// What else a name says that has the one of this page in it, before that or
    /// behind it: "camera" for "Privacy: Camera".
    fn beside(&self, name: &str) -> Vec<String> {
        let whole = halves(name).concat();
        let own = self.names.iter();
        let own = own.flat_map(|name| name.iter().cloned().chain([name.concat()]));
        let rests = own.flat_map(|own| {
            let rests = [whole.strip_prefix(&*own), whole.strip_suffix(&*own)];
            rests.map(|rest| rest.map(str::to_owned))
        });
        rests.flatten().collect()
    }

    /// Beside "Privacy", the word of its place is as good as its name: what all know
    /// as "Accessibility" has another one in macOS 27. The `namesake` outside, a page
    /// of that name too, has the word in every language.
    fn is_there(&self, name: &str, namesake: Option<&Page>) -> bool {
        let place = self.id.rsplit('_').next().unwrap_or_default().to_lowercase();
        self.is_called(name) || name == place || namesake.is_some_and(|page| page.is_called(&place))
    }
}

/// All that this Mac has, each with those inside of it. Only an update of the
/// system changes them.
pub struct Pages(Vec<(Page, Vec<Page>)>);

impl Pages {
    /// It takes a moment: once, before anybody waits for it.
    pub fn of_this_mac() -> Pages {
        Pages::in_folder(Path::new(EXTENSIONS))
    }

    fn in_folder(folder: &Path) -> Pages {
        let files = fs::read_dir(folder).into_iter().flatten().flatten();
        let pages = files.filter_map(|file| {
            autoreleasepool(|_| {
                let page = page_in(&file.path())?;
                let inside = pages_inside(&file.path(), &page);
                Some((page, inside))
            })
        });
        Pages(pages.collect())
    }

    /// The page of that name, all of it.
    pub fn called(&self, name: &str) -> Option<&Page> {
        self.only(|page| page.is_called(name))
    }

    /// The page for the settings of that.
    pub fn about(&self, subject: &str) -> Option<&Page> {
        self.called(subject)
            .or_else(|| self.only(|page| page.is_about(subject)))
    }

    /// The page for that inside of another one, whose name may be beside it. Some
    /// are called as a page of their own, or as an app: whoever asks looks for
    /// these first.
    pub fn inside(&self, subject: &str) -> Option<&Page> {
        only(self.0.iter().flat_map(|(holder, inside)| {
            let beside = holder.beside(subject).into_iter();
            let beside: Vec<_> = beside.map(|name| (self.called(&name), name)).collect();
            let is_there = move |page: &Page| beside.iter().any(|(namesake, name)| page.is_there(name, *namesake));
            inside
                .iter()
                .filter(move |page| page.is_called(subject) || is_there(page))
        }))
    }

    fn only(&self, is_it: impl Fn(&Page) -> bool) -> Option<&Page> {
        only(self.0.iter().map(|(page, _)| page).filter(|page| is_it(page)))
    }
}

/// Two are none.
fn only<'a>(mut found: impl Iterator<Item = &'a Page>) -> Option<&'a Page> {
    found.next().filter(|_| found.next().is_none())
}

/// `None`: it is another kind of extension.
fn page_in(extension: &Path) -> Option<Page> {
    let info = bundle::info(extension)?;
    let extends = bundle::table(&info, ns_string!("EXAppExtensionAttributes"))?;
    if bundle::text(&extends, ns_string!("EXExtensionPointIdentifier"))? != SETTINGS {
        return None;
    }
    // The first is the one on the screen. The other may mean something else: the
    // page for the languages is "Localización" in its files, and in Spanish that
    // is where the Mac is.
    let mut names: Vec<String> = once(&info)
        .chain(&bundle::translations(extension, "InfoPlist"))
        .filter_map(|table| bundle::names(table).next())
        .collect();
    let more = bundle::table(&extends, ns_string!("SettingsExtensionAttributes"));
    let keys = more.as_ref().map(other_names).unwrap_or_default();
    if !keys.is_empty() {
        names.extend(names_of(&keys, &bundle::translations(extension, "Localizable")));
        names.extend(keys);
    }
    let id = bundle::text(&info, ns_string!("CFBundleIdentifier"))?;
    let names = in_halves(&names);
    Some(Page { id, names })
}

/// Those that this Mac has a name for.
fn pages_inside(extension: &Path, holder: &Page) -> Vec<Page> {
    let services = bundle::list(extension, SERVICES);
    if services.is_empty() {
        return Vec::new();
    }
    let known = IN_THE_PROGRAM.iter().map(|(place, keys)| {
        let keys = keys.iter().map(|key| key.to_string()).collect();
        (place.to_string(), keys)
    });
    let mut places: BTreeMap<String, Vec<String>> = known.collect();
    places.extend(services.iter().filter_map(|service| {
        let place = bundle::text(service, ns_string!("revealElementKeyName"))?;
        Some((place, vec![bundle::text(service, ns_string!("serviceName"))?]))
    }));
    let languages = bundle::translations(extension, "Localizable");
    let page = |(place, keys): (String, Vec<String>)| Page {
        id: format!("{}?{place}", holder.id),
        names: in_halves(&names_of(&keys, &languages)),
    };
    let pages = places.into_iter().map(page);
    pages.filter(|page| !page.names.is_empty()).collect()
}

fn names_of(keys: &[String], languages: &[Table]) -> Vec<String> {
    let in_language = |language| {
        keys.iter()
            .filter_map(move |key| bundle::text(language, &NSString::from_str(key)))
    };
    languages.iter().flat_map(in_language).collect()
}

/// See [`halves`]. Each only once.
fn in_halves(names: &[String]) -> Vec<Vec<String>> {
    let names = names.iter().map(|name| halves(name));
    let mut names: Vec<_> = names.filter(|name| !name.is_empty()).collect();
    names.sort();
    names.dedup();
    names
}

/// What the sidebar calls it, where that is something else, and what it is
/// called in full. The battery has no other name.
fn other_names(page: &Table) -> Vec<String> {
    let parts = bundle::tables(page, ns_string!("representations"));
    let sidebar = parts
        .iter()
        .filter_map(|part| bundle::text(part, ns_string!("sidebar-name")));
    sidebar.chain(bundle::text(page, ns_string!("alt_name"))).collect()
}

/// Each in small letters, in one piece and without accents: "Wi-Fi" has one,
/// "wifi", and "Date & Time" has two.
fn halves(name: &str) -> Vec<String> {
    let name = lower_without_marks(name).replace('&', " and ");
    let words = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty());
    let words: Vec<&str> = words.collect();
    let halves = words.split(|word| AND.contains(word)).map(|half| half.concat());
    halves.filter(|half| !half.is_empty()).collect()
}

/// Or the same: "displays" of "display", "notificaciones" of "notificacion".
fn is_plural(many: &str, one: &str) -> bool {
    many.strip_prefix(one).is_some_and(|end| ["", "s", "es"].contains(&end))
}

/// What the tests of this crate have instead of the Mac's own.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub fn page(id: &str, name: &str) -> Page {
        let names = vec![halves(name)];
        Page { id: id.into(), names }
    }

    /// One with a "?" in its id is inside of the one before that.
    pub fn pages(known: Vec<Page>) -> Pages {
        let inside = |holder: &Page| known.iter().filter(|page| holder.holds(page)).cloned().collect();
        let outside = known.iter().filter(|page| !page.id.contains('?'));
        Pages(outside.map(|page| (page.clone(), inside(page))).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    const PAGE: &str = "com.apple.Settings.extension.ui";

    struct Mac(TempDir);

    /// Two of what apps have to be allowed: the Mac says where the second one is,
    /// and not where the first one is.
    const SERVICES: &str = "<plist version=\"1.0\"><array>\
        <dict><key>serviceClass</key><string>TCCServiceCamera</string></dict>\
        <dict><key>revealElementKeyName</key><string>Privacy_Bluetooth</string>\
        <key>serviceName</key><string>BLUETOOTH</string></dict>\
        <dict><key>revealElementKeyName</key><string>Privacy_ListenEvent</string>\
        <key>serviceName</key><string>LISTEN_EVENT</string></dict></array></plist>";

    /// The pages for Bluetooth, the displays, the date, the battery, privacy and
    /// what opens at login, as the Mac has them.
    fn mac() -> Mac {
        let mac = Mac(tempfile::tempdir().unwrap());
        mac.install("Bluetooth", PAGE, "", "Bluetooth", &[]);
        mac.install("Wi-Fi", PAGE, "", "WiFiSettings", &["Wi\u{2011}Fi"]);
        mac.install("Languages", PAGE, "", "Languages", &[]);
        let seen: &[&str] = &["Language &amp; Region", "Idioma y región"];
        let in_its_files: &[&str] = &["Localization", "Localización"];
        let names = [("CFBundleDisplayName", seen), ("CFBundleName", in_its_files)];
        mac.translate("Languages", "InfoPlist", &names);
        let access = ["Accessibility", "Accesibilidad"];
        mac.install("Access", PAGE, "", "Accessibility", &access);
        mac.install("Displays", PAGE, "", "DisplaysExt", &["Displays", "Pantallas"]);
        mac.install("DateTime", PAGE, "", "", &["Date &amp; Time", "Fecha y\u{a0}hora"]);
        let in_sidebar = "<key>representations</key><array><dict><key>hidden</key><true/></dict>\
            <dict><key>sidebar-name</key><string>TITLE</string></dict></array>";
        mac.install("Battery", PAGE, in_sidebar, "Power", &[]);
        mac.translate("Battery", "Localizable", &[("TITLE", &["Battery", "Batería"])]);
        let privacy = ["Privacy &amp; Security", "Privacidad y seguridad"];
        mac.install("Privacy", PAGE, "", "Privacy", &privacy);
        mac.lists("Privacy", SERVICES);
        let named: [(&str, &[&str]); 8] = [
            // As it is called since macOS 27.
            ("ACCESSIBILITY", &["Device Control and Data Access"]),
            ("BLUETOOTH", &["Bluetooth", "Bluetooth"]),
            ("CAMERA", &["Camera", "Cámara"]),
            ("FILE_ACCESS_COMBINED", &["Files &amp; Folders", "Archivos y carpetas"]),
            ("LISTEN_EVENT", &["Input Monitoring"]),
            ("LOCATION_SERVICES", &["Location Services", "Localización"]),
            ("SCREENANDAUDIOCAPTURE", &["Screen &amp; System Audio Recording"]),
            ("SCREEN_CAPTURE", &["Screen Recording", "Grabación de pantalla"]),
        ];
        mac.translate("Privacy", "Localizable", &named);
        let alt_name = "<key>alt_name</key><string>Login Items &amp; Extensions</string>";
        mac.install("Login", PAGE, alt_name, "", &["Login Items"]);
        mac.install("Tide", "com.apple.wallpaper", "", "Tide", &[]);
        fs::write(mac.0.path().join("Broken.appex"), "").unwrap();
        mac
    }

    impl Mac {
        fn pages(&self) -> Pages {
            Pages::in_folder(self.0.path())
        }

        fn install(&self, id: &str, kind: &str, settings: &str, own: &str, names: &[&str]) {
            let folder = self.0.path().join(format!("{id}.appex/Contents/Resources"));
            fs::create_dir_all(&folder).unwrap();
            let info = format!(
                "<plist version=\"1.0\"><dict><key>CFBundleIdentifier</key><string>org.example.{id}</string>\
                 <key>CFBundleDisplayName</key><string>{own}</string>\
                 <key>EXAppExtensionAttributes</key><dict>\
                 <key>EXExtensionPointIdentifier</key><string>{kind}</string>\
                 <key>SettingsExtensionAttributes</key><dict>{settings}</dict></dict></dict></plist>"
            );
            fs::write(folder.join("../Info.plist"), info).unwrap();
            self.translate(id, "InfoPlist", &[("CFBundleDisplayName", names)]);
        }

        /// Each key in one language after the other.
        fn translate(&self, id: &str, file: &str, keys: &[(&str, &[&str])]) {
            let in_language = |n: usize| {
                let texts = keys.iter().filter_map(|(key, texts)| Some((key, texts.get(n)?)));
                let texts = texts.map(|(key, text)| format!("<key>{key}</key><string>{text}</string>"));
                format!("<key>l{n}</key><dict>{}</dict>", texts.collect::<String>())
            };
            let most = keys.iter().map(|(_, texts)| texts.len()).max().unwrap_or_default();
            let languages: String = (0..most).map(in_language).collect();
            let whole = format!("<plist version=\"1.0\"><dict><key>Origin</key><string/>{languages}</dict></plist>");
            let file = format!("{id}.appex/Contents/Resources/{file}.loctable");
            fs::write(self.0.path().join(file), whole).unwrap();
        }

        fn lists(&self, id: &str, services: &str) {
            let file = format!("{id}.appex/Contents/Resources/TCCServiceList.plist");
            fs::write(self.0.path().join(file), services).unwrap();
        }
    }

    fn id(page: Option<&Page>) -> Option<&str> {
        page.map(|page| &*page.id)
    }

    #[test]
    fn a_page_has_the_names_that_the_mac_gives_it() {
        let pages = mac().pages();
        for (name, page) in [
            ("Bluetooth", "Bluetooth"),
            ("wifi", "Wi-Fi"),
            ("Wi-Fi", "Wi-Fi"),
            ("PANTALLAS", "Displays"),
            ("Date & Time", "DateTime"),
            ("date and time", "DateTime"),
            ("fecha y hora", "DateTime"),
            ("bateria", "Battery"),
            ("Login Items", "Login"),
            ("Login Items & Extensions", "Login"),
        ] {
            assert_eq!(id(pages.called(name)), Some(&*format!("org.example.{page}")), "{name}");
        }
        for name in ["", "Date", "Display", "Tide", "Origin", "y"] {
            assert_eq!(pages.called(name), None, "{name}");
        }
        let page = pages.called("Bluetooth").unwrap();
        assert_eq!(page.link(), "x-apple.systempreferences:org.example.Bluetooth");
    }

    #[test]
    fn settings_of_something_are_the_page_that_has_it_in_its_name() {
        let mac = mac();
        let pages = mac.pages();
        for (subject, page) in [
            ("bluetooth", "Bluetooth"),
            ("display", "Displays"),
            ("pantalla", "Displays"),
            ("date", "DateTime"),
            ("hora", "DateTime"),
            ("date time", "DateTime"),
            ("extension", "Login"),
        ] {
            assert_eq!(
                id(pages.about(subject)),
                Some(&*format!("org.example.{page}")),
                "{subject}"
            );
        }
        for subject in ["", "items", "blue", "bluetoothing"] {
            assert_eq!(pages.about(subject), None, "{subject}");
        }
        mac.install("Zone", PAGE, "", "Time &amp; Place", &[]);
        let pages = mac.pages();
        assert_eq!(pages.about("time"), None, "it could be either");
        assert_eq!(id(pages.about("place")), Some("org.example.Zone"));
    }

    /// The page for privacy has no name for the microphone here.
    #[test]
    fn what_apps_may_do_has_pages_inside_of_the_one_for_privacy() {
        let pages = mac().pages();
        for (subject, place) in [
            ("screen recording", "ScreenCapture"),
            ("Screen & System Audio Recording", "ScreenCapture"),
            ("grabacion de pantalla", "ScreenCapture"),
            ("camara", "Camera"),
            ("files and folders", "FilesAndFolders"),
            ("input monitoring", "ListenEvent"),
            ("localizacion", "LocationServices"),
            ("privacy security screen recording", "ScreenCapture"),
            ("Privacidad y seguridad: Cámara", "Camera"),
            ("camera privacy", "Camera"),
            ("privacy bluetooth", "Bluetooth"),
            ("device control and data access", "Accessibility"),
            ("privacy accessibility", "Accessibility"),
            ("Privacidad y seguridad: Accesibilidad", "Accessibility"),
        ] {
            let there = format!("org.example.Privacy?Privacy_{place}");
            assert_eq!(id(pages.inside(subject)), Some(&*there), "{subject}");
        }
        for subject in [
            "",
            "screen",
            "recording",
            "privacy",
            "accessibility",
            "microphone",
            "displays",
        ] {
            assert_eq!(pages.inside(subject), None, "{subject}");
        }
        for (subject, page) in [
            ("bluetooth", "Bluetooth"),
            ("privacy", "Privacy"),
            ("accesibilidad", "Access"),
        ] {
            let there = format!("org.example.{page}");
            assert_eq!(id(pages.about(subject)), Some(&*there), "{subject}");
        }
        for subject in ["camera", "screen recording", "localizacion"] {
            assert_eq!((pages.about(subject), pages.called(subject)), (None, None), "{subject}");
        }
        let camera = pages.inside("camera").unwrap();
        assert_eq!(
            camera.link(),
            "x-apple.systempreferences:org.example.Privacy?Privacy_Camera"
        );
        assert!(camera.is_called("Cámara") && !camera.is_called("Privacy"));
    }

    #[test]
    fn a_page_holds_those_inside_of_it() {
        let pages = mac().pages();
        let (privacy, camera) = (pages.about("privacy").unwrap(), pages.inside("camera").unwrap());
        assert!(privacy.holds(camera) && !camera.holds(privacy) && !privacy.holds(privacy));
        assert!(!pages.about("bluetooth").unwrap().holds(camera));
        assert!(!camera.holds(pages.inside("input monitoring").unwrap()));
    }

    #[test]
    fn the_window_says_which_page_it_shows() {
        let pages = mac().pages();
        let page = pages.about("login items").unwrap();
        assert!(page.is_called("Login Items") && page.is_called("Login Items & Extensions"));
        assert!(!page.is_called("Extensions") && !page.is_called("") && !page.is_called("Bluetooth"));
    }
}
