//! Gắn biểu tượng vào vilex.exe bằng windres. Máy không có windres thì vẫn build được, chỉ thiếu biểu tượng.
use std::{env::var, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=ui/vilex.ico");
    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") { return; }
    let out = format!("{}/icon.o", var("OUT_DIR").unwrap());
    if ["x86_64-w64-mingw32-windres", "windres"].iter().any(|w| Command::new(w).args(["ui/vilex.rc", "-O", "coff", "-o", &out]).status().is_ok_and(|s| s.success())) { println!("cargo:rustc-link-arg-bins={out}"); }
}
