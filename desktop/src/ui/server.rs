//! Máy chủ HTTP nhỏ chỉ phục vụ trang cài đặt, chỉ cho máy này và chỉ cho trang đã mở bằng khoá.

use super::commands;
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::Mutex,
    time::{Duration, Instant},
};

const PAGE: &str = include_str!("../../ui/settings.html");
/// Các tệp nhúng thẳng vào trang: thẻ trong settings.html, thẻ bọc ngoài và nội dung
const INLINED: [(&str, &str, &str); 3] = [
    (
        r#"<link rel="stylesheet" href="settings.css" />"#,
        "style",
        include_str!("../../ui/settings.css"),
    ),
    (
        r#"<script src="settings-text.js"></script>"#,
        "script",
        include_str!("../../ui/settings-text.js"),
    ),
    (
        r#"<script src="settings.js"></script>"#,
        "script",
        include_str!("../../ui/settings.js"),
    ),
];
/// Tải lại trang thì cũng báo đóng, nhưng sẽ gọi tiếp ngay trong khoảng này
const RELOAD: Duration = Duration::from_secs(4);
/// Yêu cầu lớn hơn thì bỏ
const MAX_REQUEST: usize = 64 * 1024;
const TEXT: &str = "text/plain; charset=utf-8";
/// Không cho trang nào khác nhúng, và trang này không gọi được ra ngoài
const SECURITY_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; \
    script-src 'unsafe-inline'; img-src data:; font-src 'self'; connect-src 'self'; \
    frame-ancestors 'none'; base-uri 'none'; form-action 'none'";
const FONTS: [(&str, &[u8]); 4] = [
    (
        "/latin-400.woff2",
        include_bytes!("../../ui/latin-400.woff2"),
    ),
    (
        "/latin-600.woff2",
        include_bytes!("../../ui/latin-600.woff2"),
    ),
    (
        "/vietnamese-400.woff2",
        include_bytes!("../../ui/vietnamese-400.woff2"),
    ),
    (
        "/vietnamese-600.woff2",
        include_bytes!("../../ui/vietnamese-600.woff2"),
    ),
];
/// Trang gọi về mỗi giây. Lâu hơn mức này là cửa sổ đã đóng.
/// Trình duyệt chỉ cho trang nằm dưới nền gọi mỗi phút một lần
const IDLE: Duration = Duration::from_secs(150);

pub struct Server {
    port: u16,
    /// khoá mở trang, dùng một lần vì nó hiện trong danh sách tiến trình của máy
    door: Mutex<Option<String>>,
    /// khoá cho các lần gọi sau, chỉ trang đã mở mới biết
    token: String,
    /// dấu của cửa sổ này
    pub id: String,
    /// lúc phải tắt nếu không ai gọi nữa
    deadline: Mutex<Instant>,
}

struct Response {
    status: &'static str,
    content_type: &'static str,
    body: Vec<u8>,
}

impl Response {
    fn ok(content_type: &'static str, body: impl Into<Vec<u8>>) -> Response {
        Response {
            status: "200 OK",
            content_type,
            body: body.into(),
        }
    }

    fn forbidden(message: &str) -> Response {
        Response {
            status: "403 Forbidden",
            content_type: TEXT,
            body: message.into(),
        }
    }

    fn not_found() -> Response {
        Response {
            status: "404 Not Found",
            content_type: TEXT,
            body: vec![],
        }
    }

    fn write(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        let headers = [
            format!("HTTP/1.1 {}", self.status),
            format!("Content-Type: {}", self.content_type),
            format!("Content-Length: {}", self.body.len()),
            "Connection: close".into(),
            "Cache-Control: no-store".into(),
            "X-Content-Type-Options: nosniff".into(),
            "Referrer-Policy: no-referrer".into(),
            format!("Content-Security-Policy: {SECURITY_POLICY}"),
        ];
        write!(stream, "{}\r\n\r\n", headers.join("\r\n"))?;
        stream.write_all(&self.body)
    }
}

