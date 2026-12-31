//! Which box has the cursor: a password box, where keys go straight through, unchanged and not learned, or a box inside
//! a web page.

use super::{ffi::*, keyboard::program, service, text};
use crate::app::is_browser;
use std::{
    mem::zeroed,
    ptr::null_mut,
    sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed},
};

/// The window whose cursor is in a password box, 0 if none. The keyboard hook only reads this number and asks nothing of
/// other apps, because a slow hook slows typing everywhere, and Windows removes a hook that takes too long
static SECRET: AtomicUsize = AtomicUsize::new(0);
/// The browser window whose cursor is known to be in a box outside the web page, such as the address bar. 0 if none
static ADDRESS_BAR: AtomicUsize = AtomicUsize::new(0);
/// The window that just received the cursor. Taken from the Windows event, not from the foreground window: the two may
/// differ for a moment, and then the other window must not be mistaken for a password box
static FOCUSED: AtomicUsize = AtomicUsize::new(0);
static FOCUS_MOVED: AtomicBool = AtomicBool::new(false);
/// Goes up with every key or click that may move the cursor: an answer to an older question no longer counts
static MOVES: AtomicU32 = AtomicU32::new(0);
/// The thread that asks. 0: not running
static THREAD: AtomicU32 = AtomicU32::new(0);

/// A browser may report that the cursor moved before it has updated which box has it,
/// so ask once more after this many milliseconds
const ASK_AGAIN_MS: u32 = 300;

const CLSID_CUI_AUTOMATION: Guid = Guid(
    0xff48dba4,
    0x60ef,
    0x4201,
    [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e],
);
const IID_IUI_AUTOMATION: Guid = Guid(
    0x30cbe57d,
    0xd9d0,
    0x452a,
    [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee],
);

/// The cursor is in a password box of the window in use
pub fn in_password_field() -> bool {
    let secret = SECRET.load(Relaxed);
    secret != 0 && secret == unsafe { GetForegroundWindow() } as usize
}

/// The cursor is in the address bar of the window in use. false: not there, or the browser does not tell.
/// A suggestion left in the address bar is easier to live with than a letter lost in a message
pub fn in_address_bar() -> bool {
    let bar = ADDRESS_BAR.load(Relaxed);
    bar != 0 && bar == unsafe { GetForegroundWindow() } as usize
}

/// A key such as Ctrl+L is about to move the cursor, most likely to the address bar. The answer may take a while on a
/// busy computer, so take it as such until then
pub fn leaves_page() {
    cursor_moves_to(unsafe { GetForegroundWindow() } as usize);
}

/// Enter, Tab or a click is about to move the cursor, maybe from the address bar into a page. A page that just opened may
/// take seconds to answer
pub fn leaves_address_bar() {
    cursor_moves_to(0);
}

fn cursor_moves_to(bar: usize) {
    MOVES.fetch_add(1, Relaxed);
    ADDRESS_BAR.store(bar, Relaxed);
    unsafe { PostThreadMessageW(THREAD.load(Relaxed), WM_NULL, 0, 0) };
}

/// The thread that asks other apps, 0 if it is not running
pub fn thread() -> u32 {
    THREAD.load(Relaxed)
}

/// A separate thread listens for Windows reporting that the cursor moved to another box, then asks UI Automation, the way screen
/// readers do, whether the box with the cursor is a password box. Windows Edit boxes, Edge, Chrome,
/// Firefox and WinUI apps all answer
pub fn watch_password_fields() {
    std::thread::spawn(|| unsafe {
        const COINIT_APARTMENTTHREADED: u32 = 2; // this thread has a message loop
        const EVENT_OBJECT_FOCUS: u32 = 0x8005;
        // WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS: loads nothing into other apps
        const FLAGS: u32 = 2;

        CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        let Some(automation) = create_automation() else {
            return;
        };
        let event = EVENT_OBJECT_FOCUS;
        if SetWinEventHook(event, event, null_mut(), on_focus, 0, 0, FLAGS).is_null() {
            return;
        }
        THREAD.store(GetCurrentThreadId(), Relaxed);
        watch(automation);
    });
}

unsafe fn create_automation() -> Option<Ptr> {
    const CLSCTX_INPROC_SERVER: u32 = 1;
    let mut automation = null_mut();
    let result = CoCreateInstance(
        &CLSID_CUI_AUTOMATION,
        null_mut(),
        CLSCTX_INPROC_SERVER,
        &IID_IUI_AUTOMATION,
        &mut automation,
    );
    (result >= 0 && !automation.is_null()).then_some(automation)
}

