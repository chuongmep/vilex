//! Cửa sổ cài đặt trên Windows: WebView2 có sẵn trong Windows 10 và 11, không có thanh tiêu đề của hệ thống.
//! Trang tự vẽ nút thu xuống, nút đóng và vùng kéo. Máy thiếu WebView2 hoặc bản quá cũ thì window trả về false và ui.rs dùng Edge như trước.
//! Gọi thẳng COM theo WebView2.h, nạp runtime theo cách của thư viện webview (giấy phép MIT), để khỏi kèm WebView2Loader.dll
use super::{draw, wide, Msg, Ptr, WndClass, SIDE};
use crate::{app::Mode, ui};
use std::{cell::Cell, mem::{size_of, transmute, zeroed}, ptr::{null, null_mut}, sync::atomic::{AtomicPtr, Ordering::Relaxed}};

#[repr(C)] #[derive(Clone, Copy, Default)] struct Rect { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct Guid(u32, u16, u16, [u8; 8]);
#[repr(C)] struct Monitor { size: u32, all: Rect, work: Rect, flags: u32 }
#[link(name = "user32")]
extern "system" {
    fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    fn GetDpiForWindow(h: Ptr) -> u32;
    fn GetClientRect(h: Ptr, r: *mut Rect) -> i32;
    fn GetWindowRect(h: Ptr, r: *mut Rect) -> i32;
    fn SetWindowPos(h: Ptr, after: Ptr, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn MonitorFromWindow(h: Ptr, flags: u32) -> Ptr;
    fn GetMonitorInfoW(m: Ptr, i: *mut Monitor) -> i32;
    fn ShowWindow(h: Ptr, cmd: i32) -> i32;
    fn DestroyWindow(h: Ptr) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn SetTimer(h: Ptr, id: usize, ms: u32, f: Ptr) -> usize;
    fn SendMessageW(h: Ptr, m: u32, w: usize, l: isize) -> isize;
    fn LoadCursorW(inst: Ptr, name: *const u16) -> Ptr;
}
#[link(name = "gdi32")] extern "system" { fn CreateSolidBrush(c: u32) -> Ptr; }
#[link(name = "dwmapi")] extern "system" { fn DwmSetWindowAttribute(h: Ptr, k: u32, v: *const i32, n: u32) -> i32; fn DwmExtendFrameIntoClientArea(h: Ptr, m: *const [i32; 4]) -> i32; }
#[link(name = "ole32")] extern "system" { fn CoInitializeEx(p: Ptr, kind: u32) -> i32; }
#[link(name = "kernel32")] extern "system" { fn LoadLibraryW(n: *const u16) -> Ptr; fn GetProcAddress(m: Ptr, n: *const u8) -> Ptr; }

const WM_WIDE: u32 = 0x8010;
const HKLM: usize = 0x8000_0002u32 as i32 as usize;
/// Mã của WebView2 trong Edge Update
const RUNTIME: &str = r"SOFTWARE\Microsoft\EdgeUpdate\ClientState\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
/// Có cửa sổ riêng thì khác null. Các luồng trả lời trang chỉ gửi tin vào đây
static WINDOW: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
thread_local! {
    static HOST: Cell<Ptr> = const { Cell::new(null_mut()) };
    static CONTROLLER: Cell<Ptr> = const { Cell::new(null_mut()) };
    static URL: Cell<String> = const { Cell::new(String::new()) };
}

pub fn framed() -> bool { !WINDOW.load(Relaxed).is_null() }
fn post(m: u32, w: usize) { let h = WINDOW.load(Relaxed); if !h.is_null() { unsafe { super::PostMessageW(h, m, w, 0); } } }
pub fn close() { post(0x10, 0) }
pub fn minimize() { post(0x112, 0xF020) }
pub fn resize(wide: bool) { post(WM_WIDE, wide as usize) }

/// Gọi hàm thứ i trong bảng hàm COM. Kết quả âm là lỗi
macro_rules! com {
    ($obj:expr, $i:expr $(, $arg:expr => $t:ty)*) => {{ let o: Ptr = $obj;
        transmute::<Ptr, unsafe extern "system" fn(Ptr $(, $t)*) -> i32>(*(*(o as *const *const Ptr)).add($i))(o $(, $arg)*) }};
}
/// Đối tượng nhận kết quả. Sống mãi nên không cần đếm
#[repr(C)] struct Table { query: unsafe extern "system" fn(Ptr, Ptr, *mut Ptr) -> i32, add: unsafe extern "system" fn(Ptr) -> u32, release: unsafe extern "system" fn(Ptr) -> u32, done: unsafe extern "system" fn(Ptr, i32, Ptr) -> i32 }
#[repr(C)] struct Handler(&'static Table);
unsafe extern "system" fn query(this: Ptr, _: Ptr, out: *mut Ptr) -> i32 { *out = this; 0 }
unsafe extern "system" fn count(_: Ptr) -> u32 { 1 }
static ON_ENVIRONMENT: Handler = Handler(&Table { query, add: count, release: count, done: on_environment });
static ON_CONTROLLER: Handler = Handler(&Table { query, add: count, release: count, done: on_controller });

/// Tệp của WebView2 đã cài trên máy, cho cả máy hoặc cho riêng người dùng
unsafe fn runtime() -> Option<String> {
    [HKLM, super::HKCU].into_iter().find_map(|root| {
        let (mut b, mut n) = ([0u16; 512], 1024u32);
        let e = super::RegGetValueW(root, wide(RUNTIME).as_ptr(), wide("EBWebView").as_ptr(), 0x20002, null_mut(), b.as_mut_ptr() as Ptr, &mut n);
        let dir = String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0)?]);
        let dll = format!(r"{dir}\EBWebView\x64\EmbeddedBrowserWebView.dll");
        (e == 0 && std::path::Path::new(&dll).exists()).then_some(dll)
    })
}

