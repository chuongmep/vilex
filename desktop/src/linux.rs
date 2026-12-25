//! Linux: một engine IBus, chạy trên cả X11 lẫn Wayland. Từ đang gõ nằm trong vùng chữ tạm nên không cần xoá lùi trong ứng dụng.
use crate::{
    app::{with, App, Item, Key, Mod, Mode, Tap},
    ui,
};
use std::{
    cell::Cell,
    ffi::{c_char, c_int, c_uint, c_void, CStr, CString},
    ptr::null_mut,
};

type Ptr = *mut c_void;
#[link(name = "ibus-1.0")]
extern "C" {
    fn ibus_init();
    fn ibus_main();
    fn ibus_quit();
    fn ibus_bus_new() -> Ptr;
    fn ibus_bus_is_connected(bus: Ptr) -> c_int;
    fn ibus_bus_get_connection(bus: Ptr) -> Ptr;
    fn ibus_bus_request_name(bus: Ptr, name: *const c_char, flags: c_uint) -> c_uint;
    fn ibus_factory_new(conn: Ptr) -> Ptr;
    fn ibus_engine_new(name: *const c_char, path: *const c_char, conn: Ptr) -> Ptr;
    fn ibus_engine_commit_text(e: Ptr, text: Ptr);
    fn ibus_engine_update_preedit_text_with_mode(
        e: Ptr,
        text: Ptr,
        cursor: c_uint,
        visible: c_int,
        mode: c_uint,
    );
    fn ibus_engine_register_properties(e: Ptr, list: Ptr);
    fn ibus_text_new_from_string(s: *const c_char) -> Ptr;
    fn ibus_text_append_attribute(t: Ptr, kind: c_uint, value: c_uint, start: c_uint, end: c_int);
    fn ibus_prop_list_new() -> Ptr;
    fn ibus_prop_list_append(list: Ptr, p: Ptr);
    fn ibus_property_new(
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
    fn ibus_keyval_to_unicode(k: c_uint) -> u32;
}
#[link(name = "gobject-2.0")]
extern "C" {
    fn g_signal_connect_data(
        obj: Ptr,
        signal: *const c_char,
        cb: *const c_void,
        data: Ptr,
        destroy: Ptr,
        flags: c_uint,
    ) -> usize;
}

const NAME: &CStr = c"org.freedesktop.IBus.Vilex";
const COMMIT_ON_LEAVE: c_uint = 1;
const PASSWORD: c_uint = 8;
const PIN: c_uint = 9;
const RELEASE: c_uint = 1 << 30;
/// Ctrl, Alt, Super (hai cách ghi), Hyper, Meta
const SHORTCUT: c_uint = 1 << 2 | 1 << 3 | 1 << 6 | 1 << 26 | 1 << 27 | 1 << 28;
/// Linux mượn cửa sổ của trình duyệt, nên khung do trình duyệt vẽ
pub fn framed() -> bool {
    false
}
pub fn close() {}
pub fn minimize() {}
pub fn resize(_: bool) {}
pub fn window(_: &str) -> bool {
    false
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
    static CONN: Cell<Ptr> = const { Cell::new(null_mut()) };
    static COUNT: Cell<u32> = const { Cell::new(0) };
    static SECRET: Cell<bool> = const { Cell::new(false) };
    /// chữ tạm đang hiện
    static SHOWN: Cell<String> = const { Cell::new(String::new()) };
}

pub fn run(arg: Option<&str>) {
    match arg {
        Some("--ibus") => unsafe { serve() },
        Some("--xml") => print!("{}", component()),
        Some("--dang-ky") => register(),
        None => { register(); ui::run() }
        _ => println!("Vilex chạy qua IBus. Cài bằng gói .deb hoặc setup.sh.\n\n  --cai-dat   mở cửa sổ cài đặt, cũng là việc khi không ghi gì thêm\n  --ibus   do IBus tự gọi\n  --xml    in tệp khai báo cho IBus\n  --dang-ky   thêm Vilex vào danh sách bàn phím GNOME, một lần cho mỗi người dùng\n  --thu    gõ thử, mỗi dòng nhập là một chuỗi phím"),
    }
}

// IBus tự mở bộ gõ cùng máy, nên không có mục này
pub fn login() -> Option<bool> {
    None
}
pub fn set_login(_: bool) {}
/// Bộ gõ tự thấy tệp đổi ở phím kế tiếp
pub fn changed() {}
pub fn allowed() -> Option<bool> {
    None
}
pub fn ask_permission() {}

/// Cài bằng gói .deb thì không có setup.sh chạy dưới tên người dùng. Lần đầu mở Vilex, hoặc lần đăng nhập đầu
/// sau khi cài (tệp tự chạy trong /etc/xdg/autostart), Vilex tự thêm mình vào danh sách bàn phím GNOME.
/// Chỉ làm một lần cho mỗi người dùng: ai đã tự bỏ Vilex khỏi danh sách thì không bị thêm lại
fn register() {
    use std::process::Command;
    let Some(dir) = crate::app::config_dir() else {
        return;
    };
    let mark = dir.join("da-them-bo-go");
    if mark.exists() {
        return;
    }
    let key = ["org.gnome.desktop.input-sources", "sources"];
    let Ok(o) = Command::new("gsettings").arg("get").args(key).output() else {
        return;
    };
    if !o.status.success() {
        return;
    } // không phải GNOME: người dùng tự thêm trong cài đặt bàn phím
    let now = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if !now.contains("'vilex'") {
        let new = if now.ends_with(")]") {
            format!("{}, ('ibus', 'vilex')]", &now[..now.len() - 1])
        } else if now.ends_with("[]") {
            "[('xkb', 'us'), ('ibus', 'vilex')]".to_string()
        } else {
            return;
        };
        // gsettings báo thành công cả khi không lưu được (chưa có D-Bus), nên đọc lại mới tin
        let _ = Command::new("gsettings")
            .arg("set")
            .args(key)
            .arg(&new)
            .status();
        let saved = Command::new("gsettings")
            .arg("get")
            .args(key)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains("'vilex'"));
        if !saved.unwrap_or(false) {
            return;
        }
        // IBus đang chạy chưa biết tệp khai báo mới của gói vừa cài
        let _ = Command::new("ibus").arg("restart").status();
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(mark, "");
}

/// Khai báo để IBus biết bộ gõ này nằm ở đâu
fn component() -> String {
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or("vilex".into());
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;");
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<component>
  <name>{}</name>
  <description>Vilex</description>
  <exec>{exe} --ibus</exec>
  <version>{}</version>
  <author>chuongmep</author>
  <license>MIT</license>
  <homepage>https://github.com/chuongmep/vilex</homepage>
  <textdomain>vilex</textdomain>
  <engines>
    <engine>
      <name>vilex</name>
      <longname>Vilex</longname>
      <description>Gõ Telex, VNI và tiếng Anh cùng lúc</description>
      <language>vi</language>
      <license>MIT</license>
      <author>chuongmep</author>
      <icon></icon>
      <layout>default</layout>
      <symbol>V</symbol>
      <rank>50</rank>
    </engine>
  </engines>
</component>
"#,
        NAME.to_str().unwrap(),
        env!("CARGO_PKG_VERSION")
    )
}

