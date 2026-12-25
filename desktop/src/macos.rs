//! macOS: event tap để nhận phím và sửa chữ, biểu tượng trên thanh trình đơn. Cần quyền Trợ năng.
use crate::{
    app::{config_dir, icon_at, is_browser, with, App, Item, Key, Mod, Mode, Tap, CLEAR},
    ui,
};
use std::{
    cell::Cell,
    ffi::{c_char, c_void, CStr, CString},
    hash::Hasher,
    mem::transmute,
    path::{Path, PathBuf},
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};
use vilex_core::typer::Edit;

type Ptr = *mut c_void;
type TapProc = unsafe extern "C" fn(Ptr, u32, Ptr, Ptr) -> Ptr;
type TimerProc = unsafe extern "C" fn(Ptr, Ptr);

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        mask: u64,
        f: TapProc,
        info: Ptr,
    ) -> Ptr;
    fn CGEventTapEnable(tap: Ptr, on: bool);
    fn CGEventTapPostEvent(proxy: Ptr, e: Ptr);
    fn CGEventGetIntegerValueField(e: Ptr, field: u32) -> i64;
    fn CGEventGetFlags(e: Ptr) -> u64;
    fn CGEventSetFlags(e: Ptr, flags: u64);
    fn CGEventKeyboardGetUnicodeString(e: Ptr, max: usize, len: *mut usize, buf: *mut u16);
    fn CGEventKeyboardSetUnicodeString(e: Ptr, len: usize, buf: *const u16);
    fn CGEventCreateKeyboardEvent(source: Ptr, key: u16, down: bool) -> Ptr;
    fn AXIsProcessTrustedWithOptions(o: Ptr) -> u8;
    static kAXTrustedCheckOptionPrompt: Ptr;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(x: Ptr);
    fn CFEqual(a: Ptr, b: Ptr) -> u8;
    fn CFMachPortCreateRunLoopSource(a: Ptr, port: Ptr, order: isize) -> Ptr;
    fn CFRunLoopGetMain() -> Ptr;
    fn CFRunLoopAddSource(l: Ptr, s: Ptr, mode: Ptr);
    fn CFRunLoopAddTimer(l: Ptr, t: Ptr, mode: Ptr);
    fn CFRunLoopTimerCreate(
        a: Ptr,
        at: f64,
        every: f64,
        flags: usize,
        order: isize,
        f: TimerProc,
        ctx: Ptr,
    ) -> Ptr;
    fn CFRunLoopTimerInvalidate(t: Ptr);
    fn CFAbsoluteTimeGetCurrent() -> f64;
    static kCFRunLoopCommonModes: Ptr;
}
#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn TISCopyCurrentKeyboardInputSource() -> Ptr;
    fn TISGetInputSourceProperty(s: Ptr, key: Ptr) -> Ptr;
    static kTISPropertyInputSourceType: Ptr;
    static kTISPropertyInputModeID: Ptr;
    static kTISTypeKeyboardLayout: Ptr;
}
#[link(name = "AppKit", kind = "framework")]
extern "C" {}
#[link(name = "WebKit", kind = "framework")]
extern "C" {}
#[link(name = "objc")]
extern "C" {
    fn objc_getClass(n: *const c_char) -> Ptr;
    fn sel_registerName(n: *const c_char) -> Ptr;
    fn objc_msgSend();
    fn objc_allocateClassPair(sup: Ptr, n: *const c_char, extra: usize) -> Ptr;
    fn objc_registerClassPair(c: Ptr);
    fn class_addMethod(c: Ptr, sel: Ptr, imp: *const c_void, types: *const c_char) -> bool;
    fn objc_autoreleasePoolPush() -> Ptr;
    fn objc_autoreleasePoolPop(p: Ptr);
}
/// Gọi một phương thức Objective-C, kiểu tham số ghi rõ vì ABI phụ thuộc vào đó
macro_rules! msg {
    ($obj:expr, $sel:literal $(, $arg:expr => $t:ty)*) => {
        transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Ptr, Ptr $(, $t)*) -> Ptr>(objc_msgSend)($obj, sel_registerName($sel.as_ptr()) $(, $arg)*)
    };
}

