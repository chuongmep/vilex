//! Settings, changed words and shorthand, stored in three text files.
//! The input method and the settings window are two processes that talk through these files.

use super::{remote::is_remote, Item, Shortcut};
use std::{fs, io::Write, path::PathBuf, time::SystemTime};
use vilex_core::{engine::Method, typer::is_word};

const SETTINGS: &str = "cai-dat.txt";
const WORDS: &str = "tu-da-doi.txt";
const SHORTHAND: &str = "go-tat.txt";
/// How this person types marks, telex or vni, so that the first word after a restart is read the right way
const HABIT: &str = "thoi-quen.txt";
/// Mark of the settings window that is open
const WINDOW: &str = "cua-so.txt";

/// Diagnostic log, written only if the user created this file
const DIAGNOSTICS: &str = "chan-doan.txt";
/// The log stops growing at this many bytes
const DIAGNOSTICS_MAX: u64 = 64 * 1024;

/// Longest short word and longest text of the shorthand list, in letters
const MAX_SHORT: usize = 20;
const MAX_TEXT: usize = 300;

/// Modification time, size and file number of SETTINGS, WORDS and SHORTHAND
pub(super) type Stamp = [Option<(SystemTime, u64, u64)>; 3];

/// What is on disk
pub struct Config {
    /// false: typing English, no marks added
    pub on: bool,
    /// the method when turned on: Mix, Telex or VNI
    pub method: Method,
    /// steps aside completely for other input methods, only until the next launch
    pub paused: bool,
    /// the window is expanded
    pub wide: bool,
    /// English interface
    pub english: bool,
    pub guess: bool,
    pub new_style: bool,
    pub ctrl_switch: bool,
    /// turns Vietnamese typing on or off
    pub shortcut: Shortcut,
    /// raw keys and chosen text, oldest first
    pub words: Vec<(String, String)>,
    /// short words and the text they stand for, oldest first
    pub shorthand: Vec<(String, String)>,
    /// apps where Vilex stays off: executable name on Windows, app identifier on macOS
    pub skipped: Vec<String>,
    /// apps for another computer where Vilex works all the same, see remote.rs
    pub kept: Vec<String>,
    /// marks are typed as digits. None: not known yet
    pub digits: Option<bool>,
    dir: Option<PathBuf>,
}

impl Config {
    pub fn load() -> Config {
        Config::at(config_dir())
    }

    pub(super) fn at(dir: Option<PathBuf>) -> Config {
        let mut config = Config {
            on: true,
            method: Method::Mix,
            paused: false,
            wide: false,
            english: false,
            guess: false,
            new_style: false,
            ctrl_switch: false,
            shortcut: Shortcut::CtrlShift,
            words: vec![],
            shorthand: vec![],
            skipped: vec![],
            kept: vec![],
            digits: None,
            dir,
        };
        config.read_settings(&config.read(SETTINGS));
        config.words = config.read_pairs(WORDS);
        config.shorthand = config.read_pairs(SHORTHAND);
        config.digits = match config.read(HABIT).trim() {
            "telex" => Some(false),
            "vni" => Some(true),
            _ => None,
        };
        config
    }

    /// Reads again from disk
    pub(super) fn reload(&mut self) {
        *self = Config::at(self.dir.take());
    }

    /// Empty if there is no file yet
    fn read(&self, file: &str) -> String {
        let path = self.dir.as_ref().map(|dir| dir.join(file));
        path.and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_default()
    }

    /// Each line is a key, a tab and a text
    fn read_pairs(&self, file: &str) -> Vec<(String, String)> {
        let text = self.read(file);
        let pairs = text.lines().filter_map(|line| line.split_once('\t'));
        pairs.map(|(a, b)| (a.into(), b.into())).collect()
    }

    fn write_pairs(&self, file: &str, pairs: &[(String, String)]) {
        let line = |(a, b): &(String, String)| format!("{a}\t{b}\n");
        self.write(file, pairs.iter().map(line).collect());
    }

