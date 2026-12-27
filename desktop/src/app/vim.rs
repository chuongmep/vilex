//! Vim and Neovim. Their command keys are letters, and nothing outside Vim can see which mode it is in, so a small
//! plugin writes the mode to a file each time it changes. A Vim on another computer cannot reach that file, so there the
//! plugin puts the mode in the title of the terminal.

use super::{config_dir, Key};
use std::{
    fs,
    path::{Path, PathBuf},
    thread::sleep,
    time::{Duration, Instant, SystemTime},
};

const PLUGIN: &str = include_str!("vilex.vim");
const STATE: &str = "vim.txt";
/// Linux rounds the time of a file down by a few ms
#[cfg(any(target_os = "linux", test))]
const ROUNDING: Duration = Duration::from_millis(10);
/// Longest wait for Vim to say that it takes text, from the key that makes it do so. Someone who types fast is quicker
/// than Vim, mostly on Windows. Windows removes a hook that takes over 300 ms
const ANSWER: Duration = Duration::from_millis(150);
/// Vim may keep Esc for up to a second, in case it is the start of a longer key code
const ESCAPE: Duration = Duration::from_millis(1100);
/// A Vim on a slow connection tells its mode at most this long after the key
const FAR: Duration = Duration::from_millis(1000);

/// What the keys are
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Text,
    /// text until Esc
    Insert,
    Commands,
}

/// What Vim last said
pub(super) struct Vim {
    dir: Option<PathBuf>,
    /// time and size of the file when it was read
    seen: Option<(SystemTime, u64)>,
    mode: Mode,
    /// process number of that Vim, 0 if not known
    pid: u32,
    /// the app in front when Vim said so
    app: Option<String>,
    /// Vim just started and has had no command yet. Its window may still have been behind another one
    opened: bool,
    /// what was written before this belongs to a window that was left
    since: Option<SystemTime>,
    /// when Esc was pressed in Insert mode. The keys after it are commands, even if Vim has not said so yet
    escaped: Option<Instant>,
    command: Command,
    /// when a command came that makes Vim take text, and Vim has not said so yet
    starting: Option<Instant>,
    /// Vim did not answer in time and Vilex took the keys as text. When Vim says so at last, that is no news
    guessed: bool,
    /// asks the system for the title of the window that gets the keys
    pub title: fn() -> Option<String>,
    /// the mode in that title, None if there is none. It counts more than the file
    far: Option<Mode>,
    /// Vilex took the keys as text from here on, because the title was late
    far_guess: Option<Instant>,
}

impl Vim {
    pub fn at(dir: Option<PathBuf>) -> Vim {
        Vim {
            dir,
            seen: None,
            mode: Mode::Text,
            pid: 0,
            app: None,
            opened: false,
            since: None,
            escaped: None,
            command: Command::default(),
            starting: None,
            guessed: false,
            title: || None,
            far: None,
            far_guess: None,
        }
    }

    /// Reads the title, and the file if it changed. front: the app that gets the keys, if the system tells.
    /// true: Vim told a mode since the last call, so what was typed before is over
    pub fn follow(&mut self, front: Option<&str>) -> bool {
        // without a name this is a window of Vilex itself, but on Linux it is any app
        let may_ask = front.map_or(cfg!(target_os = "linux"), may_hold_vim);
        let far = may_ask.then(self.title).flatten();
        let far = far.and_then(|title| mode_in(&title));
        let far_before = std::mem::replace(&mut self.far, far);
        if far.is_some() {
            return far != far_before && self.far_changed();
        }
        self.far_guess = None;
        self.follow_file(front) || far_before.is_some()
    }

    /// The title tells another mode. true: what was typed before is over
    fn far_changed(&mut self) -> bool {
        if self.far == Some(Mode::Commands) {
            self.escaped = None;
        }
        let late = self.far_guess.is_some_and(|at| at.elapsed() < FAR);
        if self.far == Some(Mode::Insert) {
            self.far_guess = None;
        }
        !late
    }

