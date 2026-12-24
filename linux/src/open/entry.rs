//! One `.desktop` file: what the app in it is called, whether it is offered on
//! this desktop, and the words that start it.

use std::path::Path;

use dardo_console::places::App;

/// The user's language and desktop.
pub struct Here {
    /// As the keys of the files have them, the best first.
    languages: Vec<String>,
    desktops: Vec<String>,
}

pub struct Entry {
    pub app: App,
    /// It stands among the apps of the desktop.
    pub is_app: bool,
    /// It is a page of the settings, which often stands nowhere.
    pub is_page: bool,
}

impl Here {
    /// `language` as in `es_ES.UTF-8`, `desktops` as in `ubuntu:GNOME`.
    pub fn new(language: &str, desktops: &str) -> Here {
        let whole = language.split(['.', '@']).next().unwrap_or_default();
        let short = whole.split('_').next().unwrap_or_default();
        let mut languages = vec![whole.to_owned(), short.to_owned()];
        languages.retain(|language| !language.is_empty());
        languages.dedup();
        let desktops = desktops.split(':').map(String::from).collect();
        Here { languages, desktops }
    }
}

impl Entry {
    /// `None`: nobody could open it here by itself.
    pub fn read(id: &str, file: &Path, text: &str, here: &Here) -> Option<Entry> {
        let is = |key: &str| value(text, key).as_deref() == Some("true");
        let list = |key: &str| value(text, key).unwrap_or_default();
        let has_this = |key: &str| {
            list(key)
                .split(';')
                .any(|name| here.desktops.iter().any(|own| own == name))
        };
        let is_for_here = (list("OnlyShowIn").is_empty() || has_this("OnlyShowIn")) && !has_this("NotShowIn");
        // One for a terminal would need a terminal first.
        if value(text, "Type")? != "Application" || is("Hidden") || is("Terminal") || !is_for_here {
            return None;
        }
        let program = words(&value(text, "Exec")?).into_iter().next()?;
        let translated = |key: &str| {
            let own = here
                .languages
                .iter()
                .find_map(|language| value(text, &format!("{key}[{language}]")));
            own.into_iter().chain(value(text, key)).collect::<Vec<String>>()
        };
        let mut names = translated("Name");
        names.dedup();
        let own = [Some(id), id.rsplit('.').next(), program.rsplit('/').next()];
        let mut also: Vec<String> = own.into_iter().flatten().map(String::from).collect();
        also.extend(value(text, "StartupWMClass"));
        also.extend(translated("GenericName"));
        Some(Entry {
            is_app: !is("NoDisplay") && !names.is_empty(),
            is_page: list("Categories").split(';').any(|kind| kind == "Settings"),
            app: App {
                names,
                also,
                start: file.to_string_lossy().into_owned(),
            },
        })
    }
}

/// The program and its words, without a file or a link to open with it.
pub fn command(text: &str, app: &App) -> Option<Vec<String>> {
    let words = words(&value(text, "Exec")?)
        .into_iter()
        .filter_map(|word| filled(&word, app));
    Some(words.collect()).filter(|words: &Vec<String>| !words.is_empty())
}

/// `%c` is its name, `%k` its file, and `%%` a sign. Every other code is for
/// what there is none of.
fn filled(word: &str, app: &App) -> Option<String> {
    let mut filled = String::new();
    let mut letters = word.chars();
    let mut is_code = false;
    while let Some(letter) = letters.next() {
        if letter != '%' {
            filled.push(letter);
            continue;
        }
        is_code = true;
        match letters.next() {
            Some('c') => filled += app.name(),
            Some('k') => filled += &app.start,
            Some('%') => filled.push('%'),
            _ => {}
        }
    }
    (!filled.is_empty() || !is_code).then_some(filled)
}

/// Of the first group, which is that of the app. The others are its actions.
fn value(text: &str, key: &str) -> Option<String> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "[Desktop Entry]")
        .skip(1);
    let own = lines.by_ref().take_while(|line| !line.starts_with('['));
    let mut values = own.filter_map(|line| line.split_once('='));
    let (_, value) = values.find(|(name, _)| name.trim_end() == key)?;
    Some(unescaped(value.trim_start()))
}

