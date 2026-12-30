//! More than 50,000 generated cases for the VNI method. The answers come from the spelling rules and the syllable list,
//! not from Vilex.
//! The focus is changing marks: vi2 then 1 must give ví, as in every VNI input method.
//! To see every wrong case: VILEX_LOI=loi.txt cargo test --test vni -- --nocapture
use std::collections::BTreeMap;
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    syl::*,
    typer::*,
};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
fn engine(m: Method) -> Engine {
    let mut e = Engine::new(Model::load_static(MODEL).unwrap());
    e.method = m;
    e
}

const BACK: char = '\u{8}';
/// Most wrong cases allowed. May only go down
const MOST_BAD: usize = 0;

/// Types in an input box, like the web page
fn typed(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        if c == BACK {
            t.backspace()
        } else {
            t.key(e, c)
        }
    }
    t.text.iter().collect()
}
/// Types through the system input layer like Windows and macOS: only backspace and insert
fn through_edits(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
    for c in keys.chars() {
        let r = if c == BACK {
            t.edit_backspace()
        } else {
            Some(t.edit_key(e, c))
        };
        match r {
            Some(r) => {
                app.truncate(app.len().saturating_sub(r.delete));
                app.extend(r.insert.chars());
            }
            None if c == BACK => {
                app.pop();
            }
            None => {}
        }
    }
    app.iter().collect()
}

/// Where the mark keys go
#[derive(Clone, Copy, PartialEq)]
enum How {
    End,
    Inline,
    HatLast,
}
/// VNI keys of a syllable. The tone goes where how says, the circumflex, horn and bar of đ right after the letter, except
/// HatLast
fn vni(base: &str, tone: u8, how: How) -> String {
    let v: Vec<char> = base.chars().collect();
    let at = tone_pos(&v, false);
    let t = (tone > 0).then(|| (b'0' + tone) as char);
    let (mut o, mut late) = (String::new(), String::new());
    for (i, &c) in v.iter().enumerate() {
        o.push(plain(c));
        let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ'); // uo7 for both letters
        let hat = match c {
            _ if pair => None,
            'â' | 'ê' | 'ô' => Some('6'),
            'ă' => Some('8'),
            'ơ' | 'ư' => Some('7'),
            'đ' => Some('9'),
            _ => None,
        };
        if let Some(h) = hat {
            if how == How::HatLast && c != 'đ' {
                late.push(h)
            } else {
                o.push(h)
            }
        }
        if how == How::Inline && Some(i) == at {
            o.extend(t);
        }
    }
    o += &late;
    if how != How::Inline {
        o.extend(t);
    }
    o
}
fn digit(t: u8) -> char {
    (b'0' + t) as char
}
fn title(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

struct Rnd(u64);
impl Rnd {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.next(v.len())]
    }
}

#[derive(Clone)]
struct Case {
    group: &'static str,
    method: Method,
    system: bool,
    keys: String,
    want: String,
}

