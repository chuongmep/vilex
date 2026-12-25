//! Windows: hook bàn phím, sửa chữ bằng SendInput, biểu tượng ở khay.
//! Một tiến trình duy nhất, không nạp gì vào ứng dụng khác.

mod ffi;
mod keyboard;
mod password;
mod tray;
mod window;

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

/// Tên lớp của cửa sổ ẩn, để các bản Vilex tìm thấy nhau
const CLASS: &str = "Vilex";
/// Chạm phím vừa xong. wparam 1: Ctrl+Shift, 0: Shift
const WM_TAP: u32 = 0x8002;
/// Cài đặt có thể vừa đổi. wparam 1: chắc chắn phải vẽ lại biểu tượng
const WM_SYNC: u32 = 0x8003;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_NAME: &str = "Vilex";

/// --an: mở cùng máy, không hiện cửa sổ
pub fn run(arg: Option<&str>) {
    unsafe { start(arg != Some("--an")) }
}

unsafe fn start(show: bool) {
    const ERROR_ALREADY_EXISTS: u32 = 183;
    CreateMutexW(null_mut(), 0, wide("vilex-mot-ban").as_ptr());
    // đã có một bản đang chạy: cùng tệp thì chỉ mở cửa sổ,
    // khác tệp thì đó là bản cũ, tắt nó để bản này gõ thay
    if GetLastError() == ERROR_ALREADY_EXISTS && !take_over() {
        return ui::run();
    }
    with(|_| ()); // nạp mô hình trước phím đầu tiên
    password::watch_password_fields();
    tray::create();
    if !keyboard::hook() {
        show_hook_error();
        tray::tray(TrayAction::Remove);
        return;
    }
    tray::start_watching();
    if show {
        ui::open();
    }
    let mut msg: Msg = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        DispatchMessageW(&msg);
    }
    with(App::save_words);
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

/// Tắt bản Vilex chạy từ tệp khác. false: không có bản nào khác, hoặc không tắt được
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
    // bản cũ lưu từ đã học rồi tự thoát
    PostThreadMessageW(thread, WM_QUIT, 0, 0);
    let gone = WaitForSingleObject(process, WAIT_MS) == 0;
    CloseHandle(process);
    // mở cùng máy cũng phải là bản này
    if gone && login() == Some(true) {
        set_login(true);
    }
    gone
}

/// Cửa sổ cài đặt báo cho bộ gõ đang chạy đọc lại tệp
pub fn changed() {
    unsafe {
        let hwnd = FindWindowW(wide(CLASS).as_ptr(), null());
        if !hwnd.is_null() {
            PostMessageW(hwnd, WM_SYNC, 0, 0);
        }
    }
}

// ---- mở cùng máy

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

// ---- Windows không cần cấp quyền

pub fn allowed() -> Option<bool> {
    None
}

pub fn ask_permission() {}
