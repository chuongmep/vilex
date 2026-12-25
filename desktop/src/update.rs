//! Cập nhật khi người dùng bấm nút. Ngoài lúc này Vilex không bao giờ nối mạng.
//! Dùng lại đúng bộ cài một dòng lệnh, nhúng sẵn trong tệp chạy. Bộ cài tự kiểm tra mã SHA-256 trước khi thay.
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

/// Đang ở bước nào: rỗng, xem, moi (đã mới nhất), cai, mang (không nối được), chua (chưa có bản nào), loi
static STEP: Mutex<&str> = Mutex::new("");
pub fn step() -> &'static str {
    STEP.lock().map_or("", |s| *s)
}
fn set(s: &'static str) {
    if let Ok(mut x) = STEP.lock() {
        *x = s;
    }
}

/// Bấm nhiều lần cũng chỉ chạy một lượt
pub fn start() {
    {
        let Ok(mut s) = STEP.lock() else { return };
        if matches!(*s, "xem" | "cai") {
            return;
        }
        *s = "xem";
    }
    thread::spawn(|| match latest() {
        Err(e) => set(e),
        Ok(v) if !newer(&v, env!("CARGO_PKG_VERSION")) => set("moi"),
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
    #[allow(unused_mut)]
    let mut c = Command::new(name);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    } // không hiện cửa sổ đen
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    c
}
fn output(c: &mut Command) -> Option<String> {
    let o = c.stdout(Stdio::piped()).output().ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// Số của bản mới nhất. GitHub chuyển địa chỉ latest tới trang của đúng bản đó
fn latest() -> Result<String, &'static str> {
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    if let Some(u) = output(command(curl).args([
        "-fsSLI",
        "--max-time",
        "20",
        "-o",
        null,
        "-w",
        "%{url_effective}",
        PAGE,
    ])) {
        return tag(&u).ok_or("chua");
    }
    // repo còn riêng tư thì chỉ người có quyền, đã đăng nhập gh, mới xem được
    output(command("gh").args([
        "release",
        "view",
        "-R",
        "chuongmep/vilex",
        "--json",
        "tagName",
        "-q",
        ".tagName",
    ]))
    .map(|t| t.trim_start_matches('v').to_string())
    .ok_or("mang")
}
fn tag(url: &str) -> Option<String> {
    url.rsplit_once("/releases/tag/")
        .map(|x| x.1.trim_start_matches('v').to_string())
}

/// 0.2.0 mới hơn 0.1.9, và 0.1.0 mới hơn 0.1.0-alpha
fn newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| {
        let (n, pre) = v.split_once('-').unwrap_or((v, ""));
        (
            n.split('.')
                .map(|x| x.parse().unwrap_or(0))
                .collect::<Vec<u32>>(),
            pre.is_empty(),
            pre.to_string(),
        )
    };
    parts(a) > parts(b)
}

/// Trên Windows và macOS bộ cài tắt luôn tiến trình này rồi mở bản mới, nên thường không trả về
fn install() -> bool {
    let mut c = if cfg!(windows) {
        let mut c = command("powershell");
        c.args(["-NoProfile", "-Command", "-"]);
        c
    } else {
        command("sh")
    };
    if let Ok(exe) = std::env::current_exe() {
        c.env("VILEX_DANG_CHAY", exe);
    }
    let Ok(mut p) = c.stdin(Stdio::piped()).spawn() else {
        return false;
    };
    let sent = p
        .stdin
        .take()
        .is_some_and(|mut i| i.write_all(SCRIPT.as_bytes()).is_ok());
    p.wait().is_ok_and(|s| s.success()) && sent
}
/// Linux: mở cửa sổ của bản vừa cài, cửa sổ này sẽ tự nhường
fn done() {
    set("");
    #[cfg(target_os = "linux")]
    if let Ok(mut p) = command("/usr/local/bin/vilex").spawn() {
        let _ = p.wait();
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
