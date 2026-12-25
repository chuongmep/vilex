//! Hook bàn phím và chuột: nhận phím, sửa chữ bằng SendInput.

use super::{ffi::*, password::in_password_field, tray, WM_SYNC, WM_TAP};
use crate::app::{is_browser, with, App, Key, Mod, Tap, CLEAR};
use std::{
    cell::Cell,
    mem::size_of,
    ptr::{null, null_mut},
};
use vilex_core::typer::Edit;

/// Đánh dấu phím do chính bộ gõ gửi ra, để không xử lý lại
const MAGIC: usize = 0x6774_6875;
/// Máy có phím hay chuột mà hook im lặng lâu hơn mức này thì coi như hook đã bị gỡ
const SILENCE_MS: i32 = 3000;
/// Mã quét của phím xoá lùi
const BACK_SCAN: u16 = 0x0E;

thread_local! {
    static HOOKS: Cell<[Ptr; 2]> = const { Cell::new([null_mut(); 2]) };
    /// lúc hook được Windows gọi lần cuối, theo GetTickCount
    static HEARD: Cell<u32> = const { Cell::new(0) };
    /// cửa sổ nhận phím lần trước
    static FRONT: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// cửa sổ đang dùng là trình duyệt
    static BROWSER: Cell<bool> = const { Cell::new(false) };
}

// ---- đặt hook

/// Đặt hook bàn phím và chuột, thay cho hook cũ nếu có.
/// Đặt hook mới trước rồi mới gỡ hook cũ, để không lọt phím nào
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

/// Windows lặng lẽ gỡ hook nào trả lời chậm, như lúc máy quá tải hay vừa thức dậy, và không báo gì.
/// Có phím hay chuột mà hook không được gọi thì đặt lại. Phím vào cửa sổ chạy quyền quản trị cũng
/// không qua hook: đặt lại khi đó cũng vô hại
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

// ---- hiểu phím

/// true: chặn phím này
unsafe fn handle_key(event: &KeyEvent, down: bool) -> bool {
    // cả Shift cũng cho qua, để chạm Shift không đổi chữ trong ô mật khẩu.
    // Quên từ đang gõ, để ra khỏi ô thì không xoá nhầm
    if in_password_field() {
        with(|a| {
            a.typer.forget();
            a.not_a_tap();
        });
        return false;
    }
    if down {
        let other = uses_other_ime(GetForegroundWindow());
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
        // làm sau khi phím đã nhả hẳn, để ứng dụng không thấy Shift cùng lúc với phím xoá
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

    let front = GetForegroundWindow();
    if FRONT.replace(front) != front {
        with(|a| a.typer.forget());
        BROWSER.set(is_browser(&program_of_window(front)));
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

unsafe fn is_held(vk: u16) -> bool {
    GetAsyncKeyState(vk as i32) < 0
}

/// Ký tự mà phím này gõ ra theo bố cục bàn phím của cửa sổ đang dùng
unsafe fn typed_char(event: &KeyEvent, front: Ptr) -> Option<char> {
    /// không làm đổi trạng thái phím chết của hệ thống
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

/// Cửa sổ đang dùng có đang gõ bằng bộ gõ Trung, Nhật, Hàn không.
/// Ở chế độ chữ Latinh của bộ gõ đó thì vẫn tính là không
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
        // không trả lời: coi như đang bật
        if ok == 0 {
            1
        } else {
            answer
        }
    };
    ask(IMC_GETOPENSTATUS) != 0 && ask(IMC_GETCONVERSIONMODE) & IME_CMODE_NATIVE != 0
}

// ---- tiến trình

/// Đường dẫn tệp chạy của cửa sổ này. Rỗng nếu không xem được
unsafe fn program_of_window(window: Ptr) -> String {
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    program(pid)
}

/// Đường dẫn tệp chạy của tiến trình này. Rỗng nếu không xem được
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

// ---- sửa chữ

/// Xoá lùi rồi gõ lại. then: phím gửi tiếp sau khi sửa, gồm mã phím và mã quét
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
    let clear = edit.delete > 0 && BROWSER.get();
    if clear {
        inputs.extend(press(0, CLEAR as u16, KEYEVENTF_UNICODE));
    }
    for _ in 0..edit.delete + clear as usize {
        inputs.extend(press(VK_BACK, BACK_SCAN, 0));
    }
    for unit in edit.insert.encode_utf16() {
        inputs.extend(press(0, unit, KEYEVENTF_UNICODE));
    }
    // chỉ nhấn xuống: lúc nhả thì phím thật tự báo
    if let Some((vk, scan)) = then {
        inputs.push(key(vk, scan, 0));
    }
    SendInput(
        inputs.len() as u32,
        inputs.as_ptr(),
        size_of::<Input>() as i32,
    );
}
