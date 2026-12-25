//! Cửa sổ cài đặt trên Windows: WebView2 có sẵn trong Windows 10 và 11, không có thanh tiêu đề
//! của hệ thống. Trang tự vẽ nút thu xuống, nút đóng và vùng kéo. Máy thiếu WebView2 hoặc bản quá
//! cũ thì window trả về false và ui dùng Edge như trước.
//! Gọi thẳng COM theo WebView2.h, nạp runtime theo cách của thư viện webview (giấy phép MIT),
//! để khỏi kèm WebView2Loader.dll

use super::{ffi::*, tray::create_icon};
use crate::{app::Mode, ui};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    mem::{size_of, transmute, zeroed},
    path::Path,
    ptr::{null, null_mut},
    sync::atomic::{AtomicPtr, Ordering::Relaxed},
};

/// Trang xin đổi cỡ. wparam 1: mở rộng
const WM_WIDE: u32 = 0x8010;
/// WebView2 đã sẵn sàng, mở trang được rồi
const WM_START: u32 = 0x8011;
const PAINT_TIMER: usize = 1;
const PAINT_CHECK_MS: u32 = 500;
/// Số lần soi màn hình trước khi coi là trang không hiện
const PATIENCE: u32 = 20;
/// Màu nền khi trang chưa vẽ xong
struct Background {
    /// cho nền cửa sổ
    bgr: u32,
    /// cho nền trang
    argb: &'static str,
}
/// Hai màu này bằng --background của nền sáng và nền tối trong ui/settings.css
const LIGHT: Background = Background {
    bgr: 0xf6f4f3,
    argb: "FFF3F4F6",
};
const DARK: Background = Background {
    bgr: 0x201d1c,
    argb: "FF1C1D20",
};
/// Mã của WebView2 trong Edge Update
const RUNTIME: &str =
    r"SOFTWARE\Microsoft\EdgeUpdate\ClientState\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

/// Có cửa sổ riêng thì khác null. Các luồng trả lời trang chỉ gửi tin vào đây
static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

