//! Reads the word at the cursor from the screen, so that a click into a finished word is enough to correct it.

use super::{classic, ffi::*, password::focused_element, password::thread};
use std::{
    ptr::null_mut,
    sync::{Condvar, Mutex, PoisonError},
    time::Duration,
};

/// Asks the thread of password.rs for the text around the cursor
pub const WM_READ: u32 = 0x8010;
/// Same amounts as on macOS
const MAX_BEFORE: i32 = 64;
const MAX_AFTER: i32 = 16;
/// The hook waits this long at most, once after a click. Windows removes a hook that takes over 300 ms
const WAIT: Duration = Duration::from_millis(100);

const IID_TEXT_PATTERN: Guid = Guid(
    0x32eba289,
    0x3583,
    0x42c9,
    [0x9c, 0x59, 0x3b, 0x6d, 0x9a, 0x1e, 0x9b, 0x6a],
);

const START: i32 = 0;
const END: i32 = 1;

type Around = Option<(String, String)>;

/// The question asked last, the last one answered, and that answer. An answer that comes too late does not count
struct Talk {
    asked: u32,
    answered: u32,
    around: Around,
}

static TALK: Mutex<Talk> = Mutex::new(Talk {
    asked: 0,
    answered: 0,
    around: None,
});
static ANSWER: Condvar = Condvar::new();

/// The characters before and after the cursor. Both are empty while some text is selected. None: the app does not tell,
/// or not in time. Another thread asks, because an app that hangs must not hold up the keyboard
pub fn text_around() -> Around {
    let mut talk = TALK.lock().unwrap_or_else(PoisonError::into_inner);
    talk.asked = talk.asked.wrapping_add(1);
    if unsafe { PostThreadMessageW(thread(), WM_READ, 0, 0) } == 0 {
        return None;
    }
    let (mut talk, _) = ANSWER
        .wait_timeout_while(talk, WAIT, |talk| talk.answered != talk.asked)
        .unwrap_or_else(PoisonError::into_inner);
    let in_time = talk.answered == talk.asked;
    talk.around.take().filter(|_| in_time)
}

/// Runs in the thread of password.rs when WM_READ arrives
pub unsafe fn answer(automation: Ptr) {
    let lock = || TALK.lock().unwrap_or_else(PoisonError::into_inner);
    let question = lock().asked;
    let around = read(automation).or_else(|| classic::text_around(MAX_BEFORE, MAX_AFTER));
    let mut talk = lock();
    talk.answered = question;
    talk.around = around;
    ANSWER.notify_all();
}

/// A COM object, released when dropped
struct Object(Ptr);

impl Drop for Object {
    fn drop(&mut self) {
        const RELEASE: usize = 2;
        type Release = unsafe extern "system" fn(Ptr) -> u32;
        unsafe {
            let release: Release = com_method(self.0, RELEASE);
            release(self.0);
        }
    }
}

impl Object {
    /// The object a method returned. None: it failed. Object(null) must never exist, since dropping it stops Vilex
    fn from(result: i32, object: Ptr) -> Option<Object> {
        (result >= 0 && !object.is_null()).then(|| Object(object))
    }

    /// Calls a method whose only argument is where to put the object it returns
    unsafe fn get(&self, slot: usize) -> Option<Object> {
        type Get = unsafe extern "system" fn(Ptr, *mut Ptr) -> i32;
        let get: Get = com_method(self.0, slot);
        let mut out = null_mut();
        let result = get(self.0, &mut out);
        Object::from(result, out)
    }
}

unsafe fn read(automation: Ptr) -> Around {
    // positions in the vtables of IUIAutomationTextPattern and IUIAutomationTextRangeArray
    const GET_SELECTION: usize = 5;
    const DOCUMENT_RANGE: usize = 7;
    const GET_ELEMENT: usize = 4;
    type GetElement = unsafe extern "system" fn(Ptr, i32, *mut Ptr) -> i32;

    let element = Object(focused_element(automation)?);
    let pattern = text_pattern(&element)?;
    let selections = pattern.get(GET_SELECTION)?;
    let get_element: GetElement = com_method(selections.0, GET_ELEMENT);
    let mut selection = null_mut();
    let result = get_element(selections.0, 0, &mut selection);
    let cursor = Object::from(result, selection)?;
    if compare(&cursor, START, &cursor, END)? != 0 {
        return Some(Default::default());
    }
    let all = pattern.get(DOCUMENT_RANGE)?;
    let before = stretch(&cursor, START, -MAX_BEFORE, &all)?;
    let after = stretch(&cursor, END, MAX_AFTER, &all)?;
    Some((before, after))
}

unsafe fn text_pattern(element: &Object) -> Option<Object> {
    const GET_CURRENT_PATTERN_AS: usize = 14;
    const UIA_TEXT_PATTERN_ID: i32 = 10014;
    type GetPattern = unsafe extern "system" fn(Ptr, i32, *const Guid, *mut Ptr) -> i32;
    let get: GetPattern = com_method(element.0, GET_CURRENT_PATTERN_AS);
    let mut out = null_mut();
    let result = get(element.0, UIA_TEXT_PATTERN_ID, &IID_TEXT_PATTERN, &mut out);
    Object::from(result, out)
}

/// Below 0: this end of a comes before that end of b
unsafe fn compare(a: &Object, end: i32, b: &Object, other: i32) -> Option<i32> {
    const COMPARE_ENDPOINTS: usize = 5;
    type Compare = unsafe extern "system" fn(Ptr, i32, Ptr, i32, *mut i32) -> i32;
    let compare: Compare = com_method(a.0, COMPARE_ENDPOINTS);
    let mut order = 0;
    (compare(a.0, end, b.0, other, &mut order) >= 0).then_some(order)
}

/// The text from the cursor to this many characters away, without leaving the box: a web page may have more text around it
unsafe fn stretch(cursor: &Object, end: i32, by: i32, all: &Object) -> Option<String> {
    const CLONE: usize = 3;
    const MOVE_ENDPOINT_BY_UNIT: usize = 14;
    const MOVE_ENDPOINT_BY_RANGE: usize = 15;
    const TEXT_UNIT_CHARACTER: i32 = 0;
    type ByUnit = unsafe extern "system" fn(Ptr, i32, i32, i32, *mut i32) -> i32;
    type ByRange = unsafe extern "system" fn(Ptr, i32, Ptr, i32) -> i32;

    let range = cursor.get(CLONE)?;
    let by_unit: ByUnit = com_method(range.0, MOVE_ENDPOINT_BY_UNIT);
    let mut moved = 0;
    if by_unit(range.0, end, TEXT_UNIT_CHARACTER, by, &mut moved) < 0 {
        return None;
    }
    if compare(&range, end, all, end)? * by.signum() > 0 {
        let by_range: ByRange = com_method(range.0, MOVE_ENDPOINT_BY_RANGE);
        if by_range(range.0, end, all.0, end) < 0 {
            return None;
        }
    }
    text(&range)
}

unsafe fn text(range: &Object) -> Option<String> {
    const GET_TEXT: usize = 12;
    type GetText = unsafe extern "system" fn(Ptr, i32, *mut *const u16) -> i32;
    let get_text: GetText = com_method(range.0, GET_TEXT);
    let mut string = std::ptr::null();
    if get_text(range.0, MAX_BEFORE * 2, &mut string) < 0 {
        return None;
    }
    if string.is_null() {
        return Some(String::new()); // how COM writes an empty text
    }
    let units = std::slice::from_raw_parts(string, SysStringLen(string) as usize);
    let text = String::from_utf16_lossy(units);
    SysFreeString(string);
    Some(text)
}
