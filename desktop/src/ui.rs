//! Cửa sổ cài đặt: một trang web nhỏ do chính tệp này phát ra ở 127.0.0.1, mở thành cửa sổ riêng.
//! macOS dùng WKWebView, Windows dùng WebView2, cả hai không có thanh tiêu đề của hệ thống. Linux dùng Chrome hoặc trình duyệt mặc định.
//! Chạy thành tiến trình riêng và tự tắt khi đóng cửa sổ, nên lúc gõ bình thường không tốn gì.
use crate::{
    app::{Config, Item},
    os,
};
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::{Command, Stdio},
    sync::Mutex,
    time::{Duration, Instant},
};

const PAGE: &str = include_str!("../ui/cai-dat.html");
const FONTS: [(&str, &[u8]); 4] = [
    ("/latin-400.woff2", include_bytes!("../ui/latin-400.woff2")),
    ("/latin-600.woff2", include_bytes!("../ui/latin-600.woff2")),
    (
        "/vietnamese-400.woff2",
        include_bytes!("../ui/vietnamese-400.woff2"),
    ),
    (
        "/vietnamese-600.woff2",
        include_bytes!("../ui/vietnamese-600.woff2"),
    ),
];
/// Trang gọi về mỗi giây. Lâu hơn mức này là cửa sổ đã đóng. Trình duyệt chỉ cho trang nằm dưới nền gọi mỗi phút một lần
const IDLE: Duration = Duration::from_secs(150);

struct Server {
    port: u16,
    /// khoá mở trang, dùng một lần vì nó hiện trong danh sách tiến trình của máy
    door: Mutex<Option<String>>,
    /// khoá cho các lần gọi sau, chỉ trang đã mở mới biết
    token: String,
    /// dấu của cửa sổ này
    id: String,
    /// lúc phải tắt nếu không ai gọi nữa
    end: Mutex<Instant>,
}

/// Mở cửa sổ từ tiến trình đang gõ. Nếu đã có một cửa sổ thì nó tự đóng, nhường cho cửa sổ mới
#[allow(dead_code)]
pub fn open() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if let Ok(mut c) = Command::new(exe)
        .arg("--cai-dat")
        .stdin(Stdio::null())
        .spawn()
    {
        std::thread::spawn(move || c.wait());
    }
}

pub fn run() {
    let Ok(l) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else {
        eprintln!("Không mở được cổng trên máy.");
        return;
    };
    let s: &'static Server = Box::leak(Box::new(Server {
        port: l.local_addr().map_or(0, |a| a.port()),
        door: Mutex::new(Some(secret())),
        token: secret(),
        id: secret(),
        end: Mutex::new(Instant::now() + IDLE),
    }));
    let url = format!(
        "http://127.0.0.1:{}/?k={}",
        s.port,
        s.door.lock().unwrap().as_deref().unwrap_or("")
    );
    let mut config = Config::load();
    config.claim_window(&s.id);
    // lần nào mở cũng bắt đầu ở cỡ thu nhỏ
    if config.wide {
        config.wide = false;
        config.save();
        os::changed();
    }
    std::thread::spawn(move || {
        for c in l.incoming().flatten() {
            std::thread::spawn(move || s.serve(c));
        }
    });
    if os::window(&url) {
        return;
    }
    // cửa sổ riêng không dùng được, có khi đã tiêu mất khoá mở trang: làm khoá mới rồi mở bằng trình duyệt
    let key = secret();
    *s.door.lock().unwrap() = Some(key.clone());
    s.stay(IDLE);
    s.wait(
        &format!("http://127.0.0.1:{}/?k={key}", s.port),
        size(false),
    );
}
/// Hai cỡ cố định của phần nội dung: thu nhỏ và mở rộng. Không chiều nào quá 500, để vừa màn hình 13 inch. Trang giữ cùng hai số này trong SIZE
pub fn size(wide: bool) -> (u32, u32) {
    if wide {
        (480, 500)
    } else {
        (300, 430)
    }
}

