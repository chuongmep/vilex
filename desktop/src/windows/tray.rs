//! The tray icon, the menu, and the hidden window that receives every message of the input method.

use super::service::State;
use super::{admin, ffi::*, keyboard, login, service, set_login, CLASS, WM_SYNC, WM_TAP};
use crate::{
    app::{icon_at, with, App, Item, Mode, Tap, DOUBLE_MS},
    ui,
};
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use vilex_core::typer::Edit;

/// Message of the tray icon
const WM_TRAY: u32 = 0x8001;
/// The user clicked the message shown by explain_admin
const NIN_BALLOONUSERCLICK: u32 = 0x405;
const WATCH_TIMER: usize = 1;
const WATCH_EVERY_MS: u32 = 5000;
/// Runs once after Tap::Wait
const TAP_TIMER: usize = 2;
/// Side of the icon, in pixels
const SIDE: usize = 32;

/// What to do with the tray icon. The values are the NIM_ codes of Windows
#[derive(Clone, Copy)]
pub enum TrayAction {
    Add = 0,
    Update = 1,
    Remove = 2,
}

thread_local! {
    static WINDOW: Cell<Ptr> = const { Cell::new(null_mut()) };
    static ICON: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// Code of the message that the taskbar was rebuilt, when the icon must be added again
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// The input method's hidden window. The hook posts here what to do after it has answered Windows
pub fn window() -> Ptr {
    WINDOW.get()
}

/// Creates the hidden window and the icon
pub unsafe fn create() {
    let instance = GetModuleHandleW(null());
    let class = wide(CLASS);
    RegisterClassW(&WndClass {
        style: 0,
        proc: on_message,
        cls_extra: 0,
        wnd_extra: 0,
        instance,
        icon: null_mut(),
        cursor: null_mut(),
        brush: null_mut(),
        menu: null(),
        name: class.as_ptr(),
    });
    WINDOW.set(CreateWindowExW(
        0,
        class.as_ptr(),
        class.as_ptr(),
        0,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        instance,
        null_mut(),
    ));
    TASKBAR_CREATED.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
    // these come from programs with fewer rights when Vilex runs as administrator
    const MSGFLT_ALLOW: u32 = 1;
    for message in [WM_SYNC, WM_TRAY, TASKBAR_CREATED.get()] {
        ChangeWindowMessageFilterEx(WINDOW.get(), message, MSGFLT_ALLOW, null_mut());
    }
    tray(TrayAction::Add);
}

/// Checks every few seconds whether the hook was removed and which window is in front
pub unsafe fn start_watching() {
    SetTimer(WINDOW.get(), WATCH_TIMER, WATCH_EVERY_MS, null_mut());
}

unsafe extern "system" fn on_message(hwnd: Ptr, msg: u32, wparam: usize, lparam: isize) -> isize {
    match msg {
        // Ctrl+Shift turns on or off, a tap on Shift changes the word
        WM_TAP if wparam == Tap::Toggle as usize => choose(Item::On),
        WM_TAP if wparam == Tap::Wait as usize => {
            SetTimer(hwnd, TAP_TIMER, DOUBLE_MS, null_mut());
        }
        WM_TAP => switch(App::switch),
        WM_TIMER if wparam == TAP_TIMER => {
            KillTimer(hwnd, TAP_TIMER);
            switch(App::switch_after_wait);
        }
        WM_SYNC => {
            if wparam == 2 {
                service::activate(true);
            }
            if with(App::sync) || wparam == 1 {
                tray(TrayAction::Update);
            }
        }
        WM_TRAY => match lparam as u32 & 0xffff {
            // a double click counts as two clicks, so the on or off state stays the same
            WM_LBUTTONUP => choose(Item::On),
            WM_LBUTTONDBLCLK => ui::open(),
            WM_RBUTTONUP => show_menu(hwnd),
            // the only message with a balloon is the one about administrator rights
            NIN_BALLOONUSERCLICK => admin::switch(),
            _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
        },
        WM_TIMER if wparam == WATCH_TIMER => {
            keyboard::rehook_if_removed();
            // Windows does not tell when an app run as administrator comes to the front
            keyboard::follow_front_window();
        }
        WM_ENDSESSION => with(App::save_words),
        _ if msg == TASKBAR_CREATED.get() && msg != 0 => tray(TrayAction::Add),
        _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
    }
    0
}

/// Changes the last word to its next reading
unsafe fn switch(change: fn(&mut App) -> Option<Edit>) {
    // a window may have come up by itself after the last key
    keyboard::follow_front_window();
    if service::switch() {
        return;
    }
    if let Some(edit) = with(change) {
        keyboard::send(&edit, None);
    }
}

unsafe fn choose(item: Item) {
    match item {
        Item::Quit => PostQuitMessage(0),
        Item::Settings => return ui::open(),
        Item::Login => set_login(login() == Some(false)),
        Item::Admin => return admin::switch(),
        Item::VsCode => return service::ask_to_change(),
        _ => with(|a| a.toggle(item)),
    }
    tray(TrayAction::Update);
}

unsafe fn show_menu(hwnd: Ptr) {
    const MF_CHECKED: u32 = 8;
    const MF_SEPARATOR: u32 = 0x800;
    const TPM_NONOTIFY: u32 = 0x80;
    const TPM_RETURNCMD: u32 = 0x100;

    let menu = CreatePopupMenu();
    let vs_code = service::state();
    for &item in Item::ALL {
        if item == Item::VsCode && vs_code == State::Missing {
            continue;
        }
        if item.starts_group() {
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        let checked = match item {
            Item::Login => login() == Some(true),
            Item::Admin => admin::is_admin(),
            Item::VsCode => vs_code == State::On,
            _ => with(|a| a.checked(item)),
        };
        let flags = if checked { MF_CHECKED } else { 0 };
        let mut label = with(|a| a.label(item));
        if item == Item::VsCode && vs_code == State::Old {
            label += if with(|a| a.english()) {
                ": update"
            } else {
                ": cập nhật"
            };
        }
        let label = wide(&label);
        AppendMenuW(menu, flags, item as usize, label.as_ptr());
    }
    let mut at = Point { x: 0, y: 0 };
    GetCursorPos(&mut at);
    SetForegroundWindow(hwnd); // so that a click outside closes the menu
    let flags = TPM_RETURNCMD | TPM_NONOTIFY;
    let id = TrackPopupMenu(menu, flags, at.x, at.y, 0, hwnd, null_mut());
    DestroyMenu(menu);
    if let Some(item) = Item::from_id(id as usize) {
        choose(item);
    }
}

pub unsafe fn tray(action: TrayAction) {
    const NIF_MESSAGE: u32 = 1;
    const NIF_ICON: u32 = 2;
    const NIF_TIP: u32 = 4;

    let (mode, english, skipping) = with(|a| (a.mode(), a.english(), a.is_skipping()));
    let mut data: NotifyIcon = zeroed();
    data.size = size_of::<NotifyIcon>() as u32;
    data.hwnd = WINDOW.get();
    data.id = 1;
    data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.callback = WM_TRAY;
    data.icon = create_icon(mode);
    let tip = wide(match (mode, english) {
        (Mode::Viet, false) => "Vilex: đang bật. Bấm đúp để mở cửa sổ",
        (Mode::Viet, true) => "Vilex is on. Double-click to open",
        (Mode::Off, false) => "Vilex: đang gõ tiếng Anh. Bấm để gõ tiếng Việt",
        (Mode::Off, true) => "Vilex is typing English. Click for Vietnamese",
        (Mode::Paused, false) if skipping => "Vilex: đang tắt trong ứng dụng này",
        (Mode::Paused, true) if skipping => "Vilex is off in this app",
        (Mode::Paused, false) => "Vilex: tạm dừng, máy đang dùng bộ gõ khác",
        (Mode::Paused, true) => "Vilex is paused for another input method",
    });
    data.tip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(action as u32, &data);
    let old = ICON.replace(data.icon);
    if !old.is_null() {
        DestroyIcon(old);
    }
}

/// Shows a message at the icon: this app runs as administrator, and a click opens Vilex that way too.
/// false: Windows did not take it, for example because the taskbar is not ready yet
pub unsafe fn explain_admin(app: &str) -> bool {
    const NIF_INFO: u32 = 0x10;
    const NIIF_INFO: u32 = 1;
    let (title, text) = if with(|a| a.english()) {
        (
            format!("Vilex cannot type in {app}"),
            "It runs as administrator, so Windows hides its keys. Click here to open Vilex as administrator too.",
        )
    } else {
        (
            format!("Vilex chưa gõ được trong {app}"),
            "Ứng dụng này chạy quyền quản trị nên Windows giấu phím với Vilex. Bấm vào đây để mở Vilex bằng quyền quản trị.",
        )
    };
    let mut data: NotifyIcon = zeroed();
    data.size = size_of::<NotifyIcon>() as u32;
    data.hwnd = WINDOW.get();
    data.id = 1;
    data.flags = NIF_INFO;
    data.info_flags = NIIF_INFO;
    // both end with a 0
    let copy = |to: &mut [u16], from: &str| {
        let room = to.len() - 1;
        for (to, from) in to[..room].iter_mut().zip(from.encode_utf16()) {
            *to = from;
        }
    };
    copy(&mut data.title, &title);
    copy(&mut data.info, text);
    Shell_NotifyIconW(TrayAction::Update as u32, &data) != 0
}

/// Letter V on red when on, letter E on gray when off, two bars when paused
pub unsafe fn create_icon(mode: Mode) -> Ptr {
    let mask = [0u8; SIDE * SIDE / 8];
    CreateIcon(
        GetModuleHandleW(null()),
        SIDE as i32,
        SIDE as i32,
        1,
        32,
        mask.as_ptr(),
        icon_pixels(mode).as_ptr(),
    )
}

/// Four bytes per pixel: blue, green, red, alpha
fn icon_pixels(mode: Mode) -> Vec<u8> {
    const CENTER: f32 = (SIDE as f32 - 1.0) / 2.0;
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            pixels.extend(match icon_at(mode, x as f32 - CENTER, y as f32 - CENTER) {
                Some(true) => [255; 4],
                None => [0; 4],
                _ if mode == Mode::Viet => [0x1e, 0x28, 0xb8, 255],
                _ => [0x70, 0x70, 0x70, 255],
            });
        }
    }
    pixels
}
