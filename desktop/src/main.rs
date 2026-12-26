//! Vilex for desktop. A single executable that uses no Rust library besides the core.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
#[cfg_attr(windows, path = "windows/mod.rs")]
#[cfg_attr(target_os = "macos", path = "macos/mod.rs")]
#[cfg_attr(target_os = "linux", path = "linux/mod.rs")]
mod os;
mod ui;
mod update;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--phien-ban") => println!("vilex {}", env!("CARGO_PKG_VERSION")),
        // try typing without the operating system: each input line is a key sequence
        Some("--thu") => {
            for line in std::io::stdin().lines().map_while(Result::ok) {
                println!("{}", app::try_keys(&line));
            }
        }
        // the same as the Vim item in the menu
        Some("--vim") => println!("Vim: {}", if app::toggle_vim() { "bật" } else { "tắt" }),
        Some("--cai-dat") => ui::run(),
        arg => os::run(arg),
    }
}