const KEY_DOWN: u32 = 10;
const FLAGS: u32 = 12;
const SHIFT: u64 = 0x2_0000;
const CTRL: u64 = 0x4_0000;
const ALT_CMD: u64 = 0x18_0000;
const BACK: i64 = 51;

thread_local! {
    static TAP: Cell<Ptr> = const { Cell::new(null_mut()) };
    static BUTTON: Cell<Ptr> = const { Cell::new(null_mut()) };
    static MENU: Cell<Ptr> = const { Cell::new(null_mut()) };
}

/// --an: mở cùng máy, không hiện cửa sổ
pub fn run(arg: Option<&str>) {
    unsafe { start(arg != Some("--an")) }
}
unsafe fn class(n: &CStr) -> Ptr {
    objc_getClass(n.as_ptr())
}
unsafe fn string(s: &str) -> Ptr {
    let c = CString::new(s).unwrap_or_default();
    msg!(class(c"NSString"), c"stringWithUTF8String:", c.as_ptr() => *const c_char)
}

unsafe fn start(show: bool) {
    let pool = objc_autoreleasePoolPush();
    // chỉ một bản được gõ: tắt bản Vilex khác, kể cả bản cũ nằm ở thư mục khác
    let id = msg!(msg!(class(c"NSBundle"), c"mainBundle"), c"bundleIdentifier");
    if !id.is_null() {
        let all = msg!(class(c"NSRunningApplication"), c"runningApplicationsWithBundleIdentifier:", id => Ptr);
        for i in 0..msg!(all, c"count") as usize {
            let a = msg!(all, c"objectAtIndex:", i => usize);
            if msg!(a, c"processIdentifier") as usize as u32 != std::process::id() {
                msg!(a, c"forceTerminate");
            }
        }
    }
    with(|_| ()); // nạp mô hình trước phím đầu tiên
    let app = msg!(class(c"NSApplication"), c"sharedApplication");
    msg!(app, c"setActivationPolicy:", 1 => isize); // chỉ nằm trên thanh trình đơn, không hiện ở Dock
    build_menu();
    refresh();
    let fresh = config_dir()
        .zip(std::env::current_exe().ok())
        .is_some_and(|(d, exe)| new_build(&d, &exe));
    if !listen() {
        // quyền Trợ năng gắn với đúng bản đã được cấp. Bản mới thì công tắc cũ vẫn bật mà không có tác dụng, nên xoá đi để macOS hỏi lại
        if fresh && !id.is_null() {
            let id = CStr::from_ptr(msg!(id, c"UTF8String") as *const c_char)
                .to_string_lossy()
                .into_owned();
            let _ = std::process::Command::new("/usr/bin/tccutil")
                .args(["reset", "Accessibility", &id])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
        // xin quyền một lần, rồi chờ tới khi được cấp. Không cần mở lại ứng dụng
        let yes = msg!(class(c"NSNumber"), c"numberWithBool:", 1 => i8);
        AXIsProcessTrustedWithOptions(
            msg!(class(c"NSDictionary"), c"dictionaryWithObject:forKey:", yes => Ptr, kAXTrustedCheckOptionPrompt => Ptr),
        );
        CFRunLoopAddTimer(
            CFRunLoopGetMain(),
            CFRunLoopTimerCreate(
                null_mut(),
                CFAbsoluteTimeGetCurrent() + 2.0,
                2.0,
                0,
                0,
                on_timer,
                null_mut(),
            ),
            kCFRunLoopCommonModes,
        );
    }
    if show {
        ui::open();
    }
    objc_autoreleasePoolPop(pool);
    msg!(app, c"run");
}
/// Tệp chạy khác với lần mở trước, dù cài bằng nút Cập nhật, kéo từ .dmg hay tự build. Ghi nhớ tệp này cho lần sau
fn new_build(dir: &Path, exe: &Path) -> bool {
    let Ok(b) = std::fs::read(exe) else {
        return false;
    };
    let mut h = std::hash::DefaultHasher::new();
    h.write(&b);
    let (now, file) = (format!("{:016x}", h.finish()), dir.join("ban-da-mo.txt"));
    if std::fs::read_to_string(&file).is_ok_and(|old| old == now) {
        return false;
    }
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(file, now);
    true
}
unsafe extern "C" fn on_timer(t: Ptr, _: Ptr) {
    if listen() {
        CFRunLoopTimerInvalidate(t);
        CFRelease(t);
        refresh();
    }
}

/// Bắt đầu nhận phím. false: chưa được cấp quyền
unsafe fn listen() -> bool {
    if AXIsProcessTrustedWithOptions(null_mut()) == 0 {
        return false;
    }
    let mask = 1 << KEY_DOWN | 1 << FLAGS | 1 << 1 | 1 << 3 | 1 << 25; // phím, phím bổ trợ, ba nút chuột
    let tap = CGEventTapCreate(1, 0, 0, mask, on_event, null_mut());
    if tap.is_null() {
        return false;
    }
    let source = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
    CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes);
    CFRelease(source);
    CGEventTapEnable(tap, true);
    TAP.set(tap);
    true
}

