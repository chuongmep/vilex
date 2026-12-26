//! Event tap: receives keys and mouse for the whole computer, fixes text with synthetic keys.

use super::{ffi::*, menu::refresh};
use crate::app::{fills_in_text, with, App, FrontApp, Item, Key, Mod, Tap, CLEAR, SPOTLIGHT};
use std::{cell::Cell, ptr::null_mut};
use vilex_core::typer::Edit;

// event type, from CGEventType
const LEFT_MOUSE_DOWN: u32 = 1;
const RIGHT_MOUSE_DOWN: u32 = 3;
const KEY_DOWN: u32 = 10;
/// a modifier key was just pressed or released
const FLAGS_CHANGED: u32 = 12;
const OTHER_MOUSE_DOWN: u32 = 25;
/// the system paused the event tap, because it answered slowly or because of the user
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xffff_fffe;
const TAP_DISABLED_BY_USER: u32 = 0xffff_ffff;

// modifier keys being held, from CGEventFlags
const SHIFT: u64 = 0x2_0000;
const CTRL: u64 = 0x4_0000;
const ALT_CMD: u64 = 0x18_0000;
/// every arrow key carries these: numeric pad and fn
const ARROW: u64 = 0xa0_0000;

/// kCGKeyboardEventKeycode
const KEYCODE_FIELD: u32 = 9;

/// Mac keyboard key codes
mod keys {
    pub const RETURN: i64 = 36;
    pub const TAB: i64 = 48;
    pub const DELETE: i64 = 51;
    pub const SHIFT_LEFT: i64 = 56;
    pub const CONTROL_LEFT: i64 = 59;
    pub const SHIFT_RIGHT: i64 = 60;
    pub const CONTROL_RIGHT: i64 = 62;
    pub const KEYPAD_ENTER: i64 = 76;
    pub const LEFT: i64 = 123;
}

/// Each event can only carry this many UTF-16 units
const MAX_UNITS: usize = 20;

/// After a permission change anywhere, let every key through for this many seconds before asking macOS again
const SETTLE: f64 = 1.0;

thread_local! {
    static TAP: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// do not turn the tap back on before this time
    static HOLD_UNTIL: Cell<f64> = const { Cell::new(0.0) };
}

/// Whether the Accessibility permission was granted
pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrustedWithOptions(null_mut()) != 0 }
}

/// Receiving keys. false: still waiting for the Accessibility permission
pub fn is_ready() -> bool {
    !TAP.get().is_null()
}

/// Starts receiving keys. false: no permission yet
pub unsafe fn listen() -> bool {
    const HEAD_INSERT: u32 = 0;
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
    let tap = create_tap(HEAD_INSERT, mask);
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

/// An event tap that may change and block events. null: no Accessibility permission
unsafe fn create_tap(place: u32, mask: u64) -> Ptr {
    // kCGSessionEventTap, kCGEventTapOptionDefault
    const SESSION: u32 = 1;
    const DEFAULT: u32 = 0;
    CGEventTapCreate(SESSION, place, DEFAULT, mask, on_event, null_mut())
}

/// Whether macOS still lets Vilex change keys. AXIsProcessTrusted keeps saying yes after Vilex is removed from the
/// Accessibility list, so also try to create a second tap
unsafe fn may_filter() -> bool {
    const TAIL_APPEND: u32 = 1;
    if !is_trusted() {
        return false;
    }
    let probe = create_tap(TAIL_APPEND, 1 << KEY_DOWN);
    if probe.is_null() {
        return false;
    }
    CFMachPortInvalidate(probe);
    CFRelease(probe);
    true
}

/// Called regularly: starts receiving keys once the permission is granted, and stops when it is taken away.
/// A tap left behind without the permission makes macOS hold back every key and click of the whole computer:
/// https://developer.apple.com/forums/thread/844416
pub unsafe fn check() {
    let tap = TAP.get();
    if CFAbsoluteTimeGetCurrent() < HOLD_UNTIL.get() {
        return;
    }
    if tap.is_null() {
        if listen() {
            refresh();
        }
    } else if !may_filter() {
        CGEventTapEnable(tap, false);
        CFMachPortInvalidate(tap);
        CFRelease(tap);
        TAP.set(null_mut());
        with(|a| {
            a.diagnose("event tap removed: no Accessibility permission");
            a.typer.forget();
        });
        refresh();
    } else if !CGEventTapIsEnabled(tap) {
        CGEventTapEnable(tap, true);
    }
}

/// The Accessibility list just changed, maybe for another app. Let keys through at once, check decides later
pub unsafe fn hold() {
    HOLD_UNTIL.set(CFAbsoluteTimeGetCurrent() + SETTLE);
    let tap = TAP.get();
    if !tap.is_null() {
        CGEventTapEnable(tap, false);
        with(|a| {
            a.forgetting("Accessibility list changed");
            a.typer.forget();
        });
    }
}

unsafe extern "C" fn check_once(_: Ptr, _: Ptr) {
    check();
}

unsafe extern "C" fn on_event(proxy: Ptr, kind: u32, event: Ptr, _: Ptr) -> Ptr {
    // the window just changed something, or the computer changed its input method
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
            with(|a| {
                a.diagnose(if kind == TAP_DISABLED_BY_TIMEOUT {
                    "event tap paused: answered too slowly"
                } else {
                    "event tap paused: by the system or the user"
                });
                a.forgetting("event tap paused");
                a.typer.forget();
            });
            // never turn it back on from here: the pause may mean that the permission is gone
            add_timer(0.0, 0.0, check_once);
        }
        // mouse
        _ => {
            with(|a| {
                a.forgetting("mouse click");
                a.press(Key::Other)
            });
        }
    }
    event
}

