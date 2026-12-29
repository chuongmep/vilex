//! Asks the app in front where the cursor is, through Accessibility.
//!
//! Whether the keys of a browser go to a web page or to its address bar.
//! Only the address bar needs CLEAR. A page may drop that character, and then the extra backspace
//! takes a letter: phẩm became pẩm and quá became qá.

use super::{ffi::*, keyboard::front_app, spotlight};
use crate::app::{is_firefox, is_page, with};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    ptr::null_mut,
    thread,
    time::{Duration, Instant},
};

/// Typing waits for the answer, so give up soon
const TIMEOUT: f32 = 0.05;
/// Look at most this many levels up from the box with the cursor
const MAX_DEPTH: usize = 60;
/// Ask again after this long: a page can take the cursor by itself
const KEEP: Duration = Duration::from_secs(1);
/// Read at most this many characters before the cursor: enough for a word and what it follows
const MAX_BEFORE: usize = 64;
/// Read at most this many characters after the cursor: enough for the rest of a word
const MAX_AFTER: usize = 16;
/// kAXValueTypeCFRange
const CF_RANGE: u32 = 4;
/// kAXErrorNoValue
const NO_VALUE: i32 = -25212;
/// Wait at most this long for an app that starts to tell where its cursor is, and look this often
const WAKE_WAIT: Duration = Duration::from_millis(200);
const WAKE_STEP: Duration = Duration::from_millis(5);

thread_local! {
    /// the latest answer, until the cursor may have moved to another box
    static IN_PAGE: Cell<Option<(bool, Instant)>> = const { Cell::new(None) };
    /// the latest line in the diagnostic log, which stays short this way
    static NOTED: Cell<&'static str> = const { Cell::new("") };
    /// the processes that wake_and_read waited for in vain
    static SILENT: RefCell<Vec<i32>> = const { RefCell::new(vec![]) };
    /// how often wake_firefox asked since Firefox came to the front
    static WAKE_TRIES: Cell<u32> = const { Cell::new(0) };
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

/// The app in front, to be released by the caller.
/// The system-wide element answers with an error for browsers, so ask the app itself
unsafe fn front() -> Ptr {
    let workspace = msg!(class(c"NSWorkspace"), c"sharedWorkspace");
    let front = msg!(workspace, c"frontmostApplication");
    let app = AXUIElementCreateApplication(msg!(front, c"processIdentifier") as usize as i32);
    AXUIElementSetMessagingTimeout(app, TIMEOUT);
    app
}

/// Title of the window in use. None: the app does not tell, or it is Vilex, which cannot answer itself
pub fn window_title() -> Option<String> {
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let app = front();
        let mut pid = 0;
        AXUIElementGetPid(app, &mut pid);
        let own = pid as u32 == std::process::id();
        let window = (!own).then(|| attribute(app, "AXFocusedWindow").ok());
        CFRelease(app);
        let title = window.flatten().and_then(|window| {
            AXUIElementSetMessagingTimeout(window, TIMEOUT);
            let title = attribute(window, "AXTitle").ok();
            CFRelease(window);
            title
        });
        let title = title.map(|title| {
            let known = text(title);
            CFRelease(title);
            known
        });
        objc_autoreleasePoolPop(pool);
        title
    }
}

/// The characters before and after the cursor, at most MAX_BEFORE and MAX_AFTER. Both are empty while some text is
/// selected. None: the app does not tell
pub unsafe fn text_around() -> Option<(String, String)> {
    if spotlight::has_keys() {
        return None;
    }
    let pool = objc_autoreleasePoolPush();
    let app = front();
    let around = read_focused(app).or_else(|| wake_and_read(app));
    CFRelease(app);
    objc_autoreleasePoolPop(pool);
    around
}

unsafe fn read_focused(app: Ptr) -> Option<(String, String)> {
    attribute(app, "AXFocusedUIElement")
        .ok()
        .and_then(|element| read_around(element))
}

/// Chrome and apps built with Electron, such as Claude, only name the box with the cursor after a program asks for the
/// role of the app. They need about 50 ms for it, so wait. An app that still does not tell is not waited for again
unsafe fn wake_and_read(app: Ptr) -> Option<(String, String)> {
    let mut pid = 0;
    AXUIElementGetPid(app, &mut pid);
    if SILENT.with_borrow(|silent| silent.contains(&pid)) {
        return None;
    }
    if let Ok(role) = attribute(app, "AXRole") {
        CFRelease(role);
    }
    let start = Instant::now();
    while start.elapsed() < WAKE_WAIT {
        thread::sleep(WAKE_STEP);
        let around = read_focused(app);
        if around.is_some() {
            return around;
        }
    }
    SILENT.with_borrow_mut(|silent| silent.push(pid));
    // some Electron apps may only know this. It takes about two seconds, so it helps the next word. Others refuse it
    let yes = msg!(class(c"NSNumber"), c"numberWithBool:", 1 => i8);
    AXUIElementSetAttributeValue(app, string("AXManualAccessibility"), yes);
    None
}

/// Firefox reads out a page only if it was opened, focused or changed after a program asked for the role of the app and
/// what is in its window. So ask as soon as it comes to the front, not when a word is already lost
pub unsafe fn wake_firefox() {
    WAKE_TRIES.set(0);
    add_timer(0.0, 0.0, on_wake_firefox);
}