impl Server {
    fn wait(&self, url: &str, size: (u32, u32)) {
        if !browse(url, size) {
            println!("Mở địa chỉ này trong trình duyệt: {url}");
        }
        while Instant::now() < *self.end.lock().unwrap() {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

/// 128 bit ngẫu nhiên. RandomState lấy mầm từ hệ điều hành
fn secret() -> String {
    (0..2)
        .map(|i| {
            let mut h = RandomState::new().build_hasher();
            h.write_u8(i);
            format!("{:016x}", h.finish())
        })
        .collect()
}

/// Chỗ để hồ sơ riêng của cửa sổ, tách khỏi hồ sơ người dùng đang lướt web. Chromium bản snap chỉ ghi được trong thư mục của nó
fn profile(browser: &str) -> Option<std::path::PathBuf> {
    let dir = |k| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    };
    if cfg!(windows) {
        return dir("LOCALAPPDATA").map(|d| d.join("Vilex").join(browser));
    }
    if std::path::Path::new("/snap/bin").join(browser).exists() {
        return dir("HOME").map(|h| h.join("snap").join(browser).join("common/vilex"));
    }
    dir("XDG_CACHE_HOME")
        .or_else(|| dir("HOME").map(|h| h.join(".cache")))
        .map(|d| d.join("vilex").join(browser))
}

/// Mở trang thành cửa sổ riêng nếu máy có Edge hoặc Chrome, không thì mở bằng trình duyệt mặc định
fn browse(url: &str, (w, h): (u32, u32)) -> bool {
    let go = |cmd: &str, args: &[&str]| {
        Command::new(cmd)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|mut c| {
                std::thread::spawn(move || c.wait());
            })
            .is_ok()
    };
    let (app, size) = (format!("--app={url}"), format!("--window-size={w},{h}"));
    // hồ sơ riêng và không tiện ích, để biểu tượng của tiện ích trình duyệt không chen vào cửa sổ Vilex
    let window = |cmd: &str, name: &str| {
        let own = profile(name).map(|d| format!("--user-data-dir={}", d.display()));
        let mut args = vec![
            app.as_str(),
            &size,
            "--disable-extensions",
            "--disable-sync",
            "--no-first-run",
            "--no-default-browser-check",
        ];
        args.extend(own.as_deref());
        go(cmd, &args)
    };
    if cfg!(windows) {
        for base in ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
        {
            for (exe, name) in [
                (r"Microsoft\Edge\Application\msedge.exe", "Edge"),
                (r"Google\Chrome\Application\chrome.exe", "Chrome"),
            ] {
                let p = format!(r"{base}\{exe}");
                if std::path::Path::new(&p).exists() && window(&p, name) {
                    return true;
                }
            }
        }
        return go("rundll32", &["url.dll,FileProtocolHandler", url]);
    }
    [
        "google-chrome",
        "chromium",
        "chromium-browser",
        "microsoft-edge",
        "brave-browser",
    ]
    .iter()
    .any(|b| window(b, b))
        || go("xdg-open", &[url])
}

impl Server {
    fn serve(&self, mut c: TcpStream) {
        if !same_user(&c) {
            return;
        }
        let _ = c.set_read_timeout(Some(Duration::from_secs(5)));
        let Some((head, body)) = read(&mut c) else {
            return;
        };
        let (code, kind, out) = self.answer(&head, &body);
        // không cho trang nào khác nhúng, và trang này không gọi được ra ngoài
        let _ = write!(c, "HTTP/1.1 {code}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:; font-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n", out.len());
        let _ = c.write_all(&out);
    }
    fn answer(&self, head: &str, body: &str) -> (&'static str, &'static str, Vec<u8>) {
        let no = |m: &str| {
            (
                "403 Forbidden",
                "text/plain; charset=utf-8",
                m.as_bytes().to_vec(),
            )
        };
        let mut lines = head.lines();
        let mut first = lines.next().unwrap_or("").split(' ');
        let (method, path) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
        let header = |k: &str| {
            head.lines()
                .skip(1)
                .filter_map(|l| l.split_once(':'))
                .find(|h| h.0.eq_ignore_ascii_case(k))
                .map_or("", |h| h.1.trim())
        };
        // trang web lạ có thể trỏ tên miền của họ về 127.0.0.1, nên phải đúng tên này
        if header("host") != format!("127.0.0.1:{}", self.port) {
            return no("Sai địa chỉ.");
        }
        if let Some(f) = FONTS.iter().find(|f| f.0 == path) {
            return ("200 OK", "font/woff2", f.1.to_vec());
        }
        if method == "GET" {
            let Some(k) = path.strip_prefix("/?k=") else {
                return ("404 Not Found", "text/plain", vec![]);
            };
            let mut door = self.door.lock().unwrap();
            if k != self.token && door.as_deref() != Some(k) {
                return no("Trang này đã đóng. Hãy mở lại từ biểu tượng Vilex.");
            }
            *door = None;
            self.stay(IDLE);
            return (
                "200 OK",
                "text/html; charset=utf-8",
                PAGE.replace("__KHOA__", &self.token).into_bytes(),
            );
        }
        // sendBeacon không gắn được tiêu đề nên khoá nằm ở dòng đầu của thân
        let Some((key, cmd)) = body.split_once('\n') else {
            return no("");
        };
        if method != "POST" || path != "/lenh" || key != self.token {
            return no("");
        }
        if cmd == "dong" {
            self.stay(Duration::from_secs(4));
            return ("200 OK", "text/plain", vec![]);
        } // tải lại trang thì sẽ gọi tiếp ngay
        self.stay(IDLE);
        (
            "200 OK",
            "application/json",
            run_command(cmd, &self.id).into_bytes(),
        )
    }
    fn stay(&self, d: Duration) {
        *self.end.lock().unwrap() = Instant::now() + d;
    }
}

/// Linux: cổng ở 127.0.0.1 dùng chung cho mọi người dùng trên máy, và ai cũng đọc được dòng lệnh của trình duyệt,
/// trong đó có khoá mở trang. Nên chỉ nhận kết nối do chính người dùng đang chạy Vilex mở ra.
/// Hệ điều hành ghi người mở mỗi kết nối trong /proc/net/tcp: tìm đầu kết nối của trình duyệt, đi từ cổng của nó tới cổng của Vilex
#[cfg(target_os = "linux")]
fn same_user(c: &TcpStream) -> bool {
    extern "C" {
        fn getuid() -> u32;
    }
    let (Ok(from), Ok(to)) = (c.peer_addr(), c.local_addr()) else {
        return false;
    };
    let (from, to) = (
        format!(":{:04X}", from.port()),
        format!(":{:04X}", to.port()),
    );
    let me = unsafe { getuid() };
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        let Ok(t) = std::fs::read_to_string(table) else {
            continue;
        };
        // cột 1: địa chỉ của kết nối này, cột 2: đầu bên kia, cột 7: người mở
        for row in t
            .lines()
            .skip(1)
            .map(|l| l.split_whitespace().collect::<Vec<_>>())
            .filter(|r| r.len() > 7)
        {
            if row[1].ends_with(&from) && row[2].ends_with(&to) {
                return row[7].parse() == Ok(me);
            }
        }
    }
    false // không biết ai mở thì không nhận
}
/// Windows và macOS mở cửa sổ qua WebView2 hay WKWebView, khoá không nằm trong dòng lệnh, và người dùng khác không đọc được dòng lệnh của mình
#[cfg(not(target_os = "linux"))]
fn same_user(_: &TcpStream) -> bool {
    true
}

