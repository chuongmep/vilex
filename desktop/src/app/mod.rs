//! The part shared by the three systems: state, settings, menu, and how to read a key.

#[cfg(any(windows, target_os = "macos", test))]
mod browser;
#[cfg(any(target_os = "macos", test))]
mod carrier;
mod config;
#[cfg(any(windows, target_os = "macos"))]
mod icon;
mod item;
mod remote;
mod shortcut;
mod taps;
#[cfg(test)]
mod tests;
mod vim;

#[cfg(any(windows, target_os = "macos"))]
pub use browser::is_browser;
#[cfg(any(windows, target_os = "macos"))]
pub use browser::CLEAR;
#[cfg(target_os = "macos")]
pub use browser::{is_firefox, is_page, needs_clear, one_letter_a_key};
#[cfg(target_os = "macos")]
pub use carrier::carrier;
pub use config::{config_dir, Config};
#[cfg(any(windows, target_os = "macos"))]
pub use icon::icon_at;
pub use item::Item;
pub use shortcut::{Held, Press, Shortcut};
pub use taps::{is_jetbrains, Mod, Tap, DOUBLE_MS};
pub use vim::toggle as toggle_vim;

use config::Stamp;
use shortcut::Presses;
use std::{cell::RefCell, path::PathBuf, time::Instant};
use taps::Taps;
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::{is_word, simulate, Edit, Kind, Typer},
};
use vim::Vim;

pub static MODEL: &[u8] = include_bytes!("../../../model/ship.bin");

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Backspace,
    /// Enter, Tab
    Close,
    /// the arrow keys, alone
    Left,
    Right,
    /// a key or the mouse moved the cursor elsewhere
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Viet,
    /// typing English, no marks added
    Off,
    Paused,
}

pub struct App {
    engine: Engine,
    pub typer: Typer,
    taps: Taps,
    /// presses of the shortcut that the user chose
    presses: Presses,
    clock: Instant,
    /// tests move the clock forward by this many milliseconds instead of sleeping
    #[cfg(test)]
    waited: u128,
    config: Config,
    /// time marks of the files when last read or written
    seen: Stamp,
    /// a word was changed and is not on disk yet
    dirty: bool,
    /// the computer is using its own input method, such as Pinyin
    yielded: bool,
    /// when a word lost its first letters, if nothing was typed since
    lost: Option<(u128, &'static str)>,
    /// a click, a shortcut or an arrow key moved the cursor, maybe into a word on screen, and nothing was typed since
    moved: bool,
    /// text that the word being typed seems to go on with, until the screen shows that it is real
    doubt: Option<Doubt>,
    /// the last key changed the text and never reached the app
    took_key: bool,
    /// the app in front opens something when Shift or Ctrl is tapped twice
    double_taps: bool,
    /// the switch key was tapped in such an app: the word changes unless a second tap follows
    waiting: bool,
    /// the last app that was in front, not counting Vilex itself
    front: Option<FrontApp>,
    /// that app gets the keys now
    in_front_app: bool,
    vim: Vim,
}

/// What the app told before the first letter of a word that joins other letters. An empty chat box may tell its hint,
/// Write a message, as if it were text, and the hint goes away with the first letter
struct Doubt {
    before: String,
    after: String,
    /// letters typed since then
    typed: String,
}

impl Doubt {
    fn new(before: &str, after: &str) -> Option<Doubt> {
        let joins = before.ends_with(is_word) || after.starts_with(is_word);
        joins.then(|| Doubt {
            before: before.into(),
            after: after.into(),
            typed: String::new(),
        })
    }

