//! How to fix text in the app with the cursor.
//!
//! Temporary text (preedit) never needs a fix, but the app does not have the word yet: a terminal does not see the key,
//! an editor shows no suggestions, and Qt apps throw the word away when the user goes to another window.

use super::ffi::Ptr;
use std::{
    collections::VecDeque,
    ffi::{c_char, c_int, c_ulong, c_void, CStr},
    ptr::null_mut,
    time::{Duration, Instant},
};

/// IBUS_CAP_SURROUNDING_TEXT: the app can delete letters before the cursor when told so
const CAN_DELETE: u32 = 1 << 5;
/// IBUS_INPUT_PURPOSE_TERMINAL
const TERMINAL: u32 = 10;
/// Every Wayland app on GNOME
const GNOME: &str = "gnome-shell";
/// GTK apps with web pages inside, where deleting was never tried
const UNTRIED: &[&str] = &[
    "firefox",
    "thunderbird",
    "librewolf",
    "zen",
    "epiphany",
    "org.gnome.epiphany",
];

/// Code editors made with Electron
const EDITORS: &[&str] = &[
    "code",
    "code-insiders",
    "code-oss",
    "codium",
    "cursor",
    "windsurf",
];

/// Browsers that change a word after an arrow key correctly: tried in Edge, Chrome and Firefox. The others are built from the
/// same code as Edge. These are the starts of the names, because Chrome calls itself google-chrome-stable
const BROWSERS: &[&str] = &[
    "microsoft-edge",
    "google-chrome",
    "chromium",
    "brave-browser",
    "firefox",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// keep the word in the temporary text area. Also for everything unknown
    Preedit,
    /// the app deletes when told so. It does this in order with the text it gets
    Surrounding,
    /// press Backspace. Only where a key sent by Vilex cannot be overtaken by the text after it. Chrome, Electron and
    /// other GTK apps put such keys in a queue, and then the wrong letter would go
    Backspace,
    /// a terminal: the character of the Backspace key, as text
    DeleteChar,
}

/// What IBus tells about the box with the cursor
pub struct Target {
    client: String,
    /// window class of an XIM app, else empty
    window: String,
    /// how to fix text if this is a terminal on GNOME with Wayland
    terminal: Way,
    pub capabilities: u32,
    pub purpose: u32,
}

impl Target {
    pub const fn new() -> Target {
        Target {
            client: String::new(),
            window: String::new(),
            terminal: Way::Preedit,
            capabilities: 0,
            purpose: 0,
        }
    }

    /// IBus tells the capabilities and the purpose again only when they differ from the last box
    pub fn enter(&mut self, client: String, window: String) {
        self.client = client;
        self.window = window;
        if self.client == GNOME {
            self.terminal = way_in_terminal(&running());
        }
    }

    pub fn way(&self) -> Way {
        // gtk3-im:mousepad
        let (kind, app) = self.client.split_once(':').unwrap_or((&self.client, ""));
        match kind {
            "gtk3-im" | "gtk4-im" if self.purpose == TERMINAL => Way::DeleteChar,
            "gtk3-im" | "gtk4-im" => {
                let can = self.capabilities & CAN_DELETE != 0 && !UNTRIED.contains(&app);
                if can {
                    Way::Surrounding
                } else {
                    Way::Preedit
                }
            }
            "QIBusInputContext" => Way::Backspace,
            // Kitty
            "GLFW_Application" => Way::DeleteChar,
            GNOME if self.purpose == TERMINAL => self.terminal,
            // xim among them: xterm and Alacritty lost letters when Vilex pressed Backspace while keys were coming in
            _ => Way::Preedit,
        }
    }

    pub fn is_xim(&self) -> bool {
        self.client == "xim"
    }

    /// With temporary text: whether the first consonants may go to the app early, for programs that wait for one key and
    /// for suggestions. Firefox, and Quill in every browser, reset the input method after each letter they get.
    /// Vilex then forgot the g of giaf and wrote gìa
    pub fn takes_letters_early(&self) -> bool {
        match self.client.split_once(':') {
            Some((_, app)) => EDITORS.contains(&app),
            None => self.is_xim(),
        }
    }

