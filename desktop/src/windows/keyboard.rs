//! Keyboard and mouse hooks: receive keys, fix text with SendInput.

use super::{ffi::*, password::in_password_field, tray, WM_SYNC, WM_TAP};
use crate::app::{fills_in_text, with, App, FrontApp, Key, Mod, Tap, CLEAR};
use std::{
    cell::Cell,
    mem::size_of,
    ptr::{null, null_mut},
};
use vilex_core::typer::Edit;

/// Marks keys sent by the input method itself, so they are not handled again
const MAGIC: usize = 0x6774_6875;
/// If keys or mouse are used while the hook stays silent longer than this, the hook was removed
const SILENCE_MS: i32 = 3000;
/// Scan code of the backspace key
const BACK_SCAN: u16 = 0x0E;

thread_local! {
    static HOOKS: Cell<[Ptr; 2]> = const { Cell::new([null_mut(); 2]) };
    /// when Windows last called the hook, from GetTickCount
    static HEARD: Cell<u32> = const { Cell::new(0) };
    /// the window that received keys last time
    static FRONT: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// the window in use belongs to an app that fills in text
    static FILLS_IN: Cell<bool> = const { Cell::new(false) };
}

// ---- setting the hooks

/// Sets the keyboard and mouse hooks, replacing old ones if any.
/// Sets the new hook before removing the old one, so no key gets through
pub unsafe fn hook() -> bool {
    const WH_KEYBOARD_LL: i32 = 13;
    const WH_MOUSE_LL: i32 = 14;
    let instance = GetModuleHandleW(null());
    let new = [
        SetWindowsHookExW(WH_KEYBOARD_LL, on_key, instance, 0),
        SetWindowsHookExW(WH_MOUSE_LL, on_mouse, instance, 0),
    ];
    if new.iter().any(|hook| hook.is_null()) {
        unhook(new);
        return false;
    }
    unhook(HOOKS.replace(new));
    HEARD.set(GetTickCount());
    true
}

unsafe fn unhook(hooks: [Ptr; 2]) {
    for hook in hooks {
        if !hook.is_null() {
            UnhookWindowsHookEx(hook);
        }
    }
}

/// Windows silently removes a hook that answers slowly, as under heavy load or after waking up, and reports nothing.
/// If keys or mouse are used and the hook is not called, set it again. Keys to a window run as administrator also
/// skip the hook: setting it again then does no harm
pub unsafe fn rehook_if_removed() {
    let mut last = LastInput {
        size: size_of::<LastInput>() as u32,
        time: 0,
    };
    if GetLastInputInfo(&mut last) == 0 {
        return;
    }
    if last.time.wrapping_sub(HEARD.get()) as i32 > SILENCE_MS {
        hook();
    }
}