/// Máy đang chọn một bộ gõ như Pinyin hay Kotoeri chứ không phải bố cục phím thường. Chế độ Romaji của bộ gõ Nhật thì vẫn là gõ thường
unsafe fn other_ime() -> bool {
    let s = TISCopyCurrentKeyboardInputSource();
    if s.is_null() {
        return false;
    }
    let (kind, id) = (
        TISGetInputSourceProperty(s, kTISPropertyInputSourceType),
        TISGetInputSourceProperty(s, kTISPropertyInputModeID),
    );
    let plain = kind.is_null()
        || CFEqual(kind, kTISTypeKeyboardLayout) != 0
        || (!id.is_null()
            && msg!(id, c"isEqualToString:", string("com.apple.inputmethod.Roman") => Ptr)
                as usize
                & 0xff
                != 0);
    CFRelease(s);
    !plain
}

// ---- bàn phím
unsafe extern "C" fn on_event(proxy: Ptr, kind: u32, e: Ptr, _: Ptr) -> Ptr {
    let y = other_ime();
    if with(|a| a.sync() | a.yield_to_system(y)) {
        refresh();
    } // cửa sổ vừa đổi gì đó, hoặc máy vừa đổi bộ gõ
    match kind {
        KEY_DOWN => {
            if key(proxy, e) {
                return null_mut();
            }
        }
        FLAGS => modifier(proxy, e),
        0xffff_fffe | 0xffff_ffff => {
            with(|a| a.typer.forget());
            CGEventTapEnable(TAP.get(), true);
        } // hệ thống tạm ngắt, nối lại
        _ => {
            with(|a| a.press(Key::Other));
        }
    }
    e
}
unsafe fn modifier(proxy: Ptr, e: Ptr) {
    let f = CGEventGetFlags(e);
    let t = match CGEventGetIntegerValueField(e, 9) {
        56 | 60 => with(|a| a.mod_key(Mod::Shift, f & SHIFT != 0)),
        59 | 62 => with(|a| a.mod_key(Mod::Ctrl, f & CTRL != 0)),
        _ => {
            with(App::not_a_tap);
            None
        }
    };
    match t {
        Some(Tap::Switch) => {
            if let Some(x) = with(App::switch) {
                send(proxy, &x);
            }
        }
        Some(Tap::Toggle) => {
            with(|a| a.toggle(Item::On));
            refresh();
        }
        None => {}
    }
}
/// true: chặn phím này
unsafe fn key(proxy: Ptr, e: Ptr) -> bool {
    let what = match CGEventGetIntegerValueField(e, 9) {
        _ if CGEventGetFlags(e) & (CTRL | ALT_CMD) != 0 => Key::Other,
        BACK => Key::Backspace,
        36 | 48 | 76 => Key::Close,
        _ => {
            let (mut n, mut b) = (0, [0u16; 4]);
            CGEventKeyboardGetUnicodeString(e, 4, &mut n, b.as_mut_ptr());
            // phím mũi tên và phím chức năng báo về mã 0xF700 trở lên
            if n == 1 {
                char::from_u32(b[0] as u32)
                    .filter(|c| !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(c))
                    .map_or(Key::Other, Key::Char)
            } else {
                Key::Other
            }
        }
    };
    let close = matches!(what, Key::Close);
    let Some(x) = with(|a| a.press(what)) else {
        return false;
    };
    send(proxy, &x);
    !close // chữ sửa đi trước, rồi Enter hoặc Tab đi tiếp như thường
}
/// Mã của ứng dụng đang dùng, như com.apple.Safari
unsafe fn front() -> String {
    let pool = objc_autoreleasePoolPush();
    let app = msg!(
        msg!(class(c"NSWorkspace"), c"sharedWorkspace"),
        c"frontmostApplication"
    );
    let s = msg!(msg!(app, c"bundleIdentifier"), c"UTF8String") as *const c_char; // gọi vào nil thì trả về nil
    let name = if s.is_null() {
        String::new()
    } else {
        CStr::from_ptr(s).to_string_lossy().into_owned()
    };
    objc_autoreleasePoolPop(pool);
    name
}
/// Phím gửi qua proxy tới ứng dụng trước phím đang xử lý, và không quay lại đây
unsafe fn send(proxy: Ptr, x: &Edit) {
    let post = |code: u16, text: &[u16]| {
        for down in [true, false] {
            let e = CGEventCreateKeyboardEvent(null_mut(), code, down);
            if e.is_null() {
                return;
            }
            CGEventSetFlags(e, 0); // người gõ có thể đang giữ Shift
            if !text.is_empty() {
                CGEventKeyboardSetUnicodeString(e, text.len(), text.as_ptr());
            }
            CGEventTapPostEvent(proxy, e);
            CFRelease(e);
        }
    };
    let clear = x.delete > 0 && is_browser(&front());
    if clear {
        post(0, &[CLEAR as u16]);
    }
    for _ in 0..x.delete + clear as usize {
        post(BACK as u16, &[]);
    }
    // mỗi sự kiện chỉ chở được 20 đơn vị UTF-16
    for part in x.insert.encode_utf16().collect::<Vec<_>>().chunks(20) {
        post(0, part);
    }
}

