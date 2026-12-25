//! Ablation study, bootstrap intervals and latency for the paper. All typing is simulated.
//! usage: vilex-experiments <model.bin> <text file, one segment per line>
use std::time::Instant;
use vilex_core::{engine::*, model::Model, sim::*, syl::*};
fn norm(w: &str) -> String {
    match parse(&w.to_lowercase()) {
        Some((b, t)) if t > 0 => compose(&b, t, false),
        _ => w.to_lowercase(),
    }
}
#[derive(Clone, Copy)]
struct Opt {
    win: usize,
    adapt: bool,
}
// per sentence: n, ok, vi, viok, en, enok, keys, tap1
type Row = [usize; 8];
fn live(e: &mut Engine, ls: &[Vec<String>], s: Style, o: Opt) -> Vec<Row> {
    let rules = Rules::new();
    let mut rnd = 7;
    e.hist = [0.0; STYLES];
    let mut out = vec![];
    for l in ls {
        let ks: Vec<String> = l.iter().map(|w| keys(w, s, &rules, &mut rnd)).collect();
        let kr: Vec<&str> = ks.iter().map(|x| x.as_str()).collect();
        let mut cx = Ctx::default();
        let mut done: Vec<Tok> = vec![];
        for i in 0..kr.len() {
            let a = done.len();
            let t = e.decode(&kr[a..=i], &[], cx);
            if t.len() > o.win || i + 1 == kr.len() {
                let k = if i + 1 == kr.len() { t.len() } else { 1 };
                for x in t.into_iter().take(k) {
                    cx = e.push(cx, &x);
                    if o.adapt {
                        e.learn(&x);
                    }
                    done.push(x);
                }
            }
        }
        let mut r = [0; 8];
        for (w, t) in l.iter().zip(&done) {
            let g = norm(w);
            let ok = (norm(&t.text) == g) as usize;
            r[0] += 1;
            r[1] += ok;
            if is_vi(w, &rules).is_some() {
                r[2] += 1;
                r[3] += ok;
                r[6] += t.raw.chars().count();
            } else {
                r[4] += 1;
                r[5] += ok;
            }
            if ok == 0
                && t.alts
                    .iter()
                    .find(|a| a.0 != t.text)
                    .map_or(false, |a| norm(&a.0) == g)
            {
                r[7] += 1;
            }
        }
        out.push(r);
    }
    out
}
fn classic_rows(ls: &[Vec<String>], vni: bool, chk: bool) -> Vec<Row> {
    let rules = Rules::new();
    let mut rnd = 1;
    ls.iter()
        .map(|l| {
            let mut r = [0; 8];
            for w in l {
                let k = keys(
                    w,
                    if vni { Style::Vni } else { Style::Telex },
                    &rules,
                    &mut rnd,
                );
                let ok = (norm(&classic(&k, vni, chk, &rules)) == norm(w)) as usize;
                r[0] += 1;
                r[1] += ok;
                if is_vi(w, &rules).is_some() {
                    r[2] += 1;
                    r[3] += ok;
                    r[6] += k.chars().count();
                } else {
                    r[4] += 1;
                    r[5] += ok;
                }
            }
            r
        })
        .collect()
}
fn rep(name: &str, v: &[Row]) {
    let sum = |ix: &mut dyn Iterator<Item = usize>| {
        let mut t = [0usize; 8];
        for i in ix {
            for k in 0..8 {
                t[k] += v[i][k];
            }
        }
        t
    };
    let t = sum(&mut (0..v.len()));
    let mut rng = 12345u64;
    let mut b: Vec<f64> = (0..2000)
        .map(|_| {
            let mut n = 0;
            let mut ok = 0;
            for _ in 0..v.len() {
                rng = rng
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let i = ((rng >> 33) as usize) % v.len();
                n += v[i][0];
                ok += v[i][1];
            }
            100.0 * ok as f64 / n as f64
        })
        .collect();
    b.sort_by(|a, b| a.total_cmp(b));
    let p = |a: usize, b: usize| 100.0 * a as f64 / b.max(1) as f64;
    println!(
        "{name} | n {} | acc {:.2} [{:.2},{:.2}] | vi {:.2} | nonvi {:.2} (n {}) | keys {:.3} | sent {:.1} | tap1 {:.0}",
        t[0],
        p(t[1], t[0]),
        b[50],
        b[1949],
        p(t[3], t[2]),
        p(t[5], t[4]),
        t[4],
        t[6] as f64 / t[2] as f64,
        p(v.iter().filter(|r| r[0] == r[1]).count(), v.len()),
        p(t[7], t[0] - t[1])
    );
}
fn zero(d: &[u8], secs: &[usize]) -> Vec<u8> {
    let mut o = d.to_vec();
    let (mut p, mut i) = (0, 0);
    let mut prev = 0usize;
    while p + 4 <= d.len() {
        let n = u32::from_le_bytes(d[p..p + 4].try_into().unwrap()) as usize;
        if secs.contains(&i) {
            for x in &mut o[p + 4..p + 4 + 2 * prev] {
                *x = 0;
            }
        }
        if n == 4 {
            prev = u32::from_le_bytes(d[p + 4..p + 8].try_into().unwrap()) as usize;
        }
        p += 4 + n;
        i += 1;
    }
    o
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let ls: Vec<Vec<String>> = std::fs::read_to_string(&a[2])
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split_whitespace().map(|x| x.to_string()).collect())
        .collect();
    println!("{} segments", ls.len());
    for (n, v, c) in [
        ("telex-plain", false, false),
        ("telex-check", false, true),
        ("vni-plain", true, false),
        ("vni-check", true, true),
    ] {
        rep(n, &classic_rows(&ls, v, c));
    }
    let st = [
        Style::Telex,
        Style::Vni,
        Style::Tone,
        Style::ToneVni,
        Style::Bare,
        Style::Mixed,
    ];
    let names = [
        "full",
        "no-trigram",
        "unigram",
        "no-adapt",
        "no-revise",
        "no-literal",
        "no-loan",
        "no-switchcost",
        "guess-off",
    ];
    let jobs: Vec<(usize, usize)> = (0..names.len())
        .flat_map(|i| (0..st.len()).map(move |j| (i, j)))
        .collect();
    let nx = std::sync::atomic::AtomicUsize::new(0);
    let res = std::sync::Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| loop {
                let k = nx.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if k >= jobs.len() {
                    break;
                }
                let (i, j) = jobs[k];
                let m = match i {
                    1 => zero(&d, &[6]),
                    2 => zero(&d, &[4, 6]),
                    _ => d.clone(),
                };
                let mut e = Engine::new(Model::load(&m).unwrap());
                // omitted marks can only be restored with the option on; it is off by default since 0.1.0-alpha.3
                e.guess = i != 8;
                let mut o = Opt {
                    win: 1,
                    adapt: true,
                };
                match i {
                    3 => o.adapt = false,
                    4 => o.win = 0,
                    5 => {
                        e.p.lit = 0.0;
                        e.p.lit_first = 0.0
                    }
                    6 => e.p.loan = 100.0,
                    7 => {
                        e.p.stay = 0.0;
                        e.p.hop_ve = 0.0;
                        e.p.hop_ev = 0.0;
                        e.p.start_en = 0.0
                    }
                    _ => {}
                }
                let r = live(&mut e, &ls, st[j], o);
                res.lock().unwrap().push((k, r));
            });
        }
    });
    let mut v = res.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    for (k, r) in &v {
        let (i, j) = jobs[*k];
        rep(&format!("{} {:?}", names[i], st[j]), r);
    }
    println!("paired diff vs full");
    for (k, r) in &v {
        let (i, j) = jobs[*k];
        if i == 0 {
            continue;
        }
        let f = &v[j].1;
        let mut g = 99u64;
        let l = r.len();
        let nt: f64 = r.iter().map(|x| x[0] as f64).sum();
        let dd: f64 = 100.0
            * r.iter()
                .zip(f)
                .map(|(a, b)| a[1] as f64 - b[1] as f64)
                .sum::<f64>()
            / nt;
        let mut b: Vec<f64> = (0..4000)
            .map(|_| {
                let (mut n, mut d) = (0i64, 0i64);
                for _ in 0..l {
                    g = g
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    let q = ((g >> 33) as usize) % l;
                    n += r[q][0] as i64;
                    d += r[q][1] as i64 - f[q][1] as i64;
                }
                100.0 * d as f64 / n as f64
            })
            .collect();
        b.sort_by(|a, b| a.total_cmp(b));
        println!(
            "D {} {:?} {:+.2} [{:+.2},{:+.2}]",
            names[i], st[j], dd, b[100], b[3899]
        );
    }
    // latency: each keystroke decodes previous + current word
    let t0 = Instant::now();
    let mut e = Engine::new(Model::load(&d).unwrap());
    e.guess = true;
    println!("load ms {:.1}", t0.elapsed().as_secs_f64() * 1e3);
    let rules = Rules::new();
    let mut rnd = 7;
    let mut ts: Vec<f64> = vec![];
    for l in ls.iter().take(300) {
        let ks: Vec<String> = l
            .iter()
            .map(|w| keys(w, Style::Telex, &rules, &mut rnd))
            .collect();
        for i in 0..ks.len() {
            let c: Vec<char> = ks[i].chars().collect();
            for j in 1..=c.len() {
                let cur: String = c[..j].iter().collect();
                let v: Vec<&str> = if i > 0 {
                    vec![&ks[i - 1], &cur]
                } else {
                    vec![&cur]
                };
                let t = Instant::now();
                std::hint::black_box(e.decode(&v, &[], Ctx::default()));
                ts.push(t.elapsed().as_secs_f64() * 1e6);
            }
        }
    }
    e.reset();
    ts.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| ts[((ts.len() - 1) as f64 * p) as usize];
    println!(
        "latency us n {} median {:.0} p95 {:.0} p99 {:.0} max {:.0}",
        ts.len(),
        q(0.5),
        q(0.95),
        q(0.99),
        q(1.0)
    );
}