    fn follow_file(&mut self, front: Option<&str>) -> bool {
        let before = (self.mode, self.seen);
        let path = self.dir.as_ref().map(|dir| dir.join(STATE));
        let stamp = path.as_ref().and_then(|path| {
            let meta = fs::metadata(path).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        });
        if stamp.is_none() {
            (self.mode, self.seen) = (Mode::Text, None);
        } else if stamp != self.seen {
            let text = path.and_then(|path| fs::read_to_string(path).ok());
            // Vim may be in the middle of writing it: look again at the next key
            if let Some((word, rest)) = text.as_deref().and_then(|t| t.trim().split_once(' ')) {
                let (pid, opened) = match rest.split_once(' ') {
                    Some((pid, word)) => (pid, word == "opened"),
                    None => (rest, false),
                };
                self.opened = opened;
                self.seen = stamp;
                self.mode = match word {
                    "commands" => Mode::Commands,
                    "insert" => Mode::Insert,
                    _ => Mode::Text,
                };
                self.escaped = None;
                self.pid = pid.parse().unwrap_or(0);
                self.app = front.map(String::from);
            }
        }
        if self.mode != Mode::Text && self.pid != 0 && !is_running(self.pid) {
            self.mode = Mode::Text;
        }
        let changed = (self.mode, self.seen) != before;
        let guessed = changed && std::mem::take(&mut self.guessed);
        changed && !(guessed && self.mode == Mode::Insert)
    }

    /// The keys are Vim commands. front: the app that gets them
    pub fn takes(&self, front: Option<&str>) -> bool {
        let escaped = self.escaped.is_some_and(|at| at.elapsed() < ESCAPE);
        let is_command = |mode| mode == Mode::Commands || mode == Mode::Insert && escaped;
        if let Some(mode) = self.far {
            let guessed = self.far_guess.is_some_and(|at| at.elapsed() < FAR);
            return !guessed && is_command(mode);
        }
        let old = |(written, _): (SystemTime, u64)| self.since.is_some_and(|since| written < since);
        is_command(self.mode) && self.app.as_deref() == front && !self.seen.is_some_and(old)
    }

    /// This app comes to the front. A Vim that just started is there, not in the app before it
    pub fn enter(&mut self, app: &str) {
        if self.opened && may_hold_vim(app) {
            self.app = Some(app.into());
        }
    }

    /// Esc is on its way to Vim
    pub fn escape(&mut self) {
        self.escaped = Some(Instant::now());
        self.starting = None;
        self.guessed = false;
        self.far_guess = None;
        self.command = Command::default();
    }

    /// Before the next key: gives Vim time to say that it takes text now, if the last command was o or cw.
    /// true: Vim told a mode, as for follow
    pub fn wait(&mut self, front: Option<&str>) -> bool {
        let mut told = self.follow(front);
        let Some(start) = self.starting.take() else {
            return told;
        };
        while self.takes(front) && start.elapsed() < ANSWER {
            sleep(Duration::from_millis(2));
            told |= self.follow(front);
        }
        if self.takes(front) {
            // Vim may hold Esc and o until yet another key, or Esc only closed a list there. Text follows in both cases
            self.escaped = None;
            if self.far.is_some() {
                self.far_guess = Some(Instant::now());
            } else {
                self.guessed = self.mode == Mode::Insert;
            }
        }
        told
    }

    /// This key goes to Vim as a command
    pub fn read(&mut self, key: Key) {
        // Alt+Tab brings the window of Vim to the front, and it is no command
        self.opened &= !matches!(key, Key::Char(_));
        let starts = self.command.starts_text(key);
        self.starting = starts.then(Instant::now);
    }

    /// IBus does not tell which app is in front, only that the keys go somewhere else from now on. If that is Vim again,
    /// it writes its mode again
    #[cfg(any(target_os = "linux", test))]
    pub fn leave(&mut self) {
        self.since = SystemTime::now().checked_sub(ROUNDING);
    }
}

/// The mode that the plugin put in a title
fn mode_in(title: &str) -> Option<Mode> {
    if title.contains("vim:commands") {
        Some(Mode::Commands)
    } else {
        title.contains("vim:insert").then_some(Mode::Insert)
    }
}

/// The part of a command typed so far, only to know when Vim starts to take text
#[derive(Default)]
struct Command {
    /// c, d and others that wait for what they act on
    operator: Option<char>,
    /// f, r and others, whose next letter is no command
    prefix: Option<char>,
    /// after :, up to Enter
    line: bool,
}