impl Server {
    /// Mở một cổng trên máy và trả lời ở các luồng riêng. None: không mở được cổng nào
    pub fn start() -> Option<&'static Server> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).ok()?;
        let server: &'static Server = Box::leak(Box::new(Server {
            port: listener.local_addr().map_or(0, |a| a.port()),
            door: Mutex::new(None),
            token: secret(),
            id: secret(),
            deadline: Mutex::new(Instant::now() + IDLE),
        }));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                std::thread::spawn(move || server.serve(stream));
            }
        });
        Some(server)
    }

    /// Địa chỉ mở trang, có khoá mới. Khoá cũ chưa dùng thì hết hiệu lực
    pub fn new_url(&self) -> String {
        let key = secret();
        let url = format!("http://127.0.0.1:{}/?k={key}", self.port);
        *self.door.lock().unwrap() = Some(key);
        self.stay(IDLE);
        url
    }

    /// Chờ tới khi trang thôi gọi về
    pub fn wait_until_idle(&self) {
        while Instant::now() < *self.deadline.lock().unwrap() {
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    fn stay(&self, time: Duration) {
        *self.deadline.lock().unwrap() = Instant::now() + time;
    }

    fn serve(&self, mut stream: TcpStream) {
        if !same_user(&stream) {
            return;
        }
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        if let Some((head, body)) = read_request(&mut stream) {
            let _ = self.answer(&head, &body).write(&mut stream);
        }
    }

    fn answer(&self, head: &str, body: &str) -> Response {
        let mut first = head.lines().next().unwrap_or("").split(' ');
        let (method, path) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
        // trang web lạ có thể trỏ tên miền của họ về 127.0.0.1, nên phải đúng tên này
        if header(head, "host") != Some(&format!("127.0.0.1:{}", self.port)) {
            return Response::forbidden("Sai địa chỉ.");
        }
        if let Some((_, font)) = FONTS.iter().find(|font| font.0 == path) {
            return Response::ok("font/woff2", *font);
        }
        if method == "GET" {
            return self.answer_page(path);
        }
        // sendBeacon không gắn được tiêu đề nên khoá nằm ở dòng đầu của thân
        match body.split_once('\n') {
            Some((key, command)) if method == "POST" && path == "/lenh" && key == self.token => {
                self.answer_command(command)
            }
            _ => Response::forbidden(""),
        }
    }

    fn answer_page(&self, path: &str) -> Response {
        let Some(key) = path.strip_prefix("/?k=") else {
            return Response::not_found();
        };
        let mut door = self.door.lock().unwrap();
        if key != self.token && door.as_deref() != Some(key) {
            return Response::forbidden("Trang này đã đóng. Hãy mở lại từ biểu tượng Vilex.");
        }
        *door = None;
        self.stay(IDLE);
        Response::ok("text/html; charset=utf-8", page(&self.token))
    }

    fn answer_command(&self, command: &str) -> Response {
        if command == "dong" {
            self.stay(RELOAD);
            return Response::ok(TEXT, "");
        }
        self.stay(IDLE);
        Response::ok("application/json", commands::run(command, &self.id))
    }
}

/// Trang cài đặt hoàn chỉnh trong một tệp, để lần mở trang nào cũng chỉ cần một khoá
fn page(token: &str) -> String {
    INLINED
        .iter()
        .fold(PAGE.to_string(), |page, (tag, wrapper, content)| {
            page.replace(tag, &format!("<{wrapper}>\n{content}</{wrapper}>"))
        })
        .replace("__KHOA__", token)
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.trim())
}

/// Đọc một yêu cầu HTTP: phần đầu và thân. None: dở dang, sai dạng hoặc quá lớn
fn read_request(stream: &mut impl Read) -> Option<(String, String)> {
    const HEAD_END: &[u8] = b"\r\n\r\n";
    let mut data = vec![];
    let head_len = loop {
        if data.len() > MAX_REQUEST {
            return None;
        }
        read_more(stream, &mut data)?;
        if let Some(at) = data.windows(HEAD_END.len()).position(|w| w == HEAD_END) {
            break at;
        }
    };
    let head = String::from_utf8(data[..head_len].to_vec()).ok()?;
    let body_len: usize = match header(&head, "content-length") {
        Some(length) => length.parse().ok()?,
        None => 0,
    };
    if body_len > MAX_REQUEST {
        return None;
    }
    let start = head_len + HEAD_END.len();
    while data.len() < start + body_len {
        read_more(stream, &mut data)?;
    }
    let body = String::from_utf8(data[start..start + body_len].to_vec()).ok()?;
    Some((head, body))
}

