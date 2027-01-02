//! Event tap: receives keys and mouse for the whole computer, fixes text with synthetic keys.

use super::{
    ffi::*,
    focus,
    menu::{self, refresh},
    spotlight,
};
use crate::app::{
    carrier, is_browser, needs_clear, one_letter_a_key, with, App, FrontApp, Held, Item, Key, Mod,
    Tap, CLEAR, DOUBLE_MS,
};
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
const ALT: u64 = 0x8_0000;
const CMD: u64 = 0x10_0000;
const ALT_CMD: u64 = ALT | CMD;

/// kCGKeyboardEventKeycode
const KEYCODE_FIELD: u32 = 9;
/// kCGKeyboardEventAutorepeat: not 0 while the key is held
const REPEAT_FIELD: u32 = 8;

/// Mac keyboard key codes
mod keys {
    pub const RETURN: i64 = 36;
    pub const TAB: i64 = 48;
    pub const DELETE: i64 = 51;
    pub const ESCAPE: i64 = 53;
    pub const SHIFT_LEFT: i64 = 56;
    pub const CONTROL_LEFT: i64 = 59;
    pub const SHIFT_RIGHT: i64 = 60;
    pub const CONTROL_RIGHT: i64 = 62;
    pub const KEYPAD_ENTER: i64 = 76;
    pub const FORWARD_DELETE: i64 = 117;
    pub const LEFT: i64 = 123;
    pub const RIGHT: i64 = 124;
}

/// kCGAnnotatedSessionEventTap: events posted there come after the tap of Vilex, so they do not come back here
const AFTER_TAP: u32 = 2;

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

/// Takes over what the settings window just changed and the input method the computer uses now, and shows it in the menu
/// bar. Called at each key and click, and regularly, so that the icon is right before the next key too
pub unsafe fn follow() {
    let other = uses_other_ime();
    let changed = with(|a| a.sync() | a.yield_to_system(other));
    if changed || menu::is_outdated() {
        refresh();
    }
}

unsafe extern "C" fn on_event(proxy: Ptr, kind: u32, event: Ptr, _: Ptr) -> Ptr {
    follow();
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
            focus::moved();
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
        Some(Tap::Wait) => add_timer(DOUBLE_MS as f64 / 1000.0, 0.0, switch_after_wait),
        Some(Tap::Toggle) => {
            with(|a| a.toggle(Item::On));
            refresh();
        }
        None => {}
    }
}

unsafe extern "C" fn switch_after_wait(_: Ptr, _: Ptr) {
    if let Some(edit) = with(App::switch_after_wait) {
        send(null_mut(), &edit);
    }
}

/// true: block this key
unsafe fn handle_key(proxy: Ptr, event: Ptr) -> bool {
    let flags = CGEventGetFlags(event);
    let shortcut = flags & (CTRL | ALT_CMD) != 0;
    let code = CGEventGetIntegerValueField(event, KEYCODE_FIELD);
    let held = Held {
        ctrl: flags & CTRL != 0,
        alt: flags & ALT != 0,
        shift: flags & SHIFT != 0,
        cmd: flags & CMD != 0,
    };
    // releases do not come here, but macOS marks a repeat itself
    let is_repeat = CGEventGetIntegerValueField(event, REPEAT_FIELD) != 0;
    if with(|a| a.press_shortcut(held, code as u32)).is_some() {
        if !is_repeat {
            with(|a| a.toggle(Item::On));
            refresh();
        }
        return true;
    }
    // with Shift they select
    let moves = || flags & SHIFT == 0 && moves_one_letter();
    let key = match code {
        _ if shortcut => Key::Other,
        keys::DELETE => Key::Backspace,
        keys::RETURN | keys::TAB | keys::KEYPAD_ENTER => Key::Close,
        keys::LEFT if moves() => Key::Left,
        keys::RIGHT if moves() => Key::Right,
        _ => typed_char(event).map_or(Key::Other, Key::Char),
    };
    if is_repeat {
        if let Some(block) = with(|a| a.repeat(key)) {
            return block;
        }
    }
    let close = matches!(key, Key::Close);
    if matches!(key, Key::Other) {
        focus::moved();
        with(|a| {
            a.forgetting(match code {
                _ if shortcut => "shortcut",
                keys::ESCAPE => return a.escape(),
                _ => "arrow or other key",
            })
        });
    }
    if with(|a| a.needs_word(key)) {
        let around = focus::text_around();
        with(|a| a.take_up(around.as_ref().map(|(before, after)| (&**before, &**after))));
    }
    let edit = with(|a| a.press(key));
    if let Some(edit) = &edit {
        send(proxy, edit);
    }
    if close {
        focus::moved();
    }
    // the corrected text goes first, then Enter or Tab as usual
    edit.is_some() && !close
}

/// Whether an arrow key moves the cursor by one letter. Spotlight and the address bar select their suggestion, and then
/// it moves by another amount
unsafe fn moves_one_letter() -> bool {
    let in_browser = front_app().is_some_and(|app| is_browser(&app.id));
    !spotlight::has_keys() && (!in_browser || focus::in_page() == Some(true))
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

/// Deletes, then types again. Keys sent through the proxy reach the app before the current key and do not come back here.
/// proxy: null when no key is being handled
unsafe fn send(proxy: Ptr, edit: &Edit) {
    let mut delete = edit.delete;
    let app = front_app().map_or(String::new(), |app| app.id);
    if delete > 0 && spotlight::may_suggest() {
        // removes only the filled-in text
        post(proxy, keys::FORWARD_DELETE as u16, &[]);
    } else if delete > 0 && needs_clear(&app, || focus::in_page()) {
        post(proxy, 0, &[CLEAR as u16]);
        delete += 1;
    }
    for _ in 0..delete {
        post(proxy, keys::DELETE as u16, &[]);
    }
    if one_letter_a_key(&app) {
        for letter in edit.insert.chars() {
            post(proxy, 0, letter.encode_utf16(&mut [0; 2]));
        }
        return;
    }
    let units: Vec<u16> = edit.insert.encode_utf16().collect();
    for part in units.chunks(MAX_UNITS) {
        post(proxy, 0, part);
    }
}

/// The key is down on the keyboard, whatever programs made of it
unsafe fn is_held(code: u16) -> bool {
    /// kCGEventSourceStateHIDSystemState
    const HARDWARE: i32 = 1;
    CGEventSourceKeyState(HARDWARE, code)
}

/// Presses and releases a key. If text is not empty, a key that is not held types text and code does not matter
unsafe fn post(proxy: Ptr, code: u16, text: &[u16]) {
    let code = if text.is_empty() {
        code
    } else {
        carrier(|key| is_held(key))
    };
    for down in [true, false] {
        let event = CGEventCreateKeyboardEvent(null_mut(), code, down);
        if event.is_null() {
            return;
        }
        CGEventSetFlags(event, 0); // the typist may be holding Shift
        if !text.is_empty() {
            CGEventKeyboardSetUnicodeString(event, text.len(), text.as_ptr());
        }
        if proxy.is_null() {
            CGEventPost(AFTER_TAP, event);
        } else {
            CGEventTapPostEvent(proxy, event);
        }
        CFRelease(event);
    }
}
