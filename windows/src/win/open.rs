//! What the Start menu lists, and to open it. What it is all called is in
//! [`crate::apps`].

use std::path::PathBuf;
use std::thread::{self, JoinHandle};

use dardo_console::backend::{Desk, Window, Windows};
use dardo_console::places::{App, Folder, Place, Places};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_MOUSE, MOUSEINPUT, SendInput};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music,
    FOLDERID_Pictures, FOLDERID_Profile, FOLDERID_Public, FOLDERID_Videos, IEnumShellItems, IShellItem,
    KF_FLAG_DEFAULT, SHGetKnownFolderItem, SHGetKnownFolderPath, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, IsIconic, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow,
};
use windows::core::{GUID, HSTRING, PWSTR};

use super::{probe, terminal};
use crate::apps;
use crate::keys::EXTRA_INFO;

/// Wherever the user has moved them, as to OneDrive.
const FOLDERS: [(Folder, GUID); 8] = [
    (Folder::Home, FOLDERID_Profile),
    (Folder::Desktop, FOLDERID_Desktop),
    (Folder::Documents, FOLDERID_Documents),
    (Folder::Downloads, FOLDERID_Downloads),
    (Folder::Pictures, FOLDERID_Pictures),
    (Folder::Music, FOLDERID_Music),
    (Folder::Videos, FOLDERID_Videos),
    (Folder::Public, FOLDERID_Public),
];

/// `ShellExecuteW` says with a number up to this one that it did not work.
const FAILED: isize = 32;

#[derive(Default)]
pub struct WinDesk {
    /// What opens now, until Windows says how that went.
    starts: Option<JoinHandle<Result<(), String>>>,
}

impl Desk for WinDesk {
    fn places(&mut self) -> Places {
        Places {
            folders: FOLDERS
                .iter()
                .filter_map(|(folder, id)| Some((*folder, path_of(id)?)))
                .collect(),
            apps: in_its_own_apartment(|| start_menu().unwrap_or_default())
                .join()
                .unwrap_or_default(),
            pages: apps::pages(),
        }
    }

    fn start(&mut self, place: &Place) -> Result<(), String> {
        may_come_forward();
        let target = HSTRING::from(apps::target(place));
        self.starts = Some(in_its_own_apartment(move || {
            // SAFETY: a text that lives as long as the call, and nothing else.
            let said = unsafe { ShellExecuteW(None, None, &target, None, None, SW_SHOWNORMAL) };
            match said.0 as isize {
                code @ ..=FAILED => Err(format!("Windows says {code}")),
                _ => Ok(()),
            }
        }));
        Ok(())
    }

    fn trouble(&mut self) -> Option<String> {
        let ended = self.starts.take_if(|starts| starts.is_finished())?;
        ended
            .join()
            .unwrap_or_else(|_| Err("Windows did not say why".into()))
            .err()
    }

    fn windows(&mut self) -> Option<Windows> {
        // SAFETY: it only reads which one it is.
        let front = unsafe { GetForegroundWindow() }.0 as isize;
        let raw = probe::raw_windows().into_iter().filter(apps::is_to_work_in);
        let all: Vec<Window> = raw.map(|raw| window(raw.hwnd)).collect();
        Some(Windows {
            front: (front != 0).then_some(front as u64),
            all,
        })
    }

    fn terminal(&mut self) -> Option<u64> {
        terminal::window().map(|window| window.0 as u64)
    }

    fn bring(&mut self, window: u64) {
        let window = probe::hwnd(window as isize);
        may_come_forward();
        // SAFETY: a window that is gone by now makes them fail, and nothing else.
        // Whether it came is seen afterwards.
        unsafe {
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let _ = SetForegroundWindow(window);
        }
    }
}

fn window(raw: isize) -> Window {
    let (pid, _) = probe::owner_of(probe::hwnd(raw));
    let path = probe::image_path(pid);
    Window {
        id: raw as u64,
        program: path.iter().map(|path| apps::program_at(path).to_owned()).collect(),
        title: probe::title(raw),
    }
}

/// Windows lets only that program bring a window to the front which sent the
/// last input, and what it starts then. This input moves and presses nothing.
fn may_come_forward() {
    let nothing = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwExtraInfo: EXTRA_INFO,
                ..MOUSEINPUT::default()
            },
        },
    };
    // SAFETY: one record that is whole.
    unsafe { SendInput(&[nothing], size_of::<INPUT>() as i32) };
}

/// On a thread of its own: much of the shell works in a single-threaded
/// apartment only, and the session has the other kind.
fn in_its_own_apartment<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> JoinHandle<T> {
    thread::spawn(move || {
        // SAFETY: once on this thread, before anything of COM, and undone at its end.
        let began = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        let done = work();
        if began.is_ok() {
            // SAFETY: `work` has given back all that it had of COM.
            unsafe { CoUninitialize() };
        }
        done
    })
}

/// All that the Start menu can start, of the Store and others.
fn start_menu() -> windows::core::Result<Vec<App>> {
    let mut found = vec![];
    // SAFETY: calls of the shell with what they gave before.
    unsafe {
        let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)?;
        let items: IEnumShellItems = folder.BindToHandler(None, &BHID_EnumItems)?;
        let mut next = [None];
        while items.Next(&mut next, None).is_ok()
            && let Some(item) = next[0].take()
        {
            let name = item
                .GetDisplayName(SIGDN_NORMALDISPLAY)
                .ok()
                .and_then(|name| taken(name));
            let id = item
                .GetDisplayName(SIGDN_PARENTRELATIVEPARSING)
                .ok()
                .and_then(|id| taken(id));
            found.extend(name.zip(id).map(|(name, id)| apps::app(&name, &id)));
        }
    }
    Ok(found)
}

fn path_of(folder: &GUID) -> Option<PathBuf> {
    // SAFETY: a number that lives as long as the call; the text is ours.
    unsafe { taken(SHGetKnownFolderPath(folder, KF_FLAG_DEFAULT, None).ok()?) }.map(PathBuf::from)
}

/// # Safety
/// `text` is one that Windows made for whoever asked, and nobody else frees it.
unsafe fn taken(text: PWSTR) -> Option<String> {
    // SAFETY: see above. It ends with a zero.
    unsafe {
        let own = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast_const().cast()));
        own
    }
}
