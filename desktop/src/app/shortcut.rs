//! The shortcut that turns Vietnamese typing on or off: Ctrl+Shift, a combination the user chose, or none.
//! Keys are named by their place on a US keyboard, as event.code does in the settings page.

/// Keys that can be part of a combination: name, place on Windows and Linux, place on macOS.
/// The scan codes of Windows and the key codes of Linux are the same for these keys
const KEYS: [(&str, u32, u32); 50] = [
    ("space", 57, 49),
    ("`", 41, 50),
    ("1", 2, 18),
    ("2", 3, 19),
    ("3", 4, 20),
    ("4", 5, 21),
    ("5", 6, 23),
    ("6", 7, 22),
    ("7", 8, 26),
    ("8", 9, 28),
    ("9", 10, 25),
    ("0", 11, 29),
    ("q", 16, 12),
    ("w", 17, 13),
    ("e", 18, 14),
    ("r", 19, 15),
    ("t", 20, 17),
    ("y", 21, 16),
    ("u", 22, 32),
    ("i", 23, 34),
    ("o", 24, 31),
    ("p", 25, 35),
    ("a", 30, 0),
    ("s", 31, 1),
    ("d", 32, 2),
    ("f", 33, 3),
    ("g", 34, 5),
    ("h", 35, 4),
    ("j", 36, 38),
    ("k", 37, 40),
    ("l", 38, 37),
    ("z", 44, 6),
    ("x", 45, 7),
    ("c", 46, 8),
    ("v", 47, 9),
    ("b", 48, 11),
    ("n", 49, 45),
    ("m", 50, 46),
    ("f1", 59, 122),
    ("f2", 60, 120),
    ("f3", 61, 99),
    ("f4", 62, 118),
    ("f5", 63, 96),
    ("f6", 64, 97),
    ("f7", 65, 98),
    ("f8", 66, 100),
    ("f9", 67, 101),
    ("f10", 68, 109),
    ("f11", 87, 103),
    ("f12", 88, 111),
];

/// While the key is held it repeats. The first repeat comes after a second at most, the others much faster
const REPEAT_MS: u128 = 1200;
/// Some apps on Linux see a repeat as a release and a press at the same moment
const SAME_MOMENT_MS: u128 = 15;

/// Modifier keys that are down
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Cmd on macOS, the Windows key, Super on Linux
    pub cmd: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shortcut {
    /// both keys tapped together, see taps.rs
    CtrlShift,
    /// these modifiers and one key of KEYS
    Keys(Held, usize),
    Off,
}

impl Shortcut {
    /// Reads what id wrote. None: unknown, or a combination that apps need for themselves
    pub fn parse(id: &str) -> Option<Shortcut> {
        match id {
            "ctrl+shift" => return Some(Shortcut::CtrlShift),
            "tat" => return Some(Shortcut::Off),
            _ => {}
        }
        let (modifiers, name) = id.rsplit_once('+').unwrap_or(("", id));
        let key = KEYS.iter().position(|key| key.0 == name)?;
        let mut held = Held::default();
        for modifier in modifiers.split('+').filter(|m| !m.is_empty()) {
            match modifier {
                "ctrl" => held.ctrl = true,
                "alt" => held.alt = true,
                "shift" => held.shift = true,
                "cmd" => held.cmd = true,
                _ => return None,
            }
        }
        let is_letter = name.len() == 1 && name.as_bytes()[0].is_ascii_lowercase();
        let is_function = name.len() > 1 && name != "space";
        let count = [held.ctrl, held.alt, held.cmd]
            .iter()
            .filter(|m| **m)
            .count();
        // a letter alone types, Ctrl+C copies, Alt+F4 closes the window
        let taken = match count {
            0 => !is_function,
            1 if held.alt => name == "f4",
            1 => is_letter && !held.shift,
            _ => false,
        };
        (!taken).then_some(Shortcut::Keys(held, key))
    }

    /// For the settings file and the page: alt+z
    pub fn id(self) -> String {
        match self {
            Shortcut::CtrlShift => "ctrl+shift".into(),
            Shortcut::Off => "tat".into(),
            Shortcut::Keys(held, key) => {
                let names = ["ctrl", "alt", "shift", "cmd"].map(String::from);
                join(held, names, KEYS[key].0.into())
            }
        }
    }

    /// For people: Alt+Z. Empty if there is no shortcut
    pub fn label(self) -> String {
        let (alt, cmd) = if cfg!(target_os = "macos") {
            ("Option", "Cmd")
        } else if cfg!(windows) {
            ("Alt", "Win")
        } else {
            ("Alt", "Super")
        };
        match self {
            Shortcut::CtrlShift => "Ctrl+Shift".into(),
            Shortcut::Off => String::new(),
            Shortcut::Keys(held, key) => {
                let name = match KEYS[key].0 {
                    "space" => "Space".into(),
                    name => name.to_uppercase(),
                };
                join(held, ["Ctrl", alt, "Shift", cmd].map(String::from), name)
            }
        }
    }