thread_local! {
    static HOST: Cell<Ptr> = const { Cell::new(null_mut()) };
    static CONTROLLER: Cell<Ptr> = const { Cell::new(null_mut()) };
    static FAILED: Cell<bool> = const { Cell::new(false) };
    static WIDE: Cell<bool> = const { Cell::new(false) };
    /// số lần đã soi màn hình mà chưa thấy trang
    static WAITED: Cell<u32> = const { Cell::new(0) };
    static LOG: RefCell<String> = const { RefCell::new(String::new()) };
    static URL: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn framed() -> bool {
    !WINDOW.load(Relaxed).is_null()
}

pub fn close() {
    post(WM_CLOSE, 0)
}

pub fn minimize() {
    const SC_MINIMIZE: usize = 0xF020;
    post(WM_SYSCOMMAND, SC_MINIMIZE)
}

pub fn resize(wide: bool) {
    post(WM_WIDE, wide as usize)
}

fn post(msg: u32, wparam: usize) {
    let hwnd = WINDOW.load(Relaxed);
    if !hwnd.is_null() {
        unsafe {
            PostMessageW(hwnd, msg, wparam, 0);
        }
    }
}

// ---- COM của WebView2

/// Số thứ tự trong bảng hàm của từng đối tượng, theo WebView2.h
mod slot {
    pub const QUERY_INTERFACE: usize = 0;
    pub const ADD_REF: usize = 1;

    pub mod environment {
        pub const CREATE_CONTROLLER: usize = 3;
    }

    pub mod controller {
        pub const PUT_IS_VISIBLE: usize = 4;
        pub const PUT_BOUNDS: usize = 6;
        pub const MOVE_FOCUS: usize = 12;
        pub const NOTIFY_PARENT_MOVED: usize = 23;
        pub const CLOSE: usize = 24;
        pub const GET_WEBVIEW: usize = 25;
    }

    pub mod webview {
        pub const GET_SETTINGS: usize = 3;
        pub const NAVIGATE: usize = 5;
    }

    pub mod settings {
        pub const PUT_STATUS_BAR: usize = 10;
        pub const PUT_DEV_TOOLS: usize = 12;
        pub const PUT_CONTEXT_MENUS: usize = 14;
        pub const PUT_ZOOM_CONTROL: usize = 18;
        /// chỉ có từ ICoreWebView2Settings9
        pub const PUT_NON_CLIENT_REGION: usize = 38;
    }
}

const IID_SETTINGS9: Guid = Guid(
    0x0528a73b,
    0xe92d,
    0x49f4,
    [0x92, 0x7a, 0xe5, 0x47, 0xdd, 0xda, 0xa3, 0x7d],
);

/// Gọi hàm thứ slot trong bảng hàm COM, kiểu tham số ghi rõ. Kết quả âm là lỗi
macro_rules! com {
    ($object:expr, $slot:expr $(, $arg:expr => $type:ty)*) => {{
        let object: Ptr = $object;
        let method: unsafe extern "system" fn(Ptr $(, $type)*) -> i32 =
            com_method(object, $slot);
        method(object $(, $arg)*)
    }};
}

/// Đối tượng nhận kết quả. Sống mãi nên không cần đếm
#[repr(C)]
struct Handler(&'static HandlerTable);

#[repr(C)]
struct HandlerTable {
    query: unsafe extern "system" fn(Ptr, Ptr, *mut Ptr) -> i32,
    add: unsafe extern "system" fn(Ptr) -> u32,
    release: unsafe extern "system" fn(Ptr) -> u32,
    done: unsafe extern "system" fn(Ptr, i32, Ptr) -> i32,
}

unsafe extern "system" fn query(this: Ptr, _: Ptr, out: *mut Ptr) -> i32 {
    *out = this;
    0
}

unsafe extern "system" fn count(_: Ptr) -> u32 {
    1
}

static ON_ENVIRONMENT: Handler = Handler(&HandlerTable {
    query,
    add: count,
    release: count,
    done: on_environment,
});
static ON_CONTROLLER: Handler = Handler(&HandlerTable {
    query,
    add: count,
    release: count,
    done: on_controller,
});

type CreateEnvironment =
    unsafe extern "system" fn(bool, u32, *const u16, Ptr, *const Handler) -> i32;

/// Tệp của WebView2 đã cài trên máy, cho cả máy hoặc cho riêng người dùng
unsafe fn runtime() -> Option<String> {
    const RRF_RT_REG_SZ: u32 = 2;
    const RRF_SUBKEY_WOW6432KEY: u32 = 0x20000;
    let (key, name) = (wide(RUNTIME), wide("EBWebView"));
    [HKLM, HKCU].into_iter().find_map(|root| {
        let mut buffer = [0u16; 512];
        let mut bytes = size_of_val(&buffer) as u32;
        let error = RegGetValueW(
            root,
            key.as_ptr(),
            name.as_ptr(),
            RRF_SUBKEY_WOW6432KEY | RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr() as Ptr,
            &mut bytes,
        );
        let len = buffer.iter().position(|c| *c == 0)?;
        let dir = String::from_utf16_lossy(&buffer[..len]);
        let dll = format!(r"{dir}\EBWebView\x64\EmbeddedBrowserWebView.dll");
        (error == 0 && Path::new(&dll).exists()).then_some(dll)
    })
}

/// Hàm tạo môi trường trong tệp của WebView2
unsafe fn load_runtime(dll: &str) -> Option<CreateEnvironment> {
    let library = LoadLibraryW(wide(dll).as_ptr());
    if library.is_null() {
        note("không nạp được tệp trên");
        return None;
    }
    let name = c"CreateWebViewEnvironmentWithOptionsInternal";
    let create = GetProcAddress(library, name.as_ptr() as *const u8);
    if create.is_null() {
        note("thiếu hàm tạo");
        return None;
    }
    Some(transmute::<Ptr, CreateEnvironment>(create))
}

/// Ghi lại từng bước mở cửa sổ, để máy nào hỏng còn biết hỏng ở đâu. Không ghi gì về chữ đã gõ
fn note(line: &str) {
    let Ok(dir) = std::env::var("LOCALAPPDATA") else {
        return;
    };
    LOG.with_borrow_mut(|log| {
        log.push_str(line);
        log.push_str("\r\n");
        let _ = std::fs::write(format!(r"{dir}\Vilex\cua-so.txt"), log);
    });
}

// ---- mở cửa sổ

/// Hiện trang và chạy tới khi người dùng đóng.
/// false: không dùng được WebView2, hoặc trang không hiện ra
pub fn window(url: &str) -> bool {
    const DPI_PER_MONITOR_AWARE_V2: isize = -4;
    const COINIT_APARTMENTTHREADED: u32 = 2;
    let Ok(data) = std::env::var("LOCALAPPDATA") else {
        return false;
    };
    let data = format!(r"{data}\Vilex");
    let _ = std::fs::create_dir_all(&data);
    note(concat!("Vilex ", env!("CARGO_PKG_VERSION")));
    unsafe {
        let Some(dll) = runtime() else {
            note("không có WebView2");
            return false;
        };
        note(&dll);
        SetProcessDpiAwarenessContext(DPI_PER_MONITOR_AWARE_V2);
        CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);
        // trang chưa vẽ xong thì cũng cùng màu nền, không chớp
        let dark = dark_theme();
        let background = if dark { DARK } else { LIGHT };
        std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", background.argb);
        let Some(create) = load_runtime(&dll) else {
            return false;
        };
        let hwnd = create_host(background.bgr, dark);
        if hwnd.is_null() {
            return false;
        }
        HOST.set(hwnd);
        URL.set(url.into());
        // hiện ngay từ đầu: WebView2 tạo trong cửa sổ đang ẩn có khi tưởng mình bị che và không vẽ
        const SW_SHOW: i32 = 5;
        place(hwnd, false);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);

        let error = create(true, 0, wide(&data).as_ptr(), null_mut(), &ON_ENVIRONMENT);
        note(&format!("tạo môi trường {error:#x}"));
        if error < 0 {
            fail();
        }
        SetTimer(hwnd, PAINT_TIMER, PAINT_CHECK_MS, null_mut());
        let mut msg: Msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    WINDOW.store(null_mut(), Relaxed);
    !FAILED.get()
}

/// Người dùng chọn nền tối cho ứng dụng trong cài đặt của Windows. Không đọc được thì coi là nền sáng
unsafe fn dark_theme() -> bool {
    const RRF_RT_REG_DWORD: u32 = 0x10;
    let mut light = 1u32;
    let mut bytes = size_of::<u32>() as u32;
    let error = RegGetValueW(
        HKCU,
        wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
        wide("AppsUseLightTheme").as_ptr(),
        RRF_RT_REG_DWORD,
        null_mut(),
        &mut light as *mut u32 as Ptr,
        &mut bytes,
    );
    error == 0 && light == 0
}

/// Cửa sổ trống để WebView2 vẽ vào
unsafe fn create_host(background: u32, dark: bool) -> Ptr {
    const CS_DROPSHADOW: u32 = 0x20000;
    const IDC_ARROW: usize = 32512;
    const WS_EX_APPWINDOW: u32 = 0x40000;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_CLIPCHILDREN: u32 = 0x0200_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_MINIMIZEBOX: u32 = 0x0002_0000;
    // WS_CLIPCHILDREN để nền cửa sổ không vẽ đè lên trang.
    // Không khai WS_CAPTION, vì có máy vẽ lại thanh tiêu đề cũ lên trên
    const STYLE: u32 = WS_POPUP | WS_CLIPCHILDREN | WS_SYSMENU | WS_MINIMIZEBOX;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: i32 = 2;

    let instance = GetModuleHandleW(null());
    let class = wide("VilexCuaSo");
    RegisterClassW(&WndClass {
        style: CS_DROPSHADOW,
        proc: on_message,
        cls_extra: 0,
        wnd_extra: 0,
        instance,
        icon: null_mut(),
        cursor: LoadCursorW(null_mut(), IDC_ARROW as *const u16),
        brush: CreateSolidBrush(background),
        menu: null(),
        name: class.as_ptr(),
    });
    let hwnd = CreateWindowExW(
        WS_EX_APPWINDOW,
        class.as_ptr(),
        wide("Vilex").as_ptr(),
        STYLE,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        instance,
        null_mut(),
    );
    if hwnd.is_null() {
        return hwnd;
    }
    // Windows 11 bo góc
    let size = size_of::<i32>() as u32;
    DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND, size);
    // viền mảnh quanh cửa sổ cũng theo nền sáng hay tối
    DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, &(dark as i32), size);
    let icon = create_icon(Mode::Viet);
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    for kind in [ICON_SMALL, ICON_BIG] {
        SendMessageW(hwnd, WM_SETICON, kind, icon as isize);
    }
    hwnd
}

