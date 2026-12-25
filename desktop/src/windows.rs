//! Windows: hook bàn phím, sửa chữ bằng SendInput, biểu tượng ở khay. Một tiến trình duy nhất, không nạp gì vào ứng dụng khác.
use crate::{
    app::{icon_at, is_browser, with, App, Item, Key, Mod, Mode, Tap, CLEAR},
    ui,
};
use std::{
    cell::Cell,
    ffi::c_void,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
use vilex_core::typer::Edit;

#[path = "webview.rs"]
mod webview;
pub use webview::{close, framed, minimize, resize, window};

type Ptr = *mut c_void;
type Proc = unsafe extern "system" fn(i32, usize, isize) -> isize;
type WndProc = unsafe extern "system" fn(Ptr, u32, usize, isize) -> isize;
type EventProc = unsafe extern "system" fn(Ptr, u32, Ptr, i32, i32, u32, u32);

#[repr(C)]
struct KeyEvent {
    vk: u32,
    scan: u32,
    flags: u32,
    time: u32,
    extra: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct KeyInput {
    vk: u16,
    scan: u16,
    flags: u32,
    time: u32,
    extra: usize,
}
/// INPUT của Windows. Phần đuôi cho đủ cỡ của nhánh chuột
#[repr(C)]
#[derive(Clone, Copy)]
struct Input {
    kind: u32,
    key: KeyInput,
    pad: [u8; 8],
}
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
struct LastInput {
    size: u32,
    time: u32,
}
/// VARIANT của COM, cỡ 24 byte trên máy 64 bit
#[repr(C)]
#[derive(Clone, Copy)]
struct Variant {
    kind: u16,
    reserved: [u16; 3],
    value: [usize; 2],
}
#[repr(C)]
struct Msg {
    hwnd: Ptr,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    pt: Point,
    private: u32,
}
#[repr(C)]
struct WndClass {
    style: u32,
    proc: WndProc,
    cls_extra: i32,
    wnd_extra: i32,
    inst: Ptr,
    icon: Ptr,
    cursor: Ptr,
    brush: Ptr,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
struct NotifyIcon {
    size: u32,
    hwnd: Ptr,
    id: u32,
    flags: u32,
    callback: u32,
    icon: Ptr,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    version: u32,
    title: [u16; 64],
    info_flags: u32,
    guid: [u32; 4],
    balloon: Ptr,
}

#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(id: i32, f: Proc, inst: Ptr, thread: u32) -> Ptr;
    fn UnhookWindowsHookEx(h: Ptr) -> i32;
    fn SetTimer(h: Ptr, id: usize, ms: u32, f: Ptr) -> usize;
    fn GetLastInputInfo(i: *mut LastInput) -> i32;
    fn CallNextHookEx(h: Ptr, code: i32, w: usize, l: isize) -> isize;
    fn SendInput(n: u32, p: *const Input, size: i32) -> u32;
    fn GetAsyncKeyState(vk: i32) -> i16;
    fn GetKeyState(vk: i32) -> i16;
    fn GetForegroundWindow() -> Ptr;
    fn GetWindowThreadProcessId(h: Ptr, pid: *mut u32) -> u32;
    fn SendMessageTimeoutW(
        h: Ptr,
        m: u32,
        w: usize,
        l: isize,
        flags: u32,
        ms: u32,
        out: *mut usize,
    ) -> isize;
    fn GetKeyboardLayout(thread: u32) -> Ptr;
    fn ToUnicodeEx(
        vk: u32,
        scan: u32,
        state: *const u8,
        buf: *mut u16,
        n: i32,
        flags: u32,
        layout: Ptr,
    ) -> i32;
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Ptr,
        menu: Ptr,
        inst: Ptr,
        p: Ptr,
    ) -> Ptr;
    fn DefWindowProcW(h: Ptr, m: u32, w: usize, l: isize) -> isize;
    fn GetMessageW(m: *mut Msg, h: Ptr, a: u32, b: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostMessageW(h: Ptr, m: u32, w: usize, l: isize) -> i32;
    fn FindWindowW(class: *const u16, name: *const u16) -> Ptr;
    fn PostQuitMessage(code: i32);
    fn PostThreadMessageW(thread: u32, m: u32, w: usize, l: isize) -> i32;
    fn RegisterWindowMessageW(s: *const u16) -> u32;
    fn CreateIcon(
        inst: Ptr,
        w: i32,
        h: i32,
        planes: u8,
        bpp: u8,
        and: *const u8,
        xor: *const u8,
    ) -> Ptr;
    fn DestroyIcon(i: Ptr) -> i32;
    fn CreatePopupMenu() -> Ptr;
    fn AppendMenuW(m: Ptr, flags: u32, id: usize, s: *const u16) -> i32;
    fn TrackPopupMenu(m: Ptr, flags: u32, x: i32, y: i32, r: i32, h: Ptr, rect: Ptr) -> i32;
    fn DestroyMenu(m: Ptr) -> i32;
    fn SetForegroundWindow(h: Ptr) -> i32;
    fn GetCursorPos(p: *mut Point) -> i32;
    fn MessageBoxW(h: Ptr, text: *const u16, title: *const u16, flags: u32) -> i32;
    fn SetWinEventHook(
        min: u32,
        max: u32,
        module: Ptr,
        f: EventProc,
        pid: u32,
        thread: u32,
        flags: u32,
    ) -> Ptr;
    fn GetAncestor(h: Ptr, how: u32) -> Ptr;
    fn MsgWaitForMultipleObjects(n: u32, handles: Ptr, all: i32, ms: u32, wake: u32) -> u32;
    fn PeekMessageW(m: *mut Msg, h: Ptr, a: u32, b: u32, remove: u32) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(r: Ptr, flags: u32) -> i32;
    fn CoCreateInstance(
        class: *const Guid,
        outer: Ptr,
        context: u32,
        iid: *const Guid,
        out: *mut Ptr,
    ) -> i32;
}
#[link(name = "oleaut32")]
extern "system" {
    fn VariantClear(v: *mut Variant) -> i32;
}
#[repr(C)]
struct Guid(u32, u16, u16, [u8; 8]);
#[link(name = "imm32")]
extern "system" {
    fn ImmGetDefaultIMEWnd(h: Ptr) -> Ptr;
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(op: u32, d: *const NotifyIcon) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(n: *const u16) -> Ptr;
    fn CreateMutexW(a: Ptr, own: i32, n: *const u16) -> Ptr;
    fn GetLastError() -> u32;
    fn WaitForSingleObject(h: Ptr, ms: u32) -> u32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Ptr;
    fn CloseHandle(h: Ptr) -> i32;
    fn QueryFullProcessImageNameW(p: Ptr, flags: u32, buf: *mut u16, n: *mut u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount() -> u32;
}
#[link(name = "advapi32")]
extern "system" {
    fn RegSetKeyValueW(
        k: usize,
        sub: *const u16,
        name: *const u16,
        kind: u32,
        data: *const u16,
        n: u32,
    ) -> i32;
    fn RegDeleteKeyValueW(k: usize, sub: *const u16, name: *const u16) -> i32;
    fn RegGetValueW(
        k: usize,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: Ptr,
        n: *mut u32,
    ) -> i32;
}

/// Đánh dấu phím do chính bộ gõ gửi ra, để không xử lý lại
const MAGIC: usize = 0x6774_6875;
const WM_TRAY: u32 = 0x8001;
const WM_TAP: u32 = 0x8002;
const WM_SYNC: u32 = 0x8003;
const HKCU: usize = 0x8000_0001u32 as i32 as usize;
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const TITLE: &str = "Vilex";
const BACK: u16 = 8;
const TAB: u16 = 9;
const ENTER: u16 = 13;
const SIDE: usize = 32;

thread_local! {
    static WINDOW: Cell<Ptr> = const { Cell::new(null_mut()) };
    static FRONT: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// cửa sổ đang dùng là trình duyệt
    static BROWSER: Cell<bool> = const { Cell::new(false) };
    static TASKBAR: Cell<u32> = const { Cell::new(0) };
    static ICON: Cell<Ptr> = const { Cell::new(null_mut()) };
    static HOOKS: Cell<[Ptr; 2]> = const { Cell::new([null_mut(); 2]) };
    /// lúc hook được Windows gọi lần cuối, theo GetTickCount
    static HEARD: Cell<u32> = const { Cell::new(0) };
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// ---- ô mật khẩu
/// Cửa sổ đang có con trỏ ở một ô mật khẩu, 0 nếu không. Hook bàn phím chỉ đọc số này, không hỏi gì ứng dụng khác,
/// vì hook chậm thì cả máy gõ chậm, và Windows còn tự gỡ hook nếu hook trả lời quá lâu
static SECRET: AtomicUsize = AtomicUsize::new(0);
/// Một luồng riêng nghe Windows báo con trỏ chuyển sang ô khác, rồi hỏi UI Automation, cách trình đọc màn hình dùng,
/// xem ô đang có con trỏ có phải ô mật khẩu không. Ô Edit của Windows, Edge, Chrome, Firefox và ứng dụng WinUI đều trả lời được
static AUTOMATION: AtomicUsize = AtomicUsize::new(0);
fn watch_password_fields() {
    std::thread::spawn(|| unsafe {
        CoInitializeEx(null_mut(), 2); // COINIT_APARTMENTTHREADED, luồng này có vòng nhận tin
                                       // CLSID_CUIAutomation, IID_IUIAutomation
        let class = Guid(
            0xff48dba4,
            0x60ef,
            0x4201,
            [0xaa, 0x87, 0x54, 0x10, 0x3e, 0xef, 0x59, 0x4e],
        );
        let iid = Guid(
            0x30cbe57d,
            0xd9d0,
            0x452a,
            [0xab, 0x13, 0x7a, 0xc5, 0xac, 0x48, 0x25, 0xee],
        );
        let mut a = null_mut();
        if CoCreateInstance(&class, null_mut(), 1, &iid, &mut a) < 0 || a.is_null() {
            return;
        }
        AUTOMATION.store(a as usize, Relaxed);
        // EVENT_OBJECT_FOCUS, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS: không nạp gì vào ứng dụng khác
        if SetWinEventHook(0x8005, 0x8005, null_mut(), on_focus, 0, 0, 2).is_null() {
            return;
        }
        // Hỏi ngay sau khi nhận tin, không hỏi trong on_focus: UI Automation gọi sang tiến trình khác, mà lúc đó Windows còn đang báo tin.
        // Trình duyệt có khi báo con trỏ đã chuyển trước khi kịp cập nhật ô nào đang có con trỏ, nên hỏi lại một lần sau 300 ms
        let (mut m, mut again): (Msg, u32) = (zeroed(), 0);
        loop {
            let wait = if again > 0 { 300 } else { u32::MAX };
            if MsgWaitForMultipleObjects(0, null_mut(), 0, wait, 0x4FF) == 0x102 {
                again = 0;
                check_focus();
                continue;
            } // WAIT_TIMEOUT
            while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 {
                if m.msg == 0x12 {
                    return;
                }
                DispatchMessageW(&m);
            } // WM_QUIT
            if FOCUS_MOVED.swap(false, Relaxed) {
                check_focus();
                again = 1;
            }
        }
    });
}
static FOCUS_MOVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Cửa sổ vừa nhận con trỏ. Lấy từ tin Windows báo, không lấy cửa sổ đang ở trước: hai cái có khi lệch nhau một lúc,
/// và khi đó không được coi nhầm cửa sổ kia là ô mật khẩu
static FOCUSED: AtomicUsize = AtomicUsize::new(0);
unsafe extern "system" fn on_focus(_: Ptr, _: u32, h: Ptr, _: i32, _: i32, _: u32, _: u32) {
    FOCUSED.store(GetAncestor(h, 2) as usize, Relaxed); // GA_ROOT: so được với GetForegroundWindow
    FOCUS_MOVED.store(true, Relaxed);
}
unsafe fn check_focus() {
    SECRET.store(
        if is_password() {
            FOCUSED.load(Relaxed)
        } else {
            0
        },
        Relaxed,
    );
}
/// Gọi một hàm COM theo số thứ tự của nó trong bảng hàm
unsafe fn method<F: Copy>(o: Ptr, slot: usize) -> F {
    let table = *(o as *const *const usize);
    std::mem::transmute_copy(&*table.add(slot))
}
unsafe fn is_password() -> bool {
    let a = AUTOMATION.load(Relaxed) as Ptr;
    let mut e = null_mut();
    // IUIAutomation::GetFocusedElement ở ô 8
    let focused: unsafe extern "system" fn(Ptr, *mut Ptr) -> i32 = method(a, 8);
    if focused(a, &mut e) < 0 || e.is_null() {
        return false;
    }
    // IUIAutomationElement::GetCurrentPropertyValue ở ô 10, UIA_IsPasswordPropertyId = 30019; Release ở ô 2
    let property: unsafe extern "system" fn(Ptr, i32, *mut Variant) -> i32 = method(e, 10);
    let release: unsafe extern "system" fn(Ptr) -> u32 = method(e, 2);
    let mut v: Variant = zeroed();
    let yes = property(e, 30019, &mut v) >= 0 && v.kind == 11 && v.value[0] as u16 != 0; // VT_BOOL, VARIANT_TRUE
    VariantClear(&mut v);
    release(e);
    yes
}
/// Con trỏ đang ở ô mật khẩu của cửa sổ đang dùng: để phím đi thẳng, không đổi, không học
unsafe fn in_password_field() -> bool {
    let s = SECRET.load(Relaxed);
    s != 0 && s == GetForegroundWindow() as usize
}

/// --an: mở cùng máy, không hiện cửa sổ
pub fn run(arg: Option<&str>) {
    unsafe { start(arg != Some("--an")) }
}
unsafe fn start(show: bool) {
    CreateMutexW(null_mut(), 0, wide("vilex-mot-ban").as_ptr());
    // đã có một bản đang chạy: cùng tệp thì chỉ mở cửa sổ, khác tệp thì đó là bản cũ, tắt nó để bản này gõ thay
    if GetLastError() == 183 && !take_over() {
        return ui::run();
    }
    with(|_| ()); // nạp mô hình trước phím đầu tiên
    watch_password_fields();
    let (inst, class) = (GetModuleHandleW(null()), wide("Vilex"));
    RegisterClassW(&WndClass {
        style: 0,
        proc: on_message,
        cls_extra: 0,
        wnd_extra: 0,
        inst,
        icon: null_mut(),
        cursor: null_mut(),
        brush: null_mut(),
        menu: null(),
        name: class.as_ptr(),
    });
    WINDOW.set(CreateWindowExW(
        0,
        class.as_ptr(),
        class.as_ptr(),
        0,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        inst,
        null_mut(),
    ));
    TASKBAR.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
    tray(0);
    if !hook() {
        MessageBoxW(null_mut(), wide(if with(|a| a.english()) { "Could not listen to the keyboard. Close other Vietnamese keyboards and open Vilex again." } else { "Không bắt được bàn phím. Hãy tắt bộ gõ khác rồi mở lại." }).as_ptr(), wide(TITLE).as_ptr(), 0x10);
        tray(2);
        return;
    }
    SetTimer(WINDOW.get(), 1, 5000, null_mut());
    if show {
        ui::open();
    }
    let mut m: Msg = zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        DispatchMessageW(&m);
    }
    with(App::save_words);
    tray(2);
}

/// Tắt bản Vilex chạy từ tệp khác. false: không có bản nào khác, hoặc không tắt được
unsafe fn take_over() -> bool {
    let h = FindWindowW(wide("Vilex").as_ptr(), null());
    if h.is_null() {
        return false;
    }
    let mut pid = 0;
    let thread = GetWindowThreadProcessId(h, &mut pid);
    let (old, mine) = (path(pid), path(std::process::id()));
    if old.is_empty() || old.eq_ignore_ascii_case(&mine) {
        return false;
    }
    let p = OpenProcess(0x10_0000, 0, pid);
    if p.is_null() {
        return false;
    }
    PostThreadMessageW(thread, 0x12, 0, 0); // WM_QUIT: bản cũ lưu từ đã học rồi tự thoát
    let gone = WaitForSingleObject(p, 3000) == 0;
    CloseHandle(p);
    if gone && login() == Some(true) {
        set_login(true);
    } // mở cùng máy cũng phải là bản này
    gone
}

/// Đặt hook bàn phím và chuột, thay cho hook cũ nếu có. Đặt hook mới trước rồi mới gỡ hook cũ, để không lọt phím nào
unsafe fn hook() -> bool {
    let inst = GetModuleHandleW(null());
    let new = [
        SetWindowsHookExW(13, on_key, inst, 0),
        SetWindowsHookExW(14, on_mouse, inst, 0),
    ];
    if new.iter().any(|h| h.is_null()) {
        for h in new {
            if !h.is_null() {
                UnhookWindowsHookEx(h);
            }
        }
        return false;
    }
    for h in HOOKS.replace(new) {
        if !h.is_null() {
            UnhookWindowsHookEx(h);
        }
    }
    HEARD.set(GetTickCount());
    true
}
/// Windows lặng lẽ gỡ hook nào trả lời chậm, như lúc máy quá tải hay vừa thức dậy, và không báo gì. Có phím hay chuột
/// mà hook không được gọi thì đặt lại. Phím vào cửa sổ chạy quyền quản trị cũng không qua hook: đặt lại khi đó cũng vô hại
unsafe fn watch() {
    let mut i = LastInput {
        size: size_of::<LastInput>() as u32,
        time: 0,
    };
    if GetLastInputInfo(&mut i) != 0 && i.time.wrapping_sub(HEARD.get()) as i32 > 3000 {
        hook();
    }
}

// ---- bàn phím
unsafe extern "system" fn on_key(code: i32, w: usize, l: isize) -> isize {
    HEARD.set(GetTickCount());
    if code == 0 {
        let k = &*(l as *const KeyEvent);
        if k.extra != MAGIC && key(k, matches!(w, 0x100 | 0x104)) {
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
unsafe extern "system" fn on_mouse(code: i32, w: usize, l: isize) -> isize {
    HEARD.set(GetTickCount());
    if code == 0 && matches!(w, 0x201 | 0x204 | 0x207 | 0x20B) {
        with(|a| a.press(Key::Other));
    }
    CallNextHookEx(null_mut(), code, w, l)
}
unsafe fn held(vk: i32) -> bool {
    GetAsyncKeyState(vk) < 0
}
/// Cửa sổ đang dùng có đang gõ bằng bộ gõ Trung, Nhật, Hàn không. Ở chế độ chữ Latinh của bộ gõ đó thì vẫn tính là không
unsafe fn other_ime(front: Ptr) -> bool {
    let lang = GetKeyboardLayout(GetWindowThreadProcessId(front, null_mut())) as usize & 0x3ff;
    if !matches!(lang, 0x04 | 0x11 | 0x12) {
        return false;
    }
    let ime = ImmGetDefaultIMEWnd(front);
    let ask = |what: usize| {
        let mut r = 0;
        if SendMessageTimeoutW(ime, 0x283, what, 0, 2, 30, &mut r) == 0 {
            1
        } else {
            r
        }
    }; // không trả lời: coi như đang bật
    ime.is_null() || (ask(5) != 0 && ask(1) & 1 != 0)
}
/// true: chặn phím này
unsafe fn key(k: &KeyEvent, down: bool) -> bool {
    let vk = k.vk as u16;
    // cả Shift cũng cho qua, để chạm Shift không đổi chữ trong ô mật khẩu. Quên từ đang gõ, để ra khỏi ô thì không xoá nhầm
    if in_password_field() {
        with(|a| {
            a.typer.forget();
            a.not_a_tap();
        });
        return false;
    }
    if down {
        let y = other_ime(GetForegroundWindow());
        if with(|a| a.yield_to_system(y)) {
            PostMessageW(WINDOW.get(), WM_SYNC, 1, 0);
        }
    }
    let m = match vk {
        0x10 | 0xA0 | 0xA1 => Some(Mod::Shift),
        0x11 | 0xA2 | 0xA3 => Some(Mod::Ctrl),
        _ => None,
    };
    if let Some(m) = m {
        // làm sau khi phím đã nhả hẳn, để ứng dụng không thấy Shift cùng lúc với phím xoá
        if let Some(t) = with(|a| a.mod_key(m, down)) {
            PostMessageW(WINDOW.get(), WM_TAP, (t == Tap::Toggle) as usize, 0);
        }
        return false;
    }
    if !down {
        return false;
    }
    if matches!(vk, 0x14 | 0x90 | 0x91) {
        with(App::not_a_tap);
        return false;
    } // CapsLock, NumLock, ScrollLock
    let front = GetForegroundWindow();
    if FRONT.replace(front) != front {
        with(|a| a.typer.forget());
        BROWSER.set(is_browser(&program(front)));
    }
    let shortcut = [0x11, 0x12, 0x5B, 0x5C].into_iter().any(|v| held(v));
    let what = match vk {
        _ if shortcut => Key::Other,
        BACK => Key::Backspace,
        TAB | ENTER => Key::Close,
        _ => typed(k, front).map_or(Key::Other, Key::Char),
    };
    let resend = matches!(what, Key::Close);
    let Some(e) = with(|a| a.press(what)) else {
        return false;
    };
    send(&e, resend.then_some((vk, k.scan as u16)));
    true
}
/// Đường dẫn tệp chạy của cửa sổ này. Rỗng nếu không xem được
unsafe fn program(front: Ptr) -> String {
    let mut pid = 0;
    GetWindowThreadProcessId(front, &mut pid);
    path(pid)
}
unsafe fn path(pid: u32) -> String {
    let p = OpenProcess(0x1000, 0, pid);
    if p.is_null() {
        return String::new();
    }
    let (mut buf, mut n) = ([0u16; 1024], 1024);
    if QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut n) == 0 {
        n = 0;
    }
    CloseHandle(p);
    String::from_utf16_lossy(&buf[..n as usize])
}
/// Ký tự mà phím này gõ ra theo bố cục bàn phím của cửa sổ đang dùng
unsafe fn typed(k: &KeyEvent, front: Ptr) -> Option<char> {
    let mut state = [0u8; 256];
    let mut buf = [0u16; 8];
    if held(0x10) {
        state[0x10] = 0x80;
    }
    state[0x14] = (GetKeyState(0x14) & 1) as u8;
    state[0x90] = (GetKeyState(0x90) & 1) as u8;
    let layout = GetKeyboardLayout(GetWindowThreadProcessId(front, null_mut()));
    // cờ 4: không làm đổi trạng thái phím chết của hệ thống
    if ToUnicodeEx(k.vk, k.scan, state.as_ptr(), buf.as_mut_ptr(), 8, 4, layout) != 1 {
        return None;
    }
    char::from_u32(buf[0] as u32).filter(|c| !c.is_control())
}
unsafe fn send(e: &Edit, then: Option<(u16, u16)>) {
    let key = |vk, scan, flags| Input {
        kind: 1,
        key: KeyInput {
            vk,
            scan,
            flags,
            time: 0,
            extra: MAGIC,
        },
        pad: [0; 8],
    };
    let mut v = Vec::with_capacity(2 * (e.delete + e.insert.len() + 3));
    let clear = e.delete > 0 && BROWSER.get();
    if clear {
        v.extend([key(0, CLEAR as u16, 4), key(0, CLEAR as u16, 4 | 2)]);
    }
    for _ in 0..e.delete + clear as usize {
        v.extend([key(BACK, 0x0E, 0), key(BACK, 0x0E, 2)]);
    }
    for c in e.insert.encode_utf16() {
        v.extend([key(0, c, 4), key(0, c, 4 | 2)]);
    }
    if let Some((vk, scan)) = then {
        v.push(key(vk, scan, 0));
    }
    SendInput(v.len() as u32, v.as_ptr(), size_of::<Input>() as i32);
}

// ---- khay và trình đơn
unsafe extern "system" fn on_message(h: Ptr, m: u32, w: usize, l: isize) -> isize {
    match (m, l as u32 & 0xffff) {
        (WM_TAP, _) if w == 1 => choose(Item::On),
        (WM_TAP, _) => {
            if let Some(e) = with(App::switch) {
                send(&e, None);
            }
        }
        (WM_SYNC, _) => {
            if with(App::sync) || w == 1 {
                tray(1);
            }
        }
        (WM_TRAY, 0x202) => choose(Item::On), // bấm trái: bật tắt. Bấm đúp thành hai lần, nên trạng thái giữ nguyên
        (WM_TRAY, 0x203) => ui::open(),       // bấm đúp: mở cửa sổ
        (WM_TRAY, 0x205) => menu(h),          // bấm phải: trình đơn
        (0x113, _) if w == 1 => watch(),      // WM_TIMER
        (0x16, _) => with(App::save_words),   // máy sắp tắt
        _ if m == TASKBAR.get() && m != 0 => tray(0),
        _ => return DefWindowProcW(h, m, w, l),
    }
    0
}
unsafe fn choose(i: Item) {
    match i {
        Item::Quit => PostQuitMessage(0),
        Item::Settings => return ui::open(),
        Item::Login => set_login(login() == Some(false)),
        i => with(|a| a.toggle(i)),
    }
    tray(1);
}
unsafe fn menu(h: Ptr) {
    let (m, english) = (CreatePopupMenu(), with(|a| a.english()));
    for i in Item::ALL {
        if matches!(i, Item::Mix | Item::Pause | Item::Guess | Item::Quit) {
            AppendMenuW(m, 0x800, 0, null());
        }
        let on = if i == Item::Login {
            login() == Some(true)
        } else {
            with(|a| a.checked(i))
        };
        AppendMenuW(
            m,
            if on { 8 } else { 0 },
            i as usize,
            wide(i.label(english)).as_ptr(),
        );
    }
    let mut p = Point { x: 0, y: 0 };
    GetCursorPos(&mut p);
    SetForegroundWindow(h); // để bấm ra ngoài thì trình đơn đóng lại
    let id = TrackPopupMenu(m, 0x100 | 0x80, p.x, p.y, 0, h, null_mut());
    DestroyMenu(m);
    if let Some(i) = Item::from_id(id as usize) {
        choose(i);
    }
}
/// op: 0 thêm, 1 sửa, 2 gỡ
unsafe fn tray(op: u32) {
    let (mode, english) = with(|a| (a.mode(), a.english()));
    let mut d: NotifyIcon = zeroed();
    d.size = size_of::<NotifyIcon>() as u32;
    d.hwnd = WINDOW.get();
    d.id = 1;
    d.flags = 1 | 2 | 4;
    d.callback = WM_TRAY;
    d.icon = CreateIcon(
        GetModuleHandleW(null()),
        SIDE as i32,
        SIDE as i32,
        1,
        32,
        [0u8; SIDE * SIDE / 8].as_ptr(),
        draw(mode).as_ptr(),
    );
    let tip = wide(match (mode, english) {
        (Mode::Viet, false) => "Vilex: đang bật. Bấm đúp để mở cửa sổ",
        (Mode::Viet, true) => "Vilex is on. Double-click to open",
        (Mode::Off, false) => "Vilex: đang gõ tiếng Anh. Bấm để gõ tiếng Việt",
        (Mode::Off, true) => "Vilex is typing English. Click for Vietnamese",
        (Mode::Paused, false) => "Vilex: tạm dừng, máy đang dùng bộ gõ khác",
        (Mode::Paused, true) => "Vilex is paused for another input method",
    });
    d.tip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(op, &d);
    let old = ICON.replace(d.icon);
    if !old.is_null() {
        DestroyIcon(old);
    }
}
/// Vẽ biểu tượng: chữ V trên nền đỏ khi bật, chữ E trên nền xám khi tắt, hai vạch khi tạm dừng. Điểm ảnh BGRA
fn draw(mode: Mode) -> Vec<u8> {
    let mut v = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            v.extend(match icon_at(mode, x as f32 - 15.5, y as f32 - 15.5) {
                Some(true) => [255; 4],
                None => [0; 4],
                _ if mode == Mode::Viet => [0x1e, 0x28, 0xb8, 255],
                _ => [0x70, 0x70, 0x70, 255],
            });
        }
    }
    v
}

// ---- mở cùng máy
pub fn login() -> Option<bool> {
    Some(
        unsafe {
            RegGetValueW(
                HKCU,
                wide(RUN_KEY).as_ptr(),
                wide("Vilex").as_ptr(),
                2,
                null_mut(),
                null_mut(),
                null_mut(),
            )
        } == 0,
    )
}
/// Cửa sổ cài đặt báo cho bộ gõ đang chạy đọc lại tệp
pub fn changed() {
    unsafe {
        let h = FindWindowW(wide("Vilex").as_ptr(), null());
        if !h.is_null() {
            PostMessageW(h, WM_SYNC, 0, 0);
        }
    }
}
pub fn allowed() -> Option<bool> {
    None
}
pub fn ask_permission() {}
pub fn set_login(on: bool) {
    unsafe {
        let (key, name) = (wide(RUN_KEY), wide("Vilex"));
        if !on {
            RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr());
            return;
        }
        if let Ok(p) = std::env::current_exe() {
            let v = wide(&format!("\"{}\" --an", p.display()));
            RegSetKeyValueW(
                HKCU,
                key.as_ptr(),
                name.as_ptr(),
                1,
                v.as_ptr(),
                2 * v.len() as u32,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Mở một cửa sổ có ô mật khẩu và ô thường ở tiến trình khác, chuyển con trỏ qua lại, xem Vilex nhận ra đúng không.
    /// Cần màn hình thật và không ai dùng máy lúc chạy (cửa sổ thử phải ở trước), nên không chạy mặc định: cargo test -- --ignored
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
        // VILEX_THU_TRANG: lệnh PowerShell mở trình duyệt với một trang chuyển con trỏ như cửa sổ trên, để thử cả trình duyệt
        let form = std::env::var("VILEX_THU_TRANG").unwrap_or(form.into());
        let mut ps = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &form])
            .spawn()
            .unwrap();
        let mut seen = vec![];
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let v = unsafe { in_password_field() };
            if seen.last() != Some(&v) {
                seen.push(v);
            }
        }
        let _ = ps.wait();
        if seen.first() == Some(&false) {
            seen.remove(0);
        } // trước khi cửa sổ hiện
          // ô mật khẩu, rồi ô thường, rồi ô mật khẩu, rồi ô thường
        assert_eq!(
            seen.get(..4),
            Some(&[true, false, true, false][..]),
            "con trỏ ở ô mật khẩu thì true: {seen:?}"
        );
    }
}
