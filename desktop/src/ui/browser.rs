//! Mở trang bằng trình duyệt có sẵn trên máy, và mở liên kết ra ngoài.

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

/// Mở trang thành cửa sổ riêng nếu máy có Edge hoặc Chrome, không thì mở bằng trình duyệt mặc định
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

/// Mở liên kết bằng ứng dụng mặc định của máy
pub fn open_link(url: &str) -> bool {
    if cfg!(windows) {
        spawn("rundll32", &["url.dll,FileProtocolHandler", url])
    } else if cfg!(target_os = "macos") {
        spawn("open", &[url])
    } else {
        spawn("xdg-open", &[url])
    }
}

/// Hồ sơ riêng và không tiện ích, để biểu tượng của tiện ích trình duyệt không chen vào cửa sổ Vilex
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

/// Chạy một lệnh mà không chờ nó. false: không có lệnh đó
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

/// Chỗ để hồ sơ riêng của cửa sổ, tách khỏi hồ sơ người dùng đang lướt web.
/// Chromium bản snap chỉ ghi được trong thư mục của nó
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
