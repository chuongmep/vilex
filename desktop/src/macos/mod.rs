//! macOS: an event tap to receive keys and fix text, an icon in the menu bar. Needs the Accessibility permission.

mod ffi;
mod focus;
mod keyboard;
mod menu;
mod spotlight;
mod warnings;
mod window;

pub use focus::window_title;
pub use window::{close, framed, minimize, resize, window};

use crate::{
    app::{config_dir, with},
    ui,
};
use ffi::*;
use std::{
    ffi::c_void,
    fs,
    hash::Hasher,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr::null_mut,
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

/// Check every this many seconds whether the Accessibility permission was granted or taken away,
/// and whether the icon still shows the right state
const PERMISSION_CHECK_EVERY: f64 = 1.0;
/// Wait at most this long for another copy to stop
const STOP_WAIT: Duration = Duration::from_secs(3);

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
    repair_login();
    with(|_| ()); // load the model before the first key
    msg!(application(), c"setActivationPolicy:", ACCESSORY => isize);
    menu::build();
    let is_new = config_dir()
        .zip(std::env::current_exe().ok())
        .is_some_and(|(dir, exe)| new_build(&dir, &exe));
    let waiting = !keyboard::listen();
    if waiting {
        // the Accessibility permission belongs to the exact build it was granted to. For a new build the old switch still looks on
        // but does nothing, so remove it to make macOS ask again
        if is_new && !bundle_id.is_null() {
            reset_permission(&text(bundle_id));
        }
        // ask for the permission once, then wait until it is granted. No need to reopen the app
        request_permission();
    }
    menu::watch_front_app(); // also draws the menu
    warnings::watch();
    watch_permission();
    // since macOS 27.3 there is no dialog, so the steps in the window are the only sign that Vilex waits
    if show || (waiting && needs_override()) {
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
    let mut stopping = Vec::new();
    for i in 0..msg!(copies, c"count") as usize {
        let copy = msg!(copies, c"objectAtIndex:", i => usize);
        let pid = msg!(copy, c"processIdentifier") as usize as i32;
        if pid > 0 && pid as u32 != std::process::id() {
            msg!(copy, c"forceTerminate");
            stopping.push(pid);
        }
    }
    // forceTerminate returns at once. The permission must not be reset while an old copy still holds its event tap
    let start = Instant::now();
    while stopping.iter().any(|&pid| kill(pid, 0) == 0) && start.elapsed() < STOP_WAIT {
        thread::sleep(Duration::from_millis(20));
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

/// Shows the macOS permission dialog. Since macOS 27.3 nothing appears, see needs_override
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

/// Watches the permission for as long as Vilex runs. macOS announces most changes, but not when Vilex is removed
/// from the list, so a timer checks too
unsafe fn watch_permission() {
    let observer = new_object(
        c"VilexPermission",
        &[(c"changed:", on_change as *const c_void, c"v@:@")],
    );
    let center = msg!(class(c"NSDistributedNotificationCenter"), c"defaultCenter");
    const DELIVER_IMMEDIATELY: usize = 4;
    msg!(
        center,
        c"addObserver:selector:name:object:suspensionBehavior:",
        observer => Ptr,
        sel_registerName(c"changed:".as_ptr()) => Ptr,
        string("com.apple.accessibility.api") => Ptr,
        null_mut() => Ptr,
        DELIVER_IMMEDIATELY => usize,
    );
    add_timer(PERMISSION_CHECK_EVERY, PERMISSION_CHECK_EVERY, on_timer);
}

unsafe extern "C" fn on_change(_: Ptr, _: Ptr, _: Ptr) {
    keyboard::hold();
}

unsafe extern "C" fn on_timer(_: Ptr, _: Ptr) {
    keyboard::check();
    keyboard::follow();
}

pub fn allowed() -> Option<bool> {
    Some(keyboard::is_trusted())
}

/// Opens the right permission page in System Settings
pub fn ask_permission() {
    let pane = if needs_override() {
        "com.apple.settings.PrivacySecurity.extension"
    } else {
        "com.apple.preference.security"
    };
    let _ = Command::new("open")
        .arg(format!(
            "x-apple.systempreferences:{pane}?Privacy_Accessibility"
        ))
        .status();
}

/// Since macOS 27.3 the permission is called System & App Protection Override, macOS no longer shows a dialog for it,
/// and people have to add the app by hand. The settings window then shows the steps
pub fn needs_override() -> bool {
    static ANSWER: OnceLock<bool> = OnceLock::new();
    // sw_vers, because macOS may report an older version to an app built with an older SDK
    *ANSWER.get_or_init(|| {
        Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .is_ok_and(|out| has_override(&String::from_utf8_lossy(&out.stdout)))
    })
}

/// version: such as 27.3.1
fn has_override(version: &str) -> bool {
    let mut parts = version.trim().split('.').map(|part| part.parse().ok());
    let mut next = || parts.next().flatten().unwrap_or(0u32);
    (next(), next()) >= (27, 3)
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

/// Open at login keeps the path of the copy that turned it on, maybe an old build in another folder.
/// The installed copy takes it over, so that the next login does not bring the old one back
fn repair_login() {
    let (Some(file), Ok(exe)) = (login_file(), std::env::current_exe()) else {
        return;
    };
    let is_other = fs::read_to_string(&file).is_ok_and(|old| old != launch_agent(&exe));
    if is_installed(&exe) && is_other {
        set_login(true);
    }
}

/// In /Applications or ~/Applications, not a build in a source folder or a copy inside a .dmg
fn is_installed(exe: &Path) -> bool {
    let home = std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications"));
    exe.starts_with("/Applications") || home.is_some_and(|dir| exe.starts_with(dir))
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

    #[test]
    fn knows_which_macos_has_no_dialog() {
        for version in ["27.3", "27.3.1\n", "27.10", "28.0", "28"] {
            assert!(has_override(version), "{version}");
        }
        for version in ["", "11.7.10", "15.6", "26.4", "27", "27.2.1"] {
            assert!(!has_override(version), "{version}");
        }
    }

    #[test]
    fn only_an_installed_copy_takes_over_login() {
        let inside = "Vilex.app/Contents/MacOS/vilex";
        let home = PathBuf::from(std::env::var_os("HOME").unwrap());
        assert!(is_installed(&Path::new("/Applications").join(inside)));
        assert!(is_installed(&home.join("Applications").join(inside)));
        assert!(!is_installed(
            &home.join("repos/vilex/desktop/target").join(inside)
        ));
        assert!(!is_installed(&Path::new("/Volumes/Vilex").join(inside)));
    }
}
