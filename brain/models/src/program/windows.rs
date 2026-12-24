//! What Windows says of a file, and where programs lie there. Who else may
//! change it is decided in `rights`.

use std::fs::OpenOptions;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf, Prefix};
use std::ptr::null_mut;

use dardo_kernel::config::{Env, is_same_name};
use windows::Win32::Foundation::{HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::{ConvertSidToStringSidW, GetSecurityInfo, SE_FILE_OBJECT};
use windows::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACL, DACL_SECURITY_INFORMATION, GetAce, GetTokenInformation, OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, READ_CONTROL};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::core::{Owned, PWSTR, Result};

use super::rights::{self, Entry};

/// Without them a program opens no connection, and finds neither a folder for
/// what is temporary nor the one of the user.
const KEPT: [&str; 13] = [
    "SystemRoot",
    "SystemDrive",
    "windir",
    "ComSpec",
    "PATHEXT",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "USERNAME",
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "ProgramFiles",
];

pub fn keeps(name: &str) -> bool {
    KEPT.iter().any(|kept| is_same_name(kept, name, true))
}

/// Where the installer of Claude Code puts it, and npm its scripts.
pub fn usual(env: &Env) -> Vec<PathBuf> {
    let of_npm = env.get("APPDATA").map(|folder| Path::new(folder).join("npm"));
    [env.home().join(".local").join("bin")]
        .into_iter()
        .chain(of_npm)
        .collect()
}

/// The places in a folder where a program called so can be. Of Claude Code npm
/// puts only scripts there, which need a shell, and the program itself below.
pub fn called(name: &str, folder: &Path) -> Vec<PathBuf> {
    let file = format!("{name}.exe");
    let mut places = vec![folder.join(&file)];
    if name == "claude" {
        places.push(folder.join(r"node_modules\@anthropic-ai\claude-code\bin").join(file));
    }
    places
}

pub fn lives_in(program: &Path) -> Vec<PathBuf> {
    program.parent().map(Path::to_owned).into_iter().collect()
}

pub fn of_the_system(env: &Env) -> Vec<PathBuf> {
    let windows = PathBuf::from(env.get("SystemRoot").unwrap_or(r"C:\Windows"));
    vec![windows.join("System32"), windows]
}

/// Windows starts no other file by itself.
pub fn can_run(path: &Path) -> bool {
    path.extension().is_some_and(|it| it.eq_ignore_ascii_case("exe"))
}

/// Of a link this is about itself: who may change where it leads can be somebody
/// else than who may change what is there.
pub fn only_ours(path: &Path) -> bool {
    let is_here = !is_on_another_computer(path);
    is_here
        && me()
            .and_then(|me| Ok((me, rights_of(path)?)))
            .is_ok_and(|(me, (owner, list))| rights::only_ours(&me, &owner, list.as_deref()))
}

/// Its administrators are others than ours.
fn is_on_another_computer(path: &Path) -> bool {
    let Some(Component::Prefix(start)) = path.components().next() else {
        return false;
    };
    matches!(start.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
}

/// Who owns a file or a folder, and its list of rights, if it has one.
fn rights_of(path: &Path) -> Result<(String, Option<Vec<Entry>>)> {
    let file = OpenOptions::new()
        .access_mode(READ_CONTROL.0)
        // The first opens a folder as well, the second a link itself.
        .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
        .open(path)?;
    let (mut owner, mut list) = (PSID::default(), null_mut::<ACL>());
    let mut whole = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the file is open until the end, and all that is written to is ours.
    // `owner` and `list` are parts of `whole`, which goes after both were read.
    unsafe {
        GetSecurityInfo(
            HANDLE(file.as_raw_handle()),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            Some(&mut list),
            None,
            Some(&mut whole),
        )
        .ok()?;
        let _whole = Owned::new(HLOCAL(whole.0));
        let entries = match list.is_null() {
            true => None,
            false => Some(entries(list)?),
        };
        Ok((number_of(owner)?, entries))
    }
}

/// # Safety
///
/// `list` is one that Windows gave, and still there.
unsafe fn entries(list: *const ACL) -> Result<Vec<Entry>> {
    // SAFETY: Windows counts what is in it, and an entry that can be read has its
    // rights and a number of somebody behind its head.
    unsafe {
        let count = u32::from((*list).AceCount);
        let entry = |n| {
            let mut entry = null_mut();
            GetAce(list, n, &mut entry)?;
            let entry = entry.cast::<ACCESS_ALLOWED_ACE>();
            let head = (*entry).Header;
            let (rights, whose) = match rights::can_be_read(head.AceType) {
                true => ((*entry).Mask, number_of(PSID((&raw mut (*entry).SidStart).cast()))?),
                false => (0, String::new()),
            };
            Ok(Entry {
                kind: head.AceType,
                flags: head.AceFlags,
                rights,
                whose,
            })
        };
        (0..count).map(entry).collect()
    }
}

/// The user that this program runs as.
fn me() -> Result<String> {
    // For a TOKEN_USER and, behind it, the longest number there can be.
    let mut about = [0u64; 16];
    let (mut token, mut length) = (HANDLE::default(), 0);
    // SAFETY: what is written to is ours, large enough and in line for a
    // TOKEN_USER, and the number in it lies in the same place.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        let room = size_of_val(&about) as u32;
        GetTokenInformation(*token, TokenUser, Some(about.as_mut_ptr().cast()), room, &mut length)?;
        number_of((*about.as_ptr().cast::<TOKEN_USER>()).User.Sid)
    }
}

