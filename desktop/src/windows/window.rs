//! The settings window on Windows: WebView2, built into Windows 10 and 11, without the system
//! title bar. The page draws the minimize button, the close button and the drag area. If WebView2 is missing or too
//! old, window returns false and ui uses Edge as before.
//! Calls COM directly following WebView2.h, and loads the runtime the way the webview library does (MIT license),
//! to avoid shipping WebView2Loader.dll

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

/// The page asks for another size. wparam 1: expand
const WM_WIDE: u32 = 0x8010;
/// WebView2 is ready, the page can be opened
const WM_START: u32 = 0x8011;
const PAINT_TIMER: usize = 1;
const PAINT_CHECK_MS: u32 = 500;
/// How many times to look at the screen before deciding that the page does not appear
const PATIENCE: u32 = 20;
/// The red of Vilex, as BGR for the window background and ARGB for the page background
const RED_BGR: u32 = 0x1e28b8;
const RED_ARGB: &str = "FFB8281E";
/// The WebView2 code in Edge Update
const RUNTIME: &str =
    r"SOFTWARE\Microsoft\EdgeUpdate\ClientState\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

/// Not null when there is an own window. The threads that answer the page only post messages here
static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

thread_local! {
    static HOST: Cell<Ptr> = const { Cell::new(null_mut()) };
    static CONTROLLER: Cell<Ptr> = const { Cell::new(null_mut()) };
    static FAILED: Cell<bool> = const { Cell::new(false) };
    static WIDE: Cell<bool> = const { Cell::new(false) };
    /// how many times the screen was checked without seeing the page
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

// ---- WebView2 COM

/// Positions in the vtable of each object, from WebView2.h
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
        /// only from ICoreWebView2Settings9 on
        pub const PUT_NON_CLIENT_REGION: usize = 38;
    }
}

const IID_SETTINGS9: Guid = Guid(
    0x0528a73b,
    0xe92d,
    0x49f4,
    [0x92, 0x7a, 0xe5, 0x47, 0xdd, 0xda, 0xa3, 0x7d],
);

/// Calls function number slot in the COM vtable, with explicit parameter types. A negative result is an error
macro_rules! com {
    ($object:expr, $slot:expr $(, $arg:expr => $type:ty)*) => {{
        let object: Ptr = $object;
        let method: unsafe extern "system" fn(Ptr $(, $type)*) -> i32 =
            com_method(object, $slot);
        method(object $(, $arg)*)
    }};
}

/// The object that receives results. Lives forever, so it needs no reference count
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

/// The WebView2 file installed on this computer, for everyone or for this user only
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

/// The function in the WebView2 file that creates the environment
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

/// Logs each step of opening the window, to know where it breaks on a failing computer. Writes nothing about typed text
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

// ---- opening the window

/// Shows the page and runs until the user closes it.
/// false: WebView2 cannot be used, or the page does not appear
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
        // still red while the page is not drawn yet, no white flash
        std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", RED_ARGB);
        let Some(create) = load_runtime(&dll) else {
            return false;
        };
        let hwnd = create_host();
        if hwnd.is_null() {
            return false;
        }
        HOST.set(hwnd);
        URL.set(url.into());
        // show it from the start: a WebView2 created in a hidden window may think it is covered and not draw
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

/// An empty window for WebView2 to draw into
unsafe fn create_host() -> Ptr {
    const CS_DROPSHADOW: u32 = 0x20000;
    const IDC_ARROW: usize = 32512;
    const WS_EX_APPWINDOW: u32 = 0x40000;
    const WS_POPUP: u32 = 0x8000_0000;
    const WS_CLIPCHILDREN: u32 = 0x0200_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_MINIMIZEBOX: u32 = 0x0002_0000;
    // WS_CLIPCHILDREN so that the red background is not drawn over the page.
    // WS_CAPTION is not declared, because some computers draw the old title bar on top again
    const STYLE: u32 = WS_POPUP | WS_CLIPCHILDREN | WS_SYSMENU | WS_MINIMIZEBOX;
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
        brush: CreateSolidBrush(RED_BGR),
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
    // Windows 11 rounded corners
    let size = size_of::<i32>() as u32;
    DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND, size);
    let icon = create_icon(Mode::Viet);
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    for kind in [ICON_SMALL, ICON_BIG] {
        SendMessageW(hwnd, WM_SETICON, kind, icon as isize);
    }
    hwnd
}

/// Closes this window so that ui can open one another way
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
    com!(environment, slot::ADD_REF); // kept until the process ends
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
    // only keep it here, the settings and the page come after WebView2 has left this function
    com!(controller, slot::ADD_REF);
    CONTROLLER.set(controller);
    PostMessageW(HOST.get(), WM_START, 0, 0);
    0
}

/// Sets up WebView2, then opens the page. false: cannot be used
unsafe fn open_page(hwnd: Ptr, controller: Ptr) -> bool {
    use slot::{controller as c, settings as s, webview as w};
    let (mut webview, mut settings, mut settings9): (Ptr, Ptr, Ptr) =
        (null_mut(), null_mut(), null_mut());
    if com!(controller, c::GET_WEBVIEW, &mut webview => *mut Ptr) < 0
        || com!(webview, w::GET_SETTINGS, &mut settings => *mut Ptr) < 0
    {
        return false;
    }
    // lets CSS app-region drag the window. Without it this window cannot be moved, so do not use it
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

// ---- window size and place

/// Lets the page fill the whole window
unsafe fn fill(hwnd: Ptr) {
    let controller = CONTROLLER.get();
    if !controller.is_null() {
        let mut area = Rect::default();
        GetClientRect(hwnd, &mut area);
        com!(controller, slot::controller::PUT_BOUNDS, area => Rect);
    }
}

/// Whether the page is visible: samples a grid of points on screen inside the window, one single color means not yet
unsafe fn is_painted(hwnd: Ptr) -> bool {
    const GRID: i32 = 20;
    let mut area = Rect::default();
    GetWindowRect(hwnd, &mut area);
    let (width, height) = (area.right - area.left, area.bottom - area.top);
    // leave a margin on each side, because the window edge has a border and rounded corners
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

/// Resizes around the old center and stays fully on screen. The first time it goes to the center of the screen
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

// ---- window messages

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

/// If the page still does not appear after a long wait, switch to a browser. Does not count while minimized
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
