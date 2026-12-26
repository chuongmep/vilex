//! The IBus and GObject functions Vilex uses.

use std::{
    ffi::{c_char, c_int, c_uint, c_void, CStr},
    ptr::null_mut,
};

pub type Ptr = *mut c_void;

#[link(name = "ibus-1.0")]
extern "C" {
    pub fn ibus_init();
    pub fn ibus_main();
    pub fn ibus_quit();
    pub fn ibus_bus_new() -> Ptr;
    pub fn ibus_bus_is_connected(bus: Ptr) -> c_int;
    pub fn ibus_bus_get_connection(bus: Ptr) -> Ptr;
    pub fn ibus_bus_request_name(bus: Ptr, name: *const c_char, flags: c_uint) -> c_uint;
    pub fn ibus_factory_new(conn: Ptr) -> Ptr;
    pub fn ibus_engine_get_type() -> usize;
    pub fn ibus_engine_commit_text(e: Ptr, text: Ptr);
    pub fn ibus_engine_delete_surrounding_text(e: Ptr, offset: c_int, count: c_uint);
    pub fn ibus_engine_get_surrounding_text(
        e: Ptr,
        text: *mut Ptr,
        cursor: *mut c_uint,
        anchor: *mut c_uint,
    );
    pub fn ibus_engine_forward_key_event(e: Ptr, keyval: c_uint, code: c_uint, state: c_uint);
    pub fn ibus_engine_update_preedit_text_with_mode(
        e: Ptr,
        text: Ptr,
        cursor: c_uint,
        visible: c_int,
        mode: c_uint,
    );
    pub fn ibus_engine_register_properties(e: Ptr, list: Ptr);
    pub fn ibus_text_new_from_string(s: *const c_char) -> Ptr;
    pub fn ibus_text_get_text(t: Ptr) -> *const c_char;
    pub fn ibus_text_append_attribute(
        t: Ptr,
        kind: c_uint,
        value: c_uint,
        start: c_uint,
        end: c_int,
    );
    pub fn ibus_prop_list_new() -> Ptr;
    pub fn ibus_prop_list_append(list: Ptr, p: Ptr);
    pub fn ibus_property_new(
        key: *const c_char,
        kind: c_uint,
        label: Ptr,
        icon: *const c_char,
        tip: Ptr,
        sensitive: c_int,
        visible: c_int,
        state: c_uint,
        sub: Ptr,
    ) -> Ptr;
    pub fn ibus_keyval_to_unicode(k: c_uint) -> u32;
}

#[link(name = "glib-2.0")]
extern "C" {
    /// f returns 0 to run only once
    pub fn g_timeout_add(ms: c_uint, f: unsafe extern "C" fn(Ptr) -> c_int, data: Ptr) -> c_uint;
}

#[link(name = "gobject-2.0")]
extern "C" {
    pub fn g_object_new(kind: usize, first: *const c_char, ...) -> Ptr;
    pub fn g_type_class_ref(kind: usize) -> Ptr;
    pub fn g_object_class_find_property(class: Ptr, name: *const c_char) -> Ptr;
    pub fn g_signal_connect_data(
        obj: Ptr,
        signal: *const c_char,
        cb: *const c_void,
        data: Ptr,
        destroy: Ptr,
        flags: c_uint,
    ) -> usize;
}

/// Calls cb every time obj emits signal
pub unsafe fn connect(obj: Ptr, signal: &CStr, cb: *const c_void) {
    g_signal_connect_data(obj, signal.as_ptr(), cb, null_mut(), null_mut(), 0);
}
