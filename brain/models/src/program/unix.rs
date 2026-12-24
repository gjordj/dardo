//! What macOS and Linux say of a file, and where programs lie there.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use dardo_kernel::config::Env;

/// How to run, and in which language.
const KEPT: [&str; 8] = [
    "HOME",
    "USER",
    "LOGNAME",
    "SHELL",
    "TMPDIR",
    "LANG",
    "TERM",
    "__CF_USER_TEXT_ENCODING",
];

pub fn keeps(name: &str) -> bool {
    KEPT.contains(&name) || name.starts_with("LC_")
}

/// Where programs of the user are installed.
pub fn usual(env: &Env) -> Vec<PathBuf> {
    let home = env.home();
    let in_home = |folders: &[&str]| folders.iter().map(|f| home.join(f)).collect::<Vec<_>>();
    let mut usual = in_home(&[".local/bin"]);
    usual.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    usual.extend(in_home(&[".npm-global/bin", ".bun/bin", ".volta/bin", ".cargo/bin"]));
    usual.extend(node_versions(&home));
    usual
}

/// `~/.nvm/versions/node/*/bin`, the newest names first.
fn node_versions(home: &Path) -> Vec<PathBuf> {
    let versions = fs::read_dir(home.join(".nvm/versions/node"));
    let mut folders: Vec<PathBuf> = versions
        .into_iter()
        .flatten()
        .flatten()
        .map(|v| v.path().join("bin"))
        .collect();
    folders.sort_unstable_by(|a, b| b.cmp(a));
    folders
}

/// The places in a folder where a program called so can be.
pub fn called(name: &str, folder: &Path) -> Vec<PathBuf> {
    vec![folder.join(name)]
}

/// Those of a program: its own folder, and the one it really lives in, for an npm
/// install starts with `#!/usr/bin/env node`.
pub fn lives_in(program: &Path) -> Vec<PathBuf> {
    let real = program.canonicalize().ok();
    let both = [Some(program), real.as_deref()].into_iter().flatten();
    both.filter_map(Path::parent).map(Path::to_owned).collect()
}

pub fn of_the_system(_: &Env) -> Vec<PathBuf> {
    ["/usr/bin", "/bin", "/usr/sbin", "/sbin"].map(PathBuf::from).into()
}

/// Owned by root or this user, and nobody else may write to it.
pub fn only_ours(path: &Path) -> bool {
    /// wheel and admin: their members can act as root anyway. Homebrew's
    /// folder is writable by admins.
    const TRUSTED_GROUPS: [u32; 2] = [0, 80];
    path.metadata().is_ok_and(|info| {
        (info.uid() == 0 || info.uid() == rustix::process::getuid().as_raw())
            && info.mode() & 0o002 == 0
            && (info.mode() & 0o020 == 0 || TRUSTED_GROUPS.contains(&info.gid()))
    })
}

pub fn can_run(path: &Path) -> bool {
    rustix::fs::access(path, rustix::fs::Access::EXEC_OK).is_ok()
}