/// Mở liên kết bằng ứng dụng mặc định của máy
fn open_link(url: &str) {
    let mut c = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        })
    };
    if let Ok(mut p) = c
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        std::thread::spawn(move || p.wait());
    }
}

/// Đọc một yêu cầu HTTP: phần đầu và thân. Quá 64 KB thì bỏ
fn read(c: &mut impl Read) -> Option<(String, String)> {
    let (mut v, mut b) = (vec![], [0u8; 4096]);
    loop {
        let n = c.read(&mut b).ok()?;
        if n == 0 || v.len() > 65536 {
            return None;
        }
        v.extend(&b[..n]);
        let Some(i) = v.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8(v[..i].to_vec()).ok()?;
        let len: usize = head
            .lines()
            .filter_map(|l| l.split_once(':'))
            .find(|h| h.0.eq_ignore_ascii_case("content-length"))
            .map_or(Some(0), |h| h.1.trim().parse().ok())?;
        if len > 65536 {
            return None;
        }
        while v.len() < i + 4 + len {
            let n = c.read(&mut b).ok()?;
            if n == 0 {
                return None;
            }
            v.extend(&b[..n]);
        }
        return Some((
            head,
            String::from_utf8(v[i + 4..i + 4 + len].to_vec()).ok()?,
        ));
    }
}

