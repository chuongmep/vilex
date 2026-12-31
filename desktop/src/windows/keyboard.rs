//! Keyboard and mouse hooks: receive keys, fix text with SendInput.

use super::{
    admin,
    classic::{ask, focused_box, SMTO_ABORTIFHUNG, TIMEOUT_MS},
    ffi::*,
    password::{in_address_bar, in_password_field, leaves_address_bar, leaves_page},
    service,
    text::text_around,
    tray, WM_SYNC, WM_TAP,
};
use crate::app::{
    is_browser, is_jetbrains, with, App, FrontApp, Held, Key, Mod, Press, Tap, CLEAR,
};
use std::{
    cell::Cell,
    mem::size_of,
    path::Path,
    ptr::{null, null_mut},
    thread::sleep,
    time::Duration,
};
use vilex_core::typer::Edit;

/// Marks keys sent by the input method itself, so they are not handled again
const MAGIC: usize = 0x6774_6875;
/// If keys or mouse are used while the hook stays silent longer than this, the hook was removed
const SILENCE_MS: i32 = 3000;
/// Scan code of the backspace key
const BACK_SCAN: u16 = 0x0E;
const DELETE_SCAN: u16 = 0x53;
/// While a JetBrains app looks up what a backspace does, it throws away the keys that arrive, whoever sends them:
/// EventStealer.java. So let it finish each backspace first. In PyCharm 46 of 300 sentences came out wrong without
/// a pause, 2 of 1200 with 10 ms and none of 1200 with 20 ms
const AFTER_BACKSPACE: Duration = Duration::from_millis(20);
/// All these pauses together, as Windows removes a hook that takes over 300 ms
const PAUSES: Duration = Duration::from_millis(200);

thread_local! {
    static HOOKS: Cell<[Ptr; 2]> = const { Cell::new([null_mut(); 2]) };
    /// when Windows last called the hook, from GetTickCount
    static HEARD: Cell<u32> = const { Cell::new(0) };
    /// the window that received keys last time
    static FRONT: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// the window in use is a browser
    static BROWSER: Cell<bool> = const { Cell::new(false) };
    /// the window in use is a JetBrains app
    static JETBRAINS: Cell<bool> = const { Cell::new(false) };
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
        with(|a| {
            a.forgetting("mouse click");
            a.press(Key::Other)
        });
        if BROWSER.get() {
            leaves_address_bar();
        }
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
        service::follow(GetForegroundWindow(), false);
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
            PostMessageW(tray::window(), WM_TAP, tap as usize, 0);
        }
        return false;
    }
    if !down {
        with(App::release_key);
        return false;
    }
    if is_shortcut(event) {
        return true;
    }
    if matches!(vk, VK_CAPITAL | VK_NUMLOCK | VK_SCROLL) {
        with(App::not_a_tap);
        return false;
    }

    let shortcut = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(|vk| is_held(vk));
    if BROWSER.get() && (vk == VK_F6 || shortcut && moves_cursor_away(vk)) {
        leaves_page();
    }
    if vk == VK_ESCAPE && !shortcut {
        with(App::escape);
    }
    let key = match vk {
        _ if shortcut => Key::Other,
        VK_BACK => Key::Backspace,
        VK_TAB | VK_RETURN => Key::Close,
        // with Shift they select. The address bar selects its suggestion, and then the cursor moves by another amount
        VK_LEFT if moves_one_letter() => Key::Left,
        VK_RIGHT if moves_one_letter() => Key::Right,
        _ => typed_char(event, front).map_or(Key::Other, Key::Char),
    };
    // in VS Code the service sees this key next. Here it only counts as a key that was pressed
    if service::follow(front, with(App::types_here)) {
        with(|a| {
            a.forgetting("the service types");
            a.press(Key::Other)
        });
        let [ctrl, alt, shift] = [VK_CONTROL, VK_MENU, VK_SHIFT].map(|vk| is_held(vk));
        service::tell_shortcut(vk, ctrl, alt, shift);
        return false;
    }
    let resend = matches!(key, Key::Close);
    if matches!(key, Key::Other) && (shortcut || vk != VK_ESCAPE) {
        with(|a| {
            a.forgetting(if shortcut {
                "shortcut"
            } else {
                "arrow or other key"
            })
        });
    }
    if with(|a| a.needs_word(key)) {
        let around = text_around()
            .filter(|(before, after)| !(starts_file_name(before, after) && is_dialog(front)));
        with(|a| a.take_up(around.as_ref().map(|(before, after)| (&**before, &**after))));
    }
    let edit = with(|a| a.press(key));
    if let Some(edit) = &edit {
        send(edit, resend.then_some((vk, event.scan as u16)));
    }
    if BROWSER.get() && resend {
        leaves_address_bar();
    }
    edit.is_some()
}