unsafe fn connect(obj: Ptr, signal: &CStr, cb: *const c_void) {
    g_signal_connect_data(obj, signal.as_ptr(), cb, null_mut(), null_mut(), 0);
}

unsafe fn serve() {
    ibus_init();
    let bus = ibus_bus_new();
    if ibus_bus_is_connected(bus) == 0 {
        eprintln!("Không nối được với IBus. Hãy chạy ibus-daemon trước.");
        std::process::exit(1);
    }
    with(|_| ()); // nạp mô hình trước phím đầu tiên
    connect(bus, c"disconnected", on_disconnected as *const c_void);
    let conn = ibus_bus_get_connection(bus);
    CONN.set(conn);
    connect(
        ibus_factory_new(conn),
        c"create-engine",
        on_create as *const c_void,
    );
    ibus_bus_request_name(bus, NAME.as_ptr(), 0);
    ibus_main();
    with(App::save_words);
}
unsafe extern "C" fn on_disconnected(_: Ptr, _: Ptr) {
    ibus_quit();
}
unsafe extern "C" fn on_create(_: Ptr, name: *const c_char, _: Ptr) -> Ptr {
    COUNT.set(COUNT.get() + 1);
    let path = CString::new(format!(
        "/org/freedesktop/IBus/Engine/Vilex/{}",
        COUNT.get()
    ))
    .unwrap();
    let e = ibus_engine_new(name, path.as_ptr(), CONN.get());
    connect(e, c"process-key-event", on_key as *const c_void);
    connect(e, c"focus-in", on_focus_in as *const c_void);
    connect(e, c"enable", on_focus_in as *const c_void);
    connect(e, c"focus-out", on_leave as *const c_void);
    connect(e, c"disable", on_leave as *const c_void);
    connect(e, c"reset", on_leave as *const c_void);
    connect(e, c"set-content-type", on_content as *const c_void);
    connect(e, c"property-activate", on_property as *const c_void);
    e
}

unsafe fn text(s: &str) -> Ptr {
    ibus_text_new_from_string(CString::new(s).unwrap_or_default().as_ptr())
}
unsafe fn commit(e: Ptr, s: &str) {
    if !s.is_empty() {
        ibus_engine_commit_text(e, text(s));
    }
}
unsafe fn show(e: Ptr, s: String) {
    let old = SHOWN.replace(s.clone());
    if s.is_empty() && old.is_empty() {
        return;
    }
    let (t, n) = (text(&s), s.chars().count() as u32);
    ibus_text_append_attribute(t, 1, 1, 0, n as i32); // gạch chân một nét
    ibus_engine_update_preedit_text_with_mode(e, t, n, !s.is_empty() as c_int, COMMIT_ON_LEAVE);
}
/// Giao hết chữ tạm cho ứng dụng rồi quên
unsafe fn flush(e: Ptr) {
    let s = SHOWN.take();
    SHOWN.set(s.clone());
    show(e, String::new());
    commit(e, &s);
    with(|a| a.typer.forget());
}
unsafe fn properties(e: Ptr) {
    let (list, english) = (ibus_prop_list_new(), with(|a| a.english()));
    for i in ITEMS {
        let key = CString::new((i as usize).to_string()).unwrap();
        let kind = (i != Item::Settings) as c_uint; // 0: nút bấm, 1: bật tắt
        ibus_prop_list_append(
            list,
            ibus_property_new(
                key.as_ptr(),
                kind,
                text(i.label(english)),
                c"".as_ptr(),
                text(""),
                1,
                1,
                with(|a| a.checked(i)) as c_uint,
                null_mut(),
            ),
        );
    }
    ibus_engine_register_properties(e, list);
}

