//! Reads the text around the cursor in boxes that tell nothing to UI Automation: the Edit and RichEdit boxes of older
//! programs, by window messages, and Scintilla, the editor inside Notepad++.

use super::ffi::*;
use std::{mem::zeroed, ptr::null_mut};

/// Longer lines are not read
const MAX_LINE: usize = 4096;

pub const SMTO_ABORTIFHUNG: u32 = 2;
/// The longest wait for one answer. The hook waits for some of them
pub const TIMEOUT_MS: u32 = 30;

/// The characters before and after the cursor, both empty while some text is selected
pub unsafe fn text_around(before: i32, after: i32) -> Option<(String, String)> {
    let (window, class) = focused_box(GetForegroundWindow())?;
    if class == "scintilla" {
        scintilla(window, before, after)
    } else if class.contains("edit") {
        edit_box(window, before as usize, after as usize)
    } else {
        None
    }
}

/// The box with the cursor in this window, and its class in lower case. Libraries that build on Edit use a longer
/// name, such as WindowsForms10.EDIT.app.0
pub unsafe fn focused_box(front: Ptr) -> Option<(Ptr, String)> {
    let mut input: ThreadInput = zeroed();
    input.size = size_of::<ThreadInput>() as u32;
    let thread = GetWindowThreadProcessId(front, null_mut());
    if GetGUIThreadInfo(thread, &mut input) == 0 || input.focus.is_null() {
        return None;
    }
    let mut name = [0u16; 64];
    let len = GetClassNameW(input.focus, name.as_mut_ptr(), name.len() as i32);
    let class = String::from_utf16_lossy(&name[..len.max(0) as usize]);
    Some((input.focus, class.to_lowercase()))
}

/// Sends a message and gives the answer. None: the program hangs
pub unsafe fn ask(window: Ptr, message: u32, w: usize, l: isize) -> Option<usize> {
    let mut answer = 0;
    let flags = SMTO_ABORTIFHUNG;
    let ok = SendMessageTimeoutW(window, message, w, l, flags, TIMEOUT_MS, &mut answer);
    (ok != 0).then_some(answer)
}

/// Only the line with the cursor, because the whole text may be long. Windows copies what these messages point to
/// between the two programs
unsafe fn edit_box(window: Ptr, before: usize, after: usize) -> Option<(String, String)> {
    const EM_GETSEL: u32 = 0xB0;
    const EM_LINEINDEX: u32 = 0xBB;
    const EM_GETLINE: u32 = 0xC4;
    const EM_LINEFROMCHAR: u32 = 0xC9;

    let (mut start, mut end) = (0u32, 0u32);
    let to = |place: &mut u32| place as *mut u32 as usize;
    ask(window, EM_GETSEL, to(&mut start), to(&mut end) as isize)?;
    if start != end {
        return Some(Default::default());
    }
    let line = ask(window, EM_LINEFROMCHAR, start as usize, 0)?;
    let first = ask(window, EM_LINEINDEX, line, 0)?;
    let column = (start as usize).checked_sub(first)?;
    let mut text = vec![0u16; MAX_LINE];
    text[0] = MAX_LINE as u16; // how EM_GETLINE learns the size
    let len = ask(window, EM_GETLINE, line, text.as_mut_ptr() as isize)?.min(MAX_LINE);
    let text = &text[..len];
    if column > len {
        return None;
    }
    let left = &text[column.saturating_sub(before)..column];
    let right = &text[column..len.min(column + after)];
    Some((
        String::from_utf16_lossy(left),
        String::from_utf16_lossy(right),
    ))
}

/// Byte by byte, because its other messages need memory inside the program
unsafe fn scintilla(window: Ptr, before: i32, after: i32) -> Option<(String, String)> {
    const SCI_GETLENGTH: u32 = 2006;
    const SCI_GETCHARAT: u32 = 2007;
    const SCI_GETCURRENTPOS: u32 = 2008;
    const SCI_GETANCHOR: u32 = 2009;
    const SCI_GETCODEPAGE: u32 = 2137;
    const UTF_8: usize = 65001;
    /// Vietnamese letters take up to three
    const BYTES: usize = 3;

    if ask(window, SCI_GETCODEPAGE, 0, 0)? != UTF_8 {
        return None;
    }
    let cursor = ask(window, SCI_GETCURRENTPOS, 0, 0)?;
    if ask(window, SCI_GETANCHOR, 0, 0)? != cursor {
        return Some(Default::default());
    }
    let length = ask(window, SCI_GETLENGTH, 0, 0)?;
    let read = |place: usize| ask(window, SCI_GETCHARAT, place, 0).map(|byte| byte as u8);
    // up to the space: that is as far as a word goes
    let mut left = Vec::new();
    for place in (cursor.saturating_sub(before as usize)..cursor).rev() {
        let byte = read(place)?;
        left.push(byte);
        if byte.is_ascii_whitespace() {
            break;
        }
    }
    left.reverse();
    let mut right = Vec::new();
    for place in cursor..length.min(cursor + after as usize * BYTES) {
        let byte = read(place)?;
        if byte.is_ascii_whitespace() {
            break;
        }
        right.push(byte);
    }
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    Some((text(&left), text(&right)))
}
