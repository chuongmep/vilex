//! Linux: an IBus engine that runs on both X11 and Wayland.
//! In apps where letters can be deleted safely, each letter goes into the app at once and is fixed there. In the others
//! the current word stays in the temporary text area until it is certain. target.rs decides.

mod engine;
mod ffi;
mod register;
mod target;
mod x11;

pub use engine::window_title;

use crate::ui;
use register::{component, register};
use std::ffi::CStr;

const IBUS_NAME: &CStr = c"org.freedesktop.IBus.Vilex";

const HELP: &str = "\
Vilex chạy qua IBus. Cài bằng gói .deb hoặc setup.sh.

  --cai-dat   mở cửa sổ cài đặt, cũng là việc khi không ghi gì thêm
  --ibus   do IBus tự gọi
  --xml    in tệp khai báo cho IBus
  --dang-ky   thêm Vilex vào danh sách bàn phím GNOME, một lần cho mỗi người dùng
  --vim    bật hoặc tắt phần hiểu phím lệnh của Vim và Neovim
  --thu    gõ thử, mỗi dòng nhập là một chuỗi phím";

pub fn run(arg: Option<&str>) {
    match arg {
        Some("--ibus") => engine::serve(),
        Some("--xml") => print!("{}", component()),
        Some("--dang-ky") => register(),
        None => {
            register();
            ui::run();
        }
        _ => println!("{HELP}"),
    }
}

// ---- Window: Linux borrows a browser window, so the browser draws the frame

pub fn window(_: &str) -> bool {
    false
}

pub fn framed() -> bool {
    false
}

pub fn close() {}

pub fn minimize() {}

pub fn resize(_: bool) {}

// ---- Open at login and permissions: IBus handles both, so these two items do not exist

pub fn login() -> Option<bool> {
    None
}

pub fn set_login(_: bool) {}

pub fn allowed() -> Option<bool> {
    None
}

pub fn ask_permission() {}

pub fn needs_override() -> bool {
    false
}

/// The input method notices the file change at the next key
pub fn changed() {}
