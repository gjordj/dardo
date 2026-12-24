//! The newer version starts. If it does not, or ends before it has settled, the
//! old one comes back.

use std::io;
use std::path::Path;
use std::time::Duration;

use freefall_system::Reopen;

/// The app moves the note when it starts, and takes it away once it has settled.
/// Whoever moves it has the last word. The names are those of `folder.rs`.
const OR_ELSE: &str = r#"
sleep "$2"
cd "$(dirname "$1")" || exit
begun="begun-${1##*/installed-}"
[ -e "$begun" ] && sleep "$2"
if mv "$1" skipped.json; then old=other; elif mv "$begun" skipped.json; then old=before; else exit 0; fi
mkdir -p failed && mv "$app" failed && { mv "$old"/*.app "$app" || mv failed/*.app "$app"; }
"$open" -g "$app"
"#;

/// `note`: what was left for it, in the folder of the updates. `patience`: how
/// long it may take to start, and as long again to settle, in whole seconds.
pub fn start(reopen: &Reopen, app: &Path, note: &Path, patience: Duration) -> io::Result<()> {
    let patience = patience.as_secs().to_string();
    reopen.open(app, OR_ELSE, &[note.as_ref(), patience.as_ref()])
}
