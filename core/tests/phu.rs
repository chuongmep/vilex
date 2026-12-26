//! About 50,000 cases for areas the other sets do not cover: backspace then ending the word, Telex tone changes, the
//! hoà and thuý style, moving the cursor into an older word, tapping Shift, capitals and punctuation with tone changes, extra keys and
//! long words.
//! The answers come from the spelling rules, the syllable list or required properties, not from Vilex.
//! To see every wrong case: VILEX_LOI=loi.txt cargo test --test phu -- --nocapture
use std::collections::{BTreeMap, HashSet};
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    syl::*,
    typer::*,
};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
fn engine() -> Engine {
    Engine::new(Model::load_static(MODEL).unwrap())
}

/// Special keys in a key sequence
const BACK: char = '\u{8}';
const SHIFT: char = '\u{e}';
const UNDO: char = '\u{1a}';
/// Moves the cursor one letter left, like an arrow key
const LEFT: char = '\u{2}';
/// Moves the cursor to the end of the text
const END: char = '\u{5}';

/// Most wrong cases allowed, not counting ambiguous ones. May only go down. The first run had 1,468 wrong:
/// group A
/// (backspace then ending the word let raw keys through, or ươ lost the horn of ư) and group H (a VNI word with one
/// digit next to a name with capitals). All fixed
const MOST_BAD: usize = 0;
/// Group counted separately: the task has more than one sensible answer
const VAGUE: &str = "(Ambiguous, not counted)";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Run {
    /// types in an input box and compares the text with the answer
    Field,
    /// types through the system input layer: only backspace and insert
    System,
    /// types, then taps Shift a full cycle: must return to the text before the taps
    Cycle,
}
#[derive(Clone)]
struct Case {
    group: &'static str,
    run: Run,
    method: Method,
    new_style: bool,
    keys: String,
    want: String,
}