/// Làm một lệnh của trang rồi trả về trạng thái mới. Lệnh lạ thì chỉ trả trạng thái
fn run_command(cmd: &str, id: &str) -> String {
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock();
    let mut c = Config::load();
    let (name, arg) = cmd.split_once(' ').unwrap_or((cmd, ""));
    match name {
        "doi" => match arg.parse().ok().and_then(Item::from_id) {
            Some(Item::Login) => {
                if let Some(on) = os::login() {
                    os::set_login(!on);
                }
            }
            Some(
                i @ (Item::On
                | Item::Pause
                | Item::Guess
                | Item::NewStyle
                | Item::CtrlSwitch
                | Item::Mix
                | Item::Telex
                | Item::Vni
                | Item::English),
            ) => {
                c.toggle(i);
                c.save();
                os::changed();
            }
            _ => {}
        },
        "rong" => {
            c.wide = arg == "1";
            c.save();
            os::changed();
            os::resize(c.wide);
        }
        "thoat" => os::close(),
        "xuong" => os::minimize(),
        "tieng" => {
            c.english = arg == "en";
            c.save();
            os::changed();
        }
        "mo" => match arg {
            "github" => open_link("https://github.com/chuongmep"),
            "email" => open_link("mailto:chuongpqvn@gmail.com"),
            _ => {}
        },
        "cap-nhat" => crate::update::start(),
        "quyen" => os::ask_permission(),
        "quen" => {
            c.words.retain(|w| w.0 != arg);
            c.save_words();
            os::changed();
        }
        "quen-het" => {
            c.words.clear();
            c.save_words();
            os::changed();
        }
        _ => {}
    }
    let old = !c.owns_window(id);
    if old {
        os::close();
    }
    let maybe = |b: Option<bool>| b.map_or("null".into(), |b| b.to_string());
    let words: Vec<String> = c
        .words
        .iter()
        .rev()
        .map(|(r, t)| format!("[{},{}]", quote(r), quote(t)))
        .collect();
    format!("{{\"he\":\"{}\",\"ban\":\"{}\",\"bat\":{},\"kieu\":\"{}\",\"them\":{},\"moi\":{},\"ctrl\":{},\"cung\":{},\"nghi\":{},\"rong\":{},\"en\":{},\"quyen\":{},\"cu\":{},\"khung\":{},\"cap\":\"{}\",\"tu\":[{}]}}", std::env::consts::OS, env!("CARGO_PKG_VERSION"),
        c.on, c.method_name(), c.guess, c.new_style, c.ctrl_switch, maybe(os::login()), c.paused, c.wide, c.english, maybe(os::allowed()), old, os::framed(), crate::update::step(), words.join(","))
}
fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                o.push('\\');
                o.push(c);
            }
            c if c < ' ' => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn server() -> Server {
        Server {
            port: 5,
            door: Mutex::new(Some("cua".into())),
            token: "khoa".into(),
            id: String::new(),
            end: Mutex::new(Instant::now()),
        }
    }
    #[test]
    fn only_the_opened_page_gets_in() {
        let s = server();
        let get = |p: &str, h: &str| s.answer(&format!("GET {p} HTTP/1.1\r\nHost: {h}"), "").0;
        assert_eq!(get("/?k=cua", "evil.test:5"), "403 Forbidden");
        assert_eq!(get("/?k=sai", "127.0.0.1:5"), "403 Forbidden");
        assert_eq!(get("/", "127.0.0.1:5"), "404 Not Found");
        assert_eq!(get("/?k=cua", "127.0.0.1:5"), "200 OK");
        assert_eq!(
            get("/?k=cua", "127.0.0.1:5"),
            "403 Forbidden",
            "khoá mở trang chỉ dùng một lần"
        );
        assert_eq!(get("/?k=khoa", "127.0.0.1:5"), "200 OK", "tải lại trang");
        let post = |b: &str| s.answer("POST /lenh HTTP/1.1\r\nhost: 127.0.0.1:5", b).0;
        assert_eq!(post("sai\ndong"), "403 Forbidden");
        assert_eq!(post("khoa\ndong"), "200 OK");
        assert_ne!(secret(), secret());
        assert_eq!(secret().len(), 32);
    }
    #[test]
    fn own_connections_are_accepted() {
        let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let _c = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        assert!(same_user(&l.accept().unwrap().0));
    }
    #[test]
    fn reads_split_requests() {
        struct Slow(Vec<u8>);
        impl Read for Slow {
            fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
                if self.0.is_empty() {
                    return Ok(0);
                }
                b[0] = self.0.remove(0);
                Ok(1)
            }
        }
        let r = |s: &str| read(&mut Slow(s.as_bytes().to_vec()));
        assert_eq!(
            r("POST / HTTP/1.1\r\nContent-Length: 3\r\n\r\né1")
                .unwrap()
                .1,
            "é1"
        );
        assert!(r("POST / HTTP/1.1\r\ncontent-length: 9\r\n\r\nab").is_none());
        assert!(r("POST / HTTP/1.1\r\ncontent-length: 99999999\r\n\r\n").is_none());
        assert_eq!(quote("a\"\\\n<"), "\"a\\\"\\\\\\u000a<\"");
    }
}
