//! For whoever writes the texts of a language. `docs/languages.md` says how it goes.

use std::path::Path;
use std::process::ExitCode;
use std::{env, fs, io};

use dardo_translate::{Asked, Languages};

const TEXTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../language/texts");
const HOW: &str = "\
dardo-translate lacks FOLDER [CODE]...  writes there, for each language, a file with what it lacks
                --without TABLE         but not of this table of en.toml, such as learn
                --news COUNT            and of what is new only so many versions, the newest ones
dardo-translate put [FOLDER]            puts the files that are filled in back in their place
dardo-translate macos FOLDER            writes there what macOS shows of the app, for its package";

fn main() -> ExitCode {
    let words: Vec<String> = env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words[..] {
        ["lacks", folder, ref rest @ ..] => match asked(rest) {
            Some((codes, asked)) => lacks(Path::new(folder), &codes, asked),
            None => {
                eprintln!("{HOW}");
                return ExitCode::FAILURE;
            }
        },
        ["put"] => put(None),
        ["put", folder] => put(Some(Path::new(folder))),
        ["macos", folder] => macos(Path::new(folder)),
        _ => {
            eprintln!("{HOW}");
            return ExitCode::FAILURE;
        }
    };
    match done {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// The codes of the languages, and which texts. `None`: nobody understands that.
fn asked<'a>(mut words: &[&'a str]) -> Option<(Vec<&'a str>, Asked<'a>)> {
    let (mut codes, mut asked) = (vec![], Asked::default());
    while let [word, rest @ ..] = words {
        words = match (*word, rest) {
            ("--without", [table, rest @ ..]) => {
                asked.without.push(table);
                rest
            }
            ("--news", [count, rest @ ..]) => {
                asked.news = Some(count.parse().ok()?);
                rest
            }
            (word, _) if word.starts_with('-') => return None,
            (code, rest) => {
                codes.push(code);
                rest
            }
        };
    }
    // Who names a variant looks for what differs.
    asked.every = !codes.is_empty();
    Some((codes, asked))
}

/// `codes`: only these. None are all.
fn lacks(folder: &Path, codes: &[&str], asked: Asked) -> io::Result<bool> {
    let all = Languages::read(Path::new(TEXTS))?;
    fs::create_dir_all(folder)?;
    let meant = |code: &str| codes.is_empty() || codes.contains(&code);
    for language in all.all().iter().skip(1).filter(|language| meant(&language.code)) {
        match all.lacks(language, &asked) {
            Some((count, file)) => {
                fs::write(folder.join(format!("{}.toml", language.code)), file)?;
                println!("{}: {count}", language.code);
            }
            None => println!("{}: it has them all", language.code),
        }
    }
    Ok(true)
}

/// Every file is written once more, with nothing in it that English has not.
fn put(filled: Option<&Path>) -> io::Result<bool> {
    let all = Languages::read(Path::new(TEXTS))?;
    let mut is_right = true;
    for language in all.all().iter().skip(1) {
        let name = format!("{}.toml", language.code);
        let new = filled.map(|folder| folder.join(&name)).filter(|file| file.exists());
        let new = new.map_or(Ok(String::new()), fs::read_to_string)?;
        let (file, mistakes) = all.put(language, &new);
        fs::write(Path::new(TEXTS).join(name), file)?;
        for mistake in mistakes {
            is_right = false;
            eprintln!("{mistake}");
        }
    }
    let left = Languages::read(Path::new(TEXTS))?.check();
    left.iter().for_each(|mistake| eprintln!("{mistake}"));
    Ok(is_right && left.is_empty())
}

/// `resources`: the folder of the app with that name.
fn macos(resources: &Path) -> io::Result<bool> {
    for language in Languages::read(Path::new(TEXTS))?.for_macos() {
        let folder = resources.join(format!("{}.lproj", language.code));
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("InfoPlist.strings"), &language.reasons)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_languages_are_asked_for_some_of_it() {
        let (codes, first) = asked(&["fr", "--without", "learn", "de", "--news", "3"]).unwrap();
        assert_eq!(codes, ["fr", "de"]);
        assert_eq!(
            (first.every, &*first.without, first.news),
            (true, &["learn"][..], Some(3))
        );
        let (codes, all) = asked(&[]).unwrap();
        assert!(codes.is_empty() && !all.every && all.without.is_empty() && all.news.is_none());
        for wrong in [
            &["--news"][..],
            &["--news", "some"],
            &["--without"],
            &["--with", "learn"],
        ] {
            assert!(asked(wrong).is_none(), "{wrong:?}");
        }
    }
}