/// The computer has an input method such as Pinyin or Kotoeri selected, not a plain keyboard layout.
/// The Romaji mode of the Japanese input method still counts as plain typing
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
    // BOOL is only in the low byte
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

/// true: block this key
unsafe fn handle_key(proxy: Ptr, event: Ptr) -> bool {
    let shortcut = CGEventGetFlags(event) & (CTRL | ALT_CMD) != 0;
    let key = match CGEventGetIntegerValueField(event, KEYCODE_FIELD) {
        _ if shortcut => Key::Other,
        keys::DELETE => Key::Backspace,
        keys::RETURN | keys::TAB | keys::KEYPAD_ENTER => Key::Close,
        _ => typed_char(event).map_or(Key::Other, Key::Char),
    };
    if matches!(key, Key::Other) {
        with(|a| {
            a.forgetting(if shortcut {
                "shortcut"
            } else {
                "arrow or other key"
            })
        });
    }
    let close = matches!(key, Key::Close);
    let Some(edit) = with(|a| a.press(key)) else {
        return false;
    };
    send(proxy, &edit);
    // the corrected text goes first, then Enter or Tab as usual
    !close
}

unsafe fn typed_char(event: Ptr) -> Option<char> {
    /// arrow and function keys report these codes
    const FUNCTION_KEYS: std::ops::RangeInclusive<char> = '\u{f700}'..='\u{f8ff}';
    let mut len = 0;
    let mut buffer = [0u16; 4];
    CGEventKeyboardGetUnicodeString(event, buffer.len(), &mut len, buffer.as_mut_ptr());
    if len != 1 {
        return None;
    }
    char::from_u32(buffer[0] as u32).filter(|c| !c.is_control() && !FUNCTION_KEYS.contains(c))
}

/// The app in use, with an identifier such as com.apple.Safari. None: Vilex itself, or unknown
pub unsafe fn front_app() -> Option<FrontApp> {
    let pool = objc_autoreleasePoolPush();
    let workspace = msg!(class(c"NSWorkspace"), c"sharedWorkspace");
    let application = msg!(workspace, c"frontmostApplication");
    let app = FrontApp {
        id: text(msg!(application, c"bundleIdentifier")),
        name: text(msg!(application, c"localizedName")),
    };
    let bundle = msg!(class(c"NSBundle"), c"mainBundle");
    let own = text(msg!(bundle, c"bundleIdentifier"));
    objc_autoreleasePoolPop(pool);
    (!app.id.is_empty() && app.id != own).then_some(app)
}

/// Identifier of the app that gets the keys, also when it is only a panel above the app in front.
/// Empty if unknown
unsafe fn keyboard_app() -> String {
    /// typing waits for the answer, so give up soon
    const TIMEOUT: f32 = 0.05;
    let everything = AXUIElementCreateSystemWide();
    AXUIElementSetMessagingTimeout(everything, TIMEOUT);
    let mut element = null_mut();
    let pool = objc_autoreleasePoolPush();
    let key = string("AXFocusedApplication");
    let failed = AXUIElementCopyAttributeValue(everything, key, &mut element) != 0;
    CFRelease(everything);
    let mut name = String::new();
    if !failed && !element.is_null() {
        let mut pid = 0;
        AXUIElementGetPid(element, &mut pid);
        CFRelease(element);
        let app = msg!(
            class(c"NSRunningApplication"),
            c"runningApplicationWithProcessIdentifier:",
            pid => i32,
        );
        name = text(msg!(app, c"bundleIdentifier"));
    }
    objc_autoreleasePoolPop(pool);
    name
}

/// Deletes, then types again. Keys sent through the proxy reach the app before the current key and do not come back here
unsafe fn send(proxy: Ptr, edit: &Edit) {
    let mut delete = edit.delete;
    if delete > 0 && keyboard_app() == SPOTLIGHT {
        // after a backspace Spotlight fills in its suggestion again, so select the old text and type over it
        type_text(proxy, &[CLEAR as u16]);
        for _ in 0..delete + 1 {
            post(proxy, keys::LEFT as u16, SHIFT | ARROW, &[]);
        }
        delete = edit.insert.is_empty() as usize; // the whole selection goes with one backspace
    } else if delete > 0 && front_app().is_some_and(|app| fills_in_text(&app.id)) {
        type_text(proxy, &[CLEAR as u16]);
        delete += 1;
    }
    for _ in 0..delete {
        post(proxy, keys::DELETE as u16, 0, &[]);
    }
    let units: Vec<u16> = edit.insert.encode_utf16().collect();
    for part in units.chunks(MAX_UNITS) {
        type_text(proxy, part);
    }
}

unsafe fn type_text(proxy: Ptr, text: &[u16]) {
    post(proxy, 0, 0, text);
}

/// Presses and releases a key. If text is not empty the key types text
unsafe fn post(proxy: Ptr, code: u16, flags: u64, text: &[u16]) {
    for down in [true, false] {
        let event = CGEventCreateKeyboardEvent(null_mut(), code, down);
        if event.is_null() {
            return;
        }
        CGEventSetFlags(event, flags); // not what the typist holds, such as Shift
        if !text.is_empty() {
            CGEventKeyboardSetUnicodeString(event, text.len(), text.as_ptr());
        }
        CGEventTapPostEvent(proxy, event);
        CFRelease(event);
    }
}
