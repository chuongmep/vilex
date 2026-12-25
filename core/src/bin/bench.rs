//! Đo trên văn bản giữ riêng. bench <mô hình> <chế độ> <tệp...>  Kết quả là mô phỏng, không phải người thật.
use vilex_core::{engine::*, model::Model, sim::*, syl::*};
fn norm(w: &str) -> String {
    match parse(&w.to_lowercase()) {
        Some((b, t)) if t > 0 => {
            let c = compose(&b, t, false);
            if w.starts_with(|c: char| c.is_uppercase()) {
                let mut x = c.chars();
                x.next().unwrap().to_uppercase().collect::<String>() + x.as_str()
            } else {
                c
            }
        }
        _ => w.to_string(),
    }
}
#[derive(Default, Clone, Debug)]
pub struct R {
    n: usize,
    ok: usize,
    vi: usize,
    viok: usize,
    en: usize,
    enok: usize,
    keys: usize,
    tap1: usize,
    tap2: usize,
    tapn: usize,
    lost: usize,
    late: usize,
    lateok: usize,
    sent: usize,
    sentok: usize,
}
/// gõ trực tiếp: mỗi lần có một từ mới thì giải mã lại win từ trước đó, từ cũ hơn thì khoá
pub fn live(e: &mut Engine, lines: &[Vec<String>], s: Style, win: usize, show: usize) -> R {
    let mut r = R::default();
    let rules = Rules::new();
    let mut rnd = 7u32;
    let mut shown = 0;
    e.hist = [0.0; STYLES];
    for l in lines {
        let ks: Vec<String> = l.iter().map(|w| keys(w, s, &rules, &mut rnd)).collect();
        let kr: Vec<&str> = ks.iter().map(|x| x.as_str()).collect();
        let mut cx = Ctx::default();
        let mut done: Vec<Tok> = vec![];
        let mut first: Vec<String> = vec![];
        for i in 0..kr.len() {
            let a = done.len();
            let t = e.decode(&kr[a..=i], &[], cx);
            first.push(t.last().unwrap().text.clone());
            if t.len() > win || i + 1 == kr.len() {
                let k = if i + 1 == kr.len() { t.len() } else { 1 };
                for x in t.into_iter().take(k) {
                    cx = e.push(cx, &x);
                    e.learn(&x);
                    done.push(x);
                }
            }
        }
        let mut all = true;
        for ((w, t), f) in l.iter().zip(&done).zip(&first) {
            let g = norm(w);
            let ok = norm(&t.text) == g;
            let vi = is_vi(w, &rules).is_some();
            r.n += 1;
            r.ok += ok as usize;
            all &= ok;
            if vi {
                r.vi += 1;
                r.viok += ok as usize;
                r.keys += t.raw.chars().count();
            } else {
                r.en += 1;
                r.enok += ok as usize;
            }
            if *f != t.text {
                r.late += 1;
                r.lateok += ok as usize;
            }
            if !ok {
                let p = t
                    .alts
                    .iter()
                    .filter(|a| a.0 != t.text)
                    .position(|a| norm(&a.0) == g);
                match p {
                    Some(0) => r.tap1 += 1,
                    Some(1) => r.tap2 += 1,
                    Some(_) => r.tapn += 1,
                    None => r.lost += 1,
                }
            }
        }
        r.sent += 1;
        r.sentok += all as usize;
        if !all && shown < show {
            shown += 1;
            println!(
                "  go  : {}\n  dung: {}\n  ra  : {}",
                ks.join(" "),
                l.join(" "),
                done.iter()
                    .zip(l)
                    .map(|(t, w)| if norm(&t.text) == norm(w) {
                        t.text.clone()
                    } else {
                        format!("[{}|{:.1}]", t.text, t.margin)
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
    }
    r
}
fn pc(a: usize, b: usize) -> f64 {
    if b == 0 {
        f64::NAN
    } else {
        100.0 * a as f64 / b as f64
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let mode = a[2].as_str();
    let env = |k: &str, v: usize| {
        std::env::var(k)
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(v)
    };
    let (win, show, max) = (env("WIN", 1), env("SHOW", 0), env("MAX", 600));
    let sel: Vec<Style> = ALL
        .iter()
        .copied()
        .filter(|s| {
            mode == "all"
                || mode
                    .split(',')
                    .any(|m| m.eq_ignore_ascii_case(&format!("{s:?}")))
        })
        .collect();
    let files: Vec<(String, Vec<Vec<String>>)> = a[3..]
        .iter()
        .map(|p| {
            (
                p.rsplit('/').next().unwrap().to_string(),
                std::fs::read_to_string(p)
                    .unwrap()
                    .lines()
                    .take(max)
                    .map(|l| l.split(' ').map(|x| x.to_string()).collect())
                    .collect(),
            )
        })
        .collect();
    if mode == "classic" {
        let rules = Rules::new();
        println!("tep | kieu | dung % | Anh bi doi % | phim/am tiet");
        for (f, ls) in &files {
            for (nm, vni, chk) in [
                ("telex", false, false),
                ("telex+luat", false, true),
                ("vni", true, false),
                ("vni+luat", true, true),
            ] {
                let (mut n, mut ok, mut en, mut eb, mut vi, mut k) = (0, 0, 0, 0, 0, 0);
                let mut rnd = 1;
                for w in ls.iter().flatten() {
                    let ks = keys(
                        w,
                        if vni { Style::Vni } else { Style::Telex },
                        &rules,
                        &mut rnd,
                    );
                    let g = norm(&classic(&ks, vni, chk, &rules)) == norm(w);
                    n += 1;
                    ok += g as usize;
                    if is_vi(w, &rules).is_some() {
                        vi += 1;
                        k += ks.chars().count();
                    } else {
                        en += 1;
                        eb += !g as usize;
                    }
                }
                println!(
                    "{f} | {nm} | {:.2} | {:.2} | {:.3}",
                    pc(ok, n),
                    pc(eb, en),
                    k as f64 / vi as f64
                );
            }
        }
        return;
    }
    println!("tep | kieu | tu dung % | Viet % | khong phai Viet % | cau dung % | phim/am tiet | 1 cham % | 2 cham % | nhieu cham % | khong cuu % | sua lui % (dung)");
    let jobs: Vec<(usize, Style)> = files
        .iter()
        .enumerate()
        .flat_map(|(i, _)| sel.iter().map(move |s| (i, *s)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let res = std::sync::Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for _ in 0..if show > 0 { 1 } else { 4 } {
            sc.spawn(|| {
                let mut e = Engine::new(Model::load(&d).unwrap());
                loop {
                    let j = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if j >= jobs.len() {
                        break;
                    }
                    let (f, s) = jobs[j];
                    let r = live(&mut e, &files[f].1, s, win, show);
                    res.lock().unwrap().push((j, r));
                }
            });
        }
    });
    let mut v = res.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    for (j, r) in v {
        let (f, s) = jobs[j];
        let bad = r.n - r.ok;
        println!("{} | {s:?} | {:.2} | {:.2} | {:.2} | {:.1} | {:.3} | {:.0} | {:.0} | {:.0} | {:.0} | {:.2} ({:.0})", files[f].0, pc(r.ok, r.n), pc(r.viok, r.vi), pc(r.enok, r.en), pc(r.sentok, r.sent), r.keys as f64 / r.vi.max(1) as f64, pc(r.tap1, bad), pc(r.tap2, bad), pc(r.tapn, bad), pc(r.lost, bad), pc(r.late, r.n), pc(r.lateok, r.late));
    }
}