    /// How much of the letters typed the app shows, in bytes, and whether the text is still around them.
    /// None: it shows none of them yet
    fn check(&self, before: &str, after: &str) -> Option<(usize, bool)> {
        if before == self.before {
            return None;
        }
        // an app may tell the latest letters a little later
        let ends = self.typed.char_indices().map(|(at, c)| at + c.len_utf8());
        let (shown, left) = ends
            .rev()
            .find_map(|end| Some((end, before.strip_suffix(&self.typed[..end])?)))?;
        // apps tell a limited length, so the start may be cut off
        let same = left.is_empty() == self.before.is_empty() && self.before.ends_with(left);
        let is_same_word = after
            .chars()
            .take_while(|c| is_word(*c))
            .eq(self.after.chars().take_while(|c| is_word(*c)));
        Some((shown, same && is_same_word))
    }
}

/// An app on this computer
pub struct FrontApp {
    /// executable name on Windows, app identifier on macOS
    pub id: String,
    /// shown in the menu
    pub name: String,
}

impl App {
    pub fn load() -> App {
        let mut app = App::at(config_dir());
        app.vim.title = crate::os::window_title;
        vim::update();
        // a pause only lasts until the next launch
        if app.config.paused {
            app.config.paused = false;
            app.config.save();
            app.seen = app.config.stamp();
        }
        app
    }

    fn at(dir: Option<PathBuf>) -> App {
        let engine = Engine::new(Model::load_static(MODEL).expect("mô hình đi kèm bị hỏng"));
        let mut app = App {
            engine,
            typer: Typer::tail(),
            taps: Taps::default(),
            presses: Presses::default(),
            clock: Instant::now(),
            #[cfg(test)]
            waited: 0,
            vim: Vim::at(dir.clone()),
            config: Config::at(dir),
            seen: Stamp::default(),
            dirty: false,
            yielded: false,
            lost: None,
            moved: false,
            doubt: None,
            took_key: false,
            double_taps: false,
            waiting: false,
            front: None,
            in_front_app: false,
        };
        app.apply();
        if let Some(digits) = app.config.digits {
            app.engine.expect_digits(digits);
        }
        app
    }

    /// Passes the current settings to the word guesser
    fn apply(&mut self) {
        self.engine.guess = self.config.guess;
        self.engine.new_style = self.config.new_style;
        self.engine.method = self.config.method;
        self.engine.fixed.clear();
        for (raw, text) in &self.config.words {
            self.engine.fix(raw, text);
        }
        self.typer.shorthand = self.config.shorthand.clone();
        self.seen = self.config.stamp();
    }

    /// Reads again if the settings window just changed a file. true: something changed
    #[allow(dead_code)]
    pub fn sync(&mut self) -> bool {
        if self.dirty || self.config.stamp() == self.seen {
            return false;
        }
        self.forgetting("settings file changed");
        self.config.reload();
        self.apply();
        self.typer.forget();
        true
    }

    /// Writes newly changed words to disk, if any
    pub fn save_words(&mut self) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        // the settings window may have removed words: take the new list, then add exactly the word just changed
        let last = self.engine.fixed.last().cloned();
        if self.config.stamp() != self.seen {
            self.config.reload();
            self.apply();
        }
        if let Some((raw, text, _)) = last {
            self.engine.fix(&raw, &text);
        }
        self.config.words = self
            .engine
            .fixed
            .iter()
            .map(|(raw, text, _)| (raw.clone(), text.clone()))
            .collect();
        self.config.save_words();
        self.seen = self.config.stamp();
    }

    /// Remembers how marks are typed for the next launch. Writes only when that changes, which is rare
    fn save_habit(&mut self) {
        let digits = self.engine.types_digits();
        if digits.is_some() && digits != self.config.digits {
            self.config.digits = digits;
            self.config.save_habit();
        }
    }

    /// Adds a line to the diagnostic log, if the user turned it on. Never pass keys or text here
    pub fn diagnose(&self, line: &str) {
        self.config.diagnose(line);
    }

    /// About to forget the text around the cursor. Only worth a line in the middle of a word:
    /// va, forget, f leaves vaf on screen
    pub fn forgetting(&mut self, reason: &str) {
        self.moved = true;
        self.doubt = None;
        if self.typer.cur.is_some() {
            self.lost = Some((self.now(), "forgetting"));
            self.diagnose(&format!("forgot in the middle of a word: {reason}"));
        }
    }

