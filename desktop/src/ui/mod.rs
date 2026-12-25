//! The settings window: a small web page served by this executable at 127.0.0.1, opened as its own window.
//! macOS uses WKWebView, Windows uses WebView2, both without a system title bar.
//! Linux uses Chrome or the default browser.
//! Runs as its own process and stops when the window closes, so normal typing costs nothing.

mod browser;
mod commands;
mod server;

use crate::{app::Config, os};
use server::Server;
use std::process::{Command, Stdio};

/// Opens the window from the typing process.
/// If there is already a window, it closes itself to make room for the new one
#[allow(dead_code)]
pub fn open() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if let Ok(mut child) = Command::new(exe)
        .arg("--cai-dat")
        .stdin(Stdio::null())
        .spawn()
    {
        std::thread::spawn(move || child.wait());
    }
}

/// Opens the window and runs until the user closes it
pub fn run() {
    let Some(server) = Server::start() else {
        eprintln!("Không mở được cổng trên máy.");
        return;
    };
    let mut config = Config::load();
    config.claim_window(&server.id);
    // always starts at the collapsed size
    if config.wide {
        config.wide = false;
        config.save();
        os::changed();
    }
    if os::window(&server.new_url()) {
        return;
    }
    // the own window does not work and may have used up the page key: make a new key, then open a browser
    let url = server.new_url();
    if !browser::open_window(&url, size(false)) {
        println!("Mở địa chỉ này trong trình duyệt: {url}");
    }
    server.wait_until_idle();
}

/// Two fixed content sizes: collapsed and expanded. Neither side is over 500,
/// to fit a 13 inch screen. The page keeps the same two sizes in SIZE
pub fn size(wide: bool) -> (u32, u32) {
    if wide {
        (480, 500)
    } else {
        (300, 430)
    }
}
