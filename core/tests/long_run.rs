//! Gõ liên tục rất lâu với một bộ gõ không bao giờ khởi động lại, như máy để Vilex chạy nhiều năm.
//! Đếm từng byte đang giữ trên heap: sau lúc làm nóng, bộ nhớ không được tăng theo số phím đã gõ.
//! Cũng đo phím chậm nhất, vì Windows tự gỡ hook bàn phím nếu hook trả lời quá lâu.
//! Mặc định 400.000 phím. Chạy dài hơn: VILEX_PHIM=20000000 cargo test --release --test long_run --
//! --nocapture
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::*,
};

struct Counting;
static LIVE: AtomicIsize = AtomicIsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = System.alloc(l);
        if !p.is_null() {
            LIVE.fetch_add(l.size() as isize, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l);
        LIVE.fetch_sub(l.size() as isize, Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = System.realloc(p, l, n);
        if !q.is_null() {
            LIVE.fetch_add(n as isize - l.size() as isize, Relaxed);
        }
        q
    }
}
#[global_allocator]
static A: Counting = Counting;

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
const WORDS: [&str; 30] = [
    "tooi",
    "ddang",
    "hocj",
    "tieengs",
    "vieetj",
    "to6i",
    "d9ang",
    "hoc5",
    "tie6ng1",
    "vie6t5",
    "server",
    "push",
    "code",
    "leen",
    "meeting",
    "max",
    "cos",
    "car",
    "nguowif",
    "dduwowcj",
    "khoong",
    "chuyeenj",
    "github.com/chuongmep/vilex",
    "win10",
    "2026",
    "ok",
    "Hello",
    "NGUOWFI",
    "ba21",
    "mix",
];

/// Cách desktop dùng Typer: một Typer::tail() sống suốt đời tiến trình, sửa bằng edit_*
struct Session {
    e: Engine,
    t: Typer,
    keys: u64,
    slowest: Duration,
    r: u64,
}
impl Session {
    fn new() -> Session {
        Session {
            e: Engine::new(Model::load_static(MODEL).unwrap()),
            t: Typer::tail(),
            keys: 0,
            slowest: Duration::ZERO,
            r: 7,
        }
    }
    fn next(&mut self, n: usize) -> usize {
        self.r = self
            .r
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.r >> 33) as usize) % n
    }
    fn timed<R>(&mut self, f: impl FnOnce(&mut Engine, &mut Typer) -> R) -> R {
        let at = Instant::now();
        let r = f(&mut self.e, &mut self.t);
        self.slowest = self.slowest.max(at.elapsed());
        self.keys += 1;
        r
    }
    /// Một câu khoảng 30 từ, có xoá lùi, đổi từ bằng Shift, Enter, đổi kiểu gõ và con trỏ đi chỗ
    /// khác
    fn sentence(&mut self) {
        for _ in 0..30 {
            let w = WORDS[self.next(WORDS.len())];
            for c in w.chars() {
                self.timed(|e, t| t.edit_key(e, c));
            }
            match self.next(20) {
                0 => {
                    self.timed(|_, t| t.edit_backspace());
                }
                1 => {
                    self.timed(|e, t| t.edit_switch(e));
                }
                2 => {
                    self.timed(|e, t| t.edit_close(e));
                }
                3 => self.t.forget(),
                _ => {}
            }
            let end = if self.next(8) == 0 { '.' } else { ' ' };
            self.timed(|e, t| t.edit_key(e, end));
            // Shift đổi từ thì ghi nhớ từ đó, như desktop gọi Engine::fix
            if self.next(40) == 0 {
                if let Some(l) = self.t.last.as_ref() {
                    let (raw, text) = (l.keys(), format!("{}{}", l.text(), self.keys % 997));
                    self.e.fix(&raw, &text);
                }
            }
        }
        if self.next(50) == 0 {
            self.e.method = [Method::Mix, Method::Telex, Method::Vni][self.next(3)];
        }
    }
}

fn live_kb() -> f64 {
    LIVE.load(Relaxed) as f64 / 1024.0
}