/// Asks right after the message arrives, not inside on_focus: UI Automation calls into another process,
/// while Windows is still delivering the event
unsafe fn watch(automation: Ptr) {
    const QS_ALLINPUT: u32 = 0x4FF;
    const WAIT_TIMEOUT: u32 = 0x102;
    const PM_REMOVE: u32 = 1;
    let mut msg: Msg = zeroed();
    // the browser may be open already, with no event to tell where its cursor is
    FOCUSED.store(GetForegroundWindow() as usize, Relaxed);
    let mut ask_again = true;
    loop {
        let wait = if ask_again { ASK_AGAIN_MS } else { u32::MAX };
        if MsgWaitForMultipleObjects(0, null_mut(), 0, wait, QS_ALLINPUT) == WAIT_TIMEOUT {
            ask_again = false;
            check_focus(automation);
            continue;
        }
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.msg == WM_QUIT {
                return;
            }
            // from cursor_moves_to. Asking right now would only find the old box
            ask_again |= msg.msg == WM_NULL;
            if msg.msg == text::WM_READ {
                text::answer(automation);
                continue;
            }
            DispatchMessageW(&msg);
        }
        if FOCUS_MOVED.swap(false, Relaxed) {
            check_focus(automation);
            ask_again = true;
        }
    }
}

unsafe extern "system" fn on_focus(_: Ptr, _: u32, hwnd: Ptr, _: i32, _: i32, _: u32, _: u32) {
    const GA_ROOT: u32 = 2; // comparable with GetForegroundWindow
    FOCUSED.store(GetAncestor(hwnd, GA_ROOT) as usize, Relaxed);
    FOCUS_MOVED.store(true, Relaxed);
}

unsafe fn check_focus(automation: Ptr) {
    let window = FOCUSED.load(Relaxed);
    let moves = MOVES.load(Relaxed);
    let element = focused_element(automation);
    let mark = |yes: bool| if yes { window } else { 0 };
    let secret = element.is_some_and(|element| is_password(element));
    SECRET.store(mark(secret), Relaxed);
    let bar = element.is_some_and(|e| {
        is_browser_window(window) && is_text_box(e) && is_in_page(automation, e) == Some(false)
    });
    if service::ACTIVE.load(Relaxed) {
        if let Some(editor) = element.map_or(Some(false), |e| is_editor(e)) {
            service::EDITOR.store(mark(editor), Relaxed);
        }
    }
    if moves == MOVES.load(Relaxed) {
        ADDRESS_BAR.store(mark(bar), Relaxed);
    }
    if let Some(element) = element {
        release(element);
    }
}

unsafe fn is_browser_window(window: usize) -> bool {
    let mut pid = 0;
    GetWindowThreadProcessId(window as Ptr, &mut pid);
    is_browser(&program(pid))
}

unsafe fn release(object: Ptr) {
    const RELEASE: usize = 2;
    type Release = unsafe extern "system" fn(Ptr) -> u32;
    let release: Release = com_method(object, RELEASE);
    release(object);
}

/// The box with the cursor, anywhere on the computer
pub unsafe fn focused_element(automation: Ptr) -> Option<Ptr> {
    // position in the vtable of IUIAutomation
    const GET_FOCUSED_ELEMENT: usize = 8;
    type GetFocused = unsafe extern "system" fn(Ptr, *mut Ptr) -> i32;
    let mut element = null_mut();
    let get_focused: GetFocused = com_method(automation, GET_FOCUSED_ELEMENT);
    (get_focused(automation, &mut element) >= 0 && !element.is_null()).then_some(element)
}

/// A property of this element, if it has the given type
unsafe fn property(element: Ptr, id: i32, kind: u16) -> Option<usize> {
    const GET_CURRENT_PROPERTY_VALUE: usize = 10;
    type GetProperty = unsafe extern "system" fn(Ptr, i32, *mut Variant) -> i32;
    let get_property: GetProperty = com_method(element, GET_CURRENT_PROPERTY_VALUE);
    let mut value: Variant = zeroed();
    let found = get_property(element, id, &mut value) >= 0 && value.kind == kind;
    let result = found.then_some(value.value[0]);
    VariantClear(&mut value);
    result
}

unsafe fn is_password(element: Ptr) -> bool {
    const UIA_IS_PASSWORD_PROPERTY_ID: i32 = 30019;
    const VT_BOOL: u16 = 11;
    property(element, UIA_IS_PASSWORD_PROPERTY_ID, VT_BOOL).is_some_and(|yes| yes as u16 != 0)
}

/// An editor of VS Code, by the class of the element that takes the keys. The terminal has another one, and it takes text
/// but does not let it be changed. None: a line of a list, such as the suggestions while typing. The keys still go where
/// they went before
unsafe fn is_editor(element: Ptr) -> Option<bool> {
    const GET_CURRENT_CLASS_NAME: usize = 30;
    type GetText = unsafe extern "system" fn(Ptr, *mut *const u16) -> i32;
    let get_class: GetText = com_method(element, GET_CURRENT_CLASS_NAME);
    let mut class = std::ptr::null();
    if get_class(element, &mut class) < 0 || class.is_null() {
        return Some(false);
    }
    let units = std::slice::from_raw_parts(class, SysStringLen(class) as usize);
    let name = String::from_utf16_lossy(units);
    SysFreeString(class);
    if name.contains("monaco-list-row") {
        return None;
    }
    Some(name.contains("native-edit-context") || name.contains("inputarea"))
}

