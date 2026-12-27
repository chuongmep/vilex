//! How to fix text in the app with the cursor.
//!
//! Temporary text (preedit) never needs a fix, but the app does not have the word yet: a terminal does not see the key,
//! an editor shows no suggestions, and Qt apps throw the word away when the user goes to another window.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// IBUS_CAP_SURROUNDING_TEXT: the app can delete letters before the cursor when told so
const CAN_DELETE: u32 = 1 << 5;
/// IBUS_INPUT_PURPOSE_TERMINAL
const TERMINAL: u32 = 10;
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
    pub capabilities: u32,
    pub purpose: u32,
}

impl Target {
    pub const fn new() -> Target {
        Target {
            client: String::new(),
            window: String::new(),
            capabilities: 0,
            purpose: 0,
        }
    }

    /// IBus tells the capabilities and the purpose again only when they differ from the last box
    pub fn enter(&mut self, client: String, window: String) {
        self.client = client;
        self.window = window;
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
            // xim among them: xterm and Alacritty lost letters when Vilex pressed Backspace while keys were coming in
            _ => Way::Preedit,
        }
    }

    pub fn is_xim(&self) -> bool {
        self.client == "xim"
    }

    /// May be a terminal, or Vim with a window of its own. Of XIM and Qt apps IBus does not tell more than that
    pub fn may_hold_vim(&self) -> bool {
        let gtk = self.client.starts_with("gtk") && self.purpose == TERMINAL;
        gtk || ["xim", "QIBusInputContext", "GLFW_Application"].contains(&self.client.as_str())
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
        match self.client.split_once(':') {
            Some((_, app)) => {
                EDITORS.contains(&app) || BROWSERS.iter().any(|name| app.starts_with(name))
            }
            // Alacritty handles an arrow key before the text that came earlier
            None => self.is_xim() && self.window == "XTerm",
        }
    }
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
        assert!(changes("xim", "XTerm") && !changes("xim", "Alacritty") && !changes("xim", ""));
        for app in ["code", "microsoft-edge", "google-chrome-stable", "firefox"] {
            assert!(changes(&format!("gtk3-im:{app}"), ""), "{app}");
        }
        for client in ["gtk3-im:soffice", "gnome-shell", ""] {
            assert!(!changes(client, ""), "{client}");
        }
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
