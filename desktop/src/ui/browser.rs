//! Opens the page in a browser already on the computer, and opens outside links.

use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const WINDOWS_BROWSERS: [(&str, &str); 2] = [
    (r"Microsoft\Edge\Application\msedge.exe", "Edge"),
    (r"Google\Chrome\Application\chrome.exe", "Chrome"),
];
const LINUX_BROWSERS: [&str; 5] = [
    "google-chrome",
    "chromium",
    "chromium-browser",
    "microsoft-edge",
    "brave-browser",
];

/// Opens the page as its own window if the computer has Edge or Chrome, otherwise in the default browser
pub fn open_window(url: &str, size: (u32, u32)) -> bool {
    let opened = if cfg!(windows) {
        ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"]
            .iter()
            .filter_map(|name| env::var(name).ok())
            .flat_map(|base| WINDOWS_BROWSERS.map(|(exe, name)| (format!(r"{base}\{exe}"), name)))
            .any(|(path, name)| Path::new(&path).exists() && app_window(&path, name, url, size))
    } else {
        LINUX_BROWSERS
            .iter()
            .any(|browser| app_window(browser, browser, url, size))
    };
    opened || open_link(url)
}

/// Opens a link with the default app
pub fn open_link(url: &str) -> bool {
    if cfg!(windows) {
        spawn("rundll32", &["url.dll,FileProtocolHandler", url])
    } else if cfg!(target_os = "macos") {
        spawn("open", &[url])
    } else {
        spawn("xdg-open", &[url])
    }
}

/// A separate profile without extensions, so that browser extension icons do not get into the Vilex window
fn app_window(command: &str, name: &str, url: &str, (width, height): (u32, u32)) -> bool {
    let app = format!("--app={url}");
    let size = format!("--window-size={width},{height}");
    let profile = profile(name).map(|dir| format!("--user-data-dir={}", dir.display()));
    let mut args = vec![
        app.as_str(),
        &size,
        "--disable-extensions",
        "--disable-sync",
        "--no-first-run",
        "--no-default-browser-check",
    ];
    args.extend(profile.as_deref());
    spawn(command, &args)
}

/// Runs a command without waiting for it. false: there is no such command
fn spawn(command: &str, args: &[&str]) -> bool {
    let child = Command::new(command)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return false;
    };
    std::thread::spawn(move || child.wait());
    true
}

/// Where the window's own profile goes, apart from the profile the user browses with.
/// The snap version of Chromium can only write in its own folder
fn profile(browser: &str) -> Option<PathBuf> {
    let dir = |name| {
        env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if cfg!(windows) {
        return dir("LOCALAPPDATA").map(|d| d.join("Vilex").join(browser));
    }
    if Path::new("/snap/bin").join(browser).exists() {
        return dir("HOME").map(|h| h.join("snap").join(browser).join("common/vilex"));
    }
    dir("XDG_CACHE_HOME")
        .or_else(|| dir("HOME").map(|h| h.join(".cache")))
        .map(|d| d.join("vilex").join(browser))
}