fn unescaped(value: &str) -> String {
    let mut text = String::new();
    let mut letters = value.chars();
    while let Some(letter) = letters.next() {
        if letter != '\\' {
            text.push(letter);
            continue;
        }
        match letters.next() {
            Some('s') => text.push(' '),
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            Some('\\') => text.push('\\'),
            other => text.extend(['\\'].into_iter().chain(other)),
        }
    }
    text
}

/// Parted at the spaces, but for those between quotes.
fn words(line: &str) -> Vec<String> {
    let mut words = vec![];
    let mut word: Option<String> = None;
    let mut is_quoted = false;
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '"' => {
                is_quoted = !is_quoted;
                word.get_or_insert_default();
            }
            '\\' if is_quoted => word.get_or_insert_default().extend(letters.next()),
            ' ' | '\t' if !is_quoted => words.extend(word.take()),
            letter => word.get_or_insert_default().push(letter),
        }
    }
    words.extend(word);
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<Entry> {
        let text =
            format!("# a comment\n[Desktop Entry]\nType=Application\n{text}\n[Desktop Action new]\nName=Another\n");
        let here = Here::new("es_MX.UTF-8@euro", "ubuntu:GNOME");
        Entry::read("org.example.Editor", Path::new("/a/editor.desktop"), &text, &here)
    }

    #[test]
    fn an_app_has_its_names_in_the_language_of_the_user_and_in_english() {
        let names = "Name=Text Editor\nName[es]=Editor de texto\nName[fr]=Éditeur\nGenericName[es]=Editor";
        let entry = read(&format!("{names}\nExec=/usr/bin/gedit --new %U\nStartupWMClass=Gedit")).unwrap();
        assert_eq!(entry.app.names, ["Editor de texto", "Text Editor"]);
        assert_eq!(
            entry.app.also,
            ["org.example.Editor", "Editor", "gedit", "Gedit", "Editor"]
        );
        assert_eq!(entry.app.start, "/a/editor.desktop");
        assert!(entry.is_app && !entry.is_page);
        let of_the_country = read("Name=A\nName[es]=B\nName[es_MX]=C\nExec=a").unwrap();
        assert_eq!(of_the_country.app.names, ["C", "A"]);
    }

    #[test]
    fn only_what_the_desktop_offers_opens() {
        let app = "Name=A\nExec=a";
        for (more, offered) in [
            ("", true),
            ("OnlyShowIn=KDE;GNOME;", true),
            ("OnlyShowIn=KDE;", false),
            ("NotShowIn=GNOME;", false),
            ("NotShowIn=KDE;", true),
            ("Hidden=true", false),
            ("Terminal=true", false),
            ("NoDisplay=true", false),
        ] {
            let entry = read(&format!("{app}\n{more}"));
            assert_eq!(entry.is_some_and(|entry| entry.is_app), offered, "{more}");
        }
        assert!(read("Name=A").is_none());
        // A page of the settings is offered inside of them.
        let page = read("Name=Sound\nExec=settings sound\nNoDisplay=true\nCategories=GNOME;Settings;").unwrap();
        assert!(page.is_page && !page.is_app);
    }

    #[test]
    fn a_command_is_parted_as_the_file_quotes_it() {
        let app = App {
            names: vec!["My App".into()],
            start: "/a/b.desktop".into(),
            ..App::default()
        };
        for (exec, words) in [
            ("app", &["app"][..]),
            ("app %u --new %F", &["app", "--new"]),
            (
                "\"/opt/My App/app\" \"a \\\"b\\\" \\$c\"",
                &["/opt/My App/app", "a \"b\" $c"],
            ),
            (
                "env A=1  app --at=%k --name %c 100%%",
                &["env", "A=1", "app", "--at=/a/b.desktop", "--name", "My App", "100%"],
            ),
            ("app \"\"", &["app", ""]),
            ("C:\\\\app\\s1", &["C:\\app", "1"]),
        ] {
            let text = format!("[Desktop Entry]\nExec={exec}\n");
            assert_eq!(command(&text, &app).unwrap(), words, "{exec}");
        }
        assert_eq!(command("[Desktop Entry]\nExec=\n", &app), None);
    }
}
