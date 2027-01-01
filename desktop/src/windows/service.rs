//! VS Code, where a text service types in place of the keyboard hook. See the folder tsf.
//!
//! VS Code does not tell which text a click lands in, but it tells a text service. The service is a DLL that Windows loads
//! into every app, so it is there only when the user asks for it, and an administrator has to agree. The hook still sees
//! each key first and says whether the service types: not with English on, in the terminal or in Vim. Without the
//! service, or when it does not answer, the hook types in VS Code like anywhere else.

use super::{ffi::*, tray, WM_SYNC};
use crate::app::with;
use std::{
    cell::Cell,
    fs,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

/// Empty when this build has no service, see build.rs
static DLL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/vilex_tsf.dll"));

// the same as in tsf/src/talk.rs
const CLASS: &str = "VilexTsf1";
const WM_ON: u32 = 0x8001;
const WM_SWITCH: u32 = 0x8002;
const WM_SHORTCUT: u32 = 0x8003;

/// Where Windows notes the DLL of the service
const SERVER: &str =
    r"Software\Classes\CLSID\{6F0F5A3E-2C0B-4B0E-9B61-7A1D5F0C8E21}\InprocServer32";
/// Arguments of Vilex when it runs as administrator only to add or remove the service
pub const ADD: &str = "--them-vscode";
pub const REMOVE: &str = "--go-vscode";

/// The window whose cursor is in an editor of VS Code, 0 if none. The thread of password.rs keeps it
pub static EDITOR: AtomicUsize = AtomicUsize::new(0);

/// The service was let into the apps
pub static ACTIVE: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// the window of the service told last, and what it was told
    static TOLD: Cell<(Ptr, bool)> = const { Cell::new((null_mut(), false)) };
    /// the last key was Esc
    static ESCAPED: Cell<bool> = const { Cell::new(false) };
}

// ---- typing

/// The window of the service on the thread of this app window, null if there is none
unsafe fn find(app: Ptr) -> Ptr {
    const HWND_MESSAGE: Ptr = -3isize as Ptr;
    let thread = GetWindowThreadProcessId(app, null_mut());
    let class = wide(CLASS);
    let mut found = null_mut();
    loop {
        found = FindWindowExW(HWND_MESSAGE, found, class.as_ptr(), null());
        if found.is_null() || GetWindowThreadProcessId(found, null_mut()) == thread {
            return found;
        }
    }
}

/// Before each key: tells the service in the window in use whether it types. true: it does, and the hook must not.
/// The message comes before the key, because Windows hands out posted messages first
pub unsafe fn follow(front: Ptr, viet: bool) -> bool {
    let (told, was_on) = TOLD.get();
    let on = viet && EDITOR.load(Relaxed) == front as usize;
    // the service was told to stay quiet when it started
    if !on && !was_on {
        return false;
    }
    let service = find(front);
    if service != told || on != was_on {
        if !told.is_null() && was_on {
            PostMessageW(told, WM_ON, 0, 0);
        }
        let on = on && !service.is_null();
        if on && PostMessageW(service, WM_ON, 1, tray::window() as isize) == 0 {
            TOLD.set((null_mut(), false));
            return false;
        }
        TOLD.set((service, on));
        let who = if on { "service" } else { "hook" };
        with(|a| a.diagnose(&format!("VS Code: the {who} types")));
    }
    TOLD.get().1
}

/// The switch key was tapped. true: the service changes the word
pub unsafe fn switch() -> bool {
    let (service, on) = TOLD.get();
    on && PostMessageW(service, WM_SWITCH, 0, 0) != 0
}

/// A key on its way to VS Code while the service types. VS Code does not hand shortcuts to the service. With more than one
/// cursor it tells what stands before one of them only, and a fix there would change the text at the others
pub unsafe fn tell_shortcut(vk: u16, ctrl: bool, alt: bool, shift: bool) {
    const VK_UP: u16 = 0x26;
    const VK_DOWN: u16 = 0x28;
    const VK_END: u16 = 0x23;
    const VK_HOME: u16 = 0x24;
    const VK_F2: u16 = 0x71;
    let is = |letter: u8| vk == letter as u16;
    // the first Esc may only close a list
    let escaped = ESCAPED.replace(vk == VK_ESCAPE);
    let cursors = match vk {
        VK_ESCAPE if escaped => 0,
        VK_ESCAPE => 2,
        VK_UP | VK_DOWN if ctrl && alt => 1,
        VK_F2 if ctrl => 1,
        _ if ctrl && (is(b'D') || shift && is(b'L')) => 1,
        VK_HOME | VK_END if ctrl => 0,
        _ if ctrl && is(b'A') => 0,
        _ if ctrl || alt => 2,
        _ => return,
    };
    PostMessageW(TOLD.get().0, WM_SHORTCUT, cursors, 0);
}

// ---- adding and removing

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// this build has no service
    Missing,
    Off,
    /// the one of another version of Vilex. It goes on typing
    Old,
    On,
}

pub fn state() -> State {
    match installed() {
        _ if DLL.is_empty() => State::Missing,
        None => State::Off,
        Some(path) if Some(&path) == own_place().as_ref() => State::On,
        Some(_) => State::Old,
    }
}

/// The DLL that Windows knows, if it is there
fn installed() -> Option<PathBuf> {
    const RRF_RT_REG_SZ: u32 = 2;
    let (key, mut path) = (wide(SERVER), [0u16; 512]);
    let mut size = size_of_val(&path) as u32;
    let out = path.as_mut_ptr().cast();
    let no_name = null();
    let error = unsafe {
        RegGetValueW(
            HKLM,
            key.as_ptr(),
            no_name,
            RRF_RT_REG_SZ,
            null_mut(),
            out,
            &mut size,
        )
    };
    let len = path.iter().position(|c| *c == 0).unwrap_or(0);
    let path = PathBuf::from(String::from_utf16_lossy(&path[..len]));
    (error == 0 && path.is_file()).then_some(path)
}

