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

/// Firefox and browsers built from it. id: app identifier on macOS
#[allow(dead_code)]
pub fn is_firefox(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    id.starts_with("org.mozilla.") || id.starts_with("app.zen-browser.")
}

/// Browsers built on WebKit, where each key may carry only one letter. WebKit gives a page the text of a key as one
/// keypress, and Google Docs reads only its first letter, so tiếng becomes tế. id: app identifier on macOS
#[cfg(any(target_os = "macos", test))]
pub fn one_letter_a_key(id: &str) -> bool {
    const WEBKIT: &[&str] = &["com.apple.safari", "com.duckduckgo.", "com.kagi."];
    let id = id.to_ascii_lowercase();
    WEBKIT.iter().any(|prefix| id.starts_with(prefix))
}

/// Whether to type CLEAR and one more backspace before a fix. Only when the cursor is known to be in the address bar:
/// a page may drop CLEAR, and then the extra backspace takes the letter before the fix, so sửa becomes ửa.
/// in_page: None if the browser does not tell. A suggestion left in the address bar is easier to live with
/// than a letter lost in a message
#[cfg(any(target_os = "macos", test))]
pub fn needs_clear(app: &str, in_page: impl FnOnce() -> Option<bool>) -> bool {
    is_browser(app) && in_page() == Some(false)
}

/// Whether the cursor is in a web page. roles: Accessibility roles, from the element with the cursor up to its window.
/// None: they do not say. Firefox names only its window or a group in it until something turns its support on
#[cfg(any(target_os = "macos", test))]
pub fn is_page(roles: &[String]) -> Option<bool> {
    const TEXT_BOXES: &[&str] = &["AXTextField", "AXComboBox", "AXTextArea"];
    let first = roles.first()?;
    match roles.last()?.as_str() {
        "AXWebArea" => Some(true),
        "AXWindow" | "AXApplication" if TEXT_BOXES.contains(&first.as_str()) => Some(false),
        _ => None,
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
        // the Claude app is no browser: fixes there never type CLEAR
        let claude = "com.anthropic.claudefordesktop";
        assert!(!MACOS_PREFIXES.iter().any(|p| claude.starts_with(p)));
    }

    #[test]
    fn firefox_and_its_relatives() {
        for id in [
            "org.mozilla.firefox",
            "org.mozilla.firefoxdeveloperedition",
            "app.zen-browser.zen",
        ] {
            assert!(is_firefox(id), "{id}");
        }
        for id in ["com.google.Chrome", "com.apple.Safari", ""] {
            assert!(!is_firefox(id), "{id}");
        }
    }

    #[test]
    fn webkit_browsers_get_one_letter_a_key() {
        for id in [
            "com.apple.Safari",
            "com.apple.SafariTechnologyPreview",
            "com.kagi.kagimacOS",
        ] {
            assert!(one_letter_a_key(id), "{id}");
        }
        for id in [
            "com.google.Chrome",
            "org.mozilla.firefox",
            "com.apple.TextEdit",
            "",
        ] {
            assert!(!one_letter_a_key(id), "{id}");
        }
    }

    #[test]
    fn only_a_text_box_outside_the_page_is_the_address_bar() {
        for (roles, want) in [
            ("AXTextField AXGroup AXToolbar AXWindow", Some(false)),
            ("AXComboBox AXGroup AXWindow", Some(false)),
            ("AXTextArea AXGroup AXWebArea", Some(true)),
            // the page itself has the cursor
            ("AXWebArea", Some(true)),
            // the browser does not name the box
            ("AXWindow", None),
            ("AXGroup AXWindow", None),
            // the way up is cut short
            ("AXTextArea AXGroup", None),
            ("", None),
        ] {
            let roles: Vec<String> = roles.split(' ').map(String::from).collect();
            assert_eq!(is_page(&roles), want, "{roles:?}");
        }
        assert_eq!(is_page(&[]), None);
    }
}
