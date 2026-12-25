//! Lệnh của trang cài đặt. Trang gửi một dòng chữ, nhận lại trạng thái mới dạng JSON.

use super::browser::open_link;
use crate::{
    app::{Config, Item},
    os, update,
};
use std::sync::Mutex;

/// Làm một lệnh của trang rồi trả về trạng thái mới. Lệnh lạ thì chỉ trả trạng thái.
/// window: dấu của cửa sổ đang gọi
pub fn run(command: &str, window: &str) -> String {
    // hai lệnh không được cùng đọc rồi cùng ghi tệp cài đặt
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock();

    let mut config = Config::load();
    let (name, arg) = command.split_once(' ').unwrap_or((command, ""));
    match name {
        "doi" => {
            if let Some(item) = arg.parse().ok().and_then(Item::from_id) {
                choose(&mut config, item);
            }
        }
        "rong" => {
            config.wide = arg == "1";
            save(&config);
            os::resize(config.wide);
        }
        "tieng" => {
            config.english = arg == "en";
            save(&config);
        }
        "quen" => {
            config.words.retain(|(raw, _)| raw != arg);
            save_words(&config);
        }
        "quen-het" => {
            config.words.clear();
            save_words(&config);
        }
        "mo" => {
            match arg {
                "github" => open_link("https://github.com/chuongmep"),
                "email" => open_link("mailto:chuongpqvn@gmail.com"),
                _ => false,
            };
        }
        "cap-nhat" => update::start(),
        "quyen" => os::ask_permission(),
        "thoat" => os::close(),
        "xuong" => os::minimize(),
        _ => {}
    }

    // đã có cửa sổ mới hơn thì cửa sổ này tự đóng
    let outdated = !config.owns_window(window);
    if outdated {
        os::close();
    }
    status(&config, outdated)
}

fn choose(config: &mut Config, item: Item) {
    match item {
        Item::Login => {
            if let Some(on) = os::login() {
                os::set_login(!on);
            }
        }
        // chỉ có trong trình đơn, không phải cài đặt
        Item::Quit | Item::Settings => {}
        _ => {
            config.toggle(item);
            save(config);
        }
    }
}

fn save(config: &Config) {
    config.save();
    os::changed();
}

fn save_words(config: &Config) {
    config.save_words();
    os::changed();
}

/// Trạng thái dạng JSON. Tên các khoá phải khớp với readState ở ui/settings.js
fn status(config: &Config, outdated: bool) -> String {
    let maybe = |value: Option<bool>| value.map_or("null".into(), |on| on.to_string());
    let words: Vec<String> = config
        .words
        .iter()
        .rev()
        .map(|(raw, text)| format!("[{},{}]", quote(raw), quote(text)))
        .collect();
    let fields = [
        ("he", quote(std::env::consts::OS)),
        ("ban", quote(env!("CARGO_PKG_VERSION"))),
        ("bat", config.on.to_string()),
        ("kieu", quote(config.method_name())),
        ("them", config.guess.to_string()),
        ("moi", config.new_style.to_string()),
        ("ctrl", config.ctrl_switch.to_string()),
        ("cung", maybe(os::login())),
        ("nghi", config.paused.to_string()),
        ("rong", config.wide.to_string()),
        ("en", config.english.to_string()),
        ("quyen", maybe(os::allowed())),
        ("cu", outdated.to_string()),
        ("khung", os::framed().to_string()),
        ("cap", quote(update::step())),
        ("tu", format!("[{}]", words.join(","))),
    ];
    let fields = fields.map(|(key, value)| format!("\"{key}\":{value}"));
    format!("{{{}}}", fields.join(","))
}

/// Chuỗi JSON
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_special_characters() {
        assert_eq!(quote("a\"\\\n<"), "\"a\\\"\\\\\\u000a<\"");
    }
}