impl Command {
    /// After this key Vim takes text: i, o, cw, ciw, gi, but not the i of diw
    fn starts_text(&mut self, key: Key) -> bool {
        let Key::Char(c) = key else {
            // Backspace may leave the line, but guessing wrong there costs nothing
            self.line &= matches!(key, Key::Backspace);
            (self.operator, self.prefix) = (None, None);
            return false;
        };
        if self.line {
            return false;
        }
        match (self.prefix.take(), self.operator) {
            // the name of a register, and the operator may still come
            (Some('"'), _) => false,
            (Some('g'), None) => "iI".contains(c),
            (Some(_), None) => false,
            (Some(_), Some(operator)) => {
                self.operator = None;
                operator == 'c'
            }
            // a count
            (None, _) if c.is_ascii_digit() => false,
            (None, Some(_)) if "iafFtTg'`[]".contains(c) => {
                self.prefix = Some(c);
                false
            }
            (None, Some(operator)) => {
                self.operator = None;
                operator == 'c'
            }
            (None, None) => {
                match c {
                    ':' => self.line = true,
                    'c' | 'd' | 'y' | '<' | '>' | '=' | '!' => self.operator = Some(c),
                    _ if "fFtTrgzmq@\"'`[]".contains(c) => self.prefix = Some(c),
                    _ => {}
                }
                "iIaAoOsSCR/?".contains(c)
            }
        }
    }
}

/// Terminals, and Vim with a window of its own. app: executable name on Windows, app identifier on macOS
fn may_hold_vim(app: &str) -> bool {
    const NAMES: &[&str] = &[
        "vim",
        "neovide",
        "term",
        "mintty",
        "cmd.exe",
        "powershell",
        "pwsh",
        "conhost",
        "conemu",
        "alacritty",
        "kitty",
        "ghostty",
        "warp",
        "tabby",
        "hyper",
        "bash",
        "wsl",
        "ssh",
        "putty",
        "securecrt",
        "xshell",
    ];
    let app = app.to_lowercase();
    NAMES.iter().any(|name| app.contains(name))
}

/// Places where Vim and Neovim look for plugins
fn places() -> Vec<PathBuf> {
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty());
    let home = var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    let mut places = vec![];
    if let Some(home) = &home {
        // the Vim of Git for Windows uses .vim too
        places.push(home.join(".vim/plugin"));
        if cfg!(windows) {
            places.push(home.join("vimfiles/plugin"));
        }
    }
    let data = if cfg!(windows) {
        var("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("nvim-data"))
    } else {
        let data = var("XDG_DATA_HOME").map(PathBuf::from);
        data.or_else(|| home.map(|home| home.join(".local/share")))
            .map(|dir| dir.join("nvim"))
    };
    places.extend(data.map(|dir| dir.join("site/plugin")));
    places
        .into_iter()
        .map(|dir| dir.join("vilex.vim"))
        .collect()
}

/// The plugin with the place of the file written into it
fn plugin(state: &Path) -> String {
    let path = state.to_string_lossy().replace('\\', "/");
    PLUGIN.replace("@FILE@", &path.replace('\'', "''"))
}

pub fn is_installed() -> bool {
    places().iter().any(|path| path.exists())
}

