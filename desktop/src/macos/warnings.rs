//! Notices in the menu about things on this Mac that stop Vilex or change what it typed.

use super::{ffi::*, menu};
use std::{
    cell::{Cell, RefCell},
    process::Command,
    ptr::null_mut,
};

const CHECK_EVERY: f64 = 2.0;
/// Every password box turns secure input on, so only speak up when it stays on for this many checks in a row
const SECURE_CHECKS: u32 = 5;

#[derive(Clone, Default, PartialEq)]
pub struct Warnings {
    /// secure input is on, so no input method gets any keys. The app that turned it on, empty if unknown
    pub blocked_by: Option<String>,
    /// macOS corrects spelling by itself and changes words Vilex typed right: đi becomes dì
    pub spelling: bool,
}

thread_local! {
    static NOW: RefCell<Warnings> = RefCell::default();
    static SECURE_FOR: Cell<u32> = const { Cell::new(0) };
}

pub fn now() -> Warnings {
    NOW.with_borrow(Warnings::clone)
}

pub unsafe fn watch() {
    check(null_mut(), null_mut());
    add_timer(CHECK_EVERY, CHECK_EVERY, check);
}

unsafe extern "C" fn check(_: Ptr, _: Ptr) {
    let pool = objc_autoreleasePoolPush();
    let checks = if IsSecureEventInputEnabled() != 0 {
        SECURE_FOR.get().saturating_add(1)
    } else {
        0
    };
    SECURE_FOR.set(checks);
    let spell_checker = class(c"NSSpellChecker");
    let spelling = msg!(spell_checker, c"isAutomaticSpellingCorrectionEnabled");
    let warnings = Warnings {
        blocked_by: (checks >= SECURE_CHECKS).then(|| secure_app()),
        // BOOL is only in the low byte
        spelling: spelling as usize & 0xff != 0,
    };
    if NOW.replace(warnings.clone()) != warnings {
        menu::refresh();
    }
    objc_autoreleasePoolPop(pool);
}

/// Name of the app that turned secure input on. Empty if macOS does not tell
unsafe fn secure_app() -> String {
    let session = CGSessionCopyCurrentDictionary();
    if session.is_null() {
        return String::new();
    }
    let pid = msg!(session, c"objectForKey:", string("kCGSSessionSecureInputPID") => Ptr);
    let pid = msg!(pid, c"intValue") as usize as i32;
    CFRelease(session);
    let app = msg!(
        class(c"NSRunningApplication"),
        c"runningApplicationWithProcessIdentifier:",
        pid => i32,
    );
    text(msg!(app, c"localizedName"))
}

/// The page of System Settings with automatic spelling correction, under Text Input, Edit
pub fn open_keyboard_settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.Keyboard-Settings.extension")
        .status();
}