const UIA_COMBO_BOX_CONTROL_TYPE_ID: u32 = 50003;
const UIA_EDIT_CONTROL_TYPE_ID: u32 = 50004;
const UIA_DOCUMENT_CONTROL_TYPE_ID: u32 = 50030;

unsafe fn control_type(element: Ptr) -> Option<u32> {
    const UIA_CONTROL_TYPE_PROPERTY_ID: i32 = 30003;
    const VT_I4: u16 = 3;
    property(element, UIA_CONTROL_TYPE_PROPERTY_ID, VT_I4).map(|kind| kind as u32)
}

/// A browser that is still busy may name its whole window instead of the box with the cursor
unsafe fn is_text_box(element: Ptr) -> bool {
    let kind = control_type(element);
    kind == Some(UIA_EDIT_CONTROL_TYPE_ID) || kind == Some(UIA_COMBO_BOX_CONTROL_TYPE_ID)
}

/// Whether this element is a web page or stands inside one. The address bar has only toolbars and the window around it.
/// None: the browser stopped answering on the way up
unsafe fn is_in_page(automation: Ptr, element: Ptr) -> Option<bool> {
    const GET_CONTROL_VIEW_WALKER: usize = 14;
    const GET_PARENT_ELEMENT: usize = 3;
    /// pages can nest deeply, but the thread must not walk forever
    const MAX_DEPTH: usize = 200;
    type GetWalker = unsafe extern "system" fn(Ptr, *mut Ptr) -> i32;
    type GetParent = unsafe extern "system" fn(Ptr, Ptr, *mut Ptr) -> i32;

    let is_page = |e: Ptr| Some(control_type(e)? == UIA_DOCUMENT_CONTROL_TYPE_ID);
    if is_page(element)? {
        return Some(true);
    }
    let mut walker = null_mut();
    let get_walker: GetWalker = com_method(automation, GET_CONTROL_VIEW_WALKER);
    if get_walker(automation, &mut walker) < 0 || walker.is_null() {
        return None;
    }
    let get_parent: GetParent = com_method(walker, GET_PARENT_ELEMENT);
    let (mut current, mut answer) = (element, None);
    for _ in 0..MAX_DEPTH {
        let mut parent = null_mut();
        let ok = get_parent(walker, current, &mut parent) >= 0;
        if current != element {
            release(current);
        }
        current = parent;
        if !ok || current.is_null() {
            // no parent: this was the desktop, the top of everything
            answer = ok.then_some(false);
            break;
        }
        answer = is_page(current);
        if answer != Some(false) {
            break;
        }
        // not the answer yet, if the walk ends here
        answer = None;
    }
    if !current.is_null() && current != element {
        release(current);
    }
    release(walker);
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opens a window with a password box and a normal box in another process, moves the cursor between them,
    /// and checks that Vilex notices. Needs a real screen and nobody using the computer meanwhile
    /// (the test window must be in front), so it does not run by default: cargo test -- --ignored
    #[test]
    #[ignore]
    fn sees_password_fields() {
        watch_password_fields();
        let form = r#"Add-Type -AssemblyName System.Windows.Forms
$f = New-Object Windows.Forms.Form; $f.TopMost = $true
$p = New-Object Windows.Forms.TextBox; $p.UseSystemPasswordChar = $true; $f.Controls.Add($p)
$t = New-Object Windows.Forms.TextBox; $t.Top = 40; $f.Controls.Add($t)
$n = 0; $timer = New-Object Windows.Forms.Timer; $timer.Interval = 1500
$timer.Add_Tick({ $script:n++; if ($n -ge 5) { $f.Close() } elseif ($n % 2) { $t.Focus() } else { $p.Focus() } })
$f.Add_Shown({ $f.Activate(); $p.Focus(); $timer.Start() }); [void]$f.ShowDialog()"#;
        // VILEX_THU_TRANG: a PowerShell command that opens a browser with a page that moves the cursor
        // like the window above, to test browsers too
        let form = std::env::var("VILEX_THU_TRANG").unwrap_or(form.into());
        let mut ps = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &form])
            .spawn()
            .unwrap();
        let mut seen = vec![];
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let v = in_password_field();
            if seen.last() != Some(&v) {
                seen.push(v);
            }
        }
        let _ = ps.wait();
        // before the window appears
        if seen.first() == Some(&false) {
            seen.remove(0);
        }
        // password box, normal box, password box, normal box
        assert_eq!(
            seen.get(..4),
            Some(&[true, false, true, false][..]),
            "con trỏ ở ô mật khẩu thì true: {seen:?}"
        );
    }
}