/// As "S-1-5-18".
///
/// # Safety
///
/// `who` is a number that Windows gave, or null.
unsafe fn number_of(who: PSID) -> Result<String> {
    let mut text = PWSTR::null();
    // SAFETY: Windows makes the text, and it is let go once it was copied.
    unsafe {
        ConvertSidToStringSidW(who, &mut text)?;
        let _text = Owned::new(HLOCAL(text.0.cast()));
        Ok(text.to_string()?)
    }
}

/// On a real Windows, whose own `icacls` gives rights away.
#[cfg(test)]
mod tests {
    use std::fs::{self, create_dir_all};
    use std::os::windows::fs::symlink_file;
    use std::process::Command;
    use std::time::Duration;

    use super::*;
    use crate::program::Programs;
    use crate::testing::env;

    const EVERYBODY: &str = "*S-1-1-0";

    fn windows() -> String {
        std::env::var("SystemRoot").unwrap()
    }

    /// A program of Windows itself, by another name in a folder of the user's.
    fn tool(folder: &Path, name: &str) -> PathBuf {
        create_dir_all(folder).unwrap();
        let path = folder.join(name);
        fs::copy(Path::new(&windows()).join(r"System32\whoami.exe"), &path).unwrap();
        path
    }

    fn icacls(path: &Path, args: &[&str]) {
        let done = Command::new("icacls").arg(path).args(args).output().unwrap();
        assert!(done.status.success(), "{args:?}: {done:?}");
    }

    fn found(programs: &Programs, name: &str) -> Option<PathBuf> {
        programs.find(name, None).map(|program| program.path().to_owned())
    }

    #[test]
    fn it_knows_who_the_user_is_and_whose_windows_is() {
        let me = me().unwrap();
        assert!(me.starts_with("S-1-"), "{me}");
        let folder = Path::new(&windows()).join("System32");
        for path in [folder.join("cmd.exe"), folder, windows().into()] {
            let (owner, list) = rights_of(&path).unwrap();
            assert!(only_ours(&path), "{path:?} of {owner}: {list:?}");
        }
        assert!(!only_ours(Path::new(r"C:\no such folder")));
        assert!(!only_ours(Path::new(r"\\localhost\C$\Windows")), "over the network");
    }

    #[test]
    fn a_program_others_can_change_is_refused() {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().join("bin");
        let path = tool(&bin, "tool.exe");
        let programs = Programs::only(&env(&[]), vec![bin.clone()]);
        let list = |path: &Path| rights_of(path).unwrap();
        assert_eq!(
            found(&programs, "tool"),
            Some(path.clone()),
            "{:?} {:?}",
            list(&path),
            list(&bin)
        );
        for of in [&path, &bin] {
            icacls(of, &["/grant", &format!("{EVERYBODY}:(RX)")]);
            assert_eq!(
                found(&programs, "tool"),
                Some(path.clone()),
                "everybody may look: {of:?}"
            );
            for right in ["(W)", "(M)", "(F)", "(WDAC)", "(D)"] {
                icacls(of, &["/grant:r", &format!("{EVERYBODY}:{right}")]);
                assert_eq!(found(&programs, "tool"), None, "{right} {of:?}");
            }
            icacls(of, &["/remove", EVERYBODY]);
            assert_eq!(found(&programs, "tool"), Some(path.clone()), "as before: {of:?}");
        }
    }

