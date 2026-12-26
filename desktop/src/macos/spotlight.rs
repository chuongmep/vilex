//! Spotlight fills in the rest of a suggestion as grey text: typing ca shows ca[lculator].
//! The first backspace only removes the grey part, so caf gave caà.

use super::ffi::*;
use std::ptr::null_mut;

const SPOTLIGHT: &str = "com.apple.Spotlight";

/// Typing waits for Spotlight to answer, so give up after this many seconds
const TIMEOUT: f32 = 0.1;
/// Spotlight is often busy right after it opens, so ask more than once
const TRIES: usize = 2;
/// kAXErrorCannotComplete: no answer in time
const NO_ANSWER: i32 = -25204;

/// Whether keys go to Spotlight and its cursor is at the end of the text, the only place where it fills in more
pub unsafe fn may_suggest() -> bool {
    ask_field(|field| is_cursor_at_end(field))
}

/// Whether keys go to Spotlight and not to the app in front
pub unsafe fn has_keys() -> bool {
    ask_field(|_| true)
}

/// Asks the box in Spotlight that gets the keys. false: there is none.
/// Spotlight is a panel above the app in front and never becomes that app, so ask Spotlight itself
unsafe fn ask_field(question: impl FnOnce(Ptr) -> bool) -> bool {
    let pool = objc_autoreleasePoolPush();
    let copies = msg!(
        class(c"NSRunningApplication"),
        c"runningApplicationsWithBundleIdentifier:",
        string(SPOTLIGHT) => Ptr,
    );
    let copy = msg!(copies, c"firstObject");
    let mut answer = false;
    if !copy.is_null() {
        let app = AXUIElementCreateApplication(msg!(copy, c"processIdentifier") as usize as i32);
        AXUIElementSetMessagingTimeout(app, TIMEOUT);
        let field = attribute(app, "AXFocusedUIElement");
        if !field.is_null() {
            AXUIElementSetMessagingTimeout(field, TIMEOUT);
            answer = question(field);
            CFRelease(field);
        }
        CFRelease(app);
    }
    objc_autoreleasePoolPop(pool);
    answer
}

/// Also true if Spotlight does not say where the cursor is, because it is nearly always at the end
unsafe fn is_cursor_at_end(field: Ptr) -> bool {
    /// kAXValueTypeCFRange
    const RANGE: u32 = 4;
    let typed = attribute(field, "AXValue");
    let selected = attribute(field, "AXSelectedTextRange");
    let mut range = Range::default();
    let known = !typed.is_null()
        && !selected.is_null()
        && AXValueGetValue(selected, RANGE, &mut range as *mut Range as Ptr) != 0;
    let at_end = !known || range.start + range.len == msg!(typed, c"length") as isize;
    for value in [typed, selected] {
        if !value.is_null() {
            CFRelease(value);
        }
    }
    at_end
}

/// An attribute of an Accessibility element, to be released by the caller. null: none, or no answer
unsafe fn attribute(element: Ptr, name: &str) -> Ptr {
    let mut value = null_mut();
    for _ in 0..TRIES {
        if AXUIElementCopyAttributeValue(element, string(name), &mut value) != NO_ANSWER {
            break;
        }
    }
    value
}