/// Đóng cửa sổ này để ui mở bằng cách khác
unsafe fn fail() {
    FAILED.set(true);
    PostMessageW(HOST.get(), WM_CLOSE, 0, 0);
}

unsafe extern "system" fn on_environment(_: Ptr, error: i32, environment: Ptr) -> i32 {
    note(&format!("môi trường {error:#x}"));
    if error < 0 || environment.is_null() {
        fail();
        return 0;
    }
    com!(environment, slot::ADD_REF); // giữ lại tới khi tiến trình tắt
    let result = com!(
        environment, slot::environment::CREATE_CONTROLLER,
        HOST.get() => Ptr,
        &ON_CONTROLLER => *const Handler
    );
    if result < 0 {
        fail();
    }
    0
}

unsafe extern "system" fn on_controller(_: Ptr, error: i32, controller: Ptr) -> i32 {
    note(&format!("khung trang {error:#x}"));
    if error < 0 || controller.is_null() {
        fail();
        return 0;
    }
    // chỉ giữ lại, còn cài đặt và mở trang thì làm sau khi WebView2 đã ra khỏi hàm này
    com!(controller, slot::ADD_REF);
    CONTROLLER.set(controller);
    PostMessageW(HOST.get(), WM_START, 0, 0);
    0
}

/// Cài đặt WebView2 rồi mở trang. false: không dùng được
unsafe fn open_page(hwnd: Ptr, controller: Ptr) -> bool {
    use slot::{controller as c, settings as s, webview as w};
    let (mut webview, mut settings, mut settings9): (Ptr, Ptr, Ptr) =
        (null_mut(), null_mut(), null_mut());
    if com!(controller, c::GET_WEBVIEW, &mut webview => *mut Ptr) < 0
        || com!(webview, w::GET_SETTINGS, &mut settings => *mut Ptr) < 0
    {
        return false;
    }
    // cho CSS app-region kéo cửa sổ. Không có thì cửa sổ này không kéo được, nên không dùng
    let found = com!(
        settings, slot::QUERY_INTERFACE,
        &IID_SETTINGS9 => *const Guid,
        &mut settings9 => *mut Ptr
    );
    if found < 0 || com!(settings9, s::PUT_NON_CLIENT_REGION, 1 => i32) < 0 {
        note("WebView2 quá cũ");
        return false;
    }
    for setting in [
        s::PUT_STATUS_BAR,
        s::PUT_DEV_TOOLS,
        s::PUT_CONTEXT_MENUS,
        s::PUT_ZOOM_CONTROL,
    ] {
        com!(settings, setting, 0 => i32);
    }
    fill(hwnd);
    com!(controller, c::PUT_IS_VISIBLE, 1 => i32);
    WINDOW.store(hwnd, Relaxed);
    let url = wide(&URL.take());
    let error = com!(webview, w::NAVIGATE, url.as_ptr() => *const u16);
    note(&format!("mở trang {error:#x}"));
    com!(controller, c::MOVE_FOCUS, 0 => i32);
    error >= 0
}

