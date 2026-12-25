//! Cửa sổ cài đặt: một trang web nhỏ do chính tệp này phát ra ở 127.0.0.1, mở thành cửa sổ riêng.
//! macOS dùng WKWebView, Windows dùng WebView2, cả hai không có thanh tiêu đề của hệ thống.
//! Linux dùng Chrome hoặc trình duyệt mặc định.
//! Chạy thành tiến trình riêng và tự tắt khi đóng cửa sổ, nên lúc gõ bình thường không tốn gì.

mod browser;
mod commands;
mod server;

use crate::{app::Config, os};
use server::Server;
use std::process::{Command, Stdio};

/// Mở cửa sổ từ tiến trình đang gõ.
/// Nếu đã có một cửa sổ thì nó tự đóng, nhường cho cửa sổ mới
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

/// Mở cửa sổ và chạy tới khi người dùng đóng nó
pub fn run() {
    let Some(server) = Server::start() else {
        eprintln!("Không mở được cổng trên máy.");
        return;
    };
    let mut config = Config::load();
    config.claim_window(&server.id);
    // lần nào mở cũng bắt đầu ở cỡ thu nhỏ
    if config.wide {
        config.wide = false;
        config.save();
        os::changed();
    }
    if os::window(&server.new_url()) {
        return;
    }
    // cửa sổ riêng không dùng được, có khi đã tiêu mất khoá mở trang: làm khoá mới rồi mở bằng trình duyệt
    let url = server.new_url();
    if !browser::open_window(&url, size(false)) {
        println!("Mở địa chỉ này trong trình duyệt: {url}");
    }
    server.wait_until_idle();
}

/// Hai cỡ cố định của phần nội dung: thu nhỏ và mở rộng. Không chiều nào quá 500,
/// để vừa màn hình 13 inch. Trang giữ cùng hai số này trong SIZE
pub fn size(wide: bool) -> (u32, u32) {
    if wide {
        (480, 500)
    } else {
        (300, 430)
    }
}
