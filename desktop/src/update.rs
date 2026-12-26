//! Updates when the user clicks the button. At any other time Vilex never goes online.
//! Uses the same one-command installer, embedded in the executable. It checks the SHA-256 hash before replacing anything.
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::Mutex,
    thread,
};

const PAGE: &str = "https://github.com/chuongmep/vilex/releases/latest";
#[cfg(windows)]
const SCRIPT: &str = include_str!("../../cai.ps1");
#[cfg(not(windows))]
const SCRIPT: &str = include_str!("../../cai.sh");

/// The current step: empty, xem (checking), moi (up to date), cai (installing), mang (offline),
/// chua (no release yet), loi (failed). The settings page reads exactly these words
static STEP: Mutex<&str> = Mutex::new("");

pub fn step() -> &'static str {
    STEP.lock().map_or("", |s| *s)
}

fn set(new: &'static str) {
    if let Ok(mut step) = STEP.lock() {
        *step = new;
    }
}

/// Many clicks still run it only once
pub fn start() {
    {
        let Ok(mut step) = STEP.lock() else { return };
        if matches!(*step, "xem" | "cai") {
            return;
        }
        *step = "xem";
    }
    thread::spawn(|| match latest() {
        Err(problem) => set(problem),
        Ok(version) if !newer(&version, env!("CARGO_PKG_VERSION")) => set("moi"),
        Ok(_) => {
            set("cai");
            if install() {
                done()
            } else {
                set("loi")
            }
        }
    });
}

fn command(name: &str) -> Command {
    let mut command = Command::new(name);
    // CREATE_NO_WINDOW: no black console window
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn output(command: &mut Command) -> Option<String> {
    let output = command.stdout(Stdio::piped()).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Number of the latest version. GitHub redirects the latest address to the page of that release
fn latest() -> Result<String, &'static str> {
    let (curl, null) = if cfg!(windows) {
        ("curl.exe", "NUL")
    } else {
        ("curl", "/dev/null")
    };
    let final_url = output(
        command(curl)
            .args(["-fsSLI", "--max-time", "20", "-o", null])
            .args(["-w", "%{url_effective}", PAGE]),
    );
    if let Some(url) = final_url {
        return tag(&url).ok_or("chua");
    }
    // while the repo is private, only people with access who are signed in to gh can see it
    output(
        command("gh")
            .args(["release", "view", "-R", "chuongmep/vilex"])
            .args(["--json", "tagName", "-q", ".tagName"]),
    )
    .map(|tag| tag.trim_start_matches('v').to_string())
    .ok_or("mang")
}

fn tag(url: &str) -> Option<String> {
    let (_, tag) = url.rsplit_once("/releases/tag/")?;
    Some(tag.trim_start_matches('v').to_string())
}

/// 0.2.0 is newer than 0.1.9, 0.1.0 than 0.1.0-alpha, and 0.1.0-beta.10 than 0.1.0-beta.9.
/// After the hyphen compare as in SemVer: part by part, numeric parts by number and below parts with letters
fn newer(a: &str, b: &str) -> bool {
    let parts = |version: &str| {
        let (numbers, pre) = version.split_once('-').unwrap_or((version, ""));
        let numbers: Vec<u32> = numbers.split('.').map(|x| x.parse().unwrap_or(0)).collect();
        let pre_parts: Vec<(bool, u64, String)> = pre
            .split('.')
            .map(|x| {
                x.parse()
                    .map_or((true, 0, x.to_string()), |n| (false, n, String::new()))
            })
            .collect();
        (numbers, pre.is_empty(), pre_parts)
    };
    parts(a) > parts(b)
}

/// On Windows and macOS the installer stops this process and opens the new version, so this usually does not return
fn install() -> bool {
    let mut shell = if cfg!(windows) {
        command("powershell")
    } else {
        command("sh")
    };
    if cfg!(windows) {
        shell.args(["-NoProfile", "-Command", "-"]);
    }
    // the installer stops Vilex and must outlive it, so it gets its own process group
    #[cfg(target_os = "macos")]
    std::os::unix::process::CommandExt::process_group(&mut shell, 0);
    if let Ok(exe) = std::env::current_exe() {
        shell.env("VILEX_DANG_CHAY", exe);
    }
    let Ok(mut child) = shell.stdin(Stdio::piped()).spawn() else {
        return false;
    };
    let sent = child
        .stdin
        .take()
        .is_some_and(|mut input| input.write_all(SCRIPT.as_bytes()).is_ok());
    child.wait().is_ok_and(|status| status.success()) && sent
}

/// Linux: opens the window of the version just installed, this window makes room by itself
fn done() {
    set("");
    #[cfg(target_os = "linux")]
    if let Ok(mut child) = command("/usr/local/bin/vilex").spawn() {
        let _ = child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        for (a, b) in [
            ("0.2.0", "0.1.9"),
            ("0.10.0", "0.9.0"),
            ("0.1.0", "0.1.0-alpha"),
            ("0.1.0-alpha.2", "0.1.0-alpha"),
            ("0.1.0-beta", "0.1.0-alpha"),
            ("0.1.1-alpha", "0.1.0"),
            ("0.1.0-beta.10", "0.1.0-beta.9"),
            ("0.1.0", "0.1.0-beta.10"),
            ("0.1.0-rc.1", "0.1.0-beta.10"),
            ("0.1.0-beta.1.1", "0.1.0-beta.1"),
            ("0.1.0-beta", "0.1.0-10"),
        ] {
            assert!(newer(a, b), "{a} {b}");
            assert!(!newer(b, a), "{b} {a}");
        }
        assert!(!newer("0.1.0-alpha", "0.1.0-alpha"));
        assert!(!newer("lạ", "0.1.0"));
        assert_eq!(
            tag("https://github.com/chuongmep/vilex/releases/tag/v0.2.0").as_deref(),
            Some("0.2.0")
        );
        assert_eq!(tag("https://github.com/chuongmep/vilex/releases"), None);
    }
}
