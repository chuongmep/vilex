//! The window with the keys on X11: its class and its title. IBus tells neither.
//! Xlib is opened only when needed, so that Vilex runs on computers without X11 too.

use super::ffi::Ptr;
use std::{
    ffi::{c_char, c_int, c_long, c_uchar, c_ulong, c_void, CStr},
    ptr::{null, null_mut},
};

#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> Ptr;
    fn dlsym(library: Ptr, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct ClassHint {
    name: *mut c_char,
    class: *mut c_char,
}

type OnError = unsafe extern "C" fn(Ptr, Ptr) -> c_int;

unsafe extern "C" fn ignore_error(_: Ptr, _: Ptr) -> c_int {
    0
}

/// The functions of Xlib used here
struct X11 {
    set_error_handler: unsafe extern "C" fn(OnError) -> Ptr,
    open: unsafe extern "C" fn(*const c_char) -> Ptr,
    close: unsafe extern "C" fn(Ptr) -> c_int,
    get_focus: unsafe extern "C" fn(Ptr, *mut c_ulong, *mut c_int) -> c_int,
    get_class: unsafe extern "C" fn(Ptr, c_ulong, *mut ClassHint) -> c_int,
    query_tree: unsafe extern "C" fn(
        Ptr,
        c_ulong,
        *mut c_ulong,
        *mut c_ulong,
        *mut *mut c_ulong,
        *mut u32,
    ) -> c_int,
    find_atom: unsafe extern "C" fn(Ptr, *const c_char, c_int) -> c_ulong,
    get_property: unsafe extern "C" fn(
        Ptr,
        c_ulong,
        c_ulong,
        c_long,
        c_long,
        c_int,
        c_ulong,
        *mut c_ulong,
        *mut c_int,
        *mut c_ulong,
        *mut c_ulong,
        *mut *mut c_uchar,
    ) -> c_int,
    free: unsafe extern "C" fn(Ptr) -> c_int,
}

impl X11 {
    unsafe fn load() -> Option<X11> {
        const RTLD_LAZY: c_int = 1;
        let library = dlopen(c"libX11.so.6".as_ptr(), RTLD_LAZY);
        if library.is_null() {
            return None;
        }
        let find = |name: &CStr| {
            let found = dlsym(library, name.as_ptr());
            (!found.is_null()).then_some(found)
        };
        use std::mem::transmute;
        Some(X11 {
            set_error_handler: transmute::<Ptr, _>(find(c"XSetErrorHandler")?),
            open: transmute::<Ptr, _>(find(c"XOpenDisplay")?),
            close: transmute::<Ptr, _>(find(c"XCloseDisplay")?),
            get_focus: transmute::<Ptr, _>(find(c"XGetInputFocus")?),
            get_class: transmute::<Ptr, _>(find(c"XGetClassHint")?),
            query_tree: transmute::<Ptr, _>(find(c"XQueryTree")?),
            find_atom: transmute::<Ptr, _>(find(c"XInternAtom")?),
            get_property: transmute::<Ptr, _>(find(c"XGetWindowProperty")?),
            free: transmute::<Ptr, _>(find(c"XFree")?),
        })
    }

    /// What look finds on the window with the keys, or else on the closest window around it
    unsafe fn on_focused<T>(&self, look: impl Fn(Ptr, c_ulong) -> Option<T>) -> Option<T> {
        // Without this a window that closes right now would end Vilex
        (self.set_error_handler)(ignore_error);
        let display = (self.open)(null());
        if display.is_null() {
            return None;
        }
        let (mut window, mut revert) = (0, 0);
        (self.get_focus)(display, &mut window, &mut revert);
        let mut found = None;
        // 0 and 1 are not windows
        while window > 1 && found.is_none() {
            found = look(display, window);
            if found.is_none() {
                window = self.parent(display, window);
            }
        }
        (self.close)(display);
        found
    }

    /// 0: the window is not inside another one
    unsafe fn parent(&self, display: Ptr, window: c_ulong) -> c_ulong {
        let (mut root, mut parent, mut children, mut count) = (0, 0, null_mut(), 0);
        let known = (self.query_tree)(
            display,
            window,
            &mut root,
            &mut parent,
            &mut children,
            &mut count,
        );
        if !children.is_null() {
            (self.free)(children.cast());
        }
        if known == 0 || parent == root {
            0
        } else {
            parent
        }
    }

    unsafe fn class(&self, display: Ptr, window: c_ulong) -> Option<String> {
        let mut hint = ClassHint {
            name: null_mut(),
            class: null_mut(),
        };
        if (self.get_class)(display, window, &mut hint) == 0 {
            return None;
        }
        let class = CStr::from_ptr(hint.class).to_string_lossy().into_owned();
        (self.free)(hint.name.cast());
        (self.free)(hint.class.cast());
        // Java gives the keys to a hidden window inside the one of PyCharm
        (class != "FocusProxy").then_some(class)
    }

    unsafe fn title(&self, display: Ptr, window: c_ulong) -> Option<String> {
        const MAX: c_long = 256; // times four bytes
        const ONLY_IF_KNOWN: c_int = 1;
        [c"_NET_WM_NAME", c"WM_NAME"].iter().find_map(|name| {
            let atom = (self.find_atom)(display, name.as_ptr(), ONLY_IF_KNOWN);
            if atom == 0 {
                return None;
            }
            let (mut kind, mut bits, mut length, mut more, mut value) = (0, 0, 0, 0, null_mut());
            (self.get_property)(
                display,
                window,
                atom,
                0,
                MAX,
                0,
                0, // any type
                &mut kind,
                &mut bits,
                &mut length,
                &mut more,
                &mut value,
            );
            if value.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(value, length as usize);
            let title = String::from_utf8_lossy(bytes).into_owned();
            (self.free)(value.cast());
            (bits == 8 && !title.is_empty()).then_some(title)
        })
    }
}

/// Class such as jetbrains-idea
pub fn window_class() -> Option<String> {
    unsafe {
        let x11 = X11::load()?;
        x11.on_focused(|display, window| x11.class(display, window))
    }
}

pub fn window_title() -> Option<String> {
    unsafe {
        let x11 = X11::load()?;
        x11.on_focused(|display, window| x11.title(display, window))
    }
}
