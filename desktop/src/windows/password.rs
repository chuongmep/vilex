//! Nhận ra ô mật khẩu, để phím ở đó đi thẳng, không đổi, không học.

use super::ffi::*;
use std::{
    mem::zeroed,
    ptr::null_mut,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

/// Cửa sổ đang có con trỏ ở một ô mật khẩu, 0 nếu không. Hook bàn phím chỉ đọc số này, không hỏi gì
/// ứng dụng khác, vì hook chậm thì cả máy gõ chậm, và Windows còn tự gỡ hook nếu hook trả lời quá lâu
static SECRET: AtomicUsize = AtomicUsize::new(0);
/// Cửa sổ vừa nhận con trỏ. Lấy từ tin Windows báo, không lấy cửa sổ đang ở trước: hai cái có khi
/// lệch nhau một lúc, và khi đó không được coi nhầm cửa sổ kia là ô mật khẩu
static FOCUSED: AtomicUsize = AtomicUsize::new(0);
static FOCUS_MOVED: AtomicBool = AtomicBool::new(false);

/// Trình duyệt có khi báo con trỏ đã chuyển trước khi kịp cập nhật ô nào đang có con trỏ,
/// nên hỏi lại một lần sau chừng này mili giây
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

/// Con trỏ đang ở ô mật khẩu của cửa sổ đang dùng
pub fn in_password_field() -> bool {
    let secret = SECRET.load(Relaxed);
    secret != 0 && secret == unsafe { GetForegroundWindow() } as usize
}

/// Một luồng riêng nghe Windows báo con trỏ chuyển sang ô khác, rồi hỏi UI Automation, cách trình đọc
/// màn hình dùng, xem ô đang có con trỏ có phải ô mật khẩu không. Ô Edit của Windows, Edge, Chrome,
/// Firefox và ứng dụng WinUI đều trả lời được
pub fn watch_password_fields() {
    std::thread::spawn(|| unsafe {
        const COINIT_APARTMENTTHREADED: u32 = 2; // luồng này có vòng nhận tin
        const EVENT_OBJECT_FOCUS: u32 = 0x8005;
        // WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS: không nạp gì vào ứng dụng khác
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

/// Hỏi ngay sau khi nhận tin, không hỏi trong on_focus: UI Automation gọi sang tiến trình khác,
/// mà lúc đó Windows còn đang báo tin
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
    const GA_ROOT: u32 = 2; // so được với GetForegroundWindow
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

/// Ô đang có con trỏ trên cả máy có phải ô mật khẩu không
unsafe fn is_password(automation: Ptr) -> bool {
    // số thứ tự trong bảng hàm của IUIAutomation và IUIAutomationElement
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

    /// Mở một cửa sổ có ô mật khẩu và ô thường ở tiến trình khác, chuyển con trỏ qua lại,
    /// xem Vilex nhận ra đúng không. Cần màn hình thật và không ai dùng máy lúc chạy
    /// (cửa sổ thử phải ở trước), nên không chạy mặc định: cargo test -- --ignored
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
        // VILEX_THU_TRANG: lệnh PowerShell mở trình duyệt với một trang chuyển con trỏ
        // như cửa sổ trên, để thử cả trình duyệt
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
        // trước khi cửa sổ hiện
        if seen.first() == Some(&false) {
            seen.remove(0);
        }
        // ô mật khẩu, rồi ô thường, rồi ô mật khẩu, rồi ô thường
        assert_eq!(
            seen.get(..4),
            Some(&[true, false, true, false][..]),
            "con trỏ ở ô mật khẩu thì true: {seen:?}"
        );
    }
}
