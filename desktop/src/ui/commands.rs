//! Commands of the settings page. The page sends one line of text and gets the new state back as JSON.

use super::browser::open_link;
use crate::{
    app::{Config, Item},
    os, update,
};
use std::sync::Mutex;

/// Runs one command of the page and returns the new state. An unknown command only returns the state.
/// window: the mark of the calling window
pub fn run(command: &str, window: &str) -> String {
    // two commands must not both read and then both write the settings file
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

    // if there is a newer window, this one closes itself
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
        // only in the menu, not a setting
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

/// The state as JSON. The key names must match readState in ui/settings.js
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

/// A JSON string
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
