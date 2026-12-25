//! Trình duyệt nào có thanh địa chỉ tự điền, và cách sửa chữ ở đó.

/// Thanh địa chỉ của trình duyệt tự điền tiếp phần gợi ý và bôi đen nó: gõ co thành co[ccoc.com].
/// Phím xoá đầu tiên khi đó chỉ xoá phần bôi đen, nên cos ra coó.
/// Gõ trước một dấu cách hẹp để xoá gợi ý, rồi xoá luôn dấu cách đó
#[cfg(any(windows, target_os = "macos"))]
pub const CLEAR: char = '\u{202f}';

/// Phần đầu của mã ứng dụng trên macOS
const MACOS_PREFIXES: &[&str] = &[
    "com.apple.safari",
    "com.google.chrome",
    "org.chromium.",
    "com.microsoft.edgemac",
    "org.mozilla.",
    "com.brave.browser",
    "com.operasoftware.",
    "com.vivaldi.",
    "company.thebrowser.",
    "com.coccoc.",
    "app.zen-browser.",
    "com.openai.atlas",
    "ai.perplexity.comet",
    "com.duckduckgo.",
    "com.kagi.",
];

/// Tên tệp chạy trên Windows, không kèm .exe
const WINDOWS_PROGRAMS: &[&str] = &[
    "chrome",
    "msedge",
    "firefox",
    "brave",
    "opera",
    "vivaldi",
    "browser",
    "chromium",
    "arc",
    "zen",
    "librewolf",
    "atlas",
    "comet",
    "duckduckgo",
    "waterfox",
    "thorium",
];

/// name: tên tệp chạy trên Windows, mã ứng dụng trên macOS
pub fn is_browser(name: &str) -> bool {
    let file = name.rsplit(['\\', '/']).next().unwrap_or("");
    let file = file.to_ascii_lowercase();
    if cfg!(target_os = "macos") {
        MACOS_PREFIXES.iter().any(|prefix| file.starts_with(prefix))
    } else {
        file.strip_suffix(".exe")
            .is_some_and(|program| WINDOWS_PROGRAMS.contains(&program))
    }
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn browsers() {
        for n in [
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\x\MSEDGE.EXE",
            r"C:\Users\a\CocCoc\browser.exe",
        ] {
            assert!(is_browser(n), "{n}");
        }
        for n in [
            r"C:\Windows\notepad.exe",
            r"C:\chrome.exe\word.exe",
            "",
            "chrome",
        ] {
            assert!(!is_browser(n), "{n}");
        }
    }
}
