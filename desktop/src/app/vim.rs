//! Vim and Neovim. Their command keys are letters, and nothing outside Vim can see which mode it is in, so a small
//! plugin writes the mode to a file each time it changes.

use super::config_dir;
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

const PLUGIN: &str = include_str!("vilex.vim");
const STATE: &str = "vim.txt";
/// Linux rounds the time of a file down by a few ms
#[cfg(any(target_os = "linux", test))]
const ROUNDING: std::time::Duration = std::time::Duration::from_millis(10);

/// What Vim last said
#[derive(Default)]
pub(super) struct Vim {
    dir: Option<PathBuf>,
    /// time and size of the file when it was read
    seen: Option<(SystemTime, u64)>,
    /// the keys are commands now
    commands: bool,
    /// process number of that Vim, 0 if not known
    pid: u32,
    /// the app in front when Vim said so
    app: Option<String>,
    /// what was written before this belongs to a window that was left
    since: Option<SystemTime>,
}

impl Vim {
    pub fn at(dir: Option<PathBuf>) -> Vim {
        Vim {
            dir,
            ..Vim::default()
        }
    }

    /// Reads the file if it changed. front: the app that gets the keys, if the system tells.
    /// true: Vim told a mode since the last call, so what was typed before is over
    pub fn follow(&mut self, front: Option<&str>) -> bool {
        let before = (self.commands, self.seen);
        let path = self.dir.as_ref().map(|dir| dir.join(STATE));
        let stamp = path.as_ref().and_then(|path| {
            let meta = fs::metadata(path).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        });
        if stamp.is_none() {
            (self.commands, self.seen) = (false, None);
        } else if stamp != self.seen {
            let text = path.and_then(|path| fs::read_to_string(path).ok());
            // Vim may be in the middle of writing it: look again at the next key
            if let Some((word, pid)) = text.as_deref().and_then(|t| t.trim().split_once(' ')) {
                self.seen = stamp;
                self.commands = word == "commands";
                self.pid = pid.parse().unwrap_or(0);
                self.app = front.map(String::from);
            }
        }
        if self.commands && self.pid != 0 && !is_running(self.pid) {
            self.commands = false;
        }
        (self.commands, self.seen) != before
    }

    /// The keys are Vim commands. front: the app that gets them
    pub fn takes(&self, front: Option<&str>) -> bool {
        let old = |(written, _): (SystemTime, u64)| self.since.is_some_and(|since| written < since);
        self.commands && self.app.as_deref() == front && !self.seen.is_some_and(old)
    }

    /// IBus does not tell which app is in front, only that the keys go somewhere else from now on. If that is Vim again,
    /// it writes its mode again
    #[cfg(any(target_os = "linux", test))]
    pub fn leave(&mut self) {
        self.since = SystemTime::now().checked_sub(ROUNDING);
    }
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

    #[test]
    fn path_in_the_plugin() {
        let text = plugin(Path::new(r"C:\Users\O'Hara\vilex\vim.txt"));
        assert!(text.contains("let s:file = 'C:/Users/O''Hara/vilex/vim.txt'"));
    }
}