unsafe extern "C" fn on_focus_in(e: Ptr, _: Ptr) {
    SHOWN.take();
    with(|a| {
        a.typer.forget();
        a.sync();
    });
    properties(e);
}
/// Ứng dụng tự nhận nốt chữ tạm (COMMIT_ON_LEAVE), ở đây chỉ cần quên
unsafe extern "C" fn on_leave(_: Ptr, _: Ptr) {
    SHOWN.take();
    with(|a| {
        a.typer.forget();
        a.save_words();
    });
}
unsafe extern "C" fn on_content(_: Ptr, purpose: c_uint, _: c_uint, _: Ptr) {
    SECRET.set(matches!(purpose, PASSWORD | PIN));
}
unsafe extern "C" fn on_property(e: Ptr, name: *const c_char, _: c_uint, _: Ptr) {
    let Some(i) = CStr::from_ptr(name)
        .to_str()
        .ok()
        .and_then(|s| s.parse().ok())
        .and_then(Item::from_id)
    else {
        return;
    };
    if i == Item::Settings {
        return ui::open();
    }
    flush(e);
    with(|a| a.toggle(i));
    properties(e);
}

unsafe extern "C" fn on_key(e: Ptr, keyval: c_uint, _code: c_uint, state: c_uint, _: Ptr) -> c_int {
    key(e, keyval, state) as c_int
}
/// true: đã nhận phím, ứng dụng không thấy phím đó nữa
unsafe fn key(e: Ptr, keyval: c_uint, state: c_uint) -> bool {
    let down = state & RELEASE == 0;
    if down && with(App::sync) {
        flush(e);
        properties(e);
    } // cửa sổ cài đặt vừa đổi gì đó
    let m = match keyval {
        0xffe1 | 0xffe2 => Some(Mod::Shift),
        0xffe3 | 0xffe4 => Some(Mod::Ctrl),
        _ => None,
    };
    if let Some(m) = m {
        match with(|a| a.mod_key(m, down)) {
            Some(Tap::Switch) if !SECRET.get() => {
                if with(App::switch).is_some() {
                    refresh(e);
                }
            }
            Some(Tap::Toggle) => {
                flush(e);
                with(|a| a.toggle(Item::On));
                properties(e);
            }
            _ => {}
        }
        return false;
    }
    if !down {
        return false;
    }
    if (0xffe5..=0xffee).contains(&keyval) || keyval == 0xfe03 {
        with(App::not_a_tap);
        return false;
    } // CapsLock, Alt, Super, AltGr
    if SECRET.get() || with(|a| a.mode()) != Mode::Viet {
        with(App::not_a_tap);
        return false;
    }
    let writing = {
        let s = SHOWN.take();
        let w = !s.is_empty();
        SHOWN.set(s);
        w
    };
    let k = if state & SHORTCUT != 0 {
        Key::Other
    } else {
        match keyval {
            0xff08 => Key::Backspace,
            0xff0d | 0xff8d | 0xff09 => Key::Close,
            k => char::from_u32(ibus_keyval_to_unicode(k))
                .filter(|c| !c.is_control())
                .map_or(Key::Other, Key::Char),
        }
    };
    match k {
        Key::Other => {
            with(|a| a.press(Key::Other));
            flush(e);
            false
        }
        Key::Close => {
            let mut s: Vec<char> = SHOWN.take().chars().collect();
            let shown = s.iter().collect();
            if let Some(r) = with(|a| a.press(Key::Close)) {
                s.truncate(s.len().saturating_sub(r.delete));
                s.extend(r.insert.chars());
            }
            SHOWN.set(shown);
            show(e, String::new());
            commit(e, &s.iter().collect::<String>());
            false
        }
        Key::Backspace => {
            with(|a| a.press(Key::Backspace));
            if writing {
                refresh(e);
            }
            writing
        }
        Key::Char(c) => {
            with(|a| a.press(Key::Char(c)));
            // dấu cách hay dấu câu khi không có chữ tạm: để phím đi thẳng tới ứng dụng
            if !writing && !vilex_core::typer::is_word(c) {
                with(|a| a.typer.split());
                return false;
            }
            refresh(e);
            true
        }
    }
}
unsafe fn refresh(e: Ptr) {
    let (ready, rest) = with(|a| a.typer.split());
    commit(e, &ready);
    show(e, rest);
}