// ---- cỡ và chỗ của cửa sổ

/// Cho trang chiếm trọn cửa sổ
unsafe fn fill(hwnd: Ptr) {
    let controller = CONTROLLER.get();
    if !controller.is_null() {
        let mut area = Rect::default();
        GetClientRect(hwnd, &mut area);
        com!(controller, slot::controller::PUT_BOUNDS, area => Rect);
    }
}

/// Trang đã hiện chưa: lấy lưới điểm trên màn hình trong vùng cửa sổ, chỉ một màu thì là chưa
unsafe fn is_painted(hwnd: Ptr) -> bool {
    const GRID: i32 = 20;
    let mut area = Rect::default();
    GetWindowRect(hwnd, &mut area);
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    // chừa lề mỗi phía, vì mép cửa sổ có viền và góc bo
    let at = |i: i32, size: i32| size * (2 * i + 3) / (2 * GRID + 5);
    let screen = GetDC(null_mut());
    let mut first = None;
    let painted = (0..GRID * GRID).any(|i| {
        let x = area.left + at(i % GRID, width);
        let y = area.top + at(i / GRID, height);
        let color = GetPixel(screen, x, y);
        *first.get_or_insert(color) != color
    });
    ReleaseDC(null_mut(), screen);
    painted
}

/// Đổi cỡ quanh tâm cũ và giữ trọn trong màn hình. Lần đầu thì ra giữa màn hình
unsafe fn place(hwnd: Ptr, wide: bool) {
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    // SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED
    const FLAGS: u32 = 0x34;
    const NORMAL_DPI: i32 = 96;

    let mut monitor = Monitor {
        size: size_of::<Monitor>() as u32,
        all: Rect::default(),
        work: Rect::default(),
        flags: 0,
    };
    GetMonitorInfoW(
        MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
        &mut monitor,
    );
    let work = monitor.work;
    let mut old = Rect::default();
    GetWindowRect(hwnd, &mut old);
    if old.right == old.left {
        old = work;
    }
    let dpi = (GetDpiForWindow(hwnd) as i32).max(NORMAL_DPI);
    let (width, height) = ui::size(wide);
    let width = width as i32 * dpi / NORMAL_DPI;
    let height = height as i32 * dpi / NORMAL_DPI;
    let center = |from: i32, to: i32, size: i32, low: i32, high: i32| {
        ((from + to - size) / 2).min(high - size).max(low)
    };
    let x = center(old.left, old.right, width, work.left, work.right);
    let y = center(old.top, old.bottom, height, work.top, work.bottom);
    SetWindowPos(hwnd, null_mut(), x, y, width, height, FLAGS);
}

