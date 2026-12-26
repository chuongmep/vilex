//! Which apps fill in the rest of what you type, and how to fix text there.

/// A browser's address bar fills in the rest of a suggestion and selects it: typing co gives co[ccoc.com].
/// The first backspace then only deletes the selected part, so cos gives coó.
/// Type a narrow space first to remove the suggestion, then delete that space too
#[cfg(any(windows, target_os = "macos"))]
pub const CLEAR: char = '\u{202f}';

/// Spotlight. It never becomes the app in front, so the keyboard has to be asked where the keys go
#[cfg(target_os = "macos")]
pub const SPOTLIGHT: &str = "com.apple.Spotlight";

/// Excel fills in the rest of a cell from the cells above it, the same way
const EXCEL: &str = if cfg!(target_os = "macos") {
    "com.microsoft.excel"
} else {
    "excel.exe"
};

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

/// Whether this app may have filled in text after the cursor, so that CLEAR is needed before deleting.
/// name: executable name on Windows, app identifier on macOS
pub fn fills_in_text(name: &str) -> bool {
    let file = name.rsplit(['\\', '/']).next().unwrap_or("");
    is_browser(name) || file.eq_ignore_ascii_case(EXCEL)
}

fn is_browser(name: &str) -> bool {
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
            assert!(fills_in_text(n), "{n}");
        }
        for n in [
            r"C:\Windows\notepad.exe",
            r"C:\chrome.exe\word.exe",
            "",
            "chrome",
        ] {
            assert!(!fills_in_text(n), "{n}");
        }
        assert!(fills_in_text(r"C:\Office16\EXCEL.EXE"));
    }
}
