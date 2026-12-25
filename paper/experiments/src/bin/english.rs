//! Types plain English text through the real editing layer, exactly as an application would see it.
//! usage: english <model.bin> <text file, one sentence per line>
//! Measures the finished text, the word shown when its space is pressed, and what flickers while typing.
use vilex_core::{engine::Engine, model::Model, sim::classic, syl::Rules, typer::*};

/// words, wrong at the end, wrong at the separator, keys, keys after which the word on screen differs from the keys typed
type Row = [usize; 5];

fn sentence(e: &mut Engine, kind: Kind, before: &str, line: &str) -> Row {
    e.reset();
    let mut t = Typer::tail();
    t.kind = kind;
    for c in before.chars() {
        t.edit_key(e, c);
    }
    let (mut screen, mut typed, mut r) = (Vec::<char>::new(), String::new(), [0; 5]);
    let last = |s: &str| s.rsplit(' ').next().unwrap().to_string();
    for c in line.chars().chain(['\n']) {
        let edit = t.edit_key(e, c);
        screen.truncate(screen.len() - edit.delete.min(screen.len()));
        screen.extend(edit.insert.chars());
        typed.push(c);
        r[3] += 1;
        let (now, want) = (screen.iter().collect::<String>(), typed.as_str());
        r[4] += (last(&now) != last(want)) as usize;
        if c == ' ' || c == '\n' {
            r[2] += (now.split_whitespace().last() != want.split_whitespace().last()) as usize;
        }
    }
    let out: String = screen.iter().collect();
    for (a, b) in out.split_whitespace().zip(line.split_whitespace()) {
        r[0] += 1;
        r[1] += (a != b) as usize;
    }
    r
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = std::fs::read(&a[1]).unwrap();
    let text = std::fs::read_to_string(&a[2]).unwrap();
    let ls: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    println!("{} sentences", ls.len());
    let (rules, mut n, mut w) = (Rules::new(), 0, 0);
    for x in text.split_whitespace() {
        n += 1;
        w += (classic(x, false, false, &rules) != x) as usize;
    }
    println!(
        "telex, plain | words {n} | final {:.2}",
        100.0 - 100.0 * w as f64 / n as f64
    );
    let bare =
        "hom nay toi di hoc tieng viet voi ban be o truong roi ve nha an com cung gia dinh\n";
    for (name, kind, guess, before) in [
        ("telex, syllable check", Kind::Telex, false, ""),
        ("vni", Kind::Vni, false, ""),
        ("vilex, guess off", Kind::Vilex, false, ""),
        ("vilex, guess on", Kind::Vilex, true, ""),
        (
            "vilex, guess on, after unmarked Vietnamese",
            Kind::Vilex,
            true,
            bare,
        ),
    ] {
        let rows: Vec<Row> = std::thread::scope(|s| {
            let hs: Vec<_> = ls
                .chunks(ls.len().div_ceil(4))
                .map(|c| {
                    let d = &d;
                    s.spawn(move || {
                        let mut e = Engine::new(Model::load(d).unwrap());
                        e.guess = guess;
                        c.iter()
                            .map(|l| sentence(&mut e, kind, before, l))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let t = rows
            .iter()
            .fold([0; 5], |t, r| std::array::from_fn(|i| t[i] + r[i]));
        let mut g = 12345u64;
        let mut b: Vec<f64> = (0..2000)
            .map(|_| {
                let (mut n, mut w) = (0, 0);
                for _ in 0..rows.len() {
                    g = g
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    let r = rows[((g >> 33) as usize) % rows.len()];
                    n += r[0];
                    w += r[1];
                }
                100.0 - 100.0 * w as f64 / n as f64
            })
            .collect();
        b.sort_by(|x, y| x.total_cmp(y));
        let p = |x: usize, y: usize| 100.0 * x as f64 / y as f64;
        println!(
            "{name} | words {} | final {:.2} [{:.2},{:.2}] | at separator {:.2} | keys showing another word {:.2}",
            t[0],
            100.0 - p(t[1], t[0]),
            b[50],
            b[1949],
            100.0 - p(t[2], t[0]),
            p(t[4], t[3])
        );
    }
}