// ---- tin nhắn của cửa sổ

unsafe extern "system" fn on_message(hwnd: Ptr, msg: u32, wparam: usize, lparam: isize) -> isize {
    const SIZE_MINIMIZED: usize = 1;
    let controller = CONTROLLER.get();
    match msg {
        WM_SIZE if wparam != SIZE_MINIMIZED => fill(hwnd),
        WM_MOVE => {
            if !controller.is_null() {
                com!(controller, slot::controller::NOTIFY_PARENT_MOVED);
            }
        }
        WM_SETFOCUS => {
            if !controller.is_null() {
                com!(controller, slot::controller::MOVE_FOCUS, 0 => i32);
            }
        }
        WM_DPICHANGED => place(hwnd, WIDE.get()),
        WM_WIDE => {
            WIDE.set(wparam == 1);
            place(hwnd, wparam == 1);
        }
        WM_START => {
            if !open_page(hwnd, controller) {
                fail();
            }
        }
        WM_TIMER => check_painted(hwnd, controller),
        WM_CLOSE => {
            if !controller.is_null() {
                CONTROLLER.set(null_mut());
                com!(controller, slot::controller::CLOSE);
            }
            DestroyWindow(hwnd);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
    }
    0
}

/// Chờ mãi mà trang không hiện thì chuyển sang trình duyệt. Đang thu xuống thì chưa tính
unsafe fn check_painted(hwnd: Ptr, controller: Ptr) {
    if IsIconic(hwnd) != 0 {
        return;
    }
    if !controller.is_null() && is_painted(hwnd) {
        KillTimer(hwnd, PAINT_TIMER);
        note("trang đã hiện");
    } else if WAITED.replace(WAITED.get() + 1) == PATIENCE {
        KillTimer(hwnd, PAINT_TIMER);
        note("trang không hiện, chuyển sang trình duyệt");
        fail();
    }
}
