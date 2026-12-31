//! How the desktop app reaches this service: a hidden window on the thread that types.
//! The desktop app sees every key first, and tells here whether this service handles it.

use crate::service;
use std::cell::Cell;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::*;

/// Another number means other messages: a desktop app that does not know them types the way it does everywhere else.
/// The same as in desktop/src/windows/service.rs
const CLASS: PCWSTR = w!("VilexTsf1");
/// wparam 1: this service types, 0: it does not. lparam: a window of the desktop app
const ON: u32 = WM_APP + 1;
/// The switch key was tapped
const SWITCH: u32 = WM_APP + 2;
/// A shortcut or Esc comes next, and VS Code does not hand it to this service.
/// wparam 1: it adds a cursor, 0: it leaves only one, 2: neither
const SHORTCUT: u32 = WM_APP + 3;

thread_local! {
    /// a window of the desktop app, while it wants this service to type
    static APP: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    /// the last such window
    static LAST: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
}

pub struct Window(HWND);

impl Window {
    pub fn open() -> Option<Window> {
        let instance = crate::register::own_module().ok()?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            hInstance: instance,
            lpszClassName: CLASS,
            ..Default::default()
        };
        let parent = Some(HWND_MESSAGE);
        let (style, more) = (WINDOW_STYLE(0), WINDOW_EX_STYLE(0));
        unsafe {
            // fails if another thread did it already
            RegisterClassW(&class);
            CreateWindowExW(
                more,
                CLASS,
                CLASS,
                style,
                0,
                0,
                0,
                0,
                parent,
                None,
                Some(instance),
                None,
            )
        }
        .ok()
        .map(Window)
    }

    /// Off as well when the desktop app is gone
    pub fn is_on(&self) -> bool {
        let app = APP.get();
        !app.is_invalid() && unsafe { IsWindow(Some(app)) }.as_bool()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        APP.set(HWND::default());
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

unsafe extern "system" fn on_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        ON if wparam.0 == 1 => {
            let app = HWND(lparam.0 as _);
            if LAST.replace(app) != app {
                service::start_anew();
            }
            APP.set(app)
        }
        ON => {
            service::leave();
            APP.set(HWND::default());
        }
        SWITCH => service::next_reading(),
        SHORTCUT => service::shortcut(match wparam.0 {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }),
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }
    LRESULT(0)
}