    /// place: scan code on Windows, key code on Linux and macOS
    fn matches(self, held: Held, place: u32) -> bool {
        let Shortcut::Keys(wanted, key) = self else {
            return false;
        };
        let (_, elsewhere, mac) = KEYS[key];
        let own = if cfg!(target_os = "macos") {
            mac
        } else {
            elsewhere
        };
        wanted == held && own == place
    }
}

fn join(held: Held, names: [String; 4], key: String) -> String {
    let down = [held.ctrl, held.alt, held.shift, held.cmd];
    let names = names.into_iter().zip(down);
    let mut parts: Vec<String> = names.filter(|n| n.1).map(|n| n.0).collect();
    parts.push(key);
    parts.join("+")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    /// turn Vietnamese typing on or off now, and keep the key from the app
    Toggle,
    /// the key is still down and repeats: only keep it from the app
    Repeat,
}

/// Tells the first press of a combination from its repeats
#[derive(Default)]
pub(super) struct Presses {
    /// when the latest press came, while the key is down
    down: Option<u128>,
    released: Option<u128>,
}

impl Presses {
    pub fn press(&mut self, shortcut: Shortcut, held: Held, place: u32, ms: u128) -> Option<Press> {
        if !shortcut.matches(held, place) {
            return None;
        }
        // the release may have gone elsewhere, so a press long after the last one is new
        let repeats = self.down.is_some_and(|last| ms - last < REPEAT_MS)
            || self.released.is_some_and(|at| ms - at < SAME_MOMENT_MS);
        self.down = Some(ms);
        Some(if repeats {
            Press::Repeat
        } else {
            Press::Toggle
        })
    }

    /// Any key was released
    #[allow(dead_code)] // macOS marks repeats itself
    pub fn release(&mut self, ms: u128) {
        if self.down.take().is_some() {
            self.released = Some(ms);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_wrote() {
        for id in [
            "ctrl+shift",
            "tat",
            "alt+z",
            "ctrl+space",
            "ctrl+alt+shift+cmd+k",
            "ctrl+shift+v",
            "ctrl+`",
            "cmd+1",
            "f9",
            "shift+f9",
        ] {
            assert_eq!(Shortcut::parse(id).map(Shortcut::id).as_deref(), Some(id));
        }
        for id in [
            "",
            "+",
            "z",
            "shift+z",
            "space",
            "shift+space",
            "1",
            "ctrl+c",
            "cmd+c",
            "alt+f4",
            "alt",
            "ctrl+alt",
            "alt+?",
            "hyper+z",
            "ctrl+shift+",
        ] {
            assert_eq!(Shortcut::parse(id), None, "{id}");
        }
        let label = |id| Shortcut::parse(id).unwrap().label();
        assert_eq!(label("ctrl+shift+space"), "Ctrl+Shift+Space");
        assert_eq!(label("ctrl+shift+f9"), "Ctrl+Shift+F9");
        assert_eq!(label("tat"), "");
    }

    #[test]
    fn every_key_has_its_own_place() {
        for (i, a) in KEYS.iter().enumerate() {
            for b in &KEYS[i + 1..] {
                assert!(a.0 != b.0 && a.1 != b.1 && a.2 != b.2, "{} {}", a.0, b.0);
            }
        }
    }

    #[test]
    fn a_held_key_counts_once() {
        let alt = Held {
            alt: true,
            ..Held::default()
        };
        let place = if cfg!(target_os = "macos") { 6 } else { 44 };
        let shortcut = Shortcut::parse("alt+z").unwrap();
        let mut p = Presses::default();
        assert_eq!(p.press(shortcut, Held::default(), place, 0), None);
        assert_eq!(p.press(shortcut, alt, place + 1, 0), None);
        assert_eq!(p.press(shortcut, alt, place, 0), Some(Press::Toggle));
        assert_eq!(p.press(shortcut, alt, place, 1000), Some(Press::Repeat));
        assert_eq!(p.press(shortcut, alt, place, 1030), Some(Press::Repeat));
        p.release(1060);
        assert_eq!(p.press(shortcut, alt, place, 1060), Some(Press::Repeat));
        p.release(1090);
        assert_eq!(p.press(shortcut, alt, place, 1200), Some(Press::Toggle));
        // no release seen
        assert_eq!(p.press(shortcut, alt, place, 3000), Some(Press::Toggle));
    }
}