/// While Firefox starts, its window answers before the part that reads out pages runs, and nothing tells the two apart.
/// So go on asking, often enough to come before the first page
unsafe extern "C" fn on_wake_firefox(_: Ptr, _: Ptr) {
    const TRIES: u32 = 100;
    const EVERY: f64 = 0.1;
    let pool = objc_autoreleasePoolPush();
    if front_app().is_some_and(|app| is_firefox(&app.id)) {
        let app = front();
        let _ = ask_window(app);
        CFRelease(app);
        let tries = WAKE_TRIES.get() + 1;
        WAKE_TRIES.set(tries);
        if tries < TRIES {
            add_timer(EVERY, 0.0, on_wake_firefox);
        }
    }
    objc_autoreleasePoolPop(pool);
}

/// Stops at the first question without an answer, so that typing does not wait for an app that is still starting
unsafe fn ask_window(app: Ptr) -> Result<(), i32> {
    CFRelease(attribute(app, "AXRole")?);
    let window = attribute(app, "AXFocusedWindow")?;
    AXUIElementSetMessagingTimeout(window, TIMEOUT);
    let children = attribute(window, "AXChildren");
    CFRelease(window);
    CFRelease(children?);
    CFRelease(attribute(app, "AXFocusedUIElement")?);
    Ok(())
}

/// Releases element
unsafe fn read_around(element: Ptr) -> Option<(String, String)> {
    AXUIElementSetMessagingTimeout(element, TIMEOUT);
    let around = cursor(element).and_then(|at| {
        // the first letter typed replaces what is selected, so it goes on with no word
        let Some(at) = at else {
            return Some(Default::default());
        };
        let start = at - at.min(MAX_BEFORE);
        let read = |from, to| {
            let text = read_range(element, from, to);
            text.or_else(|| read_value(element, from, to))
        };
        let before = if at > 0 {
            read(start, at)?
        } else {
            String::new()
        };
        // without it only what is before the cursor counts, as at the end of a word
        let length = length(element).unwrap_or(at);
        let end = length.min(at + MAX_AFTER);
        let after = (end > at).then(|| read(at, end)).flatten();
        Some((before, after.unwrap_or_default()))
    });
    CFRelease(element);
    around
}

/// How many UTF-16 units are in the box
unsafe fn length(element: Ptr) -> Option<usize> {
    let size = |name, right_type, measure: fn(Ptr) -> usize| {
        let value = attribute(element, name).ok()?;
        let size = (CFGetTypeID(value) == right_type).then(|| measure(value));
        CFRelease(value);
        size
    };
    let number = |count| msg!(count, c"integerValue") as usize;
    let units = |text| msg!(text, c"length") as usize;
    // Terminal only gives the whole text
    size("AXNumberOfCharacters", CFNumberGetTypeID(), number)
        .or_else(|| size("AXValue", CFStringGetTypeID(), units))
}

/// How many UTF-16 units are before the cursor. Some(None): some text is selected. None: the app does not tell
unsafe fn cursor(element: Ptr) -> Option<Option<usize>> {
    let selected = attribute(element, "AXSelectedTextRange").ok()?;
    let mut range = Range::default();
    let known = AXValueGetValue(selected, CF_RANGE, &mut range as *mut Range as Ptr) != 0;
    CFRelease(selected);
    (known && range.start >= 0).then(|| (range.len == 0).then_some(range.start as usize))
}

unsafe fn read_range(element: Ptr, start: usize, end: usize) -> Option<String> {
    let range = Range {
        start: start as isize,
        len: (end - start) as isize,
    };
    let range = AXValueCreate(CF_RANGE, &range as *const Range as *const c_void);
    let mut value = null_mut();
    let name = string("AXStringForRange");
    let error = AXUIElementCopyParameterizedAttributeValue(element, name, range, &mut value);
    CFRelease(range);
    if error != 0 || value.is_null() {
        return None;
    }
    let complete = msg!(value, c"length") as usize == end - start;
    let before = text(value);
    CFRelease(value);
    complete.then_some(before)
}

/// For apps that only give the whole text of a box
unsafe fn read_value(element: Ptr, start: usize, end: usize) -> Option<String> {
    let value = attribute(element, "AXValue").ok()?;
    let is_text = CFGetTypeID(value) == CFStringGetTypeID();
    let whole = if is_text { text(value) } else { String::new() };
    CFRelease(value);
    let units: Vec<u16> = whole.encode_utf16().collect();
    String::from_utf16(units.get(start..end)?).ok()
}

unsafe fn ask() -> Option<bool> {
    let app = front();
    let focused = attribute(app, "AXFocusedUIElement");
    CFRelease(app);
    let mut element = match focused {
        Ok(element) => element,
        // Chrome names its address bar, but for a page it says this until something else turns its web support on
        Err(NO_VALUE) => return Some(true),
        Err(_) => return None,
    };
    let mut roles = vec![];
    while roles.len() < MAX_DEPTH {
        roles.push(role(element));
        let parent = attribute(element, "AXParent");
        CFRelease(element);
        match parent {
            Ok(parent) if is_page(&roles).is_none() => element = parent,
            Ok(parent) => {
                CFRelease(parent);
                return is_page(&roles);
            }
            Err(_) => return is_page(&roles),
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