/// Hiện trang và chạy tới khi người dùng đóng. false: không dùng được WebView2
pub fn window(url: &str) -> bool { unsafe {
    let (Some(dll), Ok(data)) = (runtime(), std::env::var("LOCALAPPDATA")) else { return false };
    SetProcessDpiAwarenessContext(-4); CoInitializeEx(null_mut(), 2);
    std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", "FFB8281E"); // trang chưa vẽ xong thì cũng đỏ, không chớp trắng
    let lib = LoadLibraryW(wide(&dll).as_ptr()); if lib.is_null() { return false; }
    let create = GetProcAddress(lib, c"CreateWebViewEnvironmentWithOptionsInternal".as_ptr() as _); if create.is_null() { return false; }
    let (inst, class) = (super::GetModuleHandleW(null()), wide("VilexCuaSo"));
    super::RegisterClassW(&WndClass { style: 0, proc: on_message, cls_extra: 0, wnd_extra: 0, inst, icon: null_mut(), cursor: LoadCursorW(null_mut(), 32512 as _), brush: CreateSolidBrush(0x1e28b8), menu: null(), name: class.as_ptr() });
    // vẫn khai có tiêu đề để hệ thống cho bóng đổ và hiệu ứng thu xuống, rồi bỏ phần khung ở WM_NCCALCSIZE
    let h = super::CreateWindowExW(0x40000, class.as_ptr(), wide("Vilex").as_ptr(), 0x80CA_0000, 0, 0, 0, 0, null_mut(), null_mut(), inst, null_mut());
    if h.is_null() { return false; }
    HOST.set(h); URL.set(url.into());
    DwmSetWindowAttribute(h, 33, &2, 4); DwmExtendFrameIntoClientArea(h, &[0, 0, 1, 0]); // Windows 11 bo góc
    let icon = super::CreateIcon(inst, SIDE as i32, SIDE as i32, 1, 32, [0u8; SIDE * SIDE / 8].as_ptr(), draw(Mode::Viet).as_ptr());
    for kind in [0, 1] { SendMessageW(h, 0x80, kind, icon as isize); }
    place(h, false);
    let create: unsafe extern "system" fn(bool, u32, *const u16, Ptr, *const Handler) -> i32 = transmute(create);
    if create(true, 0, wide(&format!(r"{data}\Vilex")).as_ptr(), null_mut(), &ON_ENVIRONMENT) < 0 { DestroyWindow(h); }
    SetTimer(h, 1, 15000, null_mut()); // quá lâu mà chưa có gì thì thôi
    let mut m: Msg = zeroed();
    while super::GetMessageW(&mut m, null_mut(), 0, 0) > 0 { TranslateMessage(&m); super::DispatchMessageW(&m); }
    framed()
} }
unsafe extern "system" fn on_environment(_: Ptr, e: i32, env: Ptr) -> i32 {
    if e < 0 || env.is_null() || com!(env, 3, HOST.get() => Ptr, &ON_CONTROLLER => *const Handler) < 0 { DestroyWindow(HOST.get()); }
    0
}
unsafe extern "system" fn on_controller(_: Ptr, e: i32, c: Ptr) -> i32 {
    if e < 0 || c.is_null() || !start(c) { DestroyWindow(HOST.get()); }
    0
}
unsafe fn start(c: Ptr) -> bool {
    let h = HOST.get(); let (mut web, mut set, mut set9): (Ptr, Ptr, Ptr) = (null_mut(), null_mut(), null_mut());
    if com!(c, 25, &mut web => *mut Ptr) < 0 || com!(web, 3, &mut set => *mut Ptr) < 0 { return false; }
    // ICoreWebView2Settings9: cho CSS app-region kéo cửa sổ. Không có thì cửa sổ này không kéo được, nên không dùng
    let id = Guid(0x0528a73b, 0xe92d, 0x49f4, [0x92, 0x7a, 0xe5, 0x47, 0xdd, 0xda, 0xa3, 0x7d]);
    if com!(set, 0, &id as *const _ as Ptr => Ptr, &mut set9 => *mut Ptr) < 0 || com!(set9, 38, 1 => i32) < 0 { return false; }
    for i in [10, 12, 14, 18] { com!(set, i, 0 => i32); } // thanh trạng thái, công cụ lập trình, trình đơn chuột phải, phóng to
    com!(c, 1); CONTROLLER.set(c); fill(h); // giữ controller lại sau khi hàm này xong
    if com!(web, 5, wide(&URL.take()).as_ptr() => *const u16) < 0 { return false; }
    WINDOW.store(h, Relaxed);
    ShowWindow(h, 5); super::SetForegroundWindow(h); com!(c, 12, 0 => i32);
    true
}
unsafe fn fill(h: Ptr) { let c = CONTROLLER.get(); if !c.is_null() { let mut r = Rect::default(); GetClientRect(h, &mut r); com!(c, 6, r => Rect); } }
/// Đổi cỡ quanh tâm cũ và giữ trọn trong màn hình. Lần đầu thì ra giữa màn hình
unsafe fn place(h: Ptr, wide: bool) {
    let mut m = Monitor { size: size_of::<Monitor>() as u32, all: Rect::default(), work: Rect::default(), flags: 0 }; let mut o = Rect::default();
    GetMonitorInfoW(MonitorFromWindow(h, 2), &mut m); GetWindowRect(h, &mut o); if o.r == o.l { o = m.work; }
    let (dpi, (w, t)) = (GetDpiForWindow(h).max(96) as i32, ui::size(wide)); let (w, t) = (w as i32 * dpi / 96, t as i32 * dpi / 96);
    let at = |a: i32, b: i32, n: i32, lo: i32, hi: i32| ((a + b - n) / 2).min(hi - n).max(lo);
    SetWindowPos(h, null_mut(), at(o.l, o.r, w, m.work.l, m.work.r), at(o.t, o.b, t, m.work.t, m.work.b), w, t, 0x34);
}
unsafe extern "system" fn on_message(h: Ptr, m: u32, w: usize, l: isize) -> isize {
    thread_local! { static IS_WIDE: Cell<bool> = const { Cell::new(false) }; }
    let c = CONTROLLER.get();
    match m {
        0x83 if w == 1 => {}                                                        // WM_NCCALCSIZE: trang chiếm trọn cửa sổ
        0x85 => {}                                                                  // WM_NCPAINT
        0x86 => return super::DefWindowProcW(h, m, w, -1),                         // WM_NCACTIVATE, không vẽ lại khung
        0x05 if w != 1 => fill(h),                                                  // WM_SIZE, trừ lúc thu xuống
        0x03 => if !c.is_null() { com!(c, 23); },                                   // WM_MOVE
        0x07 => if !c.is_null() { com!(c, 12, 0 => i32); },                         // WM_SETFOCUS
        0x2E0 => place(h, IS_WIDE.get()),                                           // sang màn hình có tỷ lệ khác
        WM_WIDE => { IS_WIDE.set(w == 1); place(h, w == 1); }
        0x113 => if c.is_null() { DestroyWindow(h); },                              // WM_TIMER
        0x10 => { if !c.is_null() { CONTROLLER.set(null_mut()); com!(c, 24); } DestroyWindow(h); }
        0x02 => super::PostQuitMessage(0),
        _ => return super::DefWindowProcW(h, m, w, l),
    }
    0
}
