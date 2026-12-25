//! Detects password boxes, so that keys there go straight through, unchanged and not learned.

use super::ffi::*;
use std::{
    mem::zeroed,
    ptr::null_mut,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

/// The window whose cursor is in a password box, 0 if none. The keyboard hook only reads this number and asks nothing of
/// other apps, because a slow hook slows typing everywhere, and Windows removes a hook that takes too long
static SECRET: AtomicUsize = AtomicUsize::new(0);
/// The window that just received the cursor. Taken from the Windows event, not from the foreground window: the two may
/// differ for a moment, and then the other window must not be mistaken for a password box
static FOCUSED: AtomicUsize = AtomicUsize::new(0);
static FOCUS_MOVED: AtomicBool = AtomicBool::new(false);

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
    let mut ask_again = false;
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
    let secret = if is_password(automation) {
        FOCUSED.load(Relaxed)
    } else {
        0
    };
    SECRET.store(secret, Relaxed);
}

/// Whether the box with the cursor, anywhere on the computer, is a password box
unsafe fn is_password(automation: Ptr) -> bool {
    // positions in the vtables of IUIAutomation and IUIAutomationElement
    const GET_FOCUSED_ELEMENT: usize = 8;
    const RELEASE: usize = 2;
    const GET_CURRENT_PROPERTY_VALUE: usize = 10;
    const UIA_IS_PASSWORD_PROPERTY_ID: i32 = 30019;
    const VT_BOOL: u16 = 11;

    type GetFocused = unsafe extern "system" fn(Ptr, *mut Ptr) -> i32;
    type GetProperty = unsafe extern "system" fn(Ptr, i32, *mut Variant) -> i32;
    type Release = unsafe extern "system" fn(Ptr) -> u32;

    let mut element = null_mut();
    let get_focused: GetFocused = com_method(automation, GET_FOCUSED_ELEMENT);
    if get_focused(automation, &mut element) < 0 || element.is_null() {
        return false;
    }
    let get_property: GetProperty = com_method(element, GET_CURRENT_PROPERTY_VALUE);
    let release: Release = com_method(element, RELEASE);
    let mut value: Variant = zeroed();
    let found = get_property(element, UIA_IS_PASSWORD_PROPERTY_ID, &mut value) >= 0;
    let yes = found && value.kind == VT_BOOL && value.value[0] as u16 != 0;
    VariantClear(&mut value);
    release(element);
    yes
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