    /// The word is over and later letters do not go on with it. After Esc they are commands: Vim waits a moment before it
    /// leaves Insert mode, and until then Z looks like a letter of the last word
    pub fn ends_word(&mut self) {
        self.typer.forget();
        self.lost = None;
        self.moved = false;
        self.doubt = None;
    }

    /// Letters typed after a loss join letters on screen that Vilex does not know: pha, forget, an leaves phaan.
    /// The time tells an accidental click while typing from someone who came back to fix a word
    fn typed_after_loss(&mut self, c: char, now: u128) {
        let Some((at, what)) = self.lost.take() else {
            return;
        };
        if is_word(c) {
            self.diagnose(&format!("typed on {} ms after {what}", now - at));
        }
    }

    /// This key goes on with a word that is on screen but that Vilex forgot or never saw:
    /// the f of vaf after a click, an after deleting back to pha, or a click into a finished word to correct it.
    /// Or that word may have been the hint of an empty box, and the screen can tell by now
    pub fn needs_word(&self, key: Key) -> bool {
        let elsewhere = !self.typer.is_at_end() && !self.typer.is_in_word();
        (self.lost.is_some() || self.moved || elsewhere || self.doubt.is_some())
            && self.mode() == Mode::Viet
            && matches!(key, Key::Char(c) if is_word(c))
    }

    /// Takes up the word at the cursor again, from the text before and after it. None: the app does not tell
    pub fn take_up(&mut self, around: Option<(&str, &str)>) {
        self.moved = false;
        // browsers turn the space before the cursor into one that does not break, and back, as letters come
        let plain = |text: &str| text.replace('\u{a0}', " ");
        let around = around.map(|(before, after)| (plain(before), plain(after)));
        let around = around.as_ref().map(|(a, b)| (a.as_str(), b.as_str()));
        if let Some(doubt) = self.doubt.take() {
            let told = around
                .and_then(|(before, after)| Some((before, after, doubt.check(before, after)?)));
            match told {
                Some((before, after, (shown, false))) => {
                    self.diagnose("the text before the word was only a hint");
                    self.typer.forget();
                    self.read_word(&format!("{before}{}", &doubt.typed[shown..]), after);
                }
                Some(_) => {}
                None => self.doubt = Some(doubt),
            }
            return;
        }
        // VS Code always reports an empty box, and an app may leave out what follows the cursor. What Vilex typed there is
        // better known
        let around = around.filter(|(before, after)| {
            let known = self.typer.before_cursor();
            let same = known
                .iter()
                .rev()
                .zip(before.chars().rev())
                .all(|(a, b)| *a == b);
            known.is_empty() || !after.is_empty() || !same || self.typer.is_at_end()
        });
        self.diagnose(match around {
            Some(_) => "looked at the word on screen",
            None => "the app does not tell which word is on screen",
        });
        let Some((before, after)) = around else {
            return;
        };
        self.doubt = Doubt::new(before, after);
        self.read_word(before, after);
    }

    fn read_word(&mut self, before: &str, after: &str) {
        // the text may start inside a word, which is no word to go on with
        let whole = before.find(char::is_whitespace);
        let before = &before[whole.unwrap_or(0)..];
        self.typer.forget();
        let mut text: Vec<char> = before.chars().collect();
        let cursor = text.len();
        text.extend(after.chars().take_while(|c| is_word(*c)));
        self.typer.set(text, cursor);
    }

    /// English interface
    pub fn english(&self) -> bool {
        self.config.english
    }

    pub fn mode(&self) -> Mode {
        if self.config.paused || self.yielded || self.is_skipping() {
            Mode::Paused
        } else if self.config.on {
            Mode::Viet
        } else {
            Mode::Off
        }
    }

    /// The system reports that another input method takes the keys. true: this just changed
    #[allow(dead_code)]
    pub fn yield_to_system(&mut self, on: bool) -> bool {
        if self.yielded == on {
            return false;
        }
        self.diagnose(if on {
            "input source: another input method"
        } else {
            "input source: plain keyboard"
        });
        self.typer.forget();
        self.taps = Taps::default();
        self.yielded = on;
        true
    }