// ---- thanh trình đơn
unsafe extern "C" fn on_choose(_: Ptr, _: Ptr, sender: Ptr) {
    let Some(i) = Item::from_id(msg!(sender, c"tag") as usize) else {
        return;
    };
    match i {
        Item::Quit => {
            with(App::save_words);
            std::process::exit(0)
        }
        Item::Settings => return ui::open(),
        Item::Login => set_login(login() == Some(false)),
        i => with(|a| a.toggle(i)),
    }
    refresh();
}
/// Bấm đúp Vilex.app khi nó đang chạy
unsafe extern "C" fn on_reopen(_: Ptr, _: Ptr, _: Ptr, _: i8) -> i8 {
    ui::open();
    1
}
unsafe fn build_menu() {
    let c = objc_allocateClassPair(class(c"NSObject"), c"VilexMenu".as_ptr(), 0);
    let choose = sel_registerName(c"chon:".as_ptr());
    class_addMethod(c, choose, on_choose as *const c_void, c"v@:@".as_ptr());
    class_addMethod(
        c,
        sel_registerName(c"applicationShouldHandleReopen:hasVisibleWindows:".as_ptr()),
        on_reopen as *const c_void,
        c"c@:@c".as_ptr(),
    );
    objc_registerClassPair(c);
    let target = msg!(c, c"new");
    msg!(msg!(class(c"NSApplication"), c"sharedApplication"), c"setDelegate:", target => Ptr);
    let menu = msg!(class(c"NSMenu"), c"new");
    for i in Item::ALL {
        if matches!(i, Item::Mix | Item::Pause | Item::Guess | Item::Quit) {
            msg!(menu, c"addItem:", msg!(class(c"NSMenuItem"), c"separatorItem") => Ptr);
        }
        let it = msg!(menu, c"addItemWithTitle:action:keyEquivalent:", string(i.label(false)) => Ptr, choose => Ptr, string("") => Ptr);
        msg!(it, c"setTarget:", target => Ptr);
        msg!(it, c"setTag:", i as isize => isize);
    }
    let item = msg!(
        msg!(msg!(class(c"NSStatusBar"), c"systemStatusBar"), c"statusItemWithLength:", -1.0 => f64),
        c"retain"
    );
    msg!(item, c"setMenu:", menu => Ptr);
    MENU.set(menu);
    BUTTON.set(msg!(item, c"button"));
}
/// Biểu tượng 18 điểm, vẽ ở cỡ gấp đôi cho màn hình Retina. Chữ trắng trên nền đỏ khi bật, nền xám khi tắt hay tạm dừng, như ở khay Windows
unsafe fn image(mode: Mode) -> Ptr {
    const SIDE: usize = 36;
    let size = Size {
        w: SIDE as f64 / 2.0,
        h: SIDE as f64 / 2.0,
    };
    let rep = msg!(msg!(class(c"NSBitmapImageRep"), c"alloc"), c"initWithBitmapDataPlanes:pixelsWide:pixelsHigh:bitsPerSample:samplesPerPixel:hasAlpha:isPlanar:colorSpaceName:bytesPerRow:bitsPerPixel:",
        null_mut() => Ptr, SIDE as isize => isize, SIDE as isize => isize, 8 => isize, 4 => isize, 1 => i8, 0 => i8, string("NSDeviceRGBColorSpace") => Ptr, SIDE as isize * 4 => isize, 32 => isize);
    let data = msg!(rep, c"bitmapData") as *mut u8;
    if !data.is_null() {
        for i in 0..SIDE * SIDE {
            // 16 điểm con mỗi điểm ảnh, cho cạnh chéo và góc bo được mịn
            let at = |p: usize, k: usize| p as f32 + (k as f32 + 0.5) / 4.0 - SIDE as f32 / 2.0;
            let mut sum = [0u32; 4]; // RGBA, màu đã nhân với độ đục
            for k in 0..16 {
                let c = match icon_at(mode, at(i % SIDE, k % 4), at(i / SIDE, k / 4)) {
                    Some(true) => [255; 4],
                    None => [0; 4],
                    _ if mode == Mode::Viet => [0xb8, 0x28, 0x1e, 255],
                    _ => [0x70, 0x70, 0x70, 255],
                };
                for (s, c) in sum.iter_mut().zip(c) {
                    *s += c;
                }
            }
            data.add(i * 4)
                .copy_from_nonoverlapping(sum.map(|s| (s / 16) as u8).as_ptr(), 4);
        }
    }
    msg!(rep, c"setSize:", size => Size);
    let img = msg!(msg!(class(c"NSImage"), c"alloc"), c"initWithSize:", size => Size);
    msg!(img, c"addRepresentation:", rep => Ptr);
    CFRelease(rep);
    img
}
unsafe fn refresh() {
    let (mode, english) = with(|a| (a.mode(), a.english()));
    let wait = TAP.get().is_null() && AXIsProcessTrustedWithOptions(null_mut()) == 0;
    let tip = match (wait, mode, english) {
        (true, _, false) => "Vilex: chờ quyền Trợ năng",
        (true, _, true) => "Vilex is waiting for Accessibility permission",
        (_, Mode::Viet, false) => "Vilex: đang bật",
        (_, Mode::Viet, true) => "Vilex is on",
        (_, Mode::Off, false) => "Vilex: đang gõ tiếng Anh",
        (_, Mode::Off, true) => "Vilex is typing English",
        (_, Mode::Paused, false) => "Vilex: tạm dừng",
        (_, Mode::Paused, true) => "Vilex is paused",
    };
    let icon = image(if wait { Mode::Viet } else { mode });
    msg!(icon, c"setAccessibilityDescription:", string(tip) => Ptr);
    msg!(BUTTON.get(), c"setImage:", icon => Ptr);
    CFRelease(icon);
    msg!(BUTTON.get(), c"setImagePosition:", if wait { 2 } else { 1 } => usize); // 2: hình bên trái chữ, 1: chỉ có hình
    msg!(BUTTON.get(), c"setTitle:", string(match (wait, english) { (false, _) => "", (_, true) => "allow", _ => "chờ quyền" }) => Ptr);
    msg!(BUTTON.get(), c"setToolTip:", string(tip) => Ptr);
    for i in Item::ALL {
        let v = if i == Item::Login {
            login() == Some(true)
        } else {
            with(|a| a.checked(i))
        };
        let it = msg!(MENU.get(), c"itemWithTag:", i as isize => isize);
        msg!(it, c"setTitle:", string(i.label(english)) => Ptr);
        msg!(it, c"setState:", v as isize => isize);
    }
}

