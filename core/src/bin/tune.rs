//! Chỉnh tham số trên tập dev. Không bao giờ chạm vào tập test.
use vilex_core::{engine::*, model::Model, sim::*, syl::*};
fn norm(w: &str) -> String {
    match parse(&w.to_lowercase()) {
        Some((b, t)) if t > 0 => compose(&b, t, false),
        _ => w.to_lowercase(),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let max: usize = a[2].parse().unwrap();
    let secs: u64 = a[3].parse().unwrap();
    let t0 = std::time::Instant::now();
    let files: Vec<Vec<Vec<String>>> = a[4..]
        .iter()
        .map(|p| {
            std::fs::read_to_string(p)
                .unwrap()
                .lines()
                .take(max)
                .map(|l| l.split(' ').map(|x| x.to_string()).collect())
                .collect()
        })
        .collect();
    let st = [
        (Style::Telex, 4.0),
        (Style::Vni, 2.0),
        (Style::Tone, 3.0),
        (Style::Bare, 0.5),
        (Style::Mixed, 0.5),
        (Style::ToneVni, 0.7),
    ];
    let jobs: Vec<(usize, usize)> = (0..files.len())
        .flat_map(|f| (0..st.len()).map(move |s| (f, s)))
        .collect();
    let mut es: Vec<Engine> = (0..4)
        .map(|_| Engine::new(Model::load(&d).unwrap()))
        .collect();
    let mut score = |p: &P| -> f64 {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let tot = std::sync::Mutex::new(0.0);
        std::thread::scope(|sc| {
            for e in es.iter_mut() {
                let (next, tot, files, jobs, p) = (&next, &tot, &files, &jobs, p.clone());
                sc.spawn(move || {
                    e.p = p;
                    let rules = Rules::new();
                    loop {
                        let j = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if j >= jobs.len() {
                            break;
                        }
                        let (f, s) = jobs[j];
                        let mut rnd = 7;
                        e.hist = [0.0; STYLES];
                        let (mut n, mut bad) = (0, 0);
                        for l in &files[f] {
                            let ks: Vec<String> = l
                                .iter()
                                .map(|w| keys(w, st[s].0, &rules, &mut rnd))
                                .collect();
                            let kr: Vec<&str> = ks.iter().map(|x| x.as_str()).collect();
                            let mut cx = Ctx::default();
                            let mut k = 0;
                            for i in 0..kr.len() {
                                let t = e.decode(&kr[k..=i], &[], cx);
                                let m = if i + 1 == kr.len() {
                                    t.len()
                                } else if t.len() > 1 {
                                    1
                                } else {
                                    0
                                };
                                for x in t.into_iter().take(m) {
                                    cx = e.push(cx, &x);
                                    e.learn(&x);
                                    n += 1;
                                    if norm(&x.text) != norm(&l[k]) {
                                        bad += 1;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        *tot.lock().unwrap() += st[s].1 * 100.0 * bad as f64 / n as f64;
                    }
                });
            }
        });
        let x = *tot.lock().unwrap();
        x
    };
    let mut p = P::default();
    let mut b = score(&p);
    println!("dau {b:.3}");
    let get: Vec<(&str, fn(&mut P) -> &mut f32)> = vec![
        ("lam", |p| &mut p.lam),
        ("a2", |p| &mut p.a2),
        ("a3", |p| &mut p.a3),
        ("stay", |p| &mut p.stay),
        ("hop_ve", |p| &mut p.hop_ve),
        ("hop_ev", |p| &mut p.hop_ev),
        ("start_en", |p| &mut p.start_en),
        ("oov", |p| &mut p.oov),
        ("skip", |p| &mut p.skip),
        ("mid", |p| &mut p.mid),
        ("half", |p| &mut p.half),
        ("loan", |p| &mut p.loan),
        ("cancel", |p| &mut p.cancel),
        ("pre", |p| &mut p.pre),
        ("slang", |p| &mut p.slang),
        ("tone_skip_hat", |p| &mut p.tone_skip_hat),
        ("bare_given", |p| &mut p.bare_given),
        ("chan", |p| &mut p.chan),
        ("free", |p| &mut p.free),
        ("decay", |p| &mut p.decay),
        ("pr1", |p| &mut p.prior[1]),
        ("pr2", |p| &mut p.prior[2]),
        ("pr4", |p| &mut p.prior[4]),
    ];
    let mut step = vec![1.25f32; get.len()];
    'o: loop {
        let mut any = false;
        for (i, (nm, g)) in get.iter().enumerate() {
            for f in [step[i], 1.0 / step[i]] {
                if t0.elapsed().as_secs() > secs {
                    break 'o;
                }
                let mut q = p.clone();
                *g(&mut q) *= f;
                if (*nm == "decay" || *nm == "tone_skip_hat") && *g(&mut q) >= 0.99 {
                    continue;
                }
                let x = score(&q);
                if x < b - 0.005 {
                    b = x;
                    p = q;
                    any = true;
                    println!("{nm} x{f:.2} -> {b:.3}");
                    break;
                }
            }
        }
        if !any {
            for s in &mut step {
                *s = 1.0 + (*s - 1.0) / 2.0;
            }
            if step[0] < 1.05 {
                break;
            }
        }
    }
    println!("{b:.3} {p:?}");
}