    /// Another app came to the front. None: a window of Vilex itself, where typing always works.
    /// true: Vilex just turned on or off because of it
    #[allow(dead_code)] // IBus does not tell which app is in front
    pub fn enter_app(&mut self, app: Option<FrontApp>) -> bool {
        let before = self.mode();
        // what Vim wrote until now is about the app that was in front
        self.follow_vim();
        self.in_front_app = app.is_some();
        if let Some(app) = app {
            self.vim.enter(&app.id);
            self.double_taps = is_jetbrains(&app.id);
            self.waiting = false;
            self.front = Some(app);
        }
        let changed = self.mode() != before;
        // macOS reports the app a moment late, so a word may already be underway: forget it only if needed
        if changed {
            self.forgetting("Vilex turned on or off for this app");
            self.typer.forget();
            self.taps = Taps::default();
        }
        changed
    }

    /// Vilex is off in the app that gets the keys now: the user chose so, or it shows another computer
    pub fn is_skipping(&self) -> bool {
        self.in_front_app && self.skips_front()
    }

    /// The app that gets the keys, None if the system does not tell
    fn key_app(&self) -> Option<&str> {
        let front = self.front.as_ref().filter(|_| self.in_front_app);
        front.map(|app| app.id.as_str())
    }

    fn follow_vim(&mut self) {
        let front = self.front.as_ref().filter(|_| self.in_front_app);
        if self.vim.follow(front.map(|app| app.id.as_str())) {
            self.typer.forget();
        }
    }

    /// Vim gets this key and reads it as a command: dd, ciw, :w
    pub fn is_vim_command(&mut self, key: Key) -> bool {
        let front = self.front.as_ref().filter(|_| self.in_front_app);
        let front = front.map(|app| app.id.as_str());
        if self.vim.wait(front) {
            self.typer.forget();
        }
        let yes = self.vim.takes(front);
        if yes {
            self.vim.read(key);
        }
        yes
    }

    /// Esc is about to reach the app: the word is over, and in Vim commands follow
    pub fn escape(&mut self) {
        self.follow_vim();
        self.vim.escape();
        self.ends_word();
    }

    /// The keys go to another window or box from now on
    #[cfg(target_os = "linux")]
    pub fn leave_box(&mut self) {
        self.vim.leave();
    }

    /// The next key is text in the app in front, and Vilex is on there
    #[cfg(windows)]
    pub fn types_here(&mut self) -> bool {
        self.follow_vim();
        self.mode() == Mode::Viet && !self.vim.takes(self.key_app())
    }

    fn skips_front(&self) -> bool {
        let front = self.front.as_ref();
        front.is_some_and(|app| self.config.skips(&app.id))
    }

    /// Text of this menu item, with the name of the app in front where there is one
    pub fn label(&self, item: Item) -> String {
        match &self.front {
            Some(app) if item == Item::SkipApp && self.english() => {
                format!("Turn off in {}", app.name)
            }
            Some(app) if item == Item::SkipApp => format!("Tắt trong {}", app.name),
            _ => {
                let label = item.label(self.english());
                let shortcut = self.config.shortcut.label();
                if matches!(item, Item::On | Item::English) && !shortcut.is_empty() {
                    format!("{label} ({shortcut})")
                } else {
                    label.into()
                }
            }
        }
    }

    /// Whether this item has a check mark
    pub fn checked(&self, item: Item) -> bool {
        let c = &self.config;
        let is = |method| c.on && !c.paused && c.method == method;
        match item {
            Item::Mix => is(Method::Mix),
            Item::Telex => is(Method::Telex),
            Item::Vni => is(Method::Vni),
            Item::English => !c.on && !c.paused,
            Item::On => c.on && !c.paused,
            Item::Pause => c.paused,
            Item::Guess => c.guess,
            Item::NewStyle => c.new_style,
            Item::CtrlSwitch => c.ctrl_switch,
            Item::SkipApp => self.skips_front(),
            Item::Vim => vim::is_installed(),
            _ => false,
        }
    }

