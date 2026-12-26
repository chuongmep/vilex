//! macOS: an event tap to receive keys and fix text, an icon in the menu bar. Needs the Accessibility permission.

mod ffi;
mod keyboard;
mod menu;
mod window;

pub use window::{close, framed, minimize, resize, window};

use crate::{
    app::{config_dir, with},
    ui,
};
use ffi::*;
use std::{
    fs,
    hash::Hasher,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Check every this many seconds whether the Accessibility permission was granted
const PERMISSION_CHECK_EVERY: f64 = 2.0;

/// --an: open at login, without showing the window
pub fn run(arg: Option<&str>) {
    unsafe { start(arg != Some("--an")) }
}

unsafe fn start(show: bool) {
    const ACCESSORY: isize = 1; // only in the menu bar, not in the Dock
    let pool = objc_autoreleasePoolPush();
    let bundle = msg!(class(c"NSBundle"), c"mainBundle");
    let bundle_id = msg!(bundle, c"bundleIdentifier");
    if !bundle_id.is_null() {
        stop_other_copies(bundle_id);
    }
    with(|_| ()); // load the model before the first key
    msg!(application(), c"setActivationPolicy:", ACCESSORY => isize);
    menu::build();
    menu::watch_front_app();
    menu::refresh();
    let is_new = config_dir()
        .zip(std::env::current_exe().ok())
        .is_some_and(|(dir, exe)| new_build(&dir, &exe));
    if !keyboard::listen() {
        // the Accessibility permission belongs to the exact build it was granted to. For a new build the old switch still looks on
        // but does nothing, so remove it to make macOS ask again
        if is_new && !bundle_id.is_null() {
            reset_permission(&text(bundle_id));
        }
        // ask for the permission once, then wait until it is granted. No need to reopen the app
        request_permission();
        add_timer(PERMISSION_CHECK_EVERY, PERMISSION_CHECK_EVERY, on_timer);
    }
    if show {
        ui::open();
    }
    objc_autoreleasePoolPop(pool);
    msg!(application(), c"run");
}

/// Only one copy may type: stop other copies of Vilex, including old ones in another folder
unsafe fn stop_other_copies(bundle_id: Ptr) {
    let copies = msg!(
        class(c"NSRunningApplication"),
        c"runningApplicationsWithBundleIdentifier:",
        bundle_id => Ptr,
    );
    for i in 0..msg!(copies, c"count") as usize {
        let copy = msg!(copies, c"objectAtIndex:", i => usize);
        if msg!(copy, c"processIdentifier") as usize as u32 != std::process::id() {
            msg!(copy, c"forceTerminate");
        }
    }
}

/// The executable differs from the last launch, whether from the Update button, the .dmg or a local build.
/// Remembers this file for next time
fn new_build(dir: &Path, exe: &Path) -> bool {
    let Ok(bytes) = fs::read(exe) else {
        return false;
    };
    let mut hasher = std::hash::DefaultHasher::new();
    hasher.write(&bytes);
    let now = format!("{:016x}", hasher.finish());
    let file = dir.join("ban-da-mo.txt");
    if fs::read_to_string(&file).is_ok_and(|old| old == now) {
        return false;
    }
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(file, now);
    true
}

/// The input method notices the file change at the next key or mouse click
pub fn changed() {}

// ---- Accessibility permission

fn reset_permission(bundle_id: &str) {
    let _ = Command::new("/usr/bin/tccutil")
        .args(["reset", "Accessibility", bundle_id])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Shows the macOS permission dialog
unsafe fn request_permission() {
    let yes = msg!(class(c"NSNumber"), c"numberWithBool:", 1 => i8);
    let options = msg!(
        class(c"NSDictionary"),
        c"dictionaryWithObject:forKey:",
        yes => Ptr,
        kAXTrustedCheckOptionPrompt => Ptr,
    );
    AXIsProcessTrustedWithOptions(options);
}

unsafe extern "C" fn on_timer(timer: Ptr, _: Ptr) {
    if keyboard::listen() {
        CFRunLoopTimerInvalidate(timer);
        CFRelease(timer);
        menu::refresh();
    }
}

pub fn allowed() -> Option<bool> {
    Some(keyboard::is_trusted())
}

/// Opens the right permission page in System Settings
pub fn ask_permission() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .status();
}

// ---- open at login

fn login_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/LaunchAgents/vilex.plist"))
}

pub fn login() -> Option<bool> {
    login_file().map(|file| file.exists())
}

pub fn set_login(on: bool) {
    let (Some(file), Ok(exe)) = (login_file(), std::env::current_exe()) else {
        return;
    };
    if !on {
        let _ = fs::remove_file(file);
        return;
    }
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(file, launch_agent(&exe));
}

/// The file that tells macOS to open Vilex at login
fn launch_agent(exe: &Path) -> String {
    let exe = exe.display().to_string();
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>vilex</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>--an</string></array>
<key>RunAtLoad</key><true/>
</dict></plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_a_new_build() {
        let d = std::env::temp_dir().join(format!("vilex-ban-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (exe, conf) = (d.join("vilex"), d.join("cai-dat"));
        assert!(
            !new_build(&conf, &exe),
            "không đọc được tệp chạy thì không xoá quyền"
        );
        std::fs::write(&exe, "một").unwrap();
        assert!(new_build(&conf, &exe));
        assert!(!new_build(&conf, &exe), "mở lại đúng bản đó thì giữ quyền");
        std::fs::write(&exe, "hai").unwrap();
        assert!(new_build(&conf, &exe));
        assert!(!new_build(&conf, &exe));
        let _ = std::fs::remove_dir_all(&d);
    }
}