unsafe extern "system" fn on_key(code: i32, wparam: usize, lparam: isize) -> isize {
    HEARD.set(GetTickCount());
    if code == 0 {
        let event = &*(lparam as *const KeyEvent);
        let down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        if event.extra != MAGIC && handle_key(event, down) {
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn on_mouse(code: i32, wparam: usize, lparam: isize) -> isize {
    HEARD.set(GetTickCount());
    let pressed = matches!(
        wparam as u32,
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN
    );
    if code == 0 && pressed {
        with(|a| a.press(Key::Other));
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

// ---- reading keys

/// true: block this key
unsafe fn handle_key(event: &KeyEvent, down: bool) -> bool {
    // let Shift through too, so that a tap on Shift does not change text in a password box.
    // Forget the current word, so that nothing is deleted by mistake after leaving the box
    if in_password_field() {
        with(|a| {
            a.typer.forget();
            a.not_a_tap();
        });
        return false;
    }
    let front = follow_front_window();
    if down {
        let other = uses_other_ime(front);
        if with(|a| a.yield_to_system(other)) {
            PostMessageW(tray::window(), WM_SYNC, 1, 0);
        }
    }
    let vk = event.vk as u16;
    let modifier = match vk {
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT => Some(Mod::Shift),
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => Some(Mod::Ctrl),
        _ => None,
    };
    if let Some(modifier) = modifier {
        if [VK_MENU, VK_LWIN, VK_RWIN]
            .into_iter()
            .any(|vk| is_held(vk))
        {
            with(|a| a.mod_key_in_shortcut(modifier, down));
            return false;
        }
        // done after the key is fully released, so the app does not see Shift together with backspace
        if let Some(tap) = with(|a| a.mod_key(modifier, down)) {
            PostMessageW(tray::window(), WM_TAP, (tap == Tap::Toggle) as usize, 0);
        }
        return false;
    }
    if !down {
        return false;
    }
    if matches!(vk, VK_CAPITAL | VK_NUMLOCK | VK_SCROLL) {
        with(App::not_a_tap);
        return false;
    }

    let shortcut = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(|vk| is_held(vk));
    let key = match vk {
        _ if shortcut => Key::Other,
        VK_BACK => Key::Backspace,
        VK_TAB | VK_RETURN => Key::Close,
        _ => typed_char(event, front).map_or(Key::Other, Key::Char),
    };
    let resend = matches!(key, Key::Close);
    let Some(edit) = with(|a| a.press(key)) else {
        return false;
    };
    send(&edit, resend.then_some((vk, event.scan as u16)));
    true
}

/// The window in use. If it is not the one of the last key, the word being typed stays behind there:
/// changing it now would delete text in the new window
pub unsafe fn follow_front_window() -> Ptr {
    let front = GetForegroundWindow();
    if FRONT.replace(front) != front {
        with(|a| a.typer.forget());
        let path = program_of_window(front);
        FILLS_IN.set(fills_in_text(&path));
        // the tray menu acts on the app before it, so the taskbar and the menu itself do not count
        if front != tray::window() && !is_taskbar(front) && with(|a| a.enter_app(front_app(&path)))
        {
            PostMessageW(tray::window(), WM_SYNC, 1, 0);
        }
    }
    front
}

/// Follows the window in use without waiting for a key, so the icon and the menu are right as soon as it changes
pub unsafe fn watch_front_window() {
    const EVENT_SYSTEM_FOREGROUND: u32 = 3;
    const WINEVENT_OUTOFCONTEXT: u32 = 0; // loads nothing into other apps
    let event = EVENT_SYSTEM_FOREGROUND;
    let flags = WINEVENT_OUTOFCONTEXT;
    SetWinEventHook(event, event, null_mut(), on_foreground, 0, 0, flags);
    follow_front_window();
}

unsafe extern "system" fn on_foreground(_: Ptr, _: u32, _: Ptr, _: i32, _: i32, _: u32, _: u32) {
    follow_front_window();
}

unsafe fn is_taskbar(window: Ptr) -> bool {
    let mut buffer = [0u16; 64];
    let len = GetClassNameW(window, buffer.as_mut_ptr(), buffer.len() as i32);
    let class = String::from_utf16_lossy(&buffer[..len.max(0) as usize]);
    matches!(
        class.as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
    )
}

/// path: the executable. None: Vilex itself, or unknown
unsafe fn front_app(path: &str) -> Option<FrontApp> {
    let own = program(std::process::id());
    if path.is_empty() || path.eq_ignore_ascii_case(&own) {
        return None;
    }
    let file = path.rsplit('\\').next()?;
    let name = file.rsplit_once('.').map_or(file, |(name, _)| name);
    Some(FrontApp {
        id: file.to_lowercase(),
        name: name.into(),
    })
}

unsafe fn is_held(vk: u16) -> bool {
    GetAsyncKeyState(vk as i32) < 0
}

/// The character this key types with the keyboard layout of the window in use
unsafe fn typed_char(event: &KeyEvent, front: Ptr) -> Option<char> {
    /// does not change the system's dead key state
    const KEEP_STATE: u32 = 4;
    let mut state = [0u8; 256];
    let mut buffer = [0u16; 8];
    if is_held(VK_SHIFT) {
        state[VK_SHIFT as usize] = 0x80;
    }
    for lock in [VK_CAPITAL, VK_NUMLOCK] {
        state[lock as usize] = (GetKeyState(lock as i32) & 1) as u8;
    }
    let written = ToUnicodeEx(
        event.vk,
        event.scan,
        state.as_ptr(),
        buffer.as_mut_ptr(),
        buffer.len() as i32,
        KEEP_STATE,
        keyboard_layout(front),
    );
    if written != 1 {
        return None;
    }
    char::from_u32(buffer[0] as u32).filter(|c| !c.is_control())
}

unsafe fn keyboard_layout(window: Ptr) -> Ptr {
    GetKeyboardLayout(GetWindowThreadProcessId(window, null_mut()))
}

/// Whether the window in use is typing with a Chinese, Japanese or Korean input method.
/// The Latin mode of that input method still counts as no
unsafe fn uses_other_ime(front: Ptr) -> bool {
    const CHINESE: usize = 0x04;
    const JAPANESE: usize = 0x11;
    const KOREAN: usize = 0x12;
    const IMC_GETCONVERSIONMODE: usize = 1;
    const IMC_GETOPENSTATUS: usize = 5;
    const IME_CMODE_NATIVE: usize = 1;
    const SMTO_ABORTIFHUNG: u32 = 2;
    const TIMEOUT_MS: u32 = 30;

    let language = keyboard_layout(front) as usize & 0x3ff;
    if !matches!(language, CHINESE | JAPANESE | KOREAN) {
        return false;
    }
    let ime = ImmGetDefaultIMEWnd(front);
    if ime.is_null() {
        return true;
    }
    let ask = |what: usize| {
        let mut answer = 0;
        let ok = SendMessageTimeoutW(
            ime,
            WM_IME_CONTROL,
            what,
            0,
            SMTO_ABORTIFHUNG,
            TIMEOUT_MS,
            &mut answer,
        );
        // no answer: treat it as on
        if ok == 0 {
            1
        } else {
            answer
        }
    };
    ask(IMC_GETOPENSTATUS) != 0 && ask(IMC_GETCONVERSIONMODE) & IME_CMODE_NATIVE != 0
}

// ---- processes

/// Path of this window's executable. Empty if it cannot be read
unsafe fn program_of_window(window: Ptr) -> String {
    // Store apps such as Calculator share one frame program, the app itself is the window inside
    let class = wide("Windows.UI.Core.CoreWindow");
    let inside = FindWindowExW(window, null_mut(), class.as_ptr(), null());
    let window = if inside.is_null() { window } else { inside };
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    program(pid)
}

/// Path of this process's executable. Empty if it cannot be read
pub unsafe fn program(pid: u32) -> String {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return String::new();
    }
    let mut buffer = [0u16; 1024];
    let mut len = buffer.len() as u32;
    if QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut len) == 0 {
        len = 0;
    }
    CloseHandle(process);
    String::from_utf16_lossy(&buffer[..len as usize])
}

// ---- fixing text

/// Deletes, then types again. then: the key to send after the fix, as key code and scan code
pub unsafe fn send(edit: &Edit, then: Option<(u16, u16)>) {
    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_KEYUP: u32 = 2;
    const KEYEVENTF_UNICODE: u32 = 4;
    let key = |vk, scan, flags| Input {
        kind: INPUT_KEYBOARD,
        key: KeyInput {
            vk,
            scan,
            flags,
            time: 0,
            extra: MAGIC,
        },
        pad: [0; 8],
    };
    let press = |vk, scan, flags| [key(vk, scan, flags), key(vk, scan, flags | KEYEVENTF_KEYUP)];

    let mut inputs = Vec::with_capacity(2 * (edit.delete + edit.insert.len() + 3));
    let clear = edit.delete > 0 && FILLS_IN.get();
    if clear {
        inputs.extend(press(0, CLEAR as u16, KEYEVENTF_UNICODE));
    }
    for _ in 0..edit.delete + clear as usize {
        inputs.extend(press(VK_BACK, BACK_SCAN, 0));
    }
    for unit in edit.insert.encode_utf16() {
        inputs.extend(press(0, unit, KEYEVENTF_UNICODE));
    }
    // press only: the real key reports its own release
    if let Some((vk, scan)) = then {
        inputs.push(key(vk, scan, 0));
    }
    SendInput(
        inputs.len() as u32,
        inputs.as_ptr(),
        size_of::<Input>() as i32,
    );
}
