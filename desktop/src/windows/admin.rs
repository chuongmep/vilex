//! Apps run as administrator. Windows hides their keys from Vilex, unless Vilex runs as administrator too.

use super::{ffi::*, tray};
use crate::app::{with, App, FrontApp};
use std::{
    cell::Cell,
    ptr::{null, null_mut},
};

const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const TOKEN_QUERY: u32 = 8;
const ERROR_ACCESS_DENIED: u32 = 5;
const ERROR_ALREADY_EXISTS: u32 = 183;

thread_local! {
    /// held while this copy types
    static ONLY_COPY: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// the user was told about apps run as administrator
    static TOLD: Cell<bool> = const { Cell::new(false) };
}

/// Marks this process as the one that types. false: there is another one
pub unsafe fn claim() -> bool {
    let mutex = CreateMutexW(null_mut(), 0, wide("vilex-mot-ban").as_ptr());
    // a copy that runs as administrator does not even let this one look
    if matches!(GetLastError(), ERROR_ALREADY_EXISTS | ERROR_ACCESS_DENIED) {
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
        return false;
    }
    ONLY_COPY.set(mutex);
    true
}

/// What a process may do
enum Rights {
    /// the higher number may send keys to the lower one and see its keys, not the other way around
    Level(u32),
    /// Windows does not even tell
    Hidden,
    Unknown,
}

unsafe fn rights(process: Ptr) -> Rights {
    const TOKEN_INTEGRITY_LEVEL: i32 = 25;
    let mut token = null_mut();
    if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
        return match GetLastError() {
            ERROR_ACCESS_DENIED => Rights::Hidden,
            _ => Rights::Unknown,
        };
    }
    // TOKEN_MANDATORY_LABEL: a pointer to a SID, whose bytes follow in the same buffer
    let mut label = [0usize; 16];
    let (size, mut need) = (size_of_val(&label) as u32, 0);
    let out = label.as_mut_ptr().cast();
    let ok = GetTokenInformation(token, TOKEN_INTEGRITY_LEVEL, out, size, &mut need) != 0;
    CloseHandle(token);
    if !ok {
        return Rights::Unknown;
    }
    let sid = label[0] as Ptr;
    let last = *GetSidSubAuthorityCount(sid) as u32 - 1;
    Rights::Level(*GetSidSubAuthority(sid, last))
}

/// Vilex runs as administrator
pub fn is_admin() -> bool {
    const HIGH: u32 = 0x3000;
    matches!(unsafe { rights(GetCurrentProcess()) }, Rights::Level(n) if n >= HIGH)
}

/// Windows keeps the keys of this window from Vilex
unsafe fn is_out_of_reach(window: Ptr) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return false;
    }
    let theirs = rights(process);
    CloseHandle(process);
    match (rights(GetCurrentProcess()), theirs) {
        (Rights::Level(mine), Rights::Level(theirs)) => theirs > mine,
        (_, theirs) => matches!(theirs, Rights::Hidden),
    }
}

/// Tells the user why nothing happens in this app. Once is enough: the menu has the same choice
pub unsafe fn warn(window: Ptr, app: &FrontApp) {
    // it always runs as administrator, and nobody writes there
    let is_task_manager = app.id == "taskmgr.exe";
    if TOLD.get() || is_task_manager || !is_out_of_reach(window) {
        return;
    }
    TOLD.set(tray::explain_admin(&app.name));
}

/// Starts Vilex again with administrator rights, or without them. Windows asks the user first. It lasts until Vilex
/// quits: the file is in a folder any program may write to, so it must not get these rights by itself at login
pub unsafe fn switch() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe = exe.to_string_lossy();
    // the desktop runs without these rights, and so does what it opens
    let (verb, file, args) = if is_admin() {
        ("open", "explorer.exe".into(), format!("\"{exe}\""))
    } else {
        ("runas", exe.to_string(), "--an".into())
    };
    with(App::save_words);
    // the new copy takes this place as soon as it starts
    CloseHandle(ONLY_COPY.replace(null_mut()));
    let (verb, file, args) = (wide(verb), wide(&file), wide(&args));
    const SW_SHOWNORMAL: i32 = 1;
    let started = ShellExecuteW(
        null_mut(),
        verb.as_ptr(),
        file.as_ptr(),
        args.as_ptr(),
        null(),
        SW_SHOWNORMAL,
    );
    if started > 32 {
        PostQuitMessage(0);
    } else {
        claim();
    }
}