    /// Switches an on or off setting and saves it
    pub fn toggle(&mut self, item: Item) {
        if item == Item::Vim {
            vim::toggle();
            return;
        }
        self.sync();
        self.save_words();
        self.typer.forget();
        match &self.front {
            Some(app) if item == Item::SkipApp => self.config.toggle_app(&app.id),
            _ => self.config.toggle(item),
        }
        self.config.save();
        self.apply();
    }

    /// Milliseconds since the start
    fn now(&self) -> u128 {
        let ms = self.clock.elapsed().as_millis();
        #[cfg(test)]
        let ms = ms + self.waited;
        ms
    }

    /// Shift or Ctrl was just pressed or released
    pub fn mod_key(&mut self, modifier: Mod, down: bool) -> Option<Tap> {
        // Shift and Ctrl+Shift are special keys in many other input methods
        if self.mode() == Mode::Paused {
            self.taps = Taps::default();
            return None;
        }
        let ms = self.now();
        if down {
            self.taps.down(modifier, ms);
            // the second tap belongs to the app, and so did the first
            if std::mem::take(&mut self.waiting) {
                self.diagnose("switch key ignored: tapped twice");
                self.taps.interrupt();
            }
            return None;
        }
        let switch = if self.config.ctrl_switch {
            Mod::Ctrl
        } else {
            Mod::Shift
        };
        let tap = self.taps.up(modifier, ms, switch);
        if tap == Some(Tap::Toggle) && self.config.shortcut != Shortcut::CtrlShift {
            return None;
        }
        if tap == Some(Tap::Switch) && self.taps.is_brush() {
            self.diagnose("switch key ignored: pressed while still typing");
            return None;
        }
        if tap == Some(Tap::Switch) && self.double_taps {
            self.waiting = true;
            return Some(Tap::Wait);
        }
        tap
    }

    /// The app in front has shortcuts such as Shift twice. enter_app finds this out where the system tells the app
    #[cfg(target_os = "linux")]
    pub fn expect_double_taps(&mut self, app: &str) {
        self.double_taps = is_jetbrains(app);
        self.waiting = false;
    }

    /// DOUBLE_MS after Tap::Wait: no second tap came, so the word changes now
    pub fn switch_after_wait(&mut self) -> Option<Edit> {
        std::mem::take(&mut self.waiting)
            .then(|| self.switch())
            .flatten()
    }

    /// Shift or Ctrl pressed or released while Alt, Cmd or Super is held: a shortcut, not a tap
    pub fn mod_key_in_shortcut(&mut self, modifier: Mod, down: bool) {
        self.mod_key(modifier, down);
        self.not_a_tap();
    }

    /// A key went down with these modifiers held. None: it is not the shortcut the user chose.
    /// place: scan code on Windows, key code on Linux and macOS
    pub fn press_shortcut(&mut self, held: Held, place: u32) -> Option<Press> {
        if self.mode() == Mode::Paused {
            return None;
        }
        let ms = self.now();
        let press = self.presses.press(self.config.shortcut, held, place, ms);
        if press.is_some() {
            self.not_a_tap();
        }
        press
    }

    /// Any key other than Shift and Ctrl was released
    #[allow(dead_code)] // macOS marks repeats itself
    pub fn release_key(&mut self) {
        let ms = self.now();
        self.presses.release(ms);
    }

    /// Another key or the mouse came in while Shift or Ctrl was held
    pub fn not_a_tap(&mut self) {
        self.taps.interrupt();
    }

    /// A key was just pressed. None: the app gets the key itself.
    /// Some: block the key and change the text as told (Enter and Tab are sent again after the change)
    pub fn press(&mut self, key: Key) -> Option<Edit> {
        let edit = self.press_now(key);
        self.took_key = edit.is_some();
        self.doubt = match (self.doubt.take(), key) {
            (Some(mut doubt), Key::Char(c)) if is_word(c) && edit.is_none() => {
                doubt.typed.push(c);
                Some(doubt)
            }
            _ => None,
        };
        edit
    }

