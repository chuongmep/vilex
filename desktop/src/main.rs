//! Vilex cho máy tính. Một tệp chạy duy nhất, không dùng thư viện Rust nào ngoài lõi.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod app;
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
mod os;
mod ui;
mod update;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--phien-ban") => println!("vilex {}", env!("CARGO_PKG_VERSION")),
        // gõ thử không cần hệ điều hành: mỗi dòng nhập là một chuỗi phím
        Some("--thu") => {
            for l in std::io::stdin().lines().map_while(Result::ok) {
                println!("{}", app::try_keys(&l));
            }
        }
        Some("--cai-dat") => ui::run(),
        arg => os::run(arg),
    }
}