// ---- cửa sổ, chạy trong tiến trình riêng: một WKWebView của hệ thống
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Size {
    w: f64,
    h: f64,
}
static WIDE: AtomicBool = AtomicBool::new(false);
static RESIZE: AtomicBool = AtomicBool::new(false);
static CLOSE: AtomicBool = AtomicBool::new(false);
static DOWN: AtomicBool = AtomicBool::new(false);
pub fn framed() -> bool {
    true
}
pub fn minimize() {
    DOWN.store(true, Relaxed);
}
pub fn resize(wide: bool) {
    WIDE.store(wide, Relaxed);
    RESIZE.store(true, Relaxed);
}
pub fn close() {
    CLOSE.store(true, Relaxed);
}
/// Hiện trang trong cửa sổ và chạy tới khi người dùng đóng
pub fn window(url: &str) -> bool {
    unsafe {
        let (w, h) = ui::size(false);
        let pool = objc_autoreleasePoolPush();
        let app = msg!(class(c"NSApplication"), c"sharedApplication");
        msg!(app, c"setActivationPolicy:", 1 => isize);
        let r = Rect {
            x: 0.0,
            y: 0.0,
            w: w as f64,
            h: h as f64,
        };
        // vẫn khai có tiêu đề để nhận được phím và có bo góc, nhưng tiêu đề trong suốt và trang chiếm trọn cửa sổ. Không cho kéo giãn, vì chỉ có hai cỡ cố định
        let win = msg!(msg!(class(c"NSWindow"), c"alloc"), c"initWithContentRect:styleMask:backing:defer:", r => Rect, 7 | 1 << 15 => usize, 2 => usize, 0 => i8);
        msg!(win, c"setTitle:", string("Vilex") => Ptr);
        msg!(win, c"setReleasedWhenClosed:", 0 => i8);
        msg!(win, c"setTitlebarAppearsTransparent:", 1 => i8);
        msg!(win, c"setTitleVisibility:", 1 => isize);
        for i in 0..3 {
            msg!(msg!(win, c"standardWindowButton:", i => isize), c"setHidden:", 1 => i8);
        } // trang tự vẽ nút
        let c = objc_allocateClassPair(class(c"NSObject"), c"VilexWindow".as_ptr(), 0);
        class_addMethod(
            c,
            sel_registerName(c"windowWillClose:".as_ptr()),
            on_close as *const c_void,
            c"v@:@".as_ptr(),
        );
        class_addMethod(
            c,
            sel_registerName(c"userContentController:didReceiveScriptMessage:".as_ptr()),
            on_drag as *const c_void,
            c"v@:@@".as_ptr(),
        );
        objc_registerClassPair(c);
        let me = msg!(c, c"new");
        let set = msg!(class(c"WKWebViewConfiguration"), c"new");
        msg!(msg!(set, c"userContentController"), c"addScriptMessageHandler:name:", me => Ptr, string("keo") => Ptr);
        let web = msg!(msg!(class(c"WKWebView"), c"alloc"), c"initWithFrame:configuration:", r => Rect, set => Ptr);
        msg!(web, c"loadRequest:", msg!(class(c"NSURLRequest"), c"requestWithURL:", msg!(class(c"NSURL"), c"URLWithString:", string(url) => Ptr) => Ptr) => Ptr);
        msg!(win, c"setContentView:", web => Ptr);
        msg!(win, c"center");
        msg!(win, c"setDelegate:", me => Ptr);
        BUTTON.set(win);
        CFRunLoopAddTimer(
            CFRunLoopGetMain(),
            CFRunLoopTimerCreate(
                null_mut(),
                CFAbsoluteTimeGetCurrent(),
                0.1,
                0,
                0,
                on_window_timer,
                null_mut(),
            ),
            kCFRunLoopCommonModes,
        );
        msg!(win, c"makeKeyAndOrderFront:", null_mut() => Ptr);
        msg!(app, c"activateIgnoringOtherApps:", 1 => i8);
        objc_autoreleasePoolPop(pool);
        msg!(app, c"run");
        true
    }
}
/// Trang báo vừa nhấn chuột vào phần đỏ: hệ thống kéo cửa sổ theo chuột
unsafe extern "C" fn on_drag(_: Ptr, _: Ptr, _: Ptr, _: Ptr) {
    let e = msg!(
        msg!(class(c"NSApplication"), c"sharedApplication"),
        c"currentEvent"
    );
    if !e.is_null() {
        msg!(BUTTON.get(), c"performWindowDragWithEvent:", e => Ptr);
    }
}
unsafe extern "C" fn on_close(_: Ptr, _: Ptr, _: Ptr) {
    std::process::exit(0)
}
unsafe extern "C" fn on_window_timer(_: Ptr, _: Ptr) {
    if CLOSE.load(Relaxed) {
        std::process::exit(0)
    }
    if DOWN.swap(false, Relaxed) {
        msg!(BUTTON.get(), c"miniaturize:", null_mut() => Ptr);
    }
    if RESIZE.swap(false, Relaxed) {
        let (w, h) = ui::size(WIDE.load(Relaxed));
        msg!(BUTTON.get(), c"setContentSize:", Size { w: w as f64, h: h as f64 } => Size);
        msg!(BUTTON.get(), c"center");
    }
}