/// This key turns Vietnamese typing on or off, or is held after it did
unsafe fn is_shortcut(event: &KeyEvent) -> bool {
    /// LLKHF_EXTENDED: media keys and the like, with the scan codes of other keys
    const EXTENDED: u32 = 1;
    const MAPVK_VK_TO_VSC: u32 = 0;
    if event.flags & EXTENDED != 0 || event.vk == VK_PACKET as u32 {
        return false;
    }
    let held = Held {
        ctrl: is_held(VK_CONTROL),
        alt: is_held(VK_MENU),
        shift: is_held(VK_SHIFT),
        cmd: is_held(VK_LWIN) || is_held(VK_RWIN),
    };
    // programs that press keys may leave the scan code out
    let place = match event.scan {
        0 => MapVirtualKeyW(event.vk, MAPVK_VK_TO_VSC),
        scan => scan,
    };
    let Some(press) = with(|a| a.press_shortcut(held, place)) else {
        return false;
    };
    if held.alt || held.cmd {
        // the app sees no key between Alt down and Alt up, and would open its menu
        send_inputs(&press_key(VK_NOTHING, 0, 0));
    }
    if press == Press::Toggle {
        PostMessageW(tray::window(), WM_TAP, Tap::Toggle as usize, 0);
    }
    true
}

/// Together with Ctrl or Alt this key may move the cursor to the address bar or another box: Ctrl+L, Ctrl+T, Alt+D.
/// Shortcuts for editing text do not
fn moves_cursor_away(vk: u16) -> bool {
    const EDITING: &[u8] = b"ABCIUVXYZ";
    let key = u8::try_from(vk).unwrap_or(0);
    key.is_ascii_alphanumeric() && !EDITING.contains(&key)
}

