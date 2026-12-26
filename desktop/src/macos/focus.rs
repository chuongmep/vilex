//! Whether the keys of a browser go to a web page or to its address bar.
//! Only the address bar needs CLEAR. A page may drop that character, and then the extra backspace
//! takes a letter: phẩm became pẩm and quá became qá.

use super::ffi::*;
use crate::app::with;
use std::{
    cell::Cell,
    ptr::null_mut,
    time::{Duration, Instant},
};

/// Typing waits for the answer, so give up soon
const TIMEOUT: f32 = 0.05;
/// Look at most this many levels up from the box with the cursor
const MAX_DEPTH: usize = 60;
/// Ask again after this long: a page can take the cursor by itself
const KEEP: Duration = Duration::from_secs(1);
/// kAXErrorNoValue
const NO_VALUE: i32 = -25212;

thread_local! {
    /// the latest answer, until the cursor may have moved to another box
    static IN_PAGE: Cell<Option<(bool, Instant)>> = const { Cell::new(None) };
    /// the latest line in the diagnostic log, which stays short this way
    static NOTED: Cell<&'static str> = const { Cell::new("") };
}

/// A click, a shortcut, Enter or another app: ask again before the next fix
pub fn moved() {
    IN_PAGE.set(None);
}

/// The box with the cursor is part of a web page. None: the browser does not tell
pub unsafe fn in_page() -> Option<bool> {
    let start = Instant::now();
    if let Some((known, at)) = IN_PAGE.get() {
        if start - at < KEEP {
            return Some(known);
        }
    }
    let pool = objc_autoreleasePoolPush();
    let answer = ask();
    objc_autoreleasePoolPop(pool);
    let place = match answer {
        Some(true) => "a web page",
        Some(false) => "the address bar or another box outside the page",
        None => "unknown",
    };
    if NOTED.replace(place) != place {
        with(|a| a.diagnose(&format!("browser: typing in {place}")));
    }
    IN_PAGE.set(answer.map(|answer| (answer, start)));
    answer
}

unsafe fn ask() -> Option<bool> {
    // the system-wide element answers with an error for browsers, so ask the app in front
    let workspace = msg!(class(c"NSWorkspace"), c"sharedWorkspace");
    let front = msg!(workspace, c"frontmostApplication");
    let app = AXUIElementCreateApplication(msg!(front, c"processIdentifier") as usize as i32);
    AXUIElementSetMessagingTimeout(app, TIMEOUT);
    let focused = attribute(app, "AXFocusedUIElement");
    CFRelease(app);
    let mut element = match focused {
        Ok(element) => element,
        // Chrome names its address bar, but for a page it says this until something else turns its web support on
        Err(NO_VALUE) => return Some(true),
        Err(_) => return None,
    };
    for _ in 0..MAX_DEPTH {
        let role = role(element);
        let parent = attribute(element, "AXParent");
        CFRelease(element);
        let known = match role.as_str() {
            "AXWebArea" => Some(true),
            "AXWindow" | "AXApplication" => Some(false),
            _ => None,
        };
        match parent {
            Ok(parent) if known.is_none() => element = parent,
            Ok(parent) => {
                CFRelease(parent);
                return known;
            }
            Err(_) => return known,
        }
    }
    CFRelease(element);
    None
}

unsafe fn role(element: Ptr) -> String {
    let Ok(role) = attribute(element, "AXRole") else {
        return String::new();
    };
    let name = text(role);
    CFRelease(role);
    name
}

/// The caller releases the value. Err: an AXError
unsafe fn attribute(element: Ptr, name: &str) -> Result<Ptr, i32> {
    let mut value = null_mut();
    match AXUIElementCopyAttributeValue(element, string(name), &mut value) {
        0 if !value.is_null() => Ok(value),
        0 => Err(NO_VALUE),
        error => Err(error),
    }
}
