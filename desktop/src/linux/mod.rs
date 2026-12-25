//! Linux: một engine IBus, chạy trên cả X11 lẫn Wayland.
//! Từ đang gõ nằm trong vùng chữ tạm nên không cần xoá lùi trong ứng dụng.

mod engine;
mod ffi;
mod register;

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

// ---- Cửa sổ: Linux mượn cửa sổ của trình duyệt, nên khung do trình duyệt vẽ

pub fn window(_: &str) -> bool {
    false
}

pub fn framed() -> bool {
    false
}

pub fn close() {}

pub fn minimize() {}

pub fn resize(_: bool) {}

// ---- Mở cùng máy và cấp quyền: IBus tự lo, nên không có hai mục này

pub fn login() -> Option<bool> {
    None
}

pub fn set_login(_: bool) {}

pub fn allowed() -> Option<bool> {
    None
}

pub fn ask_permission() {}

/// Bộ gõ tự thấy tệp đổi ở phím kế tiếp
pub fn changed() {}
