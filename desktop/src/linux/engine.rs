//! Bộ gõ chạy trong IBus: nhận phím, hiện chữ tạm, giao chữ cho ứng dụng.

use super::{ffi::*, IBUS_NAME};
use crate::{
    app::{with, App, Item, Key, Mod, Mode, Tap},
    ui,
};
use std::{
    cell::{Cell, RefCell},
    ffi::{c_char, c_int, c_uint, c_void, CStr, CString},
    ptr::null_mut,
};
use vilex_core::typer::is_word;

/// Ô nhập mật khẩu và mã PIN, theo IBusInputPurpose
const PASSWORD: c_uint = 8;
const PIN: c_uint = 9;
/// IBUS_ENGINE_PREEDIT_COMMIT: rời ô thì ứng dụng tự nhận nốt chữ tạm
const COMMIT_ON_LEAVE: c_uint = 1;
/// IBUS_ATTR_TYPE_UNDERLINE và IBUS_ATTR_UNDERLINE_SINGLE
const UNDERLINE: c_uint = 1;
const SINGLE_LINE: c_uint = 1;
/// PROP_TYPE_NORMAL là nút bấm, PROP_TYPE_TOGGLE là nút bật tắt
const BUTTON: c_uint = 0;
const TOGGLE: c_uint = 1;

/// Phím vừa nhả ra
const RELEASE: c_uint = 1 << 30;
/// Năm nút chuột đang giữ
const MOUSE: c_uint = 0x1f << 8;
/// Ctrl, Alt, Super (hai cách ghi), Hyper, Meta
const SHORTCUT: c_uint = 1 << 2 | 1 << 3 | 1 << 6 | 1 << 26 | 1 << 27 | 1 << 28;
/// Như SHORTCUT nhưng bỏ Ctrl và thêm AltGr: đang giữ thì Shift, Ctrl không phải là chạm
const NOT_A_TAP: c_uint = SHORTCUT & !(1 << 2) | 1 << 7;

/// Mã phím của X11
mod keys {
    use super::c_uint;

    pub const BACKSPACE: c_uint = 0xff08;
    pub const TAB: c_uint = 0xff09;
    pub const ENTER: c_uint = 0xff0d;
    pub const KEYPAD_ENTER: c_uint = 0xff8d;
    pub const SHIFT_LEFT: c_uint = 0xffe1;
    pub const SHIFT_RIGHT: c_uint = 0xffe2;
    pub const CTRL_LEFT: c_uint = 0xffe3;
    pub const CTRL_RIGHT: c_uint = 0xffe4;
    /// từ CapsLock, qua Alt, Super, tới Hyper
    pub const CAPS_LOCK: c_uint = 0xffe5;
    pub const HYPER_RIGHT: c_uint = 0xffee;
    pub const ALT_GR: c_uint = 0xfe03;
}

const ITEMS: [Item; 9] = [
    Item::Settings,
    Item::Mix,
    Item::Telex,
    Item::Vni,
    Item::English,
    Item::Pause,
    Item::Guess,
    Item::NewStyle,
    Item::CtrlSwitch,
];

