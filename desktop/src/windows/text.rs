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
    // Before the first letter there is no word to go on with, and the text after may be a hint that goes away: VS Code
    // answers with "The editor is not accessible at this time", and empty boxes of a page with their label
    if before.is_empty() && !after.is_empty() {
        return None;
    }
    let new_word = before.ends_with(char::is_whitespace) || before.is_empty();
    (new_word || touches_letter(&cursor)?).then_some((before, after))
}

/// Many chat boxes draw a hint such as "Write a message" with CSS, and browsers pass it off as text before the cursor.
/// The cursor on the screen is then not right after its last letter. true if the app does not tell where the cursor is
unsafe fn touches_letter(cursor: &Object) -> Option<bool> {
    let Some(&at) = places(cursor)?.first() else {
        return Some(true);
    };
    let letter = moved(cursor, START, -1)?;
    let mut found = places(&letter)?;
    // Firefox only starts to work out where letters are when asked for the first time, and answers with nothing
    for _ in 0..5 {
        if !found.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        found = places(&letter)?;
    }
    Some(found.iter().any(|place| follows(at, *place)))
}

/// Where a text is on the screen: left, top, width, height
type Place = [f64; 4];

/// The cursor stands right after this letter. The hint has letters without a width
fn follows(cursor: Place, letter: Place) -> bool {
    let [x, y, _, height] = cursor;
    let [left, top, width, letter_height] = letter;
    let gap = (left + width - x).abs();
    width > 1.0 && gap <= height / 4.0 && y < top + letter_height && top < y + height
}

/// One place for each line of the text
unsafe fn places(range: &Object) -> Option<Vec<Place>> {
    const GET_BOUNDING_RECTANGLES: usize = 10;
    type GetPlaces = unsafe extern "system" fn(Ptr, *mut *mut SafeArray) -> i32;
    let get_places: GetPlaces = com_method(range.0, GET_BOUNDING_RECTANGLES);
    let mut array = null_mut();
    if get_places(range.0, &mut array) < 0 {
        return None;
    }
    if array.is_null() {
        return Some(vec![]);
    }
    let SafeArray { data, len, .. } = *array;
    let places = if data.is_null() {
        vec![]
    } else {
        std::slice::from_raw_parts(data as *const Place, len as usize / 4).to_vec()
    };
    SafeArrayDestroy(array);
    Some(places)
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

/// A copy of the range with this end moved by so many characters
unsafe fn moved(range: &Object, end: i32, by: i32) -> Option<Object> {
    const CLONE: usize = 3;
    const MOVE_ENDPOINT_BY_UNIT: usize = 14;
    const TEXT_UNIT_CHARACTER: i32 = 0;
    type ByUnit = unsafe extern "system" fn(Ptr, i32, i32, i32, *mut i32) -> i32;

    let copy = range.get(CLONE)?;
    let by_unit: ByUnit = com_method(copy.0, MOVE_ENDPOINT_BY_UNIT);
    let mut count = 0;
    (by_unit(copy.0, end, TEXT_UNIT_CHARACTER, by, &mut count) >= 0).then_some(copy)
}

/// The text from the cursor to this many characters away, without leaving the box: a web page may have more text around it
unsafe fn stretch(cursor: &Object, end: i32, by: i32, all: &Object) -> Option<String> {
    const MOVE_ENDPOINT_BY_RANGE: usize = 15;
    type ByRange = unsafe extern "system" fn(Ptr, i32, Ptr, i32) -> i32;

    let range = moved(cursor, end, by)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Measured in Edge and Firefox
    #[test]
    fn a_hint_is_not_text_before_the_cursor() {
        let cursor = [205.0, 100.0, 1.0, 26.0];
        assert!(follows(cursor, [193.0, 100.0, 12.0, 26.0]));
        assert!(!follows(cursor, [193.0, 100.0, 1.0, 26.0]));
        let at_the_start = [20.0, 107.0, 1.0, 26.0];
        assert!(!follows(at_the_start, [189.0, 107.0, 13.0, 26.0]));
        let next_line = [189.0, 155.0, 1.0, 26.0];
        assert!(!follows(next_line, [177.0, 107.0, 12.0, 26.0]));
    }
}
