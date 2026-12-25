//! Event tap: nhận phím và chuột của cả máy, sửa chữ bằng phím giả.

use super::{ffi::*, menu::refresh};
use crate::app::{is_browser, with, App, Item, Key, Mod, Tap, CLEAR};
use std::{cell::Cell, ptr::null_mut};
use vilex_core::typer::Edit;

// loại sự kiện, theo CGEventType
const LEFT_MOUSE_DOWN: u32 = 1;
const RIGHT_MOUSE_DOWN: u32 = 3;
const KEY_DOWN: u32 = 10;
/// phím bổ trợ vừa nhấn hoặc nhả
const FLAGS_CHANGED: u32 = 12;
const OTHER_MOUSE_DOWN: u32 = 25;
/// hệ thống tạm ngắt event tap, vì trả lời chậm hoặc vì người dùng
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xffff_fffe;
const TAP_DISABLED_BY_USER: u32 = 0xffff_ffff;

// phím bổ trợ đang giữ, theo CGEventFlags
const SHIFT: u64 = 0x2_0000;
const CTRL: u64 = 0x4_0000;
const ALT_CMD: u64 = 0x18_0000;

/// kCGKeyboardEventKeycode
const KEYCODE_FIELD: u32 = 9;

/// Mã phím của bàn phím Mac
mod keys {
    pub const RETURN: i64 = 36;
    pub const TAB: i64 = 48;
    pub const DELETE: i64 = 51;
    pub const SHIFT_LEFT: i64 = 56;
    pub const CONTROL_LEFT: i64 = 59;
    pub const SHIFT_RIGHT: i64 = 60;
    pub const CONTROL_RIGHT: i64 = 62;
    pub const KEYPAD_ENTER: i64 = 76;
}

/// Mỗi sự kiện chỉ chở được chừng này đơn vị UTF-16
const MAX_UNITS: usize = 20;

thread_local! {
    static TAP: Cell<Ptr> = const { Cell::new(null_mut()) };
}

/// Đã được cấp quyền Trợ năng chưa
pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrustedWithOptions(null_mut()) != 0 }
}

/// Đang nhận phím hoặc nhận được ngay khi cần. false: còn chờ quyền Trợ năng
pub fn is_ready() -> bool {
    !TAP.get().is_null() || is_trusted()
}

/// Bắt đầu nhận phím. false: chưa được cấp quyền
pub unsafe fn listen() -> bool {
    // kCGSessionEventTap, kCGHeadInsertEventTap, kCGEventTapOptionDefault
    const SESSION: u32 = 1;
    const HEAD_INSERT: u32 = 0;
    const DEFAULT: u32 = 0;
    if !is_trusted() {
        return false;
    }
    let mask = [
        KEY_DOWN,
        FLAGS_CHANGED,
        LEFT_MOUSE_DOWN,
        RIGHT_MOUSE_DOWN,
        OTHER_MOUSE_DOWN,
    ]
    .iter()
    .fold(0, |mask, kind| mask | 1u64 << kind);
    let tap = CGEventTapCreate(SESSION, HEAD_INSERT, DEFAULT, mask, on_event, null_mut());
    if tap.is_null() {
        return false;
    }
    let source = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
    CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
    CFRelease(source);
    CGEventTapEnable(tap, true);
    TAP.set(tap);
    true
}

unsafe extern "C" fn on_event(proxy: Ptr, kind: u32, event: Ptr, _: Ptr) -> Ptr {
    // cửa sổ vừa đổi gì đó, hoặc máy vừa đổi bộ gõ
    let other = uses_other_ime();
    if with(|a| a.sync() | a.yield_to_system(other)) {
        refresh();
    }
    match kind {
        KEY_DOWN => {
            if handle_key(proxy, event) {
                return null_mut();
            }
        }
        FLAGS_CHANGED => handle_modifier(proxy, event),
        TAP_DISABLED_BY_TIMEOUT | TAP_DISABLED_BY_USER => {
            with(|a| a.typer.forget());
            CGEventTapEnable(TAP.get(), true);
        }
        // chuột
        _ => {
            with(|a| a.press(Key::Other));
        }
    }
    event
}

/// Máy đang chọn một bộ gõ như Pinyin hay Kotoeri chứ không phải bố cục phím thường.
/// Chế độ Romaji của bộ gõ Nhật thì vẫn là gõ thường
unsafe fn uses_other_ime() -> bool {
    let source = TISCopyCurrentKeyboardInputSource();
    if source.is_null() {
        return false;
    }
    let kind = TISGetInputSourceProperty(source, kTISPropertyInputSourceType);
    let mode = TISGetInputSourceProperty(source, kTISPropertyInputModeID);
    let is_layout = kind.is_null() || CFEqual(kind, kTISTypeKeyboardLayout) != 0;
    let other = !is_layout && !is_roman(mode);
    CFRelease(source);
    other
}