    /// With temporary text: whether a word that an arrow key put in the app can still change. Vilex presses Backspace for
    /// that, which an app that was never tried may ignore, and then the word would be there twice
    pub fn changes_after_arrows(&self) -> bool {
        if self.deletes_after_arrows() {
            return true;
        }
        match self.client.split_once(':') {
            Some((_, app)) => {
                EDITORS.contains(&app) || BROWSERS.iter().any(|name| app.starts_with(name))
            }
            // these get real keys: tried in xterm, Alacritty, PyCharm and a small Java app
            None => self.is_xim() && !self.window.is_empty(),
        }
    }

    pub fn is_xim_terminal(&self) -> bool {
        self.is_xim() && ["XTerm", "Alacritty"].contains(&&*self.window)
    }

    /// The latest key stays in the queue of the app until another one comes
    pub fn keeps_latest_key(&self) -> bool {
        self.is_xim() && self.window == "Alacritty"
    }

    /// With temporary text: the app deletes when told so, in order with the text. Any app may be behind this name, so only
    /// if it told the text before the cursor. KDE does not pass this on to its apps
    pub fn deletes_after_arrows(&self) -> bool {
        self.client == GNOME && self.capabilities & CAN_DELETE != 0
    }
}

/// GNOME says that the cursor is in a terminal, but not in which one, and they need different ways. So look at the
/// terminals that are running, and keep the temporary text unless one way is right for all of them.
/// Alacritty pastes longer text, and then the shell shows the Backspace character instead of deleting.
/// VTE, which most others are made with, handles a Backspace key after the text that came later
fn way_in_terminal(running: &[String]) -> Way {
    // as in /proc, which cuts names after 15 letters
    const VTE: &[&str] = &[
        "gnome-terminal-",
        "kgx",
        "ptyxis",
        "xfce4-terminal",
        "tilix",
        "terminator",
        "foot",
        "footclient",
        "kitty",
    ];
    const NOT_TRIED: &[&str] = &["wezterm-gui", "ghostty", "rio", "warp", "contour"];
    let any = |names: &[&str]| running.iter().any(|name| names.contains(&name.as_str()));
    match (any(VTE), any(&["alacritty"])) {
        _ if any(NOT_TRIED) => Way::Preedit,
        (true, false) => Way::DeleteChar,
        (false, true) => Way::Backspace,
        _ => Way::Preedit,
    }
}

/// Names of all programs that are running
fn running() -> Vec<String> {
    let name = |entry: std::fs::DirEntry| std::fs::read_to_string(entry.path().join("comm")).ok();
    let all = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    all.filter_map(name)
        .map(|name| name.trim().into())
        .collect()
}

/// The text before the cursor as it was after each of the latest keys
pub struct Trail(VecDeque<(Instant, Vec<char>)>);

impl Trail {
    /// The app tells about a letter at most this long after the next one
    const LATE: Duration = Duration::from_millis(700);
    /// Enough to tell two places apart
    const LENGTH: usize = 20;

    pub const fn new() -> Trail {
        Trail(VecDeque::new())
    }

    /// text is about to change
    pub fn leave(&mut self, text: &[char]) {
        let now = Instant::now();
        self.0.retain(|(at, _)| now - *at < Self::LATE);
        let end = &text[text.len().saturating_sub(Self::LENGTH)..];
        self.0.push_back((now, end.to_vec()));
    }

    /// The app tells this text before the cursor: is it the text Vilex knows, or was it a moment ago?
    pub fn leads_to(&self, text: &[char], told: &str) -> bool {
        let told: Vec<char> = told.chars().rev().take(Self::LENGTH).collect();
        let fits = |text: &[char]| {
            let same = |(a, b): (&char, &char)| a == b || a.is_whitespace() && b.is_whitespace();
            text.is_empty() || !told.is_empty() && text.iter().rev().zip(&told).all(same)
        };
        let recent = |(at, _): &&(Instant, Vec<char>)| at.elapsed() < Self::LATE;
        fits(text) || self.0.iter().filter(recent).any(|(_, text)| fits(text))
    }
}

