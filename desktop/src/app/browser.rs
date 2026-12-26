//! Which browsers have an address bar that autofills, and how to fix text there.

/// A browser's address bar fills in the rest of a suggestion and selects it: typing co gives co[ccoc.com].
/// The first backspace then only deletes the selected part, so cos gives coó.
/// Type a narrow space first to remove the suggestion, then delete that space too
#[cfg(any(windows, target_os = "macos"))]
pub const CLEAR: char = '\u{202f}';

/// Start of the app identifier on macOS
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

/// Executable name on Windows, without .exe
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

/// name: executable name on Windows, app identifier on macOS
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

/// Whether to type CLEAR and one more backspace before a fix. Not inside a web page: a page may drop CLEAR,
/// and then the extra backspace takes the letter before the fix, so sửa becomes ửa.
/// in_page: None if the browser does not tell
#[cfg(any(target_os = "macos", test))]
pub fn needs_clear(app: &str, in_page: impl FnOnce() -> Option<bool>) -> bool {
    is_browser(app) && in_page() != Some(true)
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
        // the Claude app is no browser: fixes there never type CLEAR
        let claude = "com.anthropic.claudefordesktop";
        assert!(!MACOS_PREFIXES.iter().any(|p| claude.starts_with(p)));
    }
}