unsafe fn is_roman(mode: Ptr) -> bool {
    if mode.is_null() {
        return false;
    }
    let roman = string("com.apple.inputmethod.Roman");
    // BOOL chỉ nằm ở byte thấp
    msg!(mode, c"isEqualToString:", roman => Ptr) as usize & 0xff != 0
}

unsafe fn handle_modifier(proxy: Ptr, event: Ptr) {
    let flags = CGEventGetFlags(event);
    let (modifier, down) = match CGEventGetIntegerValueField(event, KEYCODE_FIELD) {
        keys::SHIFT_LEFT | keys::SHIFT_RIGHT => (Mod::Shift, flags & SHIFT != 0),
        keys::CONTROL_LEFT | keys::CONTROL_RIGHT => (Mod::Ctrl, flags & CTRL != 0),
        _ => return with(App::not_a_tap),
    };
    if flags & ALT_CMD != 0 {
        return with(|a| a.mod_key_in_shortcut(modifier, down));
    }
    let tap = with(|a| a.mod_key(modifier, down));
    match tap {
        Some(Tap::Switch) => {
            if let Some(edit) = with(App::switch) {
                send(proxy, &edit);
            }
        }
        Some(Tap::Toggle) => {
            with(|a| a.toggle(Item::On));
            refresh();
        }
        None => {}
    }
}

/// true: chặn phím này
unsafe fn handle_key(proxy: Ptr, event: Ptr) -> bool {
    let shortcut = CGEventGetFlags(event) & (CTRL | ALT_CMD) != 0;
    let key = match CGEventGetIntegerValueField(event, KEYCODE_FIELD) {
        _ if shortcut => Key::Other,
        keys::DELETE => Key::Backspace,
        keys::RETURN | keys::TAB | keys::KEYPAD_ENTER => Key::Close,
        _ => typed_char(event).map_or(Key::Other, Key::Char),
    };
    let close = matches!(key, Key::Close);
    let Some(edit) = with(|a| a.press(key)) else {
        return false;
    };
    send(proxy, &edit);
    // chữ sửa đi trước, rồi Enter hoặc Tab đi tiếp như thường
    !close
}

unsafe fn typed_char(event: Ptr) -> Option<char> {
    /// phím mũi tên và phím chức năng báo về các mã này
    const FUNCTION_KEYS: std::ops::RangeInclusive<char> = '\u{f700}'..='\u{f8ff}';
    let mut len = 0;
    let mut buffer = [0u16; 4];
    CGEventKeyboardGetUnicodeString(event, buffer.len(), &mut len, buffer.as_mut_ptr());
    if len != 1 {
        return None;
    }
    char::from_u32(buffer[0] as u32).filter(|c| !c.is_control() && !FUNCTION_KEYS.contains(c))
}

/// Mã của ứng dụng đang dùng, như com.apple.Safari
unsafe fn front_application() -> String {
    let pool = objc_autoreleasePoolPush();
    let workspace = msg!(class(c"NSWorkspace"), c"sharedWorkspace");
    let application = msg!(workspace, c"frontmostApplication");
    let name = text(msg!(application, c"bundleIdentifier"));
    objc_autoreleasePoolPop(pool);
    name
}

/// Xoá lùi rồi gõ lại. Phím gửi qua proxy tới ứng dụng trước phím đang xử lý, và không quay lại đây
unsafe fn send(proxy: Ptr, edit: &Edit) {
    let clear = edit.delete > 0 && is_browser(&front_application());
    if clear {
        post(proxy, 0, &[CLEAR as u16]);
    }
    for _ in 0..edit.delete + clear as usize {
        post(proxy, keys::DELETE as u16, &[]);
    }
    let units: Vec<u16> = edit.insert.encode_utf16().collect();
    for part in units.chunks(MAX_UNITS) {
        post(proxy, 0, part);
    }
}

/// Nhấn rồi nhả một phím. text khác rỗng thì phím đó gõ ra text
unsafe fn post(proxy: Ptr, code: u16, text: &[u16]) {
    for down in [true, false] {
        let event = CGEventCreateKeyboardEvent(null_mut(), code, down);
        if event.is_null() {
            return;
        }
        CGEventSetFlags(event, 0); // người gõ có thể đang giữ Shift
        if !text.is_empty() {
            CGEventKeyboardSetUnicodeString(event, text.len(), text.as_ptr());
        }
        CGEventTapPostEvent(proxy, event);
        CFRelease(event);
    }
}
