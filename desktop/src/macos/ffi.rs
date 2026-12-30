//! The macOS functions Vilex uses, and how to call Objective-C from Rust.
//! Function and constant names are the same as in Apple's documentation.

use std::{
    ffi::{c_char, c_void, CStr, CString},
    ptr::null_mut,
};

pub type Ptr = *mut c_void;
pub type EventProc = unsafe extern "C" fn(Ptr, u32, Ptr, Ptr) -> Ptr;
pub type TimerProc = unsafe extern "C" fn(Ptr, Ptr);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

/// CFRange
#[repr(C)]
#[derive(Default)]
pub struct Range {
    pub start: isize,
    pub len: isize,
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    pub fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        mask: u64,
        f: EventProc,
        info: Ptr,
    ) -> Ptr;
    pub fn CGEventTapEnable(tap: Ptr, on: bool);
    pub fn CGEventTapIsEnabled(tap: Ptr) -> bool;
    pub fn CGEventPost(place: u32, e: Ptr);
    pub fn CGEventTapPostEvent(proxy: Ptr, e: Ptr);
    pub fn CGEventGetIntegerValueField(e: Ptr, field: u32) -> i64;
    pub fn CGEventGetFlags(e: Ptr) -> u64;
    pub fn CGEventSetFlags(e: Ptr, flags: u64);
    pub fn CGEventKeyboardGetUnicodeString(e: Ptr, max: usize, len: *mut usize, buf: *mut u16);
    pub fn CGEventKeyboardSetUnicodeString(e: Ptr, len: usize, buf: *const u16);
    pub fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    pub fn CGEventCreateKeyboardEvent(source: Ptr, key: u16, down: bool) -> Ptr;
    pub fn CGSessionCopyCurrentDictionary() -> Ptr;
    pub fn AXUIElementCopyAttributeValue(element: Ptr, name: Ptr, value: *mut Ptr) -> i32;
    pub fn AXUIElementCopyParameterizedAttributeValue(
        element: Ptr,
        name: Ptr,
        parameter: Ptr,
        value: *mut Ptr,
    ) -> i32;
    pub fn AXUIElementSetAttributeValue(element: Ptr, name: Ptr, value: Ptr) -> i32;
    pub fn AXUIElementCreateApplication(pid: i32) -> Ptr;
    pub fn AXUIElementSetMessagingTimeout(element: Ptr, seconds: f32) -> i32;
    pub fn AXUIElementGetPid(element: Ptr, pid: *mut i32) -> i32;
    pub fn AXValueCreate(kind: u32, value: *const c_void) -> Ptr;
    pub fn AXValueGetValue(value: Ptr, kind: u32, result: Ptr) -> u8;
    pub fn AXIsProcessTrustedWithOptions(o: Ptr) -> u8;
    pub static kAXTrustedCheckOptionPrompt: Ptr;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub fn CFRelease(x: Ptr);
    pub fn CFEqual(a: Ptr, b: Ptr) -> u8;
    pub fn CFGetTypeID(x: Ptr) -> usize;
    pub fn CFStringGetTypeID() -> usize;
    pub fn CFNumberGetTypeID() -> usize;
    pub fn CFMachPortCreateRunLoopSource(a: Ptr, port: Ptr, order: isize) -> Ptr;
    pub fn CFMachPortInvalidate(port: Ptr);
    pub fn CFRunLoopGetMain() -> Ptr;
    pub fn CFRunLoopAddSource(l: Ptr, s: Ptr, mode: Ptr);
    pub fn CFRunLoopAddTimer(l: Ptr, t: Ptr, mode: Ptr);
    pub fn CFRunLoopTimerCreate(
        a: Ptr,
        at: f64,
        every: f64,
        flags: usize,
        order: isize,
        f: TimerProc,
        ctx: Ptr,
    ) -> Ptr;
    pub fn CFAbsoluteTimeGetCurrent() -> f64;
    pub static kCFRunLoopCommonModes: Ptr;
}

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    pub fn IsSecureEventInputEnabled() -> u8;
    pub fn TISCopyCurrentKeyboardInputSource() -> Ptr;
    pub fn TISGetInputSourceProperty(s: Ptr, key: Ptr) -> Ptr;
    pub static kTISPropertyInputSourceType: Ptr;
    pub static kTISPropertyInputModeID: Ptr;
    pub static kTISTypeKeyboardLayout: Ptr;
}

#[link(name = "AppKit", kind = "framework")]
extern "C" {}

#[link(name = "WebKit", kind = "framework")]
extern "C" {}

extern "C" {
    pub fn kill(pid: i32, signal: i32) -> i32;
}

#[link(name = "objc")]
extern "C" {
    pub fn objc_getClass(n: *const c_char) -> Ptr;
    pub fn sel_registerName(n: *const c_char) -> Ptr;
    pub fn objc_msgSend();
    pub fn objc_allocateClassPair(sup: Ptr, n: *const c_char, extra: usize) -> Ptr;
    pub fn objc_registerClassPair(c: Ptr);
    pub fn class_addMethod(c: Ptr, sel: Ptr, imp: *const c_void, types: *const c_char) -> bool;
    pub fn objc_autoreleasePoolPush() -> Ptr;
    pub fn objc_autoreleasePoolPop(p: Ptr);
}

/// Calls an Objective-C method, with explicit parameter types because the ABI depends on them.
/// A call to nil returns nil
macro_rules! msg {
    ($object:expr, $selector:literal $(, $arg:expr => $type:ty)* $(,)?) => {
        std::mem::transmute::<
            unsafe extern "C" fn(),
            unsafe extern "C" fn(Ptr, Ptr $(, $type)*) -> Ptr,
        >(objc_msgSend)($object, sel_registerName($selector.as_ptr()) $(, $arg)*)
    };
}
pub(super) use msg;

pub unsafe fn class(name: &CStr) -> Ptr {
    objc_getClass(name.as_ptr())
}

/// Creates a subclass of NSObject with the given methods, then one object of that class.
/// Each method has a name, a function and an Objective-C type string
pub unsafe fn new_object(name: &CStr, methods: &[(&CStr, *const c_void, &CStr)]) -> Ptr {
    let class = objc_allocateClassPair(class(c"NSObject"), name.as_ptr(), 0);
    for (selector, method, types) in methods {
        let selector = sel_registerName(selector.as_ptr());
        class_addMethod(class, selector, *method, types.as_ptr());
    }
    objc_registerClassPair(class);
    msg!(class, c"new")
}

/// A macOS NSString object
pub unsafe fn string(s: &str) -> Ptr {
    let s = CString::new(s).unwrap_or_default();
    msg!(class(c"NSString"), c"stringWithUTF8String:", s.as_ptr() => *const c_char)
}

/// The text in an NSString. Empty for nil
pub unsafe fn text(string: Ptr) -> String {
    let s = msg!(string, c"UTF8String") as *const c_char;
    if s.is_null() {
        return String::new();
    }
    CStr::from_ptr(s).to_string_lossy().into_owned()
}

pub unsafe fn application() -> Ptr {
    msg!(class(c"NSApplication"), c"sharedApplication")
}

/// Calls f after delay seconds, then again every every seconds. Only once if every is 0
pub unsafe fn add_timer(delay: f64, every: f64, f: TimerProc) {
    let at = CFAbsoluteTimeGetCurrent() + delay;
    let timer = CFRunLoopTimerCreate(null_mut(), at, every, 0, 0, f, null_mut());
    CFRunLoopAddTimer(CFRunLoopGetMain(), timer, kCFRunLoopCommonModes);
    CFRelease(timer); // the run loop keeps it
}