/// Adds the plugin to Vim and Neovim, or removes it. true: Vim has it now
pub fn toggle() -> bool {
    let Some(state) = config_dir().map(|dir| dir.join(STATE)) else {
        return false;
    };
    if is_installed() {
        for path in places() {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_file(state);
        return false;
    }
    let _ = fs::create_dir_all(state.with_file_name(""));
    for path in places() {
        let _ = fs::create_dir_all(path.with_file_name(""));
        let _ = fs::write(path, plugin(&state));
    }
    is_installed()
}

/// Brings the plugin of an older Vilex up to date
pub fn update() {
    let Some(state) = config_dir().map(|dir| dir.join(STATE)) else {
        return;
    };
    let now = plugin(&state);
    for path in places() {
        if fs::read_to_string(&path).is_ok_and(|old| old != now) {
            let _ = fs::write(path, &now);
        }
    }
}

#[cfg(unix)]
fn is_running(pid: u32) -> bool {
    extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    // signal 0 only asks. A Vim started with sudo answers with another error than one that is gone
    let gone = Some(3); // ESRCH
    unsafe { kill(pid as i32, 0) == 0 || std::io::Error::last_os_error().raw_os_error() != gone }
}

#[cfg(windows)]
fn is_running(pid: u32) -> bool {
    unsafe { crate::os::is_running(pid) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(vim: &Vim, text: &str) {
        fs::write(vim.dir.as_ref().unwrap().join(STATE), text).unwrap();
    }

    #[test]
    fn follows_the_mode() {
        let dir = std::env::temp_dir().join(format!("vilex-vim-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut vim = Vim::at(Some(dir.clone()));
        let own = std::process::id();
        assert!(!vim.follow(None) && !vim.takes(None));
        write(&vim, &format!("commands {own}\n"));
        assert!(vim.follow(Some("terminal")));
        assert!(vim.takes(Some("terminal")));
        // the browser still types Vietnamese
        assert!(!vim.takes(Some("browser")));
        // half-written
        write(&vim, "");
        assert!(!vim.follow(Some("terminal")) && vim.takes(Some("terminal")));
        write(&vim, &format!("text {own}\n"));
        assert!(vim.follow(Some("terminal")) && !vim.takes(Some("terminal")));
        // left the window, came back, and Vim says it again
        write(&vim, &format!("commands {own}\n"));
        vim.follow(None);
        assert!(vim.takes(None));
        std::thread::sleep(3 * ROUNDING);
        vim.leave();
        assert!(!vim.takes(None));
        write(&vim, &format!("commands  {own}\n"));
        vim.follow(None);
        assert!(vim.takes(None));
        // a Vim that was killed says nothing any more
        write(&vim, "commands 2147483646\n");
        vim.follow(None);
        assert!(!vim.takes(None));
        let _ = fs::remove_dir_all(dir);
    }

    /// Vim starts slowly, and says its mode while its window is still behind another one
    #[test]
    fn finds_the_window_of_a_new_vim() {
        let dir = std::env::temp_dir().join(format!("vilex-vim-new-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut vim = Vim::at(Some(dir.clone()));
        let d = Key::Char('d');
        write(&vim, "commands 0 opened\n");
        vim.follow(Some("explorer.exe"));
        // Alt of Alt+Tab
        vim.read(Key::Other);
        vim.enter("notepad.exe");
        assert!(!vim.takes(Some("notepad.exe")) && !vim.takes(Some("mintty.exe")));
        vim.enter("mintty.exe");
        assert!(vim.takes(Some("mintty.exe")));
        // it got a command there, so it is not in the next window
        vim.read(d);
        vim.enter("WindowsTerminal.exe");
        assert!(vim.takes(Some("mintty.exe")) && !vim.takes(Some("WindowsTerminal.exe")));
        // a change of mode is always about the app in front
        write(&vim, "commands 0\n");
        vim.follow(Some("Code.exe"));
        vim.enter("WindowsTerminal.exe");
        assert!(vim.takes(Some("Code.exe")) && !vim.takes(Some("WindowsTerminal.exe")));
        let _ = fs::remove_dir_all(dir);
    }

    /// Which keys of these commands make Vim take text, marked with a star
    #[test]
    fn commands_that_start_text() {
        for want in [
            "i*", "a*", "o*", "3o*", "cw*", "ciw*", "cfx*", "cc*", "c2w*", "gi*", "/*", "C*",
            "\"ac$*", "dd", "diw", "yap", "dfi", "fi", "ra", "mo", "\"add", "zo", "gg", "jjj",
            ":s/a/io/", "ddo*",
        ] {
            let mut command = Command::default();
            let mut got = String::new();
            for c in want.chars().filter(|&c| c != '*') {
                got.push(c);
                if command.starts_text(Key::Char(c)) {
                    got.push('*');
                }
            }
            assert_eq!(got, want);
        }
    }

    #[test]
    fn path_in_the_plugin() {
        let text = plugin(Path::new(r"C:\Users\O'Hara\vilex\vim.txt"));
        assert!(text.contains("let s:file = 'C:/Users/O''Hara/vilex/vim.txt'"));
    }
}