thread_local! {
    static CONNECTION: Cell<Ptr> = const { Cell::new(null_mut()) };
    /// số engine đã tạo, để mỗi engine có một đường dẫn riêng
    static COUNT: Cell<u32> = const { Cell::new(0) };
    /// con trỏ đang ở ô mật khẩu
    static SECRET: Cell<bool> = const { Cell::new(false) };
    /// chữ tạm đang hiện
    static SHOWN: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Nối với IBus và chạy tới khi IBus tắt
pub fn serve() {
    unsafe {
        ibus_init();
        let bus = ibus_bus_new();
        if ibus_bus_is_connected(bus) == 0 {
            eprintln!("Không nối được với IBus. Hãy chạy ibus-daemon trước.");
            std::process::exit(1);
        }
        with(|_| ()); // nạp mô hình trước phím đầu tiên
        connect(bus, c"disconnected", on_disconnected as *const c_void);
        let connection = ibus_bus_get_connection(bus);
        CONNECTION.set(connection);
        let factory = ibus_factory_new(connection);
        connect(factory, c"create-engine", on_create as *const c_void);
        ibus_bus_request_name(bus, IBUS_NAME.as_ptr(), 0);
        ibus_main();
    }
    with(App::save_words);
}

unsafe extern "C" fn on_disconnected(_: Ptr, _: Ptr) {
    ibus_quit();
}

unsafe extern "C" fn on_create(_: Ptr, name: *const c_char, _: Ptr) -> Ptr {
    let id = COUNT.get() + 1;
    COUNT.set(id);
    let path = CString::new(format!("/org/freedesktop/IBus/Engine/Vilex/{id}")).unwrap();
    let engine = ibus_engine_new(name, path.as_ptr(), CONNECTION.get());
    for (signal, callback) in [
        (c"process-key-event", on_key as *const c_void),
        (c"focus-in", on_focus_in as *const c_void),
        (c"enable", on_focus_in as *const c_void),
        (c"focus-out", on_leave as *const c_void),
        (c"disable", on_leave as *const c_void),
        (c"reset", on_leave as *const c_void),
        (c"set-content-type", on_content_type as *const c_void),
        (c"property-activate", on_property as *const c_void),
    ] {
        connect(engine, signal, callback);
    }
    engine
}

unsafe extern "C" fn on_focus_in(engine: Ptr, _: Ptr) {
    SHOWN.take();
    with(|a| {
        a.typer.forget();
        a.sync();
    });
    show_menu(engine);
}

/// Ứng dụng tự nhận nốt chữ tạm (COMMIT_ON_LEAVE), ở đây chỉ cần quên.
/// IBus không báo chuột, nhưng bấm chuột vào ô nhập hay sang chỗ khác thì có tín hiệu này
unsafe extern "C" fn on_leave(_: Ptr, _: Ptr) {
    SHOWN.take();
    with(|a| {
        a.not_a_tap();
        a.typer.forget();
        a.save_words();
    });
}

unsafe extern "C" fn on_content_type(_: Ptr, purpose: c_uint, _: c_uint, _: Ptr) {
    SECRET.set(matches!(purpose, PASSWORD | PIN));
}

/// Người dùng bấm một mục trong trình đơn của IBus
unsafe extern "C" fn on_property(engine: Ptr, name: *const c_char, _: c_uint, _: Ptr) {
    let id = CStr::from_ptr(name)
        .to_str()
        .ok()
        .and_then(|s| s.parse().ok());
    match id.and_then(Item::from_id) {
        None => {}
        Some(Item::Settings) => ui::open(),
        Some(item) => toggle(engine, item),
    }
}

unsafe extern "C" fn on_key(
    engine: Ptr,
    keyval: c_uint,
    _code: c_uint,
    state: c_uint,
    _: Ptr,
) -> c_int {
    handle_key(engine, keyval, state) as c_int
}

// ---- bàn phím

/// true: đã nhận phím, ứng dụng không thấy phím đó nữa
unsafe fn handle_key(engine: Ptr, keyval: c_uint, state: c_uint) -> bool {
    let down = state & RELEASE == 0;
    // cửa sổ cài đặt vừa đổi gì đó
    if down && with(App::sync) {
        flush(engine);
        show_menu(engine);
    }
    if state & MOUSE != 0 {
        with(App::not_a_tap);
    }
    match keyval {
        keys::SHIFT_LEFT | keys::SHIFT_RIGHT => {
            handle_modifier(engine, Mod::Shift, down, state);
            return false;
        }
        keys::CTRL_LEFT | keys::CTRL_RIGHT => {
            handle_modifier(engine, Mod::Ctrl, down, state);
            return false;
        }
        _ if !down => return false,
        _ => {}
    }
    let other_modifier =
        (keys::CAPS_LOCK..=keys::HYPER_RIGHT).contains(&keyval) || keyval == keys::ALT_GR;
    if other_modifier || SECRET.get() || with(|a| a.mode()) != Mode::Viet {
        with(App::not_a_tap);
        return false;
    }
    match meaning(keyval, state) {
        Key::Other => {
            with(|a| a.press(Key::Other));
            flush(engine);
            false
        }
        Key::Close => {
            close_word(engine);
            false
        }
        Key::Backspace => {
            let writing = is_writing();
            with(|a| a.press(Key::Backspace));
            if writing {
                refresh(engine);
            }
            writing
        }
        Key::Char(c) => {
            let writing = is_writing();
            with(|a| a.press(Key::Char(c)));
            // dấu cách hay dấu câu khi không có chữ tạm: để phím đi thẳng tới ứng dụng
            if !writing && !is_word(c) {
                with(|a| a.typer.split());
                return false;
            }
            refresh(engine);
            true
        }
    }
}

unsafe fn handle_modifier(engine: Ptr, modifier: Mod, down: bool, state: c_uint) {
    if state & NOT_A_TAP != 0 {
        with(|a| a.mod_key_in_shortcut(modifier, down));
        return;
    }
    match with(|a| a.mod_key(modifier, down)) {
        Some(Tap::Switch) if !SECRET.get() => {
            if with(App::switch).is_some() {
                refresh(engine);
            }
        }
        Some(Tap::Toggle) => toggle(engine, Item::On),
        _ => {}
    }
}

unsafe fn meaning(keyval: c_uint, state: c_uint) -> Key {
    if state & SHORTCUT != 0 {
        return Key::Other;
    }
    match keyval {
        keys::BACKSPACE => Key::Backspace,
        keys::ENTER | keys::KEYPAD_ENTER | keys::TAB => Key::Close,
        _ => char::from_u32(ibus_keyval_to_unicode(keyval))
            .filter(|c| !c.is_control())
            .map_or(Key::Other, Key::Char),
    }
}

/// Enter, Tab: chốt từ đang gõ rồi để phím đi tiếp tới ứng dụng
unsafe fn close_word(engine: Ptr) {
    let mut word: Vec<char> = SHOWN.with_borrow(|s| s.chars().collect());
    if let Some(edit) = with(|a| a.press(Key::Close)) {
        edit.apply(&mut word);
    }
    show(engine, String::new());
    commit(engine, &word.iter().collect::<String>());
}

unsafe fn toggle(engine: Ptr, item: Item) {
    flush(engine);
    with(|a| a.toggle(item));
    show_menu(engine);
}

// ---- chữ trên màn hình

/// Từ đang gõ còn nằm trong vùng chữ tạm
fn is_writing() -> bool {
    SHOWN.with_borrow(|s| !s.is_empty())
}

/// Giao phần đã chắc cho ứng dụng, phần còn lại để ở vùng chữ tạm
unsafe fn refresh(engine: Ptr) {
    let (ready, rest) = with(|a| a.typer.split());
    commit(engine, &ready);
    show(engine, rest);
}

/// Giao hết chữ tạm cho ứng dụng rồi quên
unsafe fn flush(engine: Ptr) {
    let word = SHOWN.with_borrow(String::clone);
    show(engine, String::new());
    commit(engine, &word);
    with(|a| a.typer.forget());
}

unsafe fn show(engine: Ptr, word: String) {
    let old = SHOWN.replace(word.clone());
    if word.is_empty() && old.is_empty() {
        return;
    }
    let (label, len) = (text(&word), word.chars().count() as u32);
    ibus_text_append_attribute(label, UNDERLINE, SINGLE_LINE, 0, len as c_int);
    let visible = !word.is_empty() as c_int;
    ibus_engine_update_preedit_text_with_mode(engine, label, len, visible, COMMIT_ON_LEAVE);
}

unsafe fn commit(engine: Ptr, word: &str) {
    if !word.is_empty() {
        ibus_engine_commit_text(engine, text(word));
    }
}

unsafe fn text(s: &str) -> Ptr {
    ibus_text_new_from_string(CString::new(s).unwrap_or_default().as_ptr())
}

/// Trình đơn của Vilex trong biểu tượng bàn phím của máy
unsafe fn show_menu(engine: Ptr) {
    let list = ibus_prop_list_new();
    let english = with(|a| a.english());
    for item in ITEMS {
        let key = CString::new((item as usize).to_string()).unwrap();
        let kind = if item == Item::Settings {
            BUTTON
        } else {
            TOGGLE
        };
        let (sensitive, visible) = (1, 1);
        ibus_prop_list_append(
            list,
            ibus_property_new(
                key.as_ptr(),
                kind,
                text(item.label(english)),
                c"".as_ptr(),
                text(""),
                sensitive,
                visible,
                with(|a| a.checked(item)) as c_uint,
                null_mut(),
            ),
        );
    }
    ibus_engine_register_properties(engine, list);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nhấn các phím này, kèm phím đang giữ, rồi nhả phím cuối. Shift và Ctrl không chạm tới engine
    fn tap(presses: &[(c_uint, c_uint)], last: Mod) -> Option<Tap> {
        for &(keyval, state) in presses {
            assert!(!unsafe { handle_key(null_mut(), keyval, state) });
        }
        let tap = with(|a| a.mod_key(last, false));
        with(|a| (a.mod_key(Mod::Shift, false), a.mod_key(Mod::Ctrl, false)));
        tap
    }

    #[test]
    fn no_tap_while_alt_or_super_is_held() {
        const CTRL: c_uint = 1 << 2;
        const ALT: c_uint = 1 << 3;
        const SUPER: c_uint = 1 << 6;
        const ALT_GR: c_uint = 1 << 7;
        const NUM_LOCK: c_uint = 1 << 4;
        const ALT_LEFT: c_uint = 0xffe9;
        let (shift, ctrl) = (keys::SHIFT_LEFT, keys::CTRL_LEFT);

        assert_eq!(tap(&[(shift, NUM_LOCK)], Mod::Shift), Some(Tap::Switch));
        assert_eq!(
            tap(&[(ctrl, 0), (shift, CTRL)], Mod::Shift),
            Some(Tap::Toggle)
        );
        for held in [ALT, SUPER, ALT_GR] {
            assert_eq!(tap(&[(shift, held)], Mod::Shift), None);
            assert_eq!(tap(&[(ctrl, held), (shift, held | CTRL)], Mod::Ctrl), None);
        }
        // Alt nhấn sau Shift
        assert_eq!(tap(&[(shift, 0), (ALT_LEFT, 1)], Mod::Shift), None);
    }

    /// Giữ Ctrl+Shift, chuột làm gì đó, rồi nhả Shift
    fn ctrl_shift(mouse: impl FnOnce()) -> Option<Tap> {
        unsafe {
            handle_key(null_mut(), keys::CTRL_LEFT, 0);
            handle_key(null_mut(), keys::SHIFT_LEFT, 1 << 2);
        }
        mouse();
        let tap = with(|a| a.mod_key(Mod::Shift, false));
        with(|a| a.mod_key(Mod::Ctrl, false));
        tap
    }

    #[test]
    fn mouse_click_is_not_a_toggle() {
        const LEFT_BUTTON: c_uint = 1 << 8;
        const ALT_LEFT: c_uint = 0xffe9;
        assert_eq!(ctrl_shift(|| ()), Some(Tap::Toggle));
        // bấm vào ô nhập thì ứng dụng gửi reset
        let click = || unsafe { on_leave(null_mut(), null_mut()) };
        assert_eq!(ctrl_shift(click), None);
        // nút chuột còn giữ lúc một phím vừa nhả
        let drag = || unsafe {
            handle_key(null_mut(), ALT_LEFT, RELEASE | LEFT_BUTTON);
        };
        assert_eq!(ctrl_shift(drag), None);
    }
}