fn cases(e: &Engine) -> Vec<Case> {
    let mut o: Vec<Case> = vec![];
    let mut r = Rnd(2026);
    let push = |o: &mut Vec<Case>, group, keys: String, want: String| {
        o.push(Case {
            group,
            method: Method::Vni,
            system: false,
            keys,
            want,
        })
    };
    // syllables in the model, common ones first. Leaves out oo (xoong, soóc): VNI cannot tell it from ô
    let mut s: Vec<(f32, String, u8)> = e
        .model
        .ids
        .iter()
        .map(|((b, t), id)| (e.model.uni(*id), b.clone(), *t))
        .filter(|x| !x.1.contains("oo"))
        .collect();
    s.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| (&a.1, a.2).cmp(&(&b.1, b.2)))
    });
    let syl: Vec<(String, u8)> = s.into_iter().map(|x| (x.1, x.2)).collect();
    let w = |b: &str, t: u8| compose(b, t, false);
    // the real tones of each syllable without its tone
    let mut tones: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for (b, t) in &syl {
        tones.entry(b.as_str()).or_default().push(*t);
    }
    for v in tones.values_mut() {
        v.sort();
    }

    // 1. every syllable, all marks, three key orders
    for (how, g) in [
        (How::End, "All marks, tone at the end of the word"),
        (How::Inline, "All marks, tone right after the vowel"),
        (How::HatLast, "All marks, vowel mark at the end, then tone"),
    ] {
        for (b, t) in &syl {
            let k = vni(b, *t, how);
            if how != How::End && k == vni(b, *t, How::End) {
                continue;
            }
            push(&mut o, g, k + " ", w(b, *t) + " ");
        }
    }
    // 2. change the tone once: vi2 then 1 gives ví. Every pair of tones where both are real
    let pairs: Vec<(&str, u8, u8)> = tones
        .iter()
        .flat_map(|(b, ts)| {
            ts.iter().flat_map(move |&a| {
                ts.iter()
                    .filter(move |&&z| z != a && z != 0)
                    .map(move |&z| (*b, a, z))
            })
        })
        .filter(|x| x.1 > 0)
        .collect();
    for &(b, a, z) in &pairs {
        push(
            &mut o,
            "Tone changed right after a tone",
            format!("{}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
    }
    // still typing, no space yet: the text on screen must change at once
    for &(b, a, z) in pairs.iter().step_by(3) {
        push(
            &mut o,
            "Tone changed, no space typed yet",
            format!("{}{}", vni(b, a, How::End), digit(z)),
            w(b, z),
        );
    }
    // tone typed right after the vowel and changed right there, then the rest of the word: ho2 then 1 then a
    // gives hóa
    for &(b, a, z) in pairs.iter().step_by(4) {
        let k = vni(b, a, How::Inline);
        let Some(i) = k.find(digit(a)) else { continue };
        if i + 1 == k.len() {
            continue;
        }
        push(
            &mut o,
            "Tone changed inside the word",
            format!("{}{}{} ", &k[..=i], digit(z), &k[i + 1..]),
            w(b, z) + " ",
        );
    }
    // 3. change twice
    for _ in 0..4000 {
        let &(b, a, z) = r.pick(&pairs);
        let ts = &tones[b];
        let y = *r.pick(ts);
        if y == 0 || y == z {
            continue;
        }
        push(
            &mut o,
            "Tone changed twice",
            format!("{}{}{} ", vni(b, a, How::End), digit(z), digit(y)),
            w(b, y) + " ",
        );
    }
    // 4. remove the tone with digit 0
    for (b, ts) in &tones {
        if !ts.contains(&0) || b.is_ascii() && b.len() < 2 {
            continue;
        }
        for &a in ts.iter().filter(|t| **t > 0) {
            push(
                &mut o,
                "Tone removed with digit 0",
                format!("{}0 ", vni(b, a, How::End)),
                w(b, 0) + " ",
            );
        }
    }
    // 5. delete the last letter, type it again, then a new tone digit. There is no digit on screen to delete: ví only
    // has the letter í
    for &(b, a, z) in pairs.iter().step_by(2) {
        let Some(l) = b.chars().last().filter(|c| c.is_ascii()) else {
            continue;
        };
        push(
            &mut o,
            "Last letter deleted and retyped, then tone changed",
            format!("{}{BACK}{l}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
    }
    // 6. finish, space, delete the space, then change the tone
    for &(b, a, z) in pairs.iter().step_by(3) {
        push(
            &mut o,
            "Back after a space, then tone changed",
            format!("{} {BACK}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
    }
    // 7. capitals. A one-letter syllable in capitals looks like a code (A12, B12), so use two letters or more
    for &(b, a, z) in pairs.iter().step_by(2) {
        let (k, x) = (
            format!("{}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
        if b.chars().count() > 1 {
            push(
                &mut o,
                "Tone changed, leading capital",
                title(&k),
                title(&x),
            );
            push(
                &mut o,
                "Tone changed, whole word in capitals",
                k.to_uppercase(),
                x.to_uppercase(),
            );
        }
    }
    // 8. in a sentence: three to six common words, one has its tone changed
    let common: Vec<&(String, u8)> = syl.iter().take(2500).collect();
    let fix: Vec<&(&str, u8, u8)> = pairs
        .iter()
        .filter(|(b, _, z)| common.iter().take(2500).any(|x| x.0 == *b && x.1 == *z))
        .collect();
    for _ in 0..8000 {
        let n = 3 + r.next(4);
        let at = r.next(n);
        let (mut k, mut x) = (String::new(), String::new());
        for i in 0..n {
            if i == at {
                let &&(b, a, z) = r.pick(&fix);
                k += &format!("{}{}", vni(b, a, How::End), digit(z));
                x += &w(b, z);
            } else {
                let (b, t) = r.pick(&common);
                k += &vni(b, *t, [How::End, How::Inline][r.next(2)]);
                x += &w(b, *t);
            }
            k.push(' ');
            x.push(' ');
        }
        push(&mut o, "Tone changed in a sentence", k, x);
    }
    // 9. Mix, the default of Vilex, must also change tones with digits. Leaves out one-letter syllables: in this
    // method u23, a12 are codes
    for &(b, a, z) in pairs.iter().step_by(2).filter(|x| x.0.chars().count() > 1) {
        o.push(Case {
            group: "Mix, tone changed with digits",
            method: Method::Mix,
            system: false,
            keys: format!("{}{} ", vni(b, a, How::End), digit(z)),
            want: w(b, z) + " ",
        });
    }
    // 11. Mix: a word followed by 10 to 50 is a real number, not a tone and its removal: win10, ba10.
    // Only words without vowel marks
    for (b, ts) in &tones {
        if !b.is_ascii() || b.len() < 2 {
            continue;
        }
        for &a in ts.iter().filter(|t| **t > 0) {
            let k = format!("{}0 ", vni(b, a, How::End));
            o.push(Case {
                group: "Mix, word followed by 10 to 50",
                method: Method::Mix,
                system: false,
                keys: k.clone(),
                want: k,
            });
        }
    }
    // 10. through the system input layer, like Windows and macOS
    for &(b, a, z) in pairs.iter().step_by(3) {
        o.push(Case {
            group: "System input, tone changed",
            method: Method::Vni,
            system: true,
            keys: format!("{}{} ", vni(b, a, How::End), digit(z)),
            want: w(b, z) + " ",
        });
    }
    o
}

#[test]
fn vni_cases() {
    let all = cases(&engine(Method::Vni));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<(usize, String)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|k| {
                let all = &all;
                s.spawn(move || {
                    let (mut vni, mut mix) = (engine(Method::Vni), engine(Method::Mix));
                    (k..all.len())
                        .step_by(n)
                        .filter_map(|i| {
                            let c = &all[i];
                            let e = if c.method == Method::Mix {
                                &mut mix
                            } else {
                                &mut vni
                            };
                            let g = if c.system {
                                through_edits(e, &c.keys)
                            } else {
                                typed(e, &c.keys)
                            };
                            (g != c.want).then_some((i, g))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut sum: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for c in &all {
        sum.entry(c.group).or_default().1 += 1;
    }
    let mut bad = bad;
    bad.sort();
    let mut log = String::new();
    let mut shown: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, g) in &bad {
        let c = &all[*i];
        sum.get_mut(c.group).unwrap().0 += 1;
        log += &format!(
            "{}\t{}\t{}\t{}\n",
            c.group,
            c.keys.escape_debug(),
            g.escape_debug(),
            c.want.escape_debug()
        );
        let s = shown.entry(c.group).or_default();
        if *s < 8 {
            *s += 1;
            println!(
                "  {}: {:?} gives {:?}, expected {:?}",
                c.group, c.keys, g, c.want
            );
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f, log).unwrap();
    }
    for (g, (b, n)) in &sum {
        println!("{g}: {b} of {n} wrong");
    }
    println!("VNI total: {} of {} wrong", bad.len(), all.len());
    assert!(
        all.len() >= 50_000,
        "there must be at least 50,000 cases, found {}",
        all.len()
    );
    assert!(
        bad.len() == MOST_BAD,
        "VNI has {} failures, the allowed number is {MOST_BAD}",
        bad.len()
    );
}

/// Someone who types marks as digits clicks behind the n of đôn, which is on screen already, and types 5
#[test]
fn digits_go_on_with_a_word_on_screen() {
    let mut e = engine(Method::Mix);
    let mut t = Typer::tail();
    for c in "to6i d9i ho5c tie6ng1 Vie6t5 ".chars() {
        t.edit_key(&mut e, c);
    }
    assert_eq!(e.types_digits(), Some(true));
    for (word, key, want) in [
        ("đôn", '5', "độn"),
        ("đôn", 'j', "độn"),
        ("hô", '5', "hộ"),
        ("tiêng", '1', "tiếng"),
    ] {
        t.forget();
        t.set(word.chars().collect(), word.chars().count());
        t.edit_key(&mut e, key);
        assert_eq!(t.text.iter().collect::<String>(), want);
    }
}
