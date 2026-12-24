//! macOS: event tap để nhận phím và sửa chữ, chữ V hoặc E trên thanh trình đơn. Cần quyền Trợ năng.
use crate::app::{with, App, Item, Key, Mod, Tap};
use go_thuan_core::typer::Edit;
use std::{cell::Cell, ffi::{c_char, c_void, CStr, CString}, mem::transmute, path::PathBuf, ptr::null_mut};

type Ptr = *mut c_void;
type TapProc = unsafe extern "C" fn(Ptr, u32, Ptr, Ptr) -> Ptr;
type TimerProc = unsafe extern "C" fn(Ptr, Ptr);

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(tap: u32, place: u32, options: u32, mask: u64, f: TapProc, info: Ptr) -> Ptr;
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
    fn CFMachPortCreateRunLoopSource(a: Ptr, port: Ptr, order: isize) -> Ptr;
    fn CFRunLoopGetMain() -> Ptr;
    fn CFRunLoopAddSource(l: Ptr, s: Ptr, mode: Ptr);
    fn CFRunLoopAddTimer(l: Ptr, t: Ptr, mode: Ptr);
    fn CFRunLoopTimerCreate(a: Ptr, at: f64, every: f64, flags: usize, order: isize, f: TimerProc, ctx: Ptr) -> Ptr;
    fn CFRunLoopTimerInvalidate(t: Ptr);
    fn CFAbsoluteTimeGetCurrent() -> f64;
    static kCFRunLoopCommonModes: Ptr;
}
#[link(name = "AppKit", kind = "framework")] extern "C" {}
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

pub fn run(_: Option<&str>) { unsafe { start() } }
unsafe fn class(n: &CStr) -> Ptr { objc_getClass(n.as_ptr()) }
unsafe fn string(s: &str) -> Ptr { let c = CString::new(s).unwrap_or_default(); msg!(class(c"NSString"), c"stringWithUTF8String:", c.as_ptr() => *const c_char) }

unsafe fn start() {
    let pool = objc_autoreleasePoolPush();
    with(|_| ()); // nạp mô hình trước phím đầu tiên
    let app = msg!(class(c"NSApplication"), c"sharedApplication");
    msg!(app, c"setActivationPolicy:", 1 => isize); // chỉ nằm trên thanh trình đơn, không hiện ở Dock
    build_menu(); refresh();
    if !listen() {
        // xin quyền một lần, rồi chờ tới khi được cấp. Không cần mở lại ứng dụng
        let yes = msg!(class(c"NSNumber"), c"numberWithBool:", 1 => i8);
        AXIsProcessTrustedWithOptions(msg!(class(c"NSDictionary"), c"dictionaryWithObject:forKey:", yes => Ptr, kAXTrustedCheckOptionPrompt => Ptr));
        CFRunLoopAddTimer(CFRunLoopGetMain(), CFRunLoopTimerCreate(null_mut(), CFAbsoluteTimeGetCurrent() + 2.0, 2.0, 0, 0, on_timer, null_mut()), kCFRunLoopCommonModes);
    }
    objc_autoreleasePoolPop(pool);
    msg!(app, c"run");
}
unsafe extern "C" fn on_timer(t: Ptr, _: Ptr) { if listen() { CFRunLoopTimerInvalidate(t); CFRelease(t); refresh(); } }

/// Bắt đầu nhận phím. false: chưa được cấp quyền
unsafe fn listen() -> bool {
    if AXIsProcessTrustedWithOptions(null_mut()) == 0 { return false; }
    let mask = 1 << KEY_DOWN | 1 << FLAGS | 1 << 1 | 1 << 3 | 1 << 25; // phím, phím bổ trợ, ba nút chuột
    let tap = CGEventTapCreate(1, 0, 0, mask, on_event, null_mut());
    if tap.is_null() { return false; }
    let source = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
    CFRunLoopAddSource(CFRunLoopGetMain(), source, kCFRunLoopCommonModes); CFRelease(source);
    CGEventTapEnable(tap, true); TAP.set(tap); true
}

