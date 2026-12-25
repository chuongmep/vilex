//! Vilex cho máy tính. Một tệp chạy duy nhất, không dùng thư viện Rust nào ngoài lõi.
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
        // gõ thử không cần hệ điều hành: mỗi dòng nhập là một chuỗi phím
        Some("--thu") => {
            for line in std::io::stdin().lines().map_while(Result::ok) {
                println!("{}", app::try_keys(&line));
            }
        }
        Some("--cai-dat") => ui::run(),
        arg => os::run(arg),
    }
}
