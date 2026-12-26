//! Recognizes taps on Shift and Ctrl.

/// Holding longer than this is not a tap
const MAX_TAP_MS: u128 = 400;
/// Shift or Ctrl pressed this soon after another key is a finger brushing it while typing on: the little
/// finger that types a rests above the left Shift. Someone fixing a word looks at it first, which takes longer
const MIN_PAUSE_MS: u128 = 200;
/// JetBrains apps open Search Everywhere on Shift twice and Run Anything on Ctrl twice, when both presses are within
/// 300 ms: lastTimePressed in ModifierKeyDoubleClickHandler.kt. A little more, for keys that arrive late
pub const DOUBLE_MS: u32 = 330;
/// Holding Ctrl+Shift longer than this means something else, such as dragging. Wide enough for unhurried people.
/// Shorter on Linux: IBus does not report mouse clicks, so in xterm only the time tells Ctrl+Shift+click from a tap
const MAX_TOGGLE_MS: u128 = if cfg!(target_os = "linux") {
    1000
} else {
    2000
};

/// The JetBrains family and Android Studio. There Shift twice or Ctrl twice is a shortcut, and on Windows a letter
/// sent right after a backspace can get lost
const JETBRAINS_APPS: &[&str] = &[
    "aqua64.exe",
    "clion64.exe",
    "datagrip64.exe",
    "dataspell64.exe",
    "goland64.exe",
    "idea64.exe",
    "phpstorm64.exe",
    "pycharm64.exe",
    "rider64.exe",
    "rubymine64.exe",
    "rustrover64.exe",
    "studio64.exe",
    "webstorm64.exe",
    "writerside64.exe",
];
/// Start of the identifier on macOS, and of the window class on Linux
const JETBRAINS_PREFIXES: &[&str] = &["com.jetbrains.", "com.google.android.studio", "jetbrains-"];

/// id: executable name on Windows, app identifier on macOS, window class on Linux
pub fn is_jetbrains(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    JETBRAINS_APPS.contains(&id.as_str())
        || JETBRAINS_PREFIXES
            .iter()
            .any(|prefix| id.starts_with(prefix))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mod {
    Shift,
    Ctrl,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tap {
    /// change the last word to its next reading
    Switch,
    /// the same, but only if no second tap follows within DOUBLE_MS
    Wait,
    /// turn Vietnamese typing on or off
    Toggle,
}

/// Recognizes a tap on Shift (change a word) and Ctrl+Shift (on or off),
/// without confusing them with holding a key for capitals or with shortcuts
#[derive(Default)]
pub struct Taps {
    shift: bool,
    ctrl: bool,
    /// both keys were held at some point
    both: bool,
    /// no other key or mouse click has come in yet
    clean: bool,
    /// when the hold started, or when both keys were down, in milliseconds
    since: u128,
    /// when the latest other key was pressed
    last_key: Option<u128>,
}

impl Taps {
    /// Another key was pressed
    pub(super) fn key(&mut self, ms: u128) {
        self.last_key = Some(ms);
        self.interrupt();
    }

    /// The current hold began while still typing
    pub(super) fn is_brush(&self) -> bool {
        self.last_key
            .is_some_and(|key| self.since < key + MIN_PAUSE_MS)
    }

    pub(super) fn down(&mut self, modifier: Mod, ms: u128) {
        let held = match modifier {
            Mod::Shift => &mut self.shift,
            Mod::Ctrl => &mut self.ctrl,
        };
        if std::mem::replace(held, true) {
            return;
        }
        if self.shift && self.ctrl {
            (self.both, self.since) = (true, ms);
        } else {
            (self.both, self.clean, self.since) = (false, true, ms);
        }
    }

    /// switch: the key that changes words
    pub(super) fn up(&mut self, modifier: Mod, ms: u128, switch: Mod) -> Option<Tap> {
        match modifier {
            Mod::Shift => self.shift = false,
            Mod::Ctrl => self.ctrl = false,
        }
        if !std::mem::take(&mut self.clean) {
            return None;
        }
        if self.both {
            return (ms - self.since < MAX_TOGGLE_MS).then_some(Tap::Toggle);
        }
        (modifier == switch && ms - self.since < MAX_TAP_MS).then_some(Tap::Switch)
    }

    /// Another key or the mouse came in while Shift or Ctrl was held
    pub(super) fn interrupt(&mut self) {
        self.clean = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taps() {
        let mut t = Taps::default();
        t.down(Mod::Shift, 0);
        assert_eq!(t.up(Mod::Shift, 100, Mod::Shift), Some(Tap::Switch));
        t.down(Mod::Shift, 0);
        t.interrupt();
        assert_eq!(t.up(Mod::Shift, 100, Mod::Shift), None);
        t.down(Mod::Shift, 0);
        assert_eq!(t.up(Mod::Shift, 900, Mod::Shift), None);
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 50);
        assert_eq!(t.up(Mod::Ctrl, 900, Mod::Shift), Some(Tap::Toggle));
        assert_eq!(t.up(Mod::Shift, 950, Mod::Shift), None);
        t.down(Mod::Ctrl, 0);
        assert_eq!(t.up(Mod::Ctrl, 90, Mod::Shift), None);
        // holding Ctrl first for any length is fine, only the time with both keys counts
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 5000);
        assert_eq!(t.up(Mod::Shift, 5900, Mod::Shift), Some(Tap::Toggle));
        assert_eq!(t.up(Mod::Ctrl, 6000, Mod::Shift), None);
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 50);
        assert_eq!(t.up(Mod::Shift, 3000, Mod::Shift), None);
        assert_eq!(t.up(Mod::Ctrl, 3100, Mod::Shift), None);
        // a slow click in xterm looks the same as holding both keys. Elsewhere the mouse hook reports the click
        let slow = cfg!(not(target_os = "linux")).then_some(Tap::Toggle);
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 50);
        assert_eq!(t.up(Mod::Shift, 1250, Mod::Shift), slow);
    }
}
