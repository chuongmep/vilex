//! Windows: a keyboard hook, text fixes with SendInput, an icon in the tray.
//! A single process that loads nothing into other apps, except in VS Code if the user asks for it, see service.rs.

mod admin;
mod classic;
mod ffi;
mod keyboard;
mod password;
mod service;
mod text;
mod tray;
mod window;

pub use keyboard::{is_running, window_title};
pub use window::{close, framed, minimize, resize, window};

use crate::{
    app::{with, App},
    ui,
};
use ffi::*;
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use tray::TrayAction;

/// Class name of the hidden window, so that copies of Vilex can find each other
const CLASS: &str = "Vilex";
/// A key tap just finished. wparam 1: Ctrl+Shift, 0: Shift
const WM_TAP: u32 = 0x8002;
/// The settings may have changed. wparam 1: the icon must be redrawn for sure, 2: the service for VS Code was added or
/// removed
const WM_SYNC: u32 = 0x8003;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Vilex";

/// --an: open at login, without showing the window
pub fn run(arg: Option<&str>) {
    if let Some(change @ (service::ADD | service::REMOVE)) = arg {
        let done = service::change(change == service::ADD);
        std::process::exit(!done as i32);
    }
    unsafe { start(arg != Some("--an")) }
}

unsafe fn start(show: bool) {
    // a copy is already running: the same file only opens the window,
    // a different file means an old version, stop it so this one takes over
    if !admin::claim() {
        if !take_over() {
            return ui::run();
        }
        admin::claim();
    }
    with(|_| ()); // load the model before the first key
    password::watch_password_fields();
    tray::create();
    if !keyboard::hook() {
        show_hook_error();
        tray::tray(TrayAction::Remove);
        return;
    }
    tray::start_watching();
    keyboard::watch_front_window();
    service::activate(true);
    if show {
        ui::open();
    }
    let mut msg: Msg = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        DispatchMessageW(&msg);
    }
    with(App::save_words);
    service::activate(false);
    tray::tray(TrayAction::Remove);
}

unsafe fn show_hook_error() {
    const MB_ICONERROR: u32 = 0x10;
    let text = if with(|a| a.english()) {
        "Could not listen to the keyboard. Close other Vietnamese keyboards and open Vilex again."
    } else {
        "Không bắt được bàn phím. Hãy tắt bộ gõ khác rồi mở lại."
    };
    let (text, title) = (wide(text), wide("Vilex"));
    MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR);
}

/// Stops a Vilex running from another file. false: there is none, or it could not be stopped
unsafe fn take_over() -> bool {
    const SYNCHRONIZE: u32 = 0x10_0000;
    const WAIT_MS: u32 = 3000;
    let hwnd = FindWindowW(wide(CLASS).as_ptr(), null());
    if hwnd.is_null() {
        return false;
    }
    let mut pid = 0;
    let thread = GetWindowThreadProcessId(hwnd, &mut pid);
    let old = keyboard::program(pid);
    let mine = keyboard::program(std::process::id());
    if old.is_empty() || old.eq_ignore_ascii_case(&mine) {
        return false;
    }
    let process = OpenProcess(SYNCHRONIZE, 0, pid);
    if process.is_null() {
        return false;
    }
    // the old copy saves its learned words, then exits by itself
    PostThreadMessageW(thread, WM_QUIT, 0, 0);
    let gone = WaitForSingleObject(process, WAIT_MS) == 0;
    CloseHandle(process);
    // open at login must also use this copy
    if gone && login() == Some(true) {
        set_login(true);
    }
    gone
}

/// The settings window tells the running input method to read the files again
pub fn changed() {
    unsafe {
        let hwnd = FindWindowW(wide(CLASS).as_ptr(), null());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_SYNC, 0, 0);
        }
    }
}

// ---- open at login

pub fn login() -> Option<bool> {
    const RRF_RT_REG_SZ: u32 = 2;
    let (key, name) = (wide(RUN_KEY), wide(RUN_NAME));
    let error = unsafe {
        RegGetValueW(
            HKCU,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    Some(error == 0)
}

pub fn set_login(on: bool) {
    const REG_SZ: u32 = 1;
    let (key, name) = (wide(RUN_KEY), wide(RUN_NAME));
    if !on {
        unsafe { RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr()) };
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let command = wide(&format!("\"{}\" --an", exe.display()));
    let bytes = 2 * command.len() as u32;
    unsafe {
        RegSetKeyValueW(
            HKCU,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            command.as_ptr(),
            bytes,
        )
    };
}

// ---- Windows needs no permission

pub fn allowed() -> Option<bool> {
    None
}

pub fn ask_permission() {}

pub fn needs_override() -> bool {
    false
}