// ---- mở cùng máy
fn agent() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/LaunchAgents/vilex.plist"))
}
pub fn login() -> Option<bool> {
    agent().map(|p| p.exists())
}
/// Bộ gõ tự thấy tệp đổi ở phím hoặc cú bấm chuột kế tiếp
pub fn changed() {}
pub fn allowed() -> Option<bool> {
    Some(unsafe { AXIsProcessTrustedWithOptions(null_mut()) } != 0)
}
pub fn ask_permission() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .status();
}
pub fn set_login(on: bool) {
    let (Some(p), Ok(exe)) = (agent(), std::env::current_exe()) else {
        return;
    };
    if !on {
        let _ = std::fs::remove_file(p);
        return;
    }
    let exe = exe
        .display()
        .to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;");
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(
        p,
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>vilex</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>--an</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notices_a_new_build() {
        let d = std::env::temp_dir().join(format!("vilex-ban-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (exe, conf) = (d.join("vilex"), d.join("cai-dat"));
        assert!(
            !new_build(&conf, &exe),
            "không đọc được tệp chạy thì không xoá quyền"
        );
        std::fs::write(&exe, "một").unwrap();
        assert!(new_build(&conf, &exe));
        assert!(!new_build(&conf, &exe), "mở lại đúng bản đó thì giữ quyền");
        std::fs::write(&exe, "hai").unwrap();
        assert!(new_build(&conf, &exe));
        assert!(!new_build(&conf, &exe));
        let _ = std::fs::remove_dir_all(&d);
    }
}