    #[test]
    fn a_link_is_as_safe_as_what_it_points_to_and_as_itself() {
        let home = tempfile::tempdir().unwrap();
        let path = tool(&home.path().join("bin"), "tool.exe");
        let links = home.path().join("links");
        create_dir_all(&links).unwrap();
        let link = links.join("tool.exe");
        if symlink_file(&path, &link).is_err() {
            eprintln!("skipped: Windows lets only administrators and developers make a link");
            return;
        }
        let programs = Programs::only(&env(&[]), vec![links]);
        assert_eq!(found(&programs, "tool"), Some(link.clone()));
        // `/L`: of the link itself.
        icacls(&link, &["/grant", &format!("{EVERYBODY}:(W)"), "/L"]);
        assert_eq!(found(&programs, "tool"), None, "the link");
        icacls(&link, &["/remove", EVERYBODY, "/L"]);
        icacls(&path, &["/grant", &format!("{EVERYBODY}:(W)")]);
        assert_eq!(found(&programs, "tool"), None, "what it points to");
    }

    /// By its installer, by npm and by a folder on PATH, which Windows calls Path.
    #[test]
    fn claude_code_is_found_where_it_is_put() {
        let home = tempfile::tempdir().unwrap();
        let at = |folder: &str| home.path().join(folder);
        let vars = [
            ("USERPROFILE", home.path().to_path_buf()),
            ("APPDATA", at("AppData")),
            ("Path", at("tools")),
        ];
        let vars = vars.each_ref().map(|(name, path)| (*name, path.to_str().unwrap()));
        let claude = || found(&Programs::new(&env(&vars)), "claude");
        assert_eq!(claude(), None);
        // Each comes before the one above it here.
        const BY_NPM: &str = r"node_modules\@anthropic-ai\claude-code\bin";
        for folder in [
            format!(r"tools\{BY_NPM}"),
            "tools".into(),
            format!(r"AppData\npm\{BY_NPM}"),
            r".local\bin".into(),
        ] {
            // Beside what npm puts there, which is no program.
            create_dir_all(at(&folder)).unwrap();
            fs::write(at(&folder).join("claude.cmd"), "@exit 1").unwrap();
            let path = tool(&at(&folder), "claude.exe");
            assert_eq!(claude(), Some(path));
        }
    }

    #[test]
    fn only_a_program_can_run() {
        let home = tempfile::tempdir().unwrap();
        let programs = Programs::only(&env(&[]), vec![]);
        for (name, can) in [
            ("tool.exe", true),
            ("TOOL2.EXE", true),
            ("tool.cmd", false),
            ("tool", false),
        ] {
            let path = tool(home.path(), name);
            let chosen = programs.find("tool", path.to_str());
            assert_eq!(chosen.is_some(), can, "{name}");
        }
    }

    #[tokio::test]
    async fn it_gets_its_settings_and_never_a_key() {
        let home = tempfile::tempdir().unwrap();
        let secret = "sk-test-not-real";
        let root = windows();
        let vars = env(&[
            ("USERPROFILE", home.path().to_str().unwrap()),
            ("SYSTEMROOT", &root),
            ("Path", r"C:\evil"),
            ("claude_config_dir", r"C:\x"),
            ("ANTHROPIC_API_KEY", secret),
            ("DARDO_BRAIN_TOKEN", secret),
        ]);
        let system = Path::new(&root).join("System32");
        let cmd = Programs::only(&vars, vec![system.clone()]).find("cmd", None).unwrap();
        let limit = Duration::from_secs(20);
        let done = cmd.run(&["/d", "/c", "set&cd"], limit).await.unwrap();
        let text = String::from_utf8_lossy(&done.stdout).into_owned();
        // Cargo's variables stand for whatever the brain itself was started with.
        for kept_from_it in [secret, "evil", "CARGO_"] {
            assert!(!text.contains(kept_from_it), "{text}");
        }
        let has = |line: &str| text.lines().any(|it| it.eq_ignore_ascii_case(line));
        assert!(has(&format!("SystemRoot={root}")), "{text}");
        assert!(has(r"CLAUDE_CONFIG_DIR=C:\x"), "{text}");
        assert!(has(&format!("PATH={};{root}", system.display())), "{text}");
        // The last line is where it runs. Windows may write its name in two ways.
        let real = |path: &str| Path::new(path).canonicalize().ok();
        let runs_in = text.lines().last().and_then(real);
        assert_eq!(runs_in, real(home.path().to_str().unwrap()), "{text}");
    }
}