fn typed(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        press(&mut t, e, c);
    }
    t.text.iter().collect()
}
fn press(t: &mut Typer, e: &mut Engine, c: char) {
    match c {
        BACK => t.backspace(),
        SHIFT => {
            t.switch(e, None);
        }
        UNDO => t.undo(),
        LEFT => {
            let (x, p) = (t.text.clone(), t.pos.saturating_sub(1));
            t.set(x, p);
        }
        END => {
            let x = t.text.clone();
            let n = x.len();
            t.set(x, n);
        }
        c => t.key(e, c),
    }
}
fn through_edits(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
    for c in keys.chars() {
        let r = match c {
            BACK => t.edit_backspace(),
            SHIFT => t.edit_switch(e),
            c => Some(t.edit_key(e, c)),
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
/// Types keys, then taps Shift once per reading. Returns (text after a full cycle, text before the taps)
fn cycle(e: &mut Engine, keys: &str) -> (String, String) {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        press(&mut t, e, c);
    }
    let before: String = t.text.iter().collect();
    let n = t.choices(e).map_or(0, |(_, w)| w.choices.len());
    if n >= 2 {
        for _ in 0..n {
            t.switch(e, None);
        }
    }
    (t.text.iter().collect(), before)
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    TelexEnd,
    TelexInline,
    VniEnd,
    VniInline,
}
const TONE_LETTER: [char; 6] = [' ', 's', 'f', 'r', 'x', 'j'];
fn tone_key(t: u8, vni: bool) -> char {
    if vni {
        (b'0' + t) as char
    } else {
        TONE_LETTER[t as usize]
    }
}
/// Keys for a syllable with all marks
fn keys(base: &str, tone: u8, how: How, new_style: bool) -> String {
    let v: Vec<char> = base.chars().collect();
    let vni = matches!(how, How::VniEnd | How::VniInline);
    let inline = matches!(how, How::TelexInline | How::VniInline);
    let at = tone_pos(&v, new_style);
    let t = (tone > 0).then(|| tone_key(tone, vni));
    let mut o = String::new();
    for (i, &c) in v.iter().enumerate() {
        o.push(plain(c));
        let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ');
        if c == 'o' && i > 0 && v[i - 1] == 'o' && !vni {
            o.push('o');
        }
        let hat = match c {
            _ if pair => None,
            'â' | 'ê' | 'ô' => Some(if vni { '6' } else { plain(c) }),
            'ă' => Some(if vni { '8' } else { 'w' }),
            'ơ' | 'ư' => Some(if vni { '7' } else { 'w' }),
            'đ' => Some(if vni { '9' } else { 'd' }),
            _ => None,
        };
        o.extend(hat);
        if inline && Some(i) == at {
            o.extend(t);
        }
    }
    if !inline {
        o.extend(t);
    }
    o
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

fn cases(e: &Engine) -> Vec<Case> {
    let mut o: Vec<Case> = vec![];
    let mut r = Rnd(31337);
    let add = |o: &mut Vec<Case>,
               group: &'static str,
               run: Run,
               method: Method,
               keys: String,
               want: String| {
        o.push(Case {
            group,
            run,
            method,
            new_style: false,
            keys,
            want,
        })
    };
    let w = |b: &str, t: u8| compose(b, t, false);
    // syllables in the model, common ones first. Leaves out oo (xoong): VNI cannot tell it from ô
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
    let is_en = |k: &str| e.model.en.contains_key(k.to_lowercase().as_str());
    // when the Telex keys match an English word, both readings are right
    let vague = |k: &str| is_en(k);
    // as in tests/many.rs: a word without marks, or with the right tone where a more common word only adds a vowel mark or
    // the bar of đ
    let mut by: BTreeMap<(String, u8), Vec<(String, f32)>> = BTreeMap::new();
    for ((b, t), id) in &e.model.ids {
        by.entry((b.chars().map(plain).collect(), *t))
            .or_default()
            .push((b.clone(), e.model.uni(*id)));
    }
    let odd = |b: &str, t: u8| {
        if t == 0 && b.is_ascii() {
            return true;
        }
        let Some(id) = e.model.ids.get(&(b.to_string(), t)) else {
            return false;
        };
        let mine = e.model.uni(*id);
        let bar = |s: &str| s.starts_with('đ');
        let hats = |s: &str| s.chars().skip(1).filter(|c| plain(*c) != *c).count();
        by[&(b.chars().map(plain).collect(), t)]
            .iter()
            .any(|(x, c)| {
                x != b
                    && *c < mine
                    && bar(x) >= bar(b)
                    && b.chars()
                        .zip(x.chars())
                        .all(|(p, q)| p == q || plain(p) == p)
                    && (hats(b) == 0 || hats(x) > hats(b))
            })
    };
    // the text left after deleting has a non-standard spelling, such as loà for lòa: the core may normalize it
    let unusual = |s: &str| {
        parse(&s.to_lowercase()).is_some_and(|(b, t)| compose(&b, t, false) != s.to_lowercase())
    };
    let mut tones: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for (b, t) in &syl {
        tones.entry(b.as_str()).or_default().push(*t);
    }
    for v in tones.values_mut() {
        v.sort();
    }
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
    let common: Vec<&(String, u8)> = syl
        .iter()
        .take(2000)
        .filter(|(b, t)| !vague(&keys(b, *t, How::TelexEnd, false)) && !(*t == 0 && b.is_ascii()))
        .collect();

    // A. backspace then ending the word: the text on screen must stay
    let ends = [" ", ", ", ". ", "? ", "\n"];
    let mut n = 0;
    for (i, (b, t)) in syl.iter().chain(syl.iter()).enumerate() {
        let full = w(b, *t);
        let len = full.chars().count();
        if len < 2 {
            continue;
        }
        let pass = i / syl.len();
        let how = [How::TelexEnd, How::VniEnd, How::TelexInline, How::VniInline][(i + pass) % 4];
        let k = keys(b, *t, how, false);
        let cut = 1 + (i + pass) % 3;
        if cut >= len {
            continue;
        }
        let left: String = full.chars().take(len - cut).collect();
        let end = ends[i % ends.len()];
        let run = if i % 4 == 3 { Run::System } else { Run::Field };
        // thist without its last t is this: a very common English word comes back, see english_comes_back in typing.rs
        let english = |k: &str| e.model.en.get(k).is_some_and(|cost| *cost < 6.3);
        let back = cut == 1 && english(&k[..k.len() - 1].to_lowercase());
        // chown is the command, not chơn, so there are other letters to delete
        let command = k == "chown";
        let g = if vague(&k) || odd(b, *t) || unusual(&left) || back || command {
            VAGUE
        } else if run == Run::System {
            "A. Backspace, then end the word, system input"
        } else {
            "A. Backspace, then end the word"
        };
        add(
            &mut o,
            g,
            run,
            if matches!(how, How::VniEnd | How::VniInline) {
                Method::Vni
            } else {
                Method::Mix
            },
            format!("{k}{}{end}", BACK.to_string().repeat(cut)),
            format!("{left}{end}"),
        );
        n += 1;
        if n >= 12000 {
            break;
        }
    }

    // B. Telex tone changes: vif then s gives ví, remove a mark with z
    let mut n = 0;
    for (i, &(b, a, z)) in pairs.iter().enumerate() {
        let k0 = keys(b, a, How::TelexEnd, false);
        let k = format!("{k0}{}", tone_key(z, false));
        let g = if vague(&k) || vague(&k0) || odd(b, z) {
            VAGUE
        } else {
            "B. Telex, tone changed right after a tone"
        };
        add(
            &mut o,
            g,
            Run::Field,
            if i % 3 == 0 {
                Method::Telex
            } else {
                Method::Mix
            },
            k + " ",
            w(b, z) + " ",
        );
        n += 1;
        if n >= 10000 {
            break;
        }
    }
    for (b, ts) in &tones {
        if !ts.contains(&0) {
            continue;
        }
        for &a in ts.iter().filter(|t| **t > 0) {
            let k0 = keys(b, a, How::TelexEnd, false);
            let k = format!("{k0}z");
            let g = if vague(&k) || vague(&k0) || odd(b, 0) {
                VAGUE
            } else {
                "B. Telex, tone removed with z"
            };
            if r.next(3) == 0 {
                add(&mut o, g, Run::Field, Method::Mix, k + " ", w(b, 0) + " ");
            }
        }
    }
    for _ in 0..1500 {
        let &(b, a, z) = r.pick(&pairs);
        let y = *r.pick(&tones[b]);
        if y == 0 || y == z {
            continue;
        }
        let k = format!(
            "{}{}{}",
            keys(b, a, How::TelexEnd, false),
            tone_key(z, false),
            tone_key(y, false)
        );
        add(
            &mut o,
            if vague(&k) || odd(b, y) {
                VAGUE
            } else {
                "B. Telex, tone changed twice"
            },
            Run::Field,
            Method::Mix,
            k + " ",
            w(b, y) + " ",
        );
    }

    // C. the hoà, thuý style: new tone placement. The other sets already test the old one
    let mut n = 0;
    for (i, (b, t)) in syl.iter().enumerate() {
        let diff = compose(b, *t, true) != compose(b, *t, false);
        for how in [How::TelexEnd, How::TelexInline, How::VniEnd, How::VniInline] {
            if !diff && how != [How::TelexEnd, How::VniEnd][i % 4 / 2] {
                continue;
            }
            let k = keys(b, *t, how, true);
            let want = compose(b, *t, true);
            let g = if vague(&k) || odd(b, *t) {
                VAGUE
            } else if diff {
                "C. hoà thuý style, words whose mark moves"
            } else {
                "C. hoà thuý style, words that stay the same"
            };
            for up in [false, true] {
                if up && !diff {
                    continue;
                }
                let (k, x) = if up {
                    (title(&k), title(&want))
                } else {
                    (k.clone(), want.clone())
                };
                o.push(Case {
                    group: g,
                    run: Run::Field,
                    method: Method::Mix,
                    new_style: true,
                    keys: k + " ",
                    want: x + " ",
                });
                n += 1;
            }
        }
        if n >= 5000 {
            break;
        }
    }

    // D. move the cursor back to the end of an older word, then change or add a tone. Other words stay
    let fix: Vec<&(&str, u8, u8)> = pairs
        .iter()
        .filter(|(b, a, _)| common.iter().any(|x| x.0 == *b && x.1 == *a))
        .collect();
    let bare: Vec<(&str, u8)> = tones
        .iter()
        .filter(|(b, ts)| {
            ts.contains(&0) && b.chars().count() > 1 && !is_en(&keys(b, 0, How::TelexEnd, false))
        })
        .flat_map(|(b, ts)| ts.iter().filter(|t| **t > 0).map(move |t| (*b, *t)))
        .collect();
    for i in 0..6000 {
        let n = 2 + r.next(3);
        let at = r.next(n - 1);
        let vni = i % 2 == 1;
        let how = if vni { How::VniEnd } else { How::TelexEnd };
        let (mut k, mut want, mut tail) = (String::new(), String::new(), 0usize);
        let add_tone = i % 3 == 2;
        for j in 0..n {
            let (piece, out, done) = if j == at {
                if add_tone {
                    let &(b, z) = r.pick(&bare);
                    (keys(b, 0, how, false), w(b, 0), w(b, z))
                } else {
                    let &&(b, a, z) = r.pick(&fix);
                    (keys(b, a, how, false), w(b, a), w(b, z))
                }
            } else {
                let (b, t) = r.pick(&common);
                let x = w(b, *t);
                (keys(b, *t, how, false), x.clone(), x)
            };
            k += &piece;
            k.push(' ');
            want += &done;
            want.push(' ');
            if j > at {
                tail += out.chars().count() + 1;
            }
        }
        // the cursor is after that word's space, move one more letter to reach the end of the word
        let z = tone_key(parse(want.split(' ').nth(at).unwrap()).unwrap().1, vni);
        let keys_all = format!("{k}{}{z}{END}", LEFT.to_string().repeat(tail + 1));
        add(
            &mut o,
            if add_tone {
                "D. Back to an older word, then add a tone"
            } else {
                "D. Back to an older word, then change the tone"
            },
            Run::Field,
            if vni { Method::Vni } else { Method::Mix },
            keys_all,
            want,
        );
    }

    // E. tap Shift: a full cycle returns to the old text, typing on keeps the change, undo restores the old text
    let en_words: Vec<&str> = {
        let mut v: Vec<(f32, &str)> = e.model.en.iter().map(|(w, c)| (*c, *w)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        v.into_iter()
            .map(|x| x.1)
            .filter(|w| w.len() > 2 && w.bytes().all(|c| c.is_ascii_lowercase()))
            .take(3000)
            .collect()
    };
    for i in 0..3000 {
        let k = if i % 3 == 0 {
            en_words[r.next(en_words.len())].to_string()
        } else {
            let (b, t) = r.pick(&common);
            keys(b, *t, [How::TelexEnd, How::VniEnd][i % 2], false)
        };
        let pre = [
            "",
            "hoom nay ",
            "ddi ",
            "minhf ",
            "the ",
            "cho tooi ",
            "I think ",
        ][i % 7];
        o.push(Case {
            group: "E. Shift tapped for a full cycle",
            run: Run::Cycle,
            method: Method::Mix,
            new_style: false,
            keys: format!("{pre}{k} "),
            want: String::new(),
        });
    }
    for i in 0..3000 {
        let (b, t) = r.pick(&common);
        let k = keys(b, *t, [How::TelexEnd, How::VniEnd][i % 2], false);
        let x = w(b, *t);
        // undo right after a tap must return exactly the typed text
        o.push(Case {
            group: "E. Shift tapped, then undo",
            run: Run::Field,
            method: Method::Mix,
            new_style: false,
            keys: format!("{k} {SHIFT}{UNDO}"),
            want: format!("{x} "),
        });
    }

    // H. capitals and punctuation with tone changes, names with capitals inside the word
    let marks = [",", ".", "?", "!", ":", ";", ")", "\"", "...", "-"];
    let mut n = 0;
    for (i, &(b, a, z)) in pairs.iter().enumerate().step_by(2) {
        let vni = i % 4 == 0;
        let k = format!(
            "{}{}",
            keys(b, a, if vni { How::VniEnd } else { How::TelexEnd }, false),
            tone_key(z, vni)
        );
        if !vni && (vague(&k) || vague(&keys(b, a, How::TelexEnd, false))) {
            continue;
        }
        let m = marks[i / 2 % marks.len()];
        let (k, x) = if m == ")" {
            (format!("({k})"), format!("({})", w(b, z)))
        } else {
            (format!("{k}{m}"), format!("{}{m}", w(b, z)))
        };
        add(
            &mut o,
            "H. Tone changed, then attached punctuation",
            Run::Field,
            if vni { Method::Vni } else { Method::Mix },
            k + " ",
            x + " ",
        );
        n += 1;
        if n >= 2500 {
            break;
        }
    }
    let mut n = 0;
    for &(b, a, z) in pairs.iter().filter(|x| x.0.chars().count() > 1).step_by(3) {
        let k0 = keys(b, a, How::TelexEnd, false);
        let k = format!("{k0}{}", tone_key(z, false));
        if vague(&k) || vague(&k0) {
            continue;
        }
        let x = w(b, z);
        add(
            &mut o,
            "H. Telex tone changed, leading capital",
            Run::Field,
            Method::Mix,
            title(&k) + " ",
            title(&x) + " ",
        );
        add(
            &mut o,
            "H. Telex tone changed, whole word in capitals",
            Run::Field,
            Method::Mix,
            k.to_uppercase() + " ",
            x.to_uppercase() + " ",
        );
        n += 2;
        if n >= 1500 {
            break;
        }
    }
    let brands = [
        "iPhone",
        "iPad",
        "macOS",
        "iOS",
        "McDonald",
        "YouTube",
        "GitHub",
        "LinkedIn",
        "TikTok",
        "PowerPoint",
        "JavaScript",
        "TypeScript",
        "PlayStation",
        "OpenAI",
        "ChatGPT",
        "WhatsApp",
        "PayPal",
        "eBay",
        "AirPods",
        "MacBook",
        "FedEx",
        "DeepMind",
        "SpaceX",
        "NodeJS",
        "PostgreSQL",
        "MySQL",
        "WordPress",
        "VnExpress",
        "ZaloPay",
        "MoMo",
        "ViettelPost",
        "GrabFood",
        "ShopeeFood",
        "VinFast",
        "BigC",
        "CoopMart",
        "FPTShop",
        "TheGioiDiDong",
        "DienMayXanh",
        "HoaSen",
    ];
    for _ in 0..1000 {
        let x = *r.pick(&brands);
        let (b1, t1) = r.pick(&common);
        let (b2, t2) = r.pick(&common);
        let how = *r.pick(&[How::TelexEnd, How::VniEnd]);
        add(
            &mut o,
            "H. Names with capitals inside, in a sentence",
            Run::Field,
            Method::Mix,
            format!(
                "{} {x} {} ",
                keys(b1, *t1, how, false),
                keys(b2, *t2, how, false)
            ),
            format!("{} {x} {} ", w(b1, *t1), w(b2, *t2)),
        );
    }

    // I. long words, and an extra letter inside a word that is deleted at once
    for (b, t) in &syl {
        for how in [How::TelexEnd, How::TelexInline, How::VniEnd, How::VniInline] {
            let k = keys(b, *t, how, false);
            if k.chars().count() < 8 {
                continue;
            }
            add(
                &mut o,
                if vague(&k) || odd(b, *t) {
                    VAGUE
                } else {
                    "I. Long words, eight keys or more"
                },
                Run::Field,
                Method::Mix,
                k + " ",
                w(b, *t) + " ",
            );
        }
    }
    let mut n = 0;
    while n < 3700 {
        let (b, t) = r.pick(&common);
        let how = *r.pick(&[How::TelexEnd, How::TelexInline, How::VniEnd, How::VniInline]);
        let k = keys(b, *t, how, false);
        let cs: Vec<char> = k.chars().collect();
        if cs.len() < 3 {
            continue;
        }
        let at = 1 + r.next(cs.len() - 1);
        let junk = *r.pick(&['k', 'q', 'v', 'b', 'h']);
        let mut kk: String = cs[..at].iter().collect();
        kk.push(junk);
        kk.push(BACK);
        kk.extend(&cs[at..]);
        add(
            &mut o,
            if vague(&k) {
                VAGUE
            } else {
                "I. Extra letter inside a word, deleted at once"
            },
            Run::Field,
            if matches!(how, How::VniEnd | How::VniInline) {
                Method::Vni
            } else {
                Method::Mix
            },
            kk + " ",
            w(b, *t) + " ",
        );
        n += 1;
    }
    let mut seen = HashSet::new();
    o.retain(|c| seen.insert((c.keys.clone(), c.method as u8, c.new_style, c.run as u8)));
    o
}

#[test]
fn more_cases() {
    let all = cases(&engine());
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<(usize, String)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|k| {
                let all = &all;
                s.spawn(move || {
                    let mut e = engine();
                    (k..all.len())
                        .step_by(n)
                        .filter_map(|i| {
                            let c = &all[i];
                            e.method = c.method;
                            e.new_style = c.new_style;
                            let (g, want) = match c.run {
                                Run::Field => (typed(&mut e, &c.keys), c.want.clone()),
                                Run::System => (through_edits(&mut e, &c.keys), c.want.clone()),
                                Run::Cycle => cycle(&mut e, &c.keys),
                            };
                            (g != want).then(|| (i, format!("{g:?}, expected {want:?}")))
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
        log += &format!("{}\t{:?}\t{}\n", c.group, c.keys, g);
        let s = shown.entry(c.group).or_default();
        if *s < 6 && c.group != VAGUE {
            *s += 1;
            println!("  {}: {:?} ({:?}) gives {g}", c.group, c.keys, c.method);
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f, log).unwrap();
    }
    for (g, (b, n)) in &sum {
        println!("{g}: {b} of {n} wrong");
    }
    let (v, vn) = sum.get(VAGUE).copied().unwrap_or_default();
    println!(
        "total: {} cases, {} wrong of {} with a certain answer",
        all.len(),
        bad.len() - v,
        all.len() - vn
    );
    assert!(
        all.len() >= 41_000,
        "there must be at least 41,000 cases, found {}",
        all.len()
    );
    assert!(
        bad.len() - v == MOST_BAD,
        "{} cases wrong, the allowed number is {MOST_BAD}",
        bad.len() - v
    );
}