// ---- bàn phím
unsafe extern "C" fn on_event(proxy: Ptr, kind: u32, e: Ptr, _: Ptr) -> Ptr {
    match kind {
        KEY_DOWN => if key(proxy, e) { return null_mut(); },
        FLAGS => modifier(proxy, e),
        0xffff_fffe | 0xffff_ffff => { with(|a| a.typer.forget()); CGEventTapEnable(TAP.get(), true); } // hệ thống tạm ngắt, nối lại
        _ => { with(|a| a.press(Key::Other)); }
    }
    e
}
unsafe fn modifier(proxy: Ptr, e: Ptr) {
    let f = CGEventGetFlags(e);
    let t = match CGEventGetIntegerValueField(e, 9) {
        56 | 60 => with(|a| a.mod_key(Mod::Shift, f & SHIFT != 0)),
        59 | 62 => with(|a| a.mod_key(Mod::Ctrl, f & CTRL != 0)),
        _ => { with(App::not_a_tap); None }
    };
    match t { Some(Tap::Switch) => if let Some(x) = with(App::switch) { send(proxy, &x); }, Some(Tap::Toggle) => { with(|a| a.toggle(Item::On)); refresh(); } None => {} }
}
/// true: chặn phím này
unsafe fn key(proxy: Ptr, e: Ptr) -> bool {
    let what = match CGEventGetIntegerValueField(e, 9) {
        _ if CGEventGetFlags(e) & (CTRL | ALT_CMD) != 0 => Key::Other,
        BACK => Key::Backspace,
        36 | 48 | 76 => Key::Close,
        _ => {
            let (mut n, mut b) = (0, [0u16; 4]); CGEventKeyboardGetUnicodeString(e, 4, &mut n, b.as_mut_ptr());
            // phím mũi tên và phím chức năng báo về mã 0xF700 trở lên
            if n == 1 { char::from_u32(b[0] as u32).filter(|c| !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(c)).map_or(Key::Other, Key::Char) } else { Key::Other }
        }
    };
    let close = matches!(what, Key::Close);
    let Some(x) = with(|a| a.press(what)) else { return false };
    send(proxy, &x);
    !close // chữ sửa đi trước, rồi Enter hoặc Tab đi tiếp như thường
}
/// Phím gửi qua proxy tới ứng dụng trước phím đang xử lý, và không quay lại đây
unsafe fn send(proxy: Ptr, x: &Edit) {
    let post = |code: u16, text: &[u16]| for down in [true, false] {
        let e = CGEventCreateKeyboardEvent(null_mut(), code, down); if e.is_null() { return; }
        CGEventSetFlags(e, 0); // người gõ có thể đang giữ Shift
        if !text.is_empty() { CGEventKeyboardSetUnicodeString(e, text.len(), text.as_ptr()); }
        CGEventTapPostEvent(proxy, e); CFRelease(e);
    };
    for _ in 0..x.delete { post(BACK as u16, &[]); }
    // mỗi sự kiện chỉ chở được 20 đơn vị UTF-16
    for part in x.insert.encode_utf16().collect::<Vec<_>>().chunks(20) { post(0, part); }
}

// ---- thanh trình đơn
unsafe extern "C" fn on_choose(_: Ptr, _: Ptr, sender: Ptr) {
    let Some(i) = Item::from_id(msg!(sender, c"tag") as usize) else { return };
    match i {
        Item::Quit => { with(App::save_words); std::process::exit(0) }
        Item::Login => set_login(!login()),
        i => with(|a| a.toggle(i)),
    }
    refresh();
}
unsafe fn build_menu() {
    let c = objc_allocateClassPair(class(c"NSObject"), c"GoThuanMenu".as_ptr(), 0);
    let choose = sel_registerName(c"chon:".as_ptr());
    class_addMethod(c, choose, on_choose as *const c_void, c"v@:@".as_ptr()); objc_registerClassPair(c);
    let target = msg!(c, c"new"); let menu = msg!(class(c"NSMenu"), c"new");
    for i in Item::ALL {
        if i == Item::Quit { msg!(menu, c"addItem:", msg!(class(c"NSMenuItem"), c"separatorItem") => Ptr); }
        let it = msg!(menu, c"addItemWithTitle:action:keyEquivalent:", string(i.label()) => Ptr, choose => Ptr, string("") => Ptr);
        msg!(it, c"setTarget:", target => Ptr); msg!(it, c"setTag:", i as isize => isize);
    }
    let item = msg!(msg!(msg!(class(c"NSStatusBar"), c"systemStatusBar"), c"statusItemWithLength:", -1.0 => f64), c"retain");
    msg!(item, c"setMenu:", menu => Ptr); MENU.set(menu); BUTTON.set(msg!(item, c"button"));
}
unsafe fn refresh() {
    let on = with(|a| a.is_on());
    msg!(BUTTON.get(), c"setTitle:", string(if TAP.get().is_null() && AXIsProcessTrustedWithOptions(null_mut()) == 0 { "V: chờ quyền" } else if on { "V" } else { "E" }) => Ptr);
    for i in Item::ALL {
        let v = if i == Item::Login { login() } else { with(|a| a.checked(i)) };
        msg!(msg!(MENU.get(), c"itemWithTag:", i as isize => isize), c"setState:", v as isize => isize);
    }
}

// ---- mở cùng máy
fn agent() -> Option<PathBuf> { std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/LaunchAgents/go-thuan.plist")) }
fn login() -> bool { agent().is_some_and(|p| p.exists()) }
fn set_login(on: bool) {
    let (Some(p), Ok(exe)) = (agent(), std::env::current_exe()) else { return };
    if !on { let _ = std::fs::remove_file(p); return; }
    let exe = exe.display().to_string().replace('&', "&amp;").replace('<', "&lt;");
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(p, format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>go-thuan</string>
<key>ProgramArguments</key><array><string>{exe}</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#));
}
