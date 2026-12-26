//! The texts of all languages, out of their files, for `mod written` in `lib.rs`.

use std::path::Path;
use std::{env, fs};

use dardo_translate::Languages;

fn main() {
    println!("cargo::rerun-if-changed=texts");
    let languages = Languages::read(Path::new("texts")).expect("the files with the texts are here");
    for mistake in languages.check() {
        // Of a translation. English is in its place, and a test says it too.
        println!("cargo::warning={mistake}");
    }
    let folder = env::var("OUT_DIR").expect("cargo says where");
    fs::write(Path::new(&folder).join("texts.rs"), dardo_translate::rust(&languages)).expect("the folder is ours");
}