/// None: hết dữ liệu hoặc lỗi
fn read_more(stream: &mut impl Read, data: &mut Vec<u8>) -> Option<()> {
    let mut buffer = [0u8; 4096];
    let n = stream.read(&mut buffer).ok().filter(|n| *n > 0)?;
    data.extend(&buffer[..n]);
    Some(())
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

/// Linux: cổng ở 127.0.0.1 dùng chung cho mọi người dùng trên máy, và ai cũng đọc được dòng lệnh
/// của trình duyệt, trong đó có khoá mở trang. Nên chỉ nhận kết nối do chính người dùng đang chạy
/// Vilex mở ra. Hệ điều hành ghi người mở mỗi kết nối trong /proc/net/tcp: tìm đầu kết nối của
/// trình duyệt, đi từ cổng của nó tới cổng của Vilex
#[cfg(target_os = "linux")]
fn same_user(stream: &TcpStream) -> bool {
    extern "C" {
        fn getuid() -> u32;
    }
    let (Ok(from), Ok(to)) = (stream.peer_addr(), stream.local_addr()) else {
        return false;
    };
    let from = format!(":{:04X}", from.port());
    let to = format!(":{:04X}", to.port());
    let me = unsafe { getuid() };
    for table in ["/proc/net/tcp", "/proc/net/tcp6"] {
        let Ok(table) = std::fs::read_to_string(table) else {
            continue;
        };
        for line in table.lines().skip(1) {
            // cột 1: địa chỉ của kết nối này, cột 2: đầu bên kia, cột 7: người mở
            let columns: Vec<&str> = line.split_whitespace().collect();
            if columns.len() > 7 && columns[1].ends_with(&from) && columns[2].ends_with(&to) {
                return columns[7].parse() == Ok(me);
            }
        }
    }
    // không biết ai mở thì không nhận
    false
}

/// Windows và macOS mở cửa sổ qua WebView2 hay WKWebView, khoá không nằm trong dòng lệnh,
/// và người dùng khác không đọc được dòng lệnh của mình
#[cfg(not(target_os = "linux"))]
fn same_user(_: &TcpStream) -> bool {
    true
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
            deadline: Mutex::new(Instant::now()),
        }
    }

    #[test]
    fn only_the_opened_page_gets_in() {
        let s = server();
        let get = |p: &str, h: &str| {
            s.answer(&format!("GET {p} HTTP/1.1\r\nHost: {h}"), "")
                .status
        };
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
        let post = |b: &str| {
            s.answer("POST /lenh HTTP/1.1\r\nhost: 127.0.0.1:5", b)
                .status
        };
        assert_eq!(post("sai\ndong"), "403 Forbidden");
        assert_eq!(post("khoa\ndong"), "200 OK");
        assert_ne!(secret(), secret());
        assert_eq!(secret().len(), 32);
    }

    #[test]
    fn page_needs_no_other_file() {
        let html = page("khoa");
        assert!(html.contains("const TOKEN = 'khoa';"));
        assert!(html.contains("const TEXT = {"));
        assert!(html.contains(":root {"));
        for outside in ["href=\"settings", "src=\"settings", "__KHOA__"] {
            assert!(!html.contains(outside), "còn sót {outside}");
        }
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
        let r = |s: &str| read_request(&mut Slow(s.as_bytes().to_vec()));
        assert_eq!(
            r("POST / HTTP/1.1\r\nContent-Length: 3\r\n\r\né1")
                .unwrap()
                .1,
            "é1"
        );
        assert!(r("POST / HTTP/1.1\r\ncontent-length: 9\r\n\r\nab").is_none());
        assert!(r("POST / HTTP/1.1\r\ncontent-length: 99999999\r\n\r\n").is_none());
    }
}