    /// macOS repeats the letter that is still held. None: handle it like a press. true: keep it from the app.
    /// Many apps on macOS show a list of accents instead of more letters, so only the screen tells what came of it
    #[allow(dead_code)] // the other systems do not mark repeats
    pub fn repeat(&mut self, key: Key) -> Option<bool> {
        let is_letter = matches!(key, Key::Char(c) if is_word(c));
        if !is_letter || self.mode() != Mode::Viet || self.vim.takes(self.key_app()) {
            return None;
        }
        // the app never saw the f of và, and a second one would bring back vaf
        if self.took_key {
            return Some(true);
        }
        self.forgetting("a letter was held");
        self.typer.forget();
        Some(false)
    }

    fn press_now(&mut self, key: Key) -> Option<Edit> {
        // still waiting for a second tap: change the word first, in one go with this key
        let switched = match key {
            Key::Char(_) | Key::Backspace | Key::Close => self.switch_after_wait(),
            _ => None,
        };
        self.waiting = false;
        let edit = self.press_alone(key);
        let Some(switched) = switched else {
            return edit;
        };
        let edit = edit.unwrap_or_else(|| match key {
            Key::Char(c) => Edit {
                delete: 0,
                insert: c.into(),
            },
            Key::Backspace => Edit {
                delete: 1,
                insert: String::new(),
            },
            _ => Edit {
                delete: 0,
                insert: String::new(),
            },
        });
        Some(switched.then(edit))
    }

    fn press_alone(&mut self, key: Key) -> Option<Edit> {
        let now = self.now();
        self.taps.key(now);
        if self.mode() != Mode::Viet {
            return None;
        }
        if self.is_vim_command(key) {
            self.ends_word();
            return None;
        }
        match key {
            Key::Char(c) => {
                self.moved = false;
                self.typed_after_loss(c, now);
                if !is_word(c) {
                    self.save_words();
                }
                let edit = self.typer.edit_key(&mut self.engine, c);
                if !is_word(c) {
                    self.save_habit();
                }
                let as_typed = edit.delete == 0 && edit.insert.chars().eq([c]);
                (!as_typed).then_some(edit)
            }
            Key::Backspace => {
                let edit = self.typer.edit_backspace();
                if edit.is_none() {
                    self.lost = Some((now, "deleting text it did not see"));
                }
                edit.filter(|e| e.delete != 1 || !e.insert.is_empty())
            }
            Key::Close => {
                self.moved = false;
                self.save_words();
                let edit = self.typer.edit_close(&mut self.engine);
                self.save_habit();
                (!edit.is_empty()).then_some(edit)
            }
            Key::Left | Key::Right => {
                if !self.typer.step(key == Key::Right) {
                    self.forgetting("arrow key");
                    self.typer.forget();
                }
                None
            }
            Key::Other => {
                self.typer.forget();
                None
            }
        }
    }

    /// Changes the last word to its next reading
    pub fn switch(&mut self) -> Option<Edit> {
        self.follow_vim();
        let is_command = self.vim.takes(self.key_app());
        if self.mode() != Mode::Viet || is_command || !self.typer.is_at_end() {
            return None;
        }
        let edit = self.typer.edit_switch(&mut self.engine);
        if edit.is_some() {
            self.diagnose("word changed with the switch key");
        }
        self.dirty |= edit.is_some();
        edit
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Every callback from the operating system runs on the main thread.
/// Do not call the operating system inside f, because it may call back into here
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with_borrow_mut(|app| f(app.get_or_insert_with(App::load)))
}

/// Tries typing with the bundled model: < is backspace, ^ is a tap on Shift
pub fn try_keys(keys: &str) -> String {
    with(|app| simulate(&mut app.engine, Kind::Vilex, keys))
}