/// Only administrators may write there: Windows loads the DLL into their apps too
fn folder() -> Option<PathBuf> {
    Some(Path::new(&std::env::var_os("ProgramFiles")?).join("Vilex"))
}

/// Each version has a folder of its own, because apps keep the old DLL open
fn own_place() -> Option<PathBuf> {
    // FNV-1a
    let hash = |sum: u32, byte: &u8| (sum ^ *byte as u32).wrapping_mul(0x0100_0193);
    let version = DLL.iter().fold(0x811c_9dc5, hash);
    Some(
        folder()?
            .join(format!("{version:08x}"))
            .join("vilex-tsf.dll"),
    )
}

/// Calls a function of the DLL that takes at most one number and returns an HRESULT
unsafe fn call(dll: &Path, name: &[u8], number: i32) -> bool {
    type Function = unsafe extern "system" fn(i32) -> i32;
    let module = LoadLibraryW(wide(&dll.to_string_lossy()).as_ptr());
    if module.is_null() {
        return false;
    }
    let function = GetProcAddress(module, name.as_ptr());
    !function.is_null() && std::mem::transmute::<Ptr, Function>(function)(number) >= 0
}

/// Lets the service into the apps of this session, or takes it out again
pub fn activate(on: bool) {
    let Some(dll) = installed().filter(|_| !DLL.is_empty()) else {
        return;
    };
    // Windows ignores this from the thread that has the windows of Vilex
    let change = std::thread::spawn(move || unsafe { call(&dll, b"VilexActivate\0", on as i32) });
    let done = change.join().unwrap_or(false);
    ACTIVE.store(on && done, Relaxed);
    let word = if done { "ok" } else { "failed" };
    with(|a| a.diagnose(&format!("service for VS Code, on {on}: {word}")));
}

/// Asks Windows to run this program as administrator, which then adds or removes the service
pub unsafe fn ask_to_change() {
    let argument = match state() {
        State::Missing => return,
        State::On => REMOVE,
        State::Off | State::Old => ADD,
    };
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    const US: usize = 0x0409_0409;
    if argument == ADD && GetKeyboardLayout(0) as usize & 0xffff_ffff != US {
        return explain_layout();
    }
    if argument == REMOVE {
        activate(false);
    }
    let (verb, file, args) = (wide("runas"), wide(&exe.to_string_lossy()), wide(argument));
    const SW_HIDE: i32 = 0;
    let (file, args) = (file.as_ptr(), args.as_ptr());
    let started = ShellExecuteW(null_mut(), verb.as_ptr(), file, args, null(), SW_HIDE) > 32;
    if !started && argument == REMOVE {
        activate(true);
    }
}

/// The service takes the place of a keyboard layout, and only knows one
unsafe fn explain_layout() {
    const MB_ICONINFORMATION: u32 = 0x40;
    let text = if with(|a| a.english()) {
        "This works only with the keyboard English (United States), layout US. Choose it in Windows Settings, then open Vilex again."
    } else {
        "Phần này chỉ chạy với bàn phím English (United States), kiểu US. Hãy chọn bàn phím đó trong Settings của Windows rồi mở lại Vilex."
    };
    let (text, title) = (wide(text), wide("Vilex"));
    MessageBoxW(
        null_mut(),
        text.as_ptr(),
        title.as_ptr(),
        MB_ICONINFORMATION,
    );
}

/// Runs as administrator. false: it did not work
pub fn change(add: bool) -> bool {
    let done = if add { put_in() } else { take_out() };
    // the Vilex that types turns the service on
    unsafe {
        let window = FindWindowW(wide(super::CLASS).as_ptr(), null());
        if !window.is_null() {
            PostMessageW(window, WM_SYNC, 2, 0);
        }
    }
    done.is_some()
}

fn put_in() -> Option<()> {
    let dll = own_place().filter(|_| !DLL.is_empty())?;
    let place = dll.parent()?;
    fs::create_dir_all(place).ok()?;
    // an app may have the same version open already
    if fs::read(&dll).ok().as_deref() != Some(DLL) {
        fs::write(&dll, DLL).ok()?;
    }
    fs::write(place.join("model.bin"), crate::app::MODEL).ok()?;
    if !unsafe { call(&dll, b"DllRegisterServer\0", 0) } {
        return None;
    }
    clear(Some(place));
    Some(())
}

fn take_out() -> Option<()> {
    let done = unsafe { call(&installed()?, b"DllUnregisterServer\0", 0) };
    clear(None);
    done.then_some(())
}

/// Deletes the other versions. What an app still has open goes when Windows starts next time
fn clear(keep: Option<&Path>) {
    let Some(folder) = folder() else { return };
    for place in fs::read_dir(&folder).into_iter().flatten().flatten() {
        let place = place.path();
        if Some(place.as_path()) == keep {
            continue;
        }
        for name in ["vilex-tsf.dll", "model.bin"] {
            remove(&place.join(name));
        }
        remove(&place);
    }
    if keep.is_none() {
        remove(&folder);
    }
}

fn remove(path: &Path) {
    const MOVEFILE_DELAY_UNTIL_REBOOT: u32 = 4;
    let gone = if path.is_dir() {
        fs::remove_dir(path)
    } else {
        fs::remove_file(path)
    };
    if gone.is_err() && path.exists() {
        let path = wide(&path.to_string_lossy());
        unsafe { MoveFileExW(path.as_ptr(), null(), MOVEFILE_DELAY_UNTIL_REBOOT) };
    }
}
