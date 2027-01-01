//! Commands of the settings page. The page sends one line of text and gets the new state back as JSON.

use super::browser::open_link;
use crate::{
    app::{Config, Item, Shortcut},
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
    let mut refused = false;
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
        "go-tat" => {
            let (short, text) = arg.split_once('\t').unwrap_or_default();
            refused = !config.add_shorthand(short, text);
            if !refused {
                save_shorthand(&config);
            }
        }
        "bo-go-tat" => {
            config.shorthand.retain(|(short, _)| short != arg);
            save_shorthand(&config);
        }
        "phim" => match Shortcut::parse(arg) {
            Some(shortcut) => {
                config.shortcut = shortcut;
                save(&config);
            }
            None => refused = true,
        },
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
    status(&config, outdated, refused)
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

fn save_shorthand(config: &Config) {
    config.save_shorthand();
    os::changed();
}

/// The state as JSON. The key names must match readState in ui/settings.js
fn status(config: &Config, outdated: bool, refused: bool) -> String {
    let maybe = |value: Option<bool>| value.map_or("null".into(), |on| on.to_string());
    // newest first
    let list = |pairs: &[(String, String)]| {
        let pair = |(a, b): &(String, String)| format!("[{},{}]", quote(a), quote(b));
        let pairs: Vec<String> = pairs.iter().rev().map(pair).collect();
        format!("[{}]", pairs.join(","))
    };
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
        ("ghide", os::needs_override().to_string()),
        ("cu", outdated.to_string()),
        ("tuchoi", refused.to_string()),
        ("khung", os::framed().to_string()),
        ("cap", quote(update::step())),
        ("tu", list(&config.words)),
        ("tat", list(&config.shorthand)),
        ("phim", quote(&config.shortcut.id())),
        ("tenphim", quote(&config.shortcut.label())),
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