/// The window in use. If it is not the one of the last key, the word being typed stays behind there:
/// changing it now would delete text in the new window
pub unsafe fn follow_front_window() -> Ptr {
    let front = GetForegroundWindow();
    if FRONT.replace(front) != front {
        with(|a| a.typer.forget());
        let path = program_of_window(front);
        BROWSER.set(is_browser(&path));
        JETBRAINS.set(is_jetbrains(path.rsplit('\\').next().unwrap_or_default()));
        // the tray menu acts on the app before it, so the taskbar and the menu itself do not count
        if front != tray::window() && !is_taskbar(front) {
            let app = front_app(&path);
            if let Some(app) = &app {
                admin::warn(front, app);
            }
            if with(|a| a.enter_app(app)) {
                PostMessageW(tray::window(), WM_SYNC, 1, 0);
            }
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

unsafe fn class_name(window: Ptr) -> String {
    let mut buffer = [0u16; 64];
    let len = GetClassNameW(window, buffer.as_mut_ptr(), buffer.len() as i32);
    String::from_utf16_lossy(&buffer[..len.max(0) as usize])
}

/// The Open and Save dialogs, and other standard dialogs of Windows
unsafe fn is_dialog(window: Ptr) -> bool {
    class_name(window) == "#32770"
}

/// The cursor is right after a folder, with no name there yet. Letters after a path are kept as typed, but in a Save
/// dialog a folder pasted first is followed by a file name, which may be Vietnamese
fn starts_file_name(before: &str, after: &str) -> bool {
    before.ends_with('\\') && after.trim().is_empty()
}

unsafe fn is_taskbar(window: Ptr) -> bool {
    matches!(
        class_name(window).as_str(),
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

unsafe fn moves_one_letter() -> bool {
    !is_held(VK_SHIFT) && !(BROWSER.get() && in_address_bar())
}

unsafe fn is_held(vk: u16) -> bool {
    GetAsyncKeyState(vk as i32) < 0
}

/// The character this key types with the keyboard layout of the window in use
unsafe fn typed_char(event: &KeyEvent, front: Ptr) -> Option<char> {
    /// does not change the system's dead key state
    const KEEP_STATE: u32 = 4;
    if event.vk == VK_PACKET as u32 {
        return remote_char(event.scan, event.flags);
    }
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

/// Remote Desktop can send characters instead of keys, as Windows App on a Mac does in its Unicode keyboard mode.
/// They are typed by a person, so they get marks. A program that types text, such as a password manager, sends the same
/// characters marked as injected, and that text is finished
fn remote_char(unit: u32, flags: u32) -> Option<char> {
    const LLKHF_INJECTED: u32 = 0x10;
    if flags & LLKHF_INJECTED != 0 {
        return None;
    }
    char::from_u32(unit).filter(|c| !c.is_control())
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
    let path = String::from_utf16_lossy(&buffer[..len as usize]);
    before_update(&path, |path| Path::new(path).exists()).unwrap_or(path)
}

/// Firefox may update while it is open. Until it restarts, its program is `tobedeleted\moz` and random letters, in the
/// folder where the new program now has the old name. None: this is not such a path
fn before_update(path: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    let (folder, _) = path.split_once(r"\tobedeleted\moz")?;
    ["firefox", "zen", "librewolf", "waterfox", "thunderbird"]
        .iter()
        .map(|name| format!(r"{folder}\{name}.exe"))
        .find(|path| exists(path))
}

/// Title of the window in use, except for one of Vilex: Windows would ask that one right now, in the middle of a key
pub fn window_title() -> Option<String> {
    let mut buffer = [0u16; 512];
    let mut pid = 0;
    let len = unsafe {
        let front = GetForegroundWindow();
        GetWindowThreadProcessId(front, &mut pid);
        if pid == std::process::id() {
            return None;
        }
        GetWindowTextW(front, buffer.as_mut_ptr(), buffer.len() as i32)
    };
    Some(String::from_utf16_lossy(&buffer[..len.max(0) as usize]))
}

/// This process has not ended
pub unsafe fn is_running(pid: u32) -> bool {
    const SYNCHRONIZE: u32 = 0x10_0000;
    const WAIT_TIMEOUT: u32 = 0x102;
    let process = OpenProcess(SYNCHRONIZE, 0, pid);
    if process.is_null() {
        return false;
    }
    let running = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
    CloseHandle(process);
    running
}

// ---- fixing text

/// The cursor is at the end of a one-line box, where Windows may have filled in the rest of a suggestion and selected
/// it: co gives co[ng ty]. The first backspace would then only delete the selected part, so cos gives coó
unsafe fn may_suggest(front: Ptr) -> bool {
    const GWL_STYLE: i32 = -16;
    const ES_MULTILINE: i32 = 4;
    const EM_GETSEL: u32 = 0xB0;
    const WM_GETTEXTLENGTH: u32 = 0x0E;

    let Some((focus, class)) = focused_box(front) else {
        return false;
    };
    let one_line = GetWindowLongW(focus, GWL_STYLE) & ES_MULTILINE == 0;
    if !class.contains("edit") || !one_line {
        return false;
    }
    let ask = |message| ask(focus, message, 0, 0);
    let (Some(selection), Some(length)) = (ask(EM_GETSEL), ask(WM_GETTEXTLENGTH)) else {
        return false;
    };
    // the end of the selection is in the high half
    length > 0 && selection >> 16 & 0xffff == length
}

/// Deletes, then types again. then: the key to send after the fix, as key code and scan code
pub unsafe fn send(edit: &Edit, then: Option<(u16, u16)>) {
    const KEYEVENTF_EXTENDEDKEY: u32 = 1;
    const KEYEVENTF_UNICODE: u32 = 4;

    let mut inputs = Vec::with_capacity(2 * (edit.delete + edit.insert.len() + 3));
    // a page may drop CLEAR, and then the extra backspace takes the letter before the fix, so sửa becomes ửa
    let clear = edit.delete > 0 && BROWSER.get() && in_address_bar();
    if clear {
        inputs.extend(press_key(0, CLEAR as u16, KEYEVENTF_UNICODE));
    } else if edit.delete > 0 && !BROWSER.get() && may_suggest(GetForegroundWindow()) {
        // removes the suggestion if there is one. At the end of the text it does nothing else
        inputs.extend(press_key(VK_DELETE, DELETE_SCAN, KEYEVENTF_EXTENDEDKEY));
    }
    let deletes = edit.delete + clear as usize;
    for _ in 0..deletes {
        inputs.extend(press_key(VK_BACK, BACK_SCAN, 0));
        if JETBRAINS.get() {
            send_inputs(&inputs);
            inputs.clear();
            sleep(AFTER_BACKSPACE.min(PAUSES / deletes as u32));
        }
    }
    for unit in edit.insert.encode_utf16() {
        inputs.extend(press_key(0, unit, KEYEVENTF_UNICODE));
    }
    // press only: the real key reports its own release
    if let Some((vk, scan)) = then {
        inputs.push(key(vk, scan, 0));
    }
    send_inputs(&inputs);
}

fn key(vk: u16, scan: u16, flags: u32) -> Input {
    const INPUT_KEYBOARD: u32 = 1;
    Input {
        kind: INPUT_KEYBOARD,
        key: KeyInput {
            vk,
            scan,
            flags,
            time: 0,
            extra: MAGIC,
        },
        pad: [0; 8],
    }
}

/// Down and up
fn press_key(vk: u16, scan: u16, flags: u32) -> [Input; 2] {
    const KEYEVENTF_KEYUP: u32 = 2;
    [key(vk, scan, flags), key(vk, scan, flags | KEYEVENTF_KEYUP)]
}

unsafe fn send_inputs(inputs: &[Input]) {
    SendInput(
        inputs.len() as u32,
        inputs.as_ptr(),
        size_of::<Input>() as i32,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_characters_from_another_computer_are_typing() {
        assert_eq!(remote_char('s' as u32, 0), Some('s'));
        assert_eq!(remote_char('s' as u32, 0x10), None);
        assert_eq!(remote_char(8, 0), None);
    }

    #[test]
    fn a_file_name_starts_after_a_folder() {
        assert!(starts_file_name(r"C:\my files\", ""));
        assert!(!starts_file_name(r"C:\my files\", "a.txt"));
        assert!(!starts_file_name(r"C:\my files\co", ""));
        assert!(!starts_file_name("", ""));
    }

    #[test]
    fn firefox_updated_while_open() {
        let new = r"C:\Program Files\Mozilla Firefox\firefox.exe";
        let old =
            r"C:\Program Files\Mozilla Firefox\tobedeleted\moz7bcdd277-b1a7-4fa2-84e8-6f7ba64ce5a6";
        assert_eq!(before_update(old, |p| p == new).as_deref(), Some(new));
        assert_eq!(before_update(old, |_| false), None);
        assert_eq!(before_update(new, |_| true), None);
    }
}
