//! The settings window on macOS: a system WKWebView, running in its own process.

use super::ffi::*;
use crate::ui;
use std::{
    cell::Cell,
    ffi::c_void,
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};

/// What the page asks for is written here by the thread that answers it, the main thread does it at the next timer tick
static CLOSE: AtomicBool = AtomicBool::new(false);
static MINIMIZE: AtomicBool = AtomicBool::new(false);
static RESIZE: AtomicBool = AtomicBool::new(false);
static WIDE: AtomicBool = AtomicBool::new(false);
const CHECK_EVERY: f64 = 0.1;

thread_local! {
    static WINDOW: Cell<Ptr> = const { Cell::new(null_mut()) };
}

pub fn framed() -> bool {
    true
}

pub fn close() {
    CLOSE.store(true, Relaxed);
}

pub fn minimize() {
    MINIMIZE.store(true, Relaxed);
}

pub fn resize(wide: bool) {
    WIDE.store(wide, Relaxed);
    RESIZE.store(true, Relaxed);
}

fn content_size(wide: bool) -> Size {
    let (w, h) = ui::size(wide);
    Size {
        w: w as f64,
        h: h as f64,
    }
}

/// Shows the page in a window and runs until the user closes it
pub fn window(url: &str) -> bool {
    const ACCESSORY: isize = 1; // not shown in the Dock
    unsafe {
        let pool = objc_autoreleasePoolPush();
        msg!(application(), c"setActivationPolicy:", ACCESSORY => isize);
        add_edit_keys();
        let Size { w, h } = content_size(false);
        let frame = Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        };
        let window = create_window(frame);
        let delegate = new_object(
            c"VilexWindow",
            &[
                (c"windowWillClose:", on_close as *const c_void, c"v@:@"),
                (
                    c"userContentController:didReceiveScriptMessage:",
                    on_drag as *const c_void,
                    c"v@:@@",
                ),
            ],
        );
        let page = create_page(frame, delegate, url);
        msg!(window, c"setContentView:", page => Ptr);
        msg!(window, c"center");
        msg!(window, c"setDelegate:", delegate => Ptr);
        WINDOW.set(window);
        add_timer(0.0, CHECK_EVERY, on_timer);
        msg!(window, c"makeKeyAndOrderFront:", null_mut() => Ptr);
        msg!(application(), c"activateIgnoringOtherApps:", 1 => i8);
        objc_autoreleasePoolPop(pool);
        msg!(application(), c"run");
    }
    true
}

/// Cmd+C, Cmd+V and the like are keys of the Edit menu on macOS. Without that menu they do nothing in the boxes of the
/// page. The menu itself is never shown, because this app is not in the Dock
unsafe fn add_edit_keys() {
    let edit = msg!(class(c"NSMenu"), c"new");
    // a capital letter is the key with Shift
    for (action, key) in [
        (c"undo:", "z"),
        (c"redo:", "Z"),
        (c"cut:", "x"),
        (c"copy:", "c"),
        (c"paste:", "v"),
        (c"selectAll:", "a"),
    ] {
        msg!(
            edit, c"addItemWithTitle:action:keyEquivalent:",
            string("") => Ptr,
            sel_registerName(action.as_ptr()) => Ptr,
            string(key) => Ptr,
        );
    }
    let bar = msg!(class(c"NSMenu"), c"new");
    let row = msg!(class(c"NSMenuItem"), c"new");
    msg!(row, c"setSubmenu:", edit => Ptr);
    msg!(bar, c"addItem:", row => Ptr);
    msg!(application(), c"setMainMenu:", bar => Ptr);
}

/// Still declares a title bar to receive keys and get rounded corners, but it is transparent and the page fills the whole
/// window. No resizing, because there are only two fixed sizes
unsafe fn create_window(frame: Rect) -> Ptr {
    const TITLED: usize = 1;
    const CLOSABLE: usize = 1 << 1;
    const MINIATURIZABLE: usize = 1 << 2;
    const FULL_SIZE_CONTENT: usize = 1 << 15;
    const BUFFERED: usize = 2;
    const TITLE_HIDDEN: isize = 1;
    let window = msg!(
        msg!(class(c"NSWindow"), c"alloc"),
        c"initWithContentRect:styleMask:backing:defer:",
        frame => Rect,
        TITLED | CLOSABLE | MINIATURIZABLE | FULL_SIZE_CONTENT => usize,
        BUFFERED => usize,
        0 => i8,
    );
    msg!(window, c"setTitle:", string("Vilex") => Ptr);
    msg!(window, c"setReleasedWhenClosed:", 0 => i8);
    msg!(window, c"setTitlebarAppearsTransparent:", 1 => i8);
    msg!(window, c"setTitleVisibility:", TITLE_HIDDEN => isize);
    // the page draws its own close and minimize buttons
    for i in 0..3 {
        let button = msg!(window, c"standardWindowButton:", i => isize);
        msg!(button, c"setHidden:", 1 => i8);
    }
    window
}

/// the delegate receives the page's keo message
unsafe fn create_page(frame: Rect, delegate: Ptr, url: &str) -> Ptr {
    let settings = msg!(class(c"WKWebViewConfiguration"), c"new");
    msg!(
        msg!(settings, c"userContentController"),
        c"addScriptMessageHandler:name:",
        delegate => Ptr,
        string("keo") => Ptr,
    );
    let page = msg!(
        msg!(class(c"WKWebView"), c"alloc"),
        c"initWithFrame:configuration:",
        frame => Rect,
        settings => Ptr,
    );
    let url = msg!(class(c"NSURL"), c"URLWithString:", string(url) => Ptr);
    let request = msg!(class(c"NSURLRequest"), c"requestWithURL:", url => Ptr);
    msg!(page, c"loadRequest:", request => Ptr);
    page
}

/// The page reports a mouse press on the red area: the system drags the window with the mouse
unsafe extern "C" fn on_drag(_: Ptr, _: Ptr, _: Ptr, _: Ptr) {
    let event = msg!(application(), c"currentEvent");
    if !event.is_null() {
        msg!(WINDOW.get(), c"performWindowDragWithEvent:", event => Ptr);
    }
}

unsafe extern "C" fn on_close(_: Ptr, _: Ptr, _: Ptr) {
    std::process::exit(0)
}

unsafe extern "C" fn on_timer(_: Ptr, _: Ptr) {
    if CLOSE.load(Relaxed) {
        std::process::exit(0)
    }
    if MINIMIZE.swap(false, Relaxed) {
        msg!(WINDOW.get(), c"miniaturize:", null_mut() => Ptr);
    }
    if RESIZE.swap(false, Relaxed) {
        let size = content_size(WIDE.load(Relaxed));
        msg!(WINDOW.get(), c"setContentSize:", size => Size);
        msg!(WINDOW.get(), c"center");
    }
}