    /// Each line is key=value. Unknown keys are skipped
    fn read_settings(&mut self, text: &str) {
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            let on = value == "1";
            match key.trim() {
                "kieu-go" => {
                    self.method = match value {
                        "telex" => Method::Telex,
                        "vni" => Method::Vni,
                        _ => Method::Mix,
                    }
                }
                "bat" => self.on = on,
                "tam-dung" => self.paused = on,
                "mo-rong" => self.wide = on,
                "tieng-anh" => self.english = on,
                // old versions wrote the key tu-them-dau and had it on by default,
                // so the key was renamed to give everyone the new default, off
                "doan-dau" => self.guess = on,
                "kieu-moi" => self.new_style = on,
                "doi-bang-ctrl" => self.ctrl_switch = on,
                "phim-bat-tat" => {
                    self.shortcut = Shortcut::parse(value).unwrap_or(Shortcut::CtrlShift)
                }
                // one line for each app
                "bo-qua" if !value.is_empty() => self.skipped.push(value.to_string()),
                "van-go" if !value.is_empty() => self.kept.push(value.to_string()),
                _ => {}
            }
        }
    }

    /// Marks of the files on disk, to know whether the other process just changed them.
    /// Two writes within the same clock tick with the same size leave the modification time unchanged
    /// (Linux rounds to a few ms). Each write renames a new file over the old one, so on Linux
    /// and macOS the inode number always changes
    pub(super) fn stamp(&self) -> Stamp {
        [SETTINGS, WORDS, SHORTHAND].map(|file| {
            let meta = fs::metadata(self.dir.as_ref()?.join(file)).ok()?;
            Some((meta.modified().ok()?, meta.len(), file_id(&meta)))
        })
    }

    /// A menu item was clicked
    pub fn toggle(&mut self, item: Item) {
        match item {
            // turning on while paused starts typing again at once
            Item::On => {
                if std::mem::take(&mut self.paused) {
                    self.on = true
                } else {
                    self.on ^= true
                }
            }
            Item::Pause => self.paused ^= true,
            // choosing a method makes it work at once, even while paused
            Item::Mix | Item::Telex | Item::Vni => {
                (self.on, self.paused) = (true, false);
                self.method = match item {
                    Item::Telex => Method::Telex,
                    Item::Vni => Method::Vni,
                    _ => Method::Mix,
                }
            }
            Item::English => (self.on, self.paused) = (false, false),
            Item::Guess => self.guess ^= true,
            Item::NewStyle => self.new_style ^= true,
            Item::CtrlSwitch => self.ctrl_switch ^= true,
            _ => {}
        }
    }

    /// Whether Vilex stays off in this app
    pub(super) fn skips(&self, id: &str) -> bool {
        let listed = |apps: &[String]| apps.iter().any(|app| app == id);
        listed(&self.skipped) || is_remote(id) && !listed(&self.kept)
    }

    /// Turns Vilex off in this app, or on again
    pub(super) fn toggle_app(&mut self, id: &str) {
        let skip = !self.skips(id);
        self.skipped.retain(|app| app != id);
        self.kept.retain(|app| app != id);
        // only what differs from the default needs a line
        if skip != is_remote(id) {
            let list = if skip {
                &mut self.skipped
            } else {
                &mut self.kept
            };
            list.push(id.into());
        }
    }

    pub fn save(&self) {
        let flags = [
            ("bat", self.on),
            ("doan-dau", self.guess),
            ("kieu-moi", self.new_style),
            ("doi-bang-ctrl", self.ctrl_switch),
            ("tam-dung", self.paused),
            ("mo-rong", self.wide),
            ("tieng-anh", self.english),
        ];
        let mut body: String = flags
            .iter()
            .map(|(key, on)| format!("{key}={}\n", *on as u8))
            .collect();
        body += &format!("kieu-go={}\n", self.method_name());
        body += &format!("phim-bat-tat={}\n", self.shortcut.id());
        for app in &self.skipped {
            body += &format!("bo-qua={app}\n");
        }
        for app in &self.kept {
            body += &format!("van-go={app}\n");
        }
        self.write(SETTINGS, body);
    }

    pub fn save_words(&self) {
        self.write_pairs(WORDS, &self.words);
    }

    /// Adds a short word, or gives it a new text. false: one of the two cannot be used
    pub fn add_shorthand(&mut self, short: &str, text: &str) -> bool {
        // a tab or a new line would break the file
        let text = text.replace(char::is_control, " ");
        let (mut short, text) = (short.trim(), text.trim());
        // Vilex types in its own window too: a short word that is in the list already became its text there
        let old = std::mem::take(&mut self.shorthand);
        if let Some((known, _)) = old.iter().find(|(_, text)| text == short) {
            short = known;
        }
        let fits = |text: &str, most| (1..=most).contains(&text.chars().count());
        let ok = fits(short, MAX_SHORT) && short.chars().all(is_word) && fits(text, MAX_TEXT);
        let new = ok.then(|| (short.to_string(), text.to_string()));
        self.shorthand = old;
        if let Some(new) = new {
            self.shorthand.retain(|(short, _)| *short != new.0);
            self.shorthand.push(new);
        }
        ok
    }

    pub fn save_shorthand(&self) {
        self.write_pairs(SHORTHAND, &self.shorthand);
    }

    /// Never holds keys or text, only one of two words
    pub(super) fn save_habit(&self) {
        if let Some(digits) = self.digits {
            self.write(HABIT, if digits { "vni\n" } else { "telex\n" }.into());
        }
    }

    pub fn method_name(&self) -> &'static str {
        match self.method {
            Method::Telex => "telex",
            Method::Vni => "vni",
            _ => "mix",
        }
    }

    /// Adds a line with the UTC time to the diagnostic log. Does nothing unless the file is there
    pub(super) fn diagnose(&self, line: &str) {
        let Some(dir) = &self.dir else { return };
        let Ok(mut file) = fs::OpenOptions::new()
            .append(true)
            .open(dir.join(DIAGNOSTICS))
        else {
            return;
        };
        if file.metadata().is_ok_and(|m| m.len() >= DIAGNOSTICS_MAX) {
            return;
        }
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let now = now.map_or(0, |t| t.as_secs());
        let (hour, minute, second) = (now / 3600 % 24, now / 60 % 60, now % 60);
        let _ = writeln!(file, "{now} {hour:02}:{minute:02}:{second:02} UTC {line}");
    }

    /// The newest window writes its mark, an older window sees a different one and closes itself
    pub fn claim_window(&self, id: &str) {
        self.write(WINDOW, id.into());
    }

    pub fn owns_window(&self, id: &str) -> bool {
        let path = self.dir.as_ref().map(|dir| dir.join(WINDOW));
        path.and_then(|path| fs::read_to_string(path).ok())
            .is_none_or(|owner| owner == id)
    }

    /// Writes a temporary file and renames it, so the other process never reads a half-written file.
    /// If the disk fails typing still works, only nothing is remembered
    fn write(&self, file: &str, body: String) {
        let Some(dir) = &self.dir else { return };
        let temporary = dir.join(format!("{file}.{}", std::process::id()));
        let mut create_dir = fs::DirBuilder::new();
        let mut open = fs::OpenOptions::new();
        // only the user can read it
        #[cfg(unix)]
        {
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            create_dir.mode(0o700);
            open.mode(0o600);
        }
        let _ = create_dir.recursive(true).create(dir);
        let done = open
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temporary)
            .and_then(|mut f| f.write_all(body.as_bytes()))
            .and_then(|_| fs::rename(&temporary, dir.join(file)));
        if done.is_err() {
            let _ = fs::remove_file(temporary);
        }
    }
}

/// The folder for every file Vilex writes. Each system has its own place
pub fn config_dir() -> Option<PathBuf> {
    let var = |name| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config")))
    };
    base.map(|dir| dir.join("vilex"))
}

#[cfg(unix)]
fn file_id(meta: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::ino(meta)
}

#[cfg(not(unix))]
fn file_id(_: &fs::Metadata) -> u64 {
    // NTFS stores modification times down to 100 ns
    0
}