// ---- the window of an XIM app, which IBus only calls xim

#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> Ptr;
    fn dlsym(library: Ptr, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct ClassHint {
    name: *mut c_char,
    class: *mut c_char,
}

unsafe extern "C" fn ignore_error(_: Ptr, _: Ptr) -> c_int {
    0
}

/// Window class such as jetbrains-idea. Empty if this is not an XIM app
pub unsafe fn window_class(client: &str) -> String {
    if client != "xim" {
        return String::new();
    }
    find_class().unwrap_or_default()
}

/// Opened only when needed, so that Vilex runs on computers without X11 too
unsafe fn find_class() -> Option<String> {
    type OnError = unsafe extern "C" fn(Ptr, Ptr) -> c_int;
    type SetErrorHandler = unsafe extern "C" fn(OnError) -> Ptr;
    type OpenDisplay = unsafe extern "C" fn(*const c_char) -> Ptr;
    type CloseDisplay = unsafe extern "C" fn(Ptr) -> c_int;
    type GetInputFocus = unsafe extern "C" fn(Ptr, *mut c_ulong, *mut c_int) -> c_int;
    type GetClassHint = unsafe extern "C" fn(Ptr, c_ulong, *mut ClassHint) -> c_int;
    type QueryTree = unsafe extern "C" fn(
        Ptr,
        c_ulong,
        *mut c_ulong,
        *mut c_ulong,
        *mut *mut c_ulong,
        *mut u32,
    ) -> c_int;
    type Free = unsafe extern "C" fn(Ptr) -> c_int;

    const RTLD_LAZY: c_int = 1;
    let library = dlopen(c"libX11.so.6".as_ptr(), RTLD_LAZY);
    if library.is_null() {
        return None;
    }
    let find = |name: &CStr| {
        let found = dlsym(library, name.as_ptr());
        (!found.is_null()).then_some(found)
    };
    let set_error_handler: SetErrorHandler = std::mem::transmute(find(c"XSetErrorHandler")?);
    let open: OpenDisplay = std::mem::transmute(find(c"XOpenDisplay")?);
    let close: CloseDisplay = std::mem::transmute(find(c"XCloseDisplay")?);
    let get_focus: GetInputFocus = std::mem::transmute(find(c"XGetInputFocus")?);
    let get_class: GetClassHint = std::mem::transmute(find(c"XGetClassHint")?);
    let query_tree: QueryTree = std::mem::transmute(find(c"XQueryTree")?);
    let free: Free = std::mem::transmute(find(c"XFree")?);

    // Without this a window that closes right now would end Vilex
    set_error_handler(ignore_error);
    let display = open(null_mut());
    if display.is_null() {
        return None;
    }
    let (mut window, mut revert) = (0, 0);
    get_focus(display, &mut window, &mut revert);
    let mut class = None;
    // the class may be on a window around the one with the keys. 0 and 1 are not windows
    while window > 1 && class.is_none() {
        let mut hint = ClassHint {
            name: null_mut(),
            class: null_mut(),
        };
        if get_class(display, window, &mut hint) != 0 {
            let found = CStr::from_ptr(hint.class).to_string_lossy().into_owned();
            free(hint.name.cast());
            free(hint.class.cast());
            // Java gives the keys to a hidden window inside the one of PyCharm
            if found != "FocusProxy" {
                class = Some(found);
                break;
            }
        }
        let (mut root, mut parent, mut children, mut count) = (0, 0, null_mut(), 0);
        let found = query_tree(
            display,
            window,
            &mut root,
            &mut parent,
            &mut children,
            &mut count,
        );
        if !children.is_null() {
            free(children.cast());
        }
        window = if found == 0 || parent == root {
            0
        } else {
            parent
        };
    }
    close(display);
    class
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(client: &str, capabilities: u32, purpose: u32) -> Way {
        let mut target = Target::new();
        (target.capabilities, target.purpose) = (capabilities, purpose);
        target.enter(client.into(), String::new());
        target.way()
    }

    /// As IBus 1.5.29 told for the real apps
    #[test]
    fn ways() {
        for (client, capabilities, purpose, want) in [
            ("gtk3-im:mousepad", 41, 0, Way::Surrounding),
            ("gtk4-im:gnome-text-editor", 41, 0, Way::Surrounding),
            ("gtk3-im:code", 9, 0, Way::Preedit),
            ("gtk3-im:firefox", 41, 0, Way::Preedit),
            ("gtk3-im:xfce4-terminal", 9, 10, Way::DeleteChar),
            ("QIBusInputContext", 41, 0, Way::Backspace),
            ("GLFW_Application", 9, 0, Way::DeleteChar),
            ("xim", 8, 0, Way::Preedit),
            ("gnome-shell", 41, 0, Way::Preedit),
            ("", 41, 0, Way::Preedit),
        ] {
            assert_eq!(way(client, capabilities, purpose), want, "{client}");
        }
    }

    #[test]
    fn terminals_on_gnome() {
        let way = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            way_in_terminal(&names)
        };
        assert_eq!(way(&["bash", "gnome-terminal-"]), Way::DeleteChar);
        assert_eq!(way(&["foot", "kitty"]), Way::DeleteChar);
        assert_eq!(way(&["alacritty"]), Way::Backspace);
        // no way is right for both, or the terminal is not known
        assert_eq!(way(&["alacritty", "ptyxis"]), Way::Preedit);
        assert_eq!(way(&["ghostty", "ptyxis"]), Way::Preedit);
        assert_eq!(way(&["bash"]), Way::Preedit);
        assert!(!running().is_empty());
    }

    #[test]
    fn letters_go_early_only_where_the_app_keeps_quiet() {
        let early = |client: &str| {
            let mut target = Target::new();
            target.enter(client.into(), String::new());
            target.takes_letters_early()
        };
        assert!(early("xim") && early("gtk3-im:code"));
        for client in [
            "gtk3-im:firefox",
            "gtk3-im:microsoft-edge",
            "gnome-shell",
            "",
        ] {
            assert!(!early(client), "{client}");
        }
    }

    #[test]
    fn changes_words_after_arrows_only_where_it_was_tried() {
        let changes = |client: &str, window: &str| {
            let mut target = Target::new();
            target.enter(client.into(), window.into());
            target.changes_after_arrows()
        };
        assert!(changes("xim", "XTerm") && changes("xim", "Alacritty") && !changes("xim", ""));
        for app in ["code", "microsoft-edge", "google-chrome-stable", "firefox"] {
            assert!(changes(&format!("gtk3-im:{app}"), ""), "{app}");
        }
        for client in ["gtk3-im:soffice", "gnome-shell", "wayland", ""] {
            assert!(!changes(client, ""), "{client}");
        }
        let mut target = Target::new();
        target.capabilities = 41;
        target.enter(GNOME.into(), String::new());
        assert!(target.changes_after_arrows() && target.deletes_after_arrows());
    }

    #[test]
    fn notices_that_the_cursor_moved() {
        let chars = |s: &str| s.chars().collect::<Vec<_>>();
        let mut trail = Trail::new();
        assert!(trail.leads_to(&[], "đi học"));
        assert!(trail.leads_to(&chars("học"), "đi học"));
        // text that was there before Vilex, and a line that starts in the middle of what Vilex knows
        assert!(trail.leads_to(&chars("đi học"), "học"));
        assert!(trail.leads_to(&chars("đi học"), "đi\u{a0}học"));
        assert!(!trail.leads_to(&chars("học"), "đi"));
        assert!(!trail.leads_to(&chars("học"), ""));
        // the app is one letter late
        trail.leave(&chars("ho"));
        assert!(trail.leads_to(&chars("hoc"), "đi ho"));
        trail.0[0].0 -= Trail::LATE;
        assert!(!trail.leads_to(&chars("hoc"), "đi ho"));
    }
}