#[test]
fn memory_stays_flat() {
    let total: u64 = std::env::var("VILEX_PHIM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(400_000);
    let mut s = Session::new();
    // làm nóng: danh sách từ đã đổi đầy tới trần 500, các bộ đệm đạt cỡ lớn nhất
    while s.keys < total / 4 {
        s.sentence();
    }
    let (base, start) = (live_kb(), Instant::now());
    let mut peak = base;
    let mut marks = vec![];
    while s.keys < total {
        s.sentence();
        peak = peak.max(live_kb());
        if marks.len() < 4 && s.keys >= total / 4 + (marks.len() as u64 + 1) * total * 3 / 16 {
            marks.push((s.keys, live_kb()));
        }
    }
    let end = live_kb();
    let rate = (s.keys - total / 4) as f64 / start.elapsed().as_secs_f64();
    println!(
        "sau làm nóng {base:.0} KB, giữa chừng {:?}, cuối {end:.0} KB, đỉnh {peak:.0} KB",
        marks
            .iter()
            .map(|m| format!("{} phím: {:.0} KB", m.0, m.1))
            .collect::<Vec<_>>()
    );
    println!(
        "{} phím, {rate:.0} phím/giây, phím chậm nhất {:?}, từ đã đổi {}",
        s.keys,
        s.slowest,
        s.e.fixed.len()
    );
    assert!(s.e.fixed.len() <= 500);
    // lệch vài KB là do độ dài từ ngẫu nhiên lúc dừng. Rò rỉ thật thì tăng theo số phím, gấp đôi
    // phím là gấp đôi
    assert!(
        end - base < 64.0,
        "bộ nhớ tăng {:.0} KB sau {} phím",
        end - base,
        s.keys - total / 4
    );
    assert!(
        s.slowest < Duration::from_millis(100),
        "có phím mất {:?}",
        s.slowest
    );
}

/// Giữ một phím chữ thật lâu, hay gõ một chuỗi dài không có dấu cách: mỗi phím vẫn phải nhanh, và
/// gõ tiếp vẫn đúng
#[test]
fn long_word_stays_fast() {
    let mut s = Session::new();
    let (mut screen, mut worst): (Vec<char>, Vec<(usize, Duration)>) = (vec![], vec![]);
    let keys = "a".repeat(20_000) + " vieetj nam ";
    for (i, c) in keys.chars().enumerate() {
        let at = Instant::now();
        let e = s.t.edit_key(&mut s.e, c);
        let d = at.elapsed();
        screen.truncate(screen.len() - e.delete);
        screen.extend(e.insert.chars());
        if [10, 100, 1000, 19_999].contains(&i) {
            worst.push((i + 1, d));
        }
        s.slowest = s.slowest.max(d);
    }
    println!(
        "thời gian một phím theo độ dài từ: {worst:?}, chậm nhất {:?}, Typer giữ {} ký tự",
        s.slowest,
        s.t.text.len()
    );
    assert!(
        s.slowest < Duration::from_millis(20),
        "từ dài làm một phím mất {:?}",
        s.slowest
    );
    assert!(
        s.t.text.len() <= 2 * 256,
        "Typer giữ {} ký tự",
        s.t.text.len()
    );
    let tail: String = screen[screen.len() - 10..].iter().collect();
    assert_eq!(tail, " việt nam ");
    assert_eq!(
        screen[..20_000].iter().collect::<String>(),
        "a".repeat(20_000),
        "chữ a đi thẳng, không mất, không thành â"
    );
}

/// IBus giữ từ đang gõ ở dạng chữ tạm: từ quá dài phải được giao hẳn cho ứng dụng, không được mất
#[test]
fn long_word_is_handed_over() {
    let mut s = Session::new();
    let mut sent = String::new();
    for c in ("x".repeat(200) + " ok ").chars() {
        s.t.edit_key(&mut s.e, c);
        let (ready, _) = s.t.split();
        sent += &ready;
    }
    let (_, rest) = s.t.split();
    assert_eq!(sent + &rest, "x".repeat(200) + " ok ");
}

/// Trang web dùng Typer::new với key(): giữ phím trong khung gõ thử cũng không được làm treo tab
#[test]
fn long_word_on_the_web_stays_fast() {
    let mut s = Session::new();
    let mut t = Typer::new(Kind::Vilex);
    let mut slowest = Duration::ZERO;
    for c in ("a".repeat(5000) + " vieetj ").chars() {
        let at = Instant::now();
        t.key(&mut s.e, c);
        slowest = slowest.max(at.elapsed());
    }
    let text: String = t.text.iter().collect();
    println!("web: chậm nhất {slowest:?}");
    assert!(
        slowest < Duration::from_millis(20),
        "một phím mất {slowest:?}"
    );
    assert!(
        text.starts_with(&"a".repeat(5000)) && text.ends_with(" việt "),
        "{}",
        &text[4990..]
    );
}
