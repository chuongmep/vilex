//! Types for a very long time with one input method that never restarts, like a computer that runs Vilex for years.
//! Counts every byte held on the heap: after warming up, memory must not grow with the number of keys.
//! Also measures the slowest key, because Windows removes a keyboard hook that takes too long.
//! 400,000 keys by default. For a longer run: VILEX_PHIM=20000000 cargo test --release --test long_run --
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

/// How desktop uses Typer: one Typer::tail() for the life of the process, edited with edit_*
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
    /// A sentence of about 30 words, with backspace, Shift changes, Enter, method changes and the cursor moving
    /// away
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
            // When Shift changes a word it is remembered, as desktop calls Engine::fix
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
    // warm up: the list of changed words fills to its cap of 500, the buffers reach their largest size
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
        "after warm-up {base:.0} KB, midway {:?}, end {end:.0} KB, peak {peak:.0} KB",
        marks
            .iter()
            .map(|m| format!("{} keys: {:.0} KB", m.0, m.1))
            .collect::<Vec<_>>()
    );
    println!(
        "{} keys, {rate:.0} keys/second, slowest key {:?}, changed words {}",
        s.keys,
        s.slowest,
        s.e.fixed.len()
    );
    assert!(s.e.fixed.len() <= 500);
    // a few KB of difference come from random word lengths at the stop. A real leak grows with the keys, twice
    // the keys is twice the leak
    assert!(
        end - base < 64.0,
        "memory grew by {:.0} KB after {} keys",
        end - base,
        s.keys - total / 4
    );
}

/// The same kind of typing for a shorter time, only to measure the slowest key
#[test]
fn every_key_is_fast() {
    let slowest = slowest_key(|| {
        let mut s = Session::new();
        while s.keys < 20_000 {
            s.sentence();
        }
        s.slowest
    });
    assert!(slowest < SLOW_KEY, "one key took {slowest:?}");
}

/// No key may take longer than this in a long word. A real one takes about 0.1 ms
const SLOW_KEY: Duration = Duration::from_millis(20);

/// The slowest key of a run, or of up to two more runs if it was slow. A busy build machine can stop any
/// program for 100 ms or more, but not at every run, while slow code is slow every time
fn slowest_key(run: impl Fn() -> Duration) -> Duration {
    let mut best = run();
    for _ in 0..2 {
        if best < SLOW_KEY {
            break;
        }
        best = best.min(run());
    }
    best
}

/// Holding a letter key for a long time, or a long run without spaces: every key must stay fast, and
/// typing afterwards still works
#[test]
fn long_word_stays_fast() {
    let slowest = slowest_key(long_word);
    assert!(
        slowest < SLOW_KEY,
        "a long word made one key take {slowest:?}"
    );
}

fn long_word() -> Duration {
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
        "time per key by word length: {worst:?}, slowest {:?}, Typer holds {} characters",
        s.slowest,
        s.t.text.len()
    );
    assert!(
        s.t.text.len() <= 2 * 256,
        "Typer holds {} characters",
        s.t.text.len()
    );
    let tail: String = screen[screen.len() - 10..].iter().collect();
    assert_eq!(tail, " việt nam ");
    assert_eq!(
        screen[..20_000].iter().collect::<String>(),
        "a".repeat(20_000),
        "the a's go straight through, none lost, none turned into â"
    );
    s.slowest
}

/// IBus keeps the current word as temporary text: a word that is too long must go to the app, nothing may be lost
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

/// The web page uses Typer::new with key(): holding a key in the typing box must not hang the tab either
#[test]
fn long_word_on_the_web_stays_fast() {
    let slowest = slowest_key(long_word_on_the_web);
    assert!(slowest < SLOW_KEY, "one key took {slowest:?}");
}

fn long_word_on_the_web() -> Duration {
    let mut s = Session::new();
    let mut t = Typer::new(Kind::Vilex);
    let mut slowest = Duration::ZERO;
    for c in ("a".repeat(5000) + " vieetj ").chars() {
        let at = Instant::now();
        t.key(&mut s.e, c);
        slowest = slowest.max(at.elapsed());
    }
    let text: String = t.text.iter().collect();
    println!("web: slowest {slowest:?}");
    assert!(
        text.starts_with(&"a".repeat(5000)) && text.ends_with(" việt "),
        "{}",
        &text[4990..]
    );
    slowest
}
