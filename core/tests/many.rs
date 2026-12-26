//! More than ten thousand generated cases. The answers come from the spelling rules or from the typed text itself,
//! not from Vilex.
//! To see every wrong case: VILEX_LOI=loi.txt cargo test --test many. To add real sentences, one per line:
//! VILEX_CAU=cau.txt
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

const BACK: char = '\u{8}';
const SHIFT: char = '\u{e}';
/// Types in an input box
fn typed(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        match c {
            BACK => t.backspace(),
            SHIFT => {
                t.switch(e, None);
            }
            c => t.key(e, c),
        }
    }
    t.text.iter().collect()
}
#[derive(Clone)]
struct Case {
    group: &'static str,
    keys: String,
    want: String,
}

/// Ways to type the same syllable with all marks
#[derive(Clone, Copy, PartialEq)]
enum How {
    TelexEnd,
    TelexInline,
    TelexToneFirst,
    TelexHatLast,
    VniEnd,
    VniInline,
    VniHatLast,
    HatLetterToneDigit,
}
const HOWS: [(How, &str); 8] = [
    (How::TelexEnd, "Telex, tone at the end of the word"),
    (How::TelexInline, "Telex, tone right after the vowel"),
    (How::TelexToneFirst, "Telex, tone before the vowel mark"),
    (How::TelexHatLast, "Telex, vowel mark at the end, then tone"),
    (How::VniEnd, "VNI, tone at the end of the word"),
    (How::VniInline, "VNI, tone right after the vowel"),
    (How::VniHatLast, "VNI, vowel mark at the end, then tone"),
    (
        How::HatLetterToneDigit,
        "Vowel marks as letters, tones as digits",
    ),
];
fn type_word(base: &str, tone: u8, how: How) -> String {
    use How::*;
    let v: Vec<char> = base.chars().collect();
    let vni = matches!(how, VniEnd | VniInline | VniHatLast);
    let t = match (tone, vni || how == HatLetterToneDigit) {
        (0, _) => None,
        (t, true) => Some((b'0' + t) as char),
        (t, false) => Some([' ', 's', 'f', 'r', 'x', 'j'][t as usize]),
    };
    let at = tone_pos(&v, false);
    let (mut o, mut late) = (String::new(), String::new());
    for (i, &c) in v.iter().enumerate() {
        o.push(plain(c));
        let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ'); // uow, uo7 for both letters
        let hat = match c {
            _ if pair => None,
            'â' | 'ê' | 'ô' => Some(if vni { '6' } else { plain(c) }),
            'ă' => Some(if vni { '8' } else { 'w' }),
            'ơ' | 'ư' => Some(if vni { '7' } else { 'w' }),
            'đ' => Some(if vni { '9' } else { 'd' }),
            _ => None,
        };
        let here = Some(i) == at;
        // a real oo, as in xoong: Telex types three o's
        if c == 'o' && i > 0 && v[i - 1] == 'o' && !vni {
            o.push('o');
        }
        if how == TelexToneFirst && here {
            o.extend(t);
        }
        if let Some(h) = hat {
            if matches!(how, TelexHatLast | VniHatLast) && c != 'đ' {
                late.push(h)
            } else {
                o.push(h)
            }
        }
        if matches!(how, TelexInline | VniInline) && here {
            o.extend(t);
        }
    }
    o += &late;
    if !matches!(how, TelexInline | VniInline | TelexToneFirst) {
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

/// Unix commands that are no word in the English dictionary: chown, also the keys of chơn, a syllable of place names
const COMMANDS: [&str; 1] = ["chown"];
/// A group counted separately, where the task has several answers
const VAGUE: &str = "(Ambiguous, not counted)";
/// VNI keys of a rare syllable that are far more often a code. On their own they stay as typed
const CODES: [&str; 10] = [
    "a4", "e1", "i3", "i5", "o1", "co2", "so2", "no2", "top1", "top5",
];
struct Data {
    /** syllables in the model, common ones first */
    syl: Vec<(String, u8)>,
    /** English words, common ones first */
    en: Vec<&'static str>,
    /** every Telex key sequence with all marks */
    telex: HashSet<String>,
}
fn data(e: &Engine) -> Data {
    let mut s: Vec<(f32, String, u8)> = e
        .model
        .ids
        .iter()
        .map(|((b, t), id)| (e.model.uni(*id), b.clone(), *t))
        .collect();
    s.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| (&a.1, a.2).cmp(&(&b.1, b.2)))
    });
    let syl: Vec<(String, u8)> = s.into_iter().map(|x| (x.1, x.2)).collect();
    let mut en: Vec<(f32, &'static str)> = e.model.en.iter().map(|(w, c)| (*c, *w)).collect();
    en.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
    let mut telex = HashSet::new();
    for (b, t) in &syl {
        for h in [
            How::TelexEnd,
            How::TelexInline,
            How::TelexToneFirst,
            How::TelexHatLast,
        ] {
            telex.insert(type_word(b, *t, h));
        }
    }
    Data {
        syl,
        en: en
            .into_iter()
            .map(|x| x.1)
            .filter(|w| w.len() > 1 && w.bytes().all(|c| c.is_ascii_lowercase()))
            .collect(),
        telex,
    }
}

fn cases(e: &Engine) -> Vec<Case> {
    let d = data(e);
    let mut o: Vec<Case> = vec![];
    let mut r = Rnd(7);
    let word = |b: &str, t: u8| compose(b, t, false);
    let is_en = |k: &str| e.model.en.contains_key(k) || COMMANDS.contains(&k);
    // Tasks without a single answer: a word typed with no marks, or with the right tone where another more
    // common word only adds a vowel mark or the bar of đ.
    // Vilex guesses here on purpose, so they are counted separately, neither right nor wrong
    let mut by: BTreeMap<(String, u8), Vec<(String, f32)>> = BTreeMap::new();
    for ((b, t), id) in &e.model.ids {
        by.entry((b.chars().map(plain).collect(), *t))
            .or_default()
            .push((b.clone(), e.model.uni(*id)));
    }
    let vague = |b: &str, t: u8| {
        if t == 0 && b.is_ascii() {
            return true;
        }
        let mine = e.model.uni(e.model.ids[&(b.to_string(), t)]);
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
    // 1. every syllable, all marks, on its own. Those that match English are kept apart, both readings are right
    for (h, name) in HOWS {
        for (b, t) in &d.syl {
            let k = type_word(b, *t, h);
            let want = word(b, *t);
            if k != want && is_en(&k) {
                continue;
            }
            o.push(Case {
                group: if vague(b, *t)
                    || b.contains("oo") && name.starts_with("VNI")
                    || CODES.contains(&k.as_str())
                {
                    VAGUE
                } else {
                    name
                },
                keys: k + " ",
                want: want + " ",
            });
        }
    }
    // 2. capitals
    for (b, t) in &d.syl {
        let (k, w) = (type_word(b, *t, How::TelexEnd), word(b, *t));
        if is_en(&k) {
            continue;
        }
        if vague(b, *t) {
            continue;
        }
        o.push(Case {
            group: "Leading capital",
            keys: title(&k) + " ",
            want: title(&w) + " ",
        });
        if b.chars().count() > 1 {
            o.push(Case {
                group: "Whole word in capitals",
                keys: k.to_uppercase() + " ",
                want: w.to_uppercase() + " ",
            });
        }
    }
    let common = &d.syl[..1500.min(d.syl.len())];
    let safe: Vec<&(String, u8)> = common
        .iter()
        .filter(|(b, t)| !is_en(&type_word(b, *t, How::TelexEnd)) && !vague(b, *t))
        .collect();
    let both = |x: &(String, u8), h: How| (type_word(&x.0, x.1, h), word(&x.0, x.1));
    // 3. fixing midway: an extra letter deleted, all deleted and retyped, going back after a space
    for x in &safe {
        let (k, w) = both(x, How::TelexEnd);
        let n = w.chars().count();
        o.push(Case {
            group: "Extra letter, then deleted",
            keys: format!("{k}q\u{8} "),
            want: format!("{w} "),
        });
        o.push(Case {
            group: "All deleted, then retyped",
            keys: format!("{k}{}{k} ", "\u{8}".repeat(n)),
            want: format!("{w} "),
        });
        o.push(Case {
            group: "Space deleted, then typed again",
            keys: format!("{k} \u{8} "),
            want: format!("{w} "),
        });
        // delete a letter and type the same one again, existing marks must stay
        let last = w.chars().last().unwrap();
        if last.is_ascii() {
            o.push(Case {
                group: "Last letter deleted, then retyped",
                keys: format!("{k}\u{8}{last} "),
                want: format!("{w} "),
            });
        }
    }
    // 4. attached punctuation
    for x in &safe {
        let (k, w) = both(x, [How::TelexEnd, How::VniEnd][r.next(2)]);
        for (a, z) in [
            ("", ","),
            ("", "."),
            ("", "?"),
            ("", "!"),
            ("", ":"),
            ("", ";"),
            ("\"", "\""),
            ("(", ")"),
            ("“", "”"),
            ("", "\n"),
            ("", "..."),
            ("- ", ""),
            ("*", "*"),
            ("[", "]"),
        ] {
            if r.next(4) == 0 {
                o.push(Case {
                    group: "Attached punctuation",
                    keys: format!("{a}{k}{z} "),
                    want: format!("{a}{w}{z} "),
                });
            }
        }
    }
    // 5. two words joined by a hyphen or a slash
    for _ in 0..1200 {
        let (x, y) = (*r.pick(&safe), *r.pick(&safe));
        let ((a, b), (c, f)) = (both(x, How::TelexEnd), both(y, How::TelexEnd));
        let s = *r.pick(&["-", "/", ", ", ". ", " - ", " + ", " & "]);
        o.push(Case {
            group: "Two words joined by punctuation",
            keys: format!("{a}{s}{c} "),
            want: format!("{b}{s}{f} "),
        });
    }
    // 6. common English
    let plain_en: Vec<&str> =
        d.en.iter()
            .take(6000)
            .copied()
            .filter(|w| !d.telex.contains(*w))
            .collect();
    for w in &plain_en {
        // hat, rap, gap: also Vietnamese words without marks
        if by.keys().any(|k| k.0 == **w) {
            continue;
        }
        o.push(Case {
            group: "English word on its own",
            keys: format!("{w} "),
            want: format!("{w} "),
        });
        o.push(Case {
            group: "English word in capitals",
            keys: format!("{} ", title(w)),
            want: format!("{} ", title(w)),
        });
    }
    let few: Vec<&str> = plain_en
        .iter()
        .take(2500)
        .copied()
        .filter(|w| w.len() > 3)
        .collect();
    for w in &few {
        let (a, b) = *r.pick(&[
            ("tooi ddang ", "tôi đang "),
            ("cais ", "cái "),
            ("nhuwngx ", "những "),
            ("cho mình ", "cho mình "),
            ("rất ", "rất "),
        ]);
        if a.is_ascii() {
            o.push(Case {
                group: "English word after Vietnamese",
                keys: format!("{a}{w} "),
                want: format!("{b}{w} "),
            });
        }
        let x = *r.pick(&safe);
        let (k, v) = both(x, How::TelexEnd);
        o.push(Case {
            group: "Vietnamese word after English",
            keys: format!("{w} {k} "),
            want: format!("{w} {v} "),
        });
    }
    // 7. codes, addresses, file names, numbers
    let en = |r: &mut Rnd| few[r.next(few.len().min(1200))];
    let vn = |r: &mut Rnd| r.pick(&safe).0.chars().map(plain).collect::<String>();
    for _ in 0..350 {
        let (a, b, c, n) = (en(&mut r), en(&mut r), en(&mut r), r.next(9999));
        let v = vn(&mut r);
        for (g, s) in [
            ("Email address", format!("{a}.{b}{n}@{c}.com")),
            ("Email address", format!("{v}{n}@gmail.com")),
            ("Web address", format!("https://{a}.com/{b}/{c}?id={n}")),
            ("Web address", format!("www.{a}{b}.vn/{v}-{c}")),
            ("Web address", format!("{a}.com.vn")),
            ("File name, path", format!("/home/{a}/{b}.txt")),
            ("File name, path", format!("C:\\{a}\\{b}\\{c}.docx")),
            ("File name, path", format!("{a}_{b}.json")),
            ("File name, path", format!("./{a}/{b}.rs")),
            (
                "Variable name, command",
                format!("{a}{}{}", title(b), title(c)),
            ),
            ("Variable name, command", format!("{a}_{b}_{c}")),
            ("Variable name, command", format!("{a}.{b}({c})")),
            ("Variable name, command", format!("--{a}-{b}")),
            (
                "Variable name, command",
                format!("{}_{}", a.to_uppercase(), b.to_uppercase()),
            ),
            ("Variable name, command", format!("{a}[{}]", n % 10)),
            ("Variable name, command", format!("<{a}>{b}</{a}>")),
            ("Variable name, command", format!("${a}={b};")),
            ("Tags and mentions", format!("#{a}{b}")),
            ("Tags and mentions", format!("@{a}{n}")),
        ] {
            o.push(Case {
                group: g,
                keys: s.clone() + " ",
                want: s + " ",
            });
        }
    }
    for i in 0..1000 {
        let (a, b, c) = (r.next(31) + 1, r.next(12) + 1, r.next(9999));
        let s = match i % 14 {
            0 => format!("{a}/{b}/20{:02}", c % 100),
            1 => format!("{a}-{b}-2026"),
            2 => format!("{:02}:{:02}", a % 24, c % 60),
            3 => format!("{a}h{:02}", c % 60),
            4 => format!("{c}k"),
            5 => format!("{a}tr{b}"),
            6 => format!("{a}.{:03}.000đ", c % 1000),
            7 => format!("{a}%"),
            8 => format!("{a}kg"),
            9 => format!("{a}x{b}"),
            10 => format!("0{}", 900000000 + c * 9973),
            11 => format!("{a},{b}"),
            12 => format!("{c}m2"),
            _ => format!("+84{}", 900000000 + c),
        };
        o.push(Case {
            group: "Numbers, dates, times, units",
            keys: s.clone() + " ",
            want: s + " ",
        });
    }
    for a in [
        "A", "B", "C", "F", "G", "H", "I", "K", "M", "N", "Q", "S", "T", "V", "X",
    ] {
        for n in 0..60 {
            let s = format!("{a}{n}");
            o.push(Case {
                group: "Letter and digit codes (A4, B12)",
                keys: s.clone() + " ",
                want: s + " ",
            });
        }
    }
    for s in "iphone15 iPhone15 mp3 mp4 h264 covid19 COVID-19 sha256 md5 utf8 UTF-8 base64 win10 \
        win11 top10 top20 ps5 PS5 rtx4090 s24 S24 a55 f1 F12 wifi6 usb3 vitamin3 b2b B2B 4g 5G \
        i7 i5 ipv4 IPv6 x64 x86 ES6 h1 h2 web3 k8s i18n 3d 2D 4K o2 co2 CO2 H2O pm2 gpt4 GPT-4 \
        m1 M2 g7 G20 u23 U23 ko dc vs vcl ntn tks thks ok oke okk hihi haha hehe kkk zzz hmm brb \
        asap lol wtf omg btw idk fyi CEO CTO HR IT PR KPI GDP API SDK CSS HTML SQL AWS CPU GPU \
        RAM SSD USB HDMI PDF TPHCM HN SG VN THPT UBND"
        .split(' ')
    {
        o.push(Case {
            group: "Abbreviations, device names",
            keys: format!("{s} "),
            want: format!("{s} "),
        });
    }
    // 8. pairs of syllables that often go together, all marks, many styles
    for _ in 0..4000 {
        let mut k = String::new();
        let mut w = String::new();
        for _ in 0..3 {
            let x = *r.pick(&safe);
            let h = HOWS[r.next(6)].0;
            let (a, b) = both(x, h);
            k += &a;
            k.push(' ');
            w += &b;
            w.push(' ');
        }
        if k.split(' ').any(is_en) {
            continue;
        }
        o.push(Case {
            group: "Three words, each in its own style",
            keys: k,
            want: w,
        });
    }
    // less usual styles
    for x in &safe {
        let (b, t) = (&x.0, x.1);
        let w = word(b, t);
        let (k, _) = both(x, How::TelexEnd);
        let v = type_word(b, t, How::VniEnd);
        if v.bytes().filter(|c| c.is_ascii_digit()).count() > 0 && b.chars().count() > 2 {
            o.push(Case {
                group: "VNI, whole word in capitals",
                keys: v.to_uppercase() + " ",
                want: w.to_uppercase() + " ",
            });
        }
        if t > 0 {
            let bad = ["", "f", "s", "x", "r", "s"][t as usize];
            let good = [" ", "s", "f", "r", "x", "j"][t as usize];
            let k0 = type_word(b, 0, How::TelexEnd);
            let z = format!("{k0}{bad}{good}");
            if !b.ends_with(['c', 'p', 't', 'h']) && !is_en(&z) {
                o.push(Case {
                    group: "Wrong tone, then the right one typed over it",
                    keys: z + " ",
                    want: format!("{w} "),
                });
            }
        }
        if b.contains("ươ") {
            let z = k.replacen("uow", "uwow", 1);
            o.push(Case {
                group: "w typed twice for ươ",
                keys: format!("{z} "),
                want: format!("{w} "),
            });
        }
        if let Some(i) = b.find('ư') {
            if !b.contains("ươ") && i > 0 {
                let z = k.replacen("uw", "w", 1);
                if !is_en(&z) {
                    o.push(Case {
                        group: "A lone w is ư (tw, nhw)",
                        keys: format!("{z} "),
                        want: format!("{w} "),
                    });
                }
            }
        }
        for q in ["ddi", "tooi", "ban"] {
            let a = match q {
                "ddi" => "đi",
                "tooi" => "tôi",
                _ => "bạn",
            };
            if q != "ban" {
                o.push(Case {
                    group: "After a word with all marks",
                    keys: format!("{q} {k} "),
                    want: format!("{a} {w} "),
                });
            }
        }
    }
    // double the mark key to cancel, following the Telex convention
    for w in &plain_en {
        let b = w.as_bytes();
        if w.len() > 3
            && matches!(b[b.len() - 1], b's' | b'f' | b'r' | b'x')
            && b[b.len() - 2] != b[b.len() - 1]
        {
            o.push(Case {
                group: "Last key doubled to cancel the mark",
                keys: format!("{w}{} ", b[b.len() - 1] as char),
                want: format!("{w} "),
            });
        }
    }
    // 9. real sentences supplied by whoever runs this
    if let Ok(t) = std::env::var("VILEX_CAU").map(|f| std::fs::read_to_string(f).unwrap()) {
        for (i, l) in t.lines().enumerate() {
            let h = HOWS[[0, 1, 4][i % 3]].0;
            let k: String = l
                .split(' ')
                .map(|w| {
                    let up: Vec<bool> = w.chars().map(|c| c.is_uppercase()).collect();
                    match parse(&w.to_lowercase()) {
                        Some((b, t)) if Rules::new().level(&b, t) > 0 => {
                            let k = type_word(&b, t, h);
                            if up.len() > 1 && up.iter().all(|x| *x) {
                                k.to_uppercase()
                            } else if up[0] {
                                title(&k)
                            } else {
                                k
                            }
                        }
                        _ => w.to_string(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
            if k.is_ascii() {
                o.push(Case {
                    group: "Real sentences, all marks",
                    keys: k + " ",
                    want: l.to_string() + " ",
                });
            }
        }
    }
    o
}

/// Mixed English and Vietnamese sentences from anh_viet.txt. Returns (item, correct sentence, keys)
fn mixed() -> Vec<(bool, &'static str, String, String)> {
    let src = include_str!("anh_viet.txt");
    let rules = Rules::new();
    let mut r = Rnd(2026);
    let mut words: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut part = false;
    let mut o = vec![];
    let mut seen = HashSet::new();
    for l in src.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if let Some((k, v)) = l.split_once(" = ") {
            words.insert(k, v.split(", ").collect());
            continue;
        }
        if l.starts_with('[') {
            part = l == "[giữ]";
            continue;
        }
        for n in 0..180 {
            // {group} is where the English word goes, the rest is Vietnamese with all marks
            let (mut want, mut keys, mut rest) = (String::new(), String::new(), l);
            let how = [How::TelexEnd, How::TelexInline, How::VniEnd][n % 3];
            let viet = |s: &str| {
                s.split_inclusive(|c: char| !c.is_alphabetic())
                    .map(|w| {
                        let (a, z) = w
                            .char_indices()
                            .last()
                            .filter(|c| !c.1.is_alphabetic())
                            .map_or((w, ""), |c| w.split_at(c.0));
                        match parse(&a.to_lowercase()) {
                            Some((b, t)) if rules.level(&b, t) > 0 => {
                                let k = type_word(&b, t, how);
                                (if a.chars().next().unwrap().is_uppercase() {
                                    title(&k)
                                } else {
                                    k
                                }) + z
                            }
                            _ => w.to_string(),
                        }
                    })
                    .collect::<String>()
            };
            while let Some((a, b)) = rest.split_once('{') {
                let (name, z) = b.split_once('}').unwrap();
                let w = *r.pick(&words[name]);
                want += a;
                want += w;
                keys += &viet(a);
                keys += &if name == "ten" || !w.is_ascii() {
                    viet(w)
                } else {
                    w.to_string()
                };
                rest = z;
            }
            want += rest;
            keys += &viet(rest);
            if n % 4 == 0 {
                want = title(&want);
                keys = title(&keys);
            }
            let end = [" ", ". ", "? ", "\n"][n / 3 % 4];
            want += end;
            keys += end;
            if seen.insert(keys.clone()) {
                o.push((
                    part,
                    [
                        "Telex, tone at the end",
                        "Telex, tone inside the word",
                        "VNI",
                    ][n % 3],
                    want,
                    keys,
                ));
            }
        }
    }
    o
}

#[test]
fn mixed_english_vietnamese() {
    let all = mixed();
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
                            let g = typed(&mut e, &all[i].3);
                            (g != all[i].2).then_some((i, g))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut sum: BTreeMap<(bool, &str), [usize; 4]> = BTreeMap::new();
    let mut log = String::new();
    let mut wrong: BTreeMap<(bool, String), usize> = BTreeMap::new();
    for (p, h, w, _) in &all {
        let s = sum.entry((*p, *h)).or_default();
        s[1] += 1;
        s[3] += w.split_whitespace().count();
    }
    for (i, g) in &bad {
        let (p, h, w, k) = &all[*i];
        let s = sum.get_mut(&(*p, *h)).unwrap();
        s[0] += 1;
        log += &format!(
            "{}\t{k:?}\t{g:?}\t{w:?}\n",
            if *p { "held out" } else { "for fixing" }
        );
        for ((a, b), k) in g
            .split_whitespace()
            .zip(w.split_whitespace())
            .zip(k.split_whitespace())
        {
            if a != b {
                s[2] += 1;
                *wrong
                    .entry((*p, format!("{k} gives {a}, should be {b}")))
                    .or_default() += 1;
            }
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f + ".tron", log).unwrap();
    }
    for ((p, h), [a, b, c, d]) in &sum {
        println!(
            "Mixed, templates {}, {h}: {a} of {b} sentences wrong, {c} of {d} words wrong",
            if *p { "held out" } else { "for fixing" }
        );
    }
    let mut w: Vec<_> = wrong.into_iter().filter(|x| !x.0 .0).collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1));
    for ((_, x), n) in w.iter().take(90) {
        println!("  {n} times: {x}");
    }
    println!(
        "Mixed: {} of {} sentences wrong in total",
        bad.len(),
        all.len()
    );
    // with guessing on a few more are wrong: son gives sơn, nha gives nhà
    let on: usize = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|k| {
                let all = &all;
                s.spawn(move || {
                    let mut e = engine();
                    e.guess = true;
                    (k..all.len())
                        .step_by(n)
                        .filter(|i| typed(&mut e, &all[*i].3) != all[*i].2)
                        .count()
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).sum()
    });
    println!("Mixed, guessing on: {on} of {} sentences wrong", all.len());
    assert!(
        // was 80 and 110 while theme always stayed English. As thêm it is right far more often, see spoken.rs, but a few
        // sentences here do mean a theme
        bad.len() <= 85 && on <= 114,
        "more wrong sentences than before"
    );
}

const LEVELS: [&str; 7] = [
    "Level 1, phrases",
    "Level 2, Vietnamese sentences",
    "Level 3, combined Vietnamese sentences",
    "Level 4, English sentences",
    "Level 5, mixed sentences",
    "Level 6, paragraphs in two languages",
    "Level 7, typos fixed inside a paragraph",
];
/// Keys for a sentence with all marks. en: words without marks stay as they are
fn keys_of(rules: &Rules, s: &str, how: How) -> String {
    s.split_inclusive(|c: char| !c.is_alphabetic())
        .map(|w| {
            let (a, z) = w
                .char_indices()
                .last()
                .filter(|c| !c.1.is_alphabetic())
                .map_or((w, ""), |c| w.split_at(c.0));
            match parse(&a.to_lowercase()) {
                Some((b, t)) if !a.is_ascii() && rules.level(&b, t) > 0 => {
                    let k = type_word(&b, t, how);
                    (if a.chars().next().unwrap().is_uppercase() {
                        title(&k)
                    } else {
                        k
                    }) + z
                }
                _ => w.to_string(),
            }
        })
        .collect()
}
/// More than 50,000 cases from easy to hard, built from cap_do.txt and anh_viet.txt. Returns (level, correct sentence, keys)
fn levels() -> Vec<(usize, String, String)> {
    let rules = Rules::new();
    let mut r = Rnd(50000);
    let mut words: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut part: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut now = "";
    for l in include_str!("cap_do.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if let Some((k, v)) = l.split_once(" = ") {
            words.insert(k, v.split(", ").collect());
        } else if l.starts_with('[') {
            now = l;
        } else {
            let p = part.entry(now).or_default();
            if now == "[cụm]" {
                p.extend(l.split(", "));
            } else {
                p.push(l);
            }
        }
    }
    let hows = [
        How::TelexEnd,
        How::TelexInline,
        How::TelexHatLast,
        How::TelexToneFirst,
        How::VniEnd,
        How::VniInline,
    ];
    let mut o = vec![];
    let mut seen = HashSet::new();
    let mut add = |lv: usize, want: String, keys: String| {
        if seen.insert(keys.clone()) {
            o.push((lv, want, keys));
            true
        } else {
            false
        }
    };
    let fill = |r: &mut Rnd, _: usize, t: &[&'static str]| {
        let (mut out, mut rest) = (String::new(), *r.pick(t));
        while let Some((a, b)) = rest.split_once('{') {
            let (n, z) = b.split_once('}').unwrap();
            out += a;
            out += *r.pick(&words[n]);
            rest = z;
        }
        out + rest
    };
    let viet = [
        "{khi} {ai} {lam} {o}",
        "{ai} {lam} {sao}",
        "{ai} muốn mua {vat} {kieu}",
        "{vat} này {kieu} nên {ai} không lấy",
        "{khi} {ai} sẽ {lam} {sao}",
        "tại sao {ai} lại {lam} {o} vậy",
        "{ai} vừa làm mất {vat} {o}",
        "đừng để {vat} {o}, {ai} dặn rồi",
        "{ai} và {ai} cùng {lam} {khi}",
        "nghe nói {khi} {ai} {lam} {sao}",
    ];
    let anh = [
        "{en_who} {en_do} {en_what} {en_when}",
        "I think {en_who} {en_do} {en_what}",
        "maybe {en_who} {en_do} {en_what} {en_when}",
        "{en_when} {en_who} {en_do} {en_what}",
        "do you know why {en_who} {en_do} {en_what}",
    ];
    let end = [". ", "? ", "! ", ", ", "\n", " "];
    for w in &part["[cụm]"] {
        for how in hows {
            for e in [" ", ", ", ". "] {
                add(0, format!("{w}{e}"), keys_of(&rules, w, how) + e);
            }
            add(0, title(w) + " ", title(&keys_of(&rules, w, how)) + " ");
        }
    }
    for w in &part["[câu]"] {
        for how in hows {
            for e in end {
                add(1, format!("{w}{e}"), keys_of(&rules, w, how) + e);
                add(1, title(w) + e, title(&keys_of(&rules, w, how)) + e);
            }
        }
    }
    let mut n = 0;
    while n < 14000 {
        let w = fill(&mut r, 0, &viet);
        let how = *r.pick(&hows);
        let e = *r.pick(&end);
        let up = r.next(2) == 0;
        let (w, k) = (w.clone() + e, keys_of(&rules, &w, how) + e);
        n += if up {
            add(2, title(&w), title(&k))
        } else {
            add(2, w, k)
        } as usize;
    }
    for w in &part["[anh]"] {
        for e in end {
            add(3, format!("{w}{e}"), format!("{w}{e}"));
            add(3, title(w) + e, title(w) + e);
        }
    }
    let mut n = 0;
    while n < 9000 {
        let w = fill(&mut r, 0, &anh) + *r.pick(&end);
        let w = if r.next(2) == 0 { title(&w) } else { w };
        n += add(3, w.clone(), w) as usize;
    }
    for w in &part["[câu trộn]"] {
        for how in hows {
            for e in end {
                add(4, format!("{w}{e}"), keys_of(&rules, w, how) + e);
                add(4, title(w) + e, title(&keys_of(&rules, w, how)) + e);
            }
        }
    }
    for (_, _, w, k) in mixed() {
        add(4, w, k);
    }
    // paragraph: two to four sentences by the same typist, with numbers, times, email and web addresses
    let raw = [
        "10:30",
        "25/12/2026",
        "1.500.000",
        "lien.he@vilex.vn",
        "https://vilex.vn/tai-ve",
        "#hanoi",
        "@minhtran",
        "v2.1.0",
        "50%",
        "A4",
    ];
    for lv in [5, 6] {
        let mut n = 0;
        while n < 5500 {
            let how = *r.pick(&hows);
            let (mut want, mut keys) = (String::new(), String::new());
            for _ in 0..r.next(3) + 2 {
                let s = match r.next(8) {
                    0 => part["[anh]"][r.next(part["[anh]"].len())].to_string(),
                    1 => fill(&mut r, 0, &anh),
                    2 | 3 => part["[câu trộn]"][r.next(part["[câu trộn]"].len())].to_string(),
                    4 => part["[câu]"][r.next(part["[câu]"].len())].to_string(),
                    _ => fill(&mut r, 0, &viet),
                };
                let mut k = keys_of(&rules, &s, how);
                if lv == 6 {
                    // type a few extra letters somewhere, delete them, and go on typing
                    let spots: Vec<usize> = k
                        .char_indices()
                        .filter(|c| c.1 == ' ')
                        .map(|c| c.0)
                        .collect();
                    if let Some(&i) = spots.get(r.next(spots.len().max(1))) {
                        let junk = *r.pick(&["k", "bn", "th", "m", "gh"]);
                        k.insert_str(
                            i + 1,
                            &format!("{junk}{}", String::from(BACK).repeat(junk.len())),
                        );
                    }
                }
                want += &title(&s);
                keys += &title(&k);
                if r.next(3) == 0 {
                    let x = *r.pick(&raw);
                    want += " ";
                    want += x;
                    keys += " ";
                    keys += x;
                }
                let e = *r.pick(&[". ", "? ", "\n", "! "]);
                want += e;
                keys += e;
            }
            n += add(lv, want, keys) as usize;
        }
    }
    o
}

#[test]
fn fifty_thousand_by_level() {
    let all = levels();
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
                            let g = typed(&mut e, &all[i].2);
                            (g != all[i].1).then_some((i, g))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut sum = [[0usize; 4]; LEVELS.len()];
    let mut wrong: BTreeMap<String, usize> = BTreeMap::new();
    let mut log = String::new();
    for (l, w, _) in &all {
        sum[*l][1] += 1;
        sum[*l][3] += w.split_whitespace().count();
    }
    for (i, g) in &bad {
        let (l, w, k) = &all[*i];
        sum[*l][0] += 1;
        log += &format!("{l}\t{k:?}\t{g:?}\t{w:?}\n");
        let (a, b): (Vec<_>, Vec<_>) = (
            g.split_whitespace().collect(),
            w.split_whitespace().collect(),
        );
        if a.len() != b.len() {
            sum[*l][2] += b.len();
            continue;
        }
        for (a, b) in a.iter().zip(&b).filter(|x| x.0 != x.1) {
            sum[*l][2] += 1;
            *wrong
                .entry(format!(
                    "{} ra {}",
                    b.trim_matches(|c: char| !c.is_alphanumeric()),
                    a.trim_matches(|c: char| !c.is_alphanumeric())
                ))
                .or_default() += 1;
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f + ".cap", log).unwrap();
    }
    let mut w: Vec<_> = wrong.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!(
        "by level, most often wrong: {}",
        w.iter()
            .take(60)
            .map(|x| format!("{} ({})", x.0, x.1))
            .collect::<Vec<_>>()
            .join(", ")
    );
    for (l, [a, b, c, d]) in LEVELS.iter().zip(sum) {
        println!(
            "{l}: {a} of {b} sentences wrong, {c} of {d} words wrong, {:.2}% right",
            100.0 - 100.0 * c as f32 / d as f32
        );
    }
    let (c, d) = sum.iter().fold((0, 0), |a, s| (a.0 + s[2], a.1 + s[3]));
    println!(
        "By level: {} cases, {} sentences wrong, {:.3}% of words right",
        all.len(),
        bad.len(),
        100.0 - 100.0 * c as f64 / d as f64
    );
    assert!(
        all.len() > 50000 && c * 1000 < d,
        "at least 99.9% of words must be right"
    );
}

/// All-Vietnamese and all-English sentences from thuan.txt, 25,000 cases per language in five levels.
/// Returns (English, level, correct sentence, keys)
fn pure() -> Vec<(bool, usize, String, String)> {
    let rules = Rules::new();
    let mut r = Rnd(2027);
    let mut words: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut part: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut now = "";
    for l in include_str!("thuan.txt")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if l.starts_with('[') {
            now = l;
        } else if let Some((k, v)) = l.split_once(" = ") {
            words.insert(k, v.split(", ").collect());
        } else {
            part.entry(now).or_default().push(l);
        }
    }
    let fill = |r: &mut Rnd, en: bool, lv: usize| {
        let (mut out, mut rest) = (
            String::new(),
            *r.pick(&part[format!("[{} {lv}]", if en { "anh" } else { "việt" }).as_str()]),
        );
        while let Some((a, b)) = rest.split_once('{') {
            let (n, z) = b.split_once('}').unwrap();
            out += a;
            out += *r.pick(&words[n]);
            rest = z;
        }
        out + rest
    };
    let hows = [
        How::TelexEnd,
        How::TelexInline,
        How::TelexHatLast,
        How::TelexToneFirst,
        How::VniEnd,
        How::VniInline,
    ];
    let (mut o, mut seen) = (vec![], HashSet::new());
    for en in [false, true] {
        for lv in 1..=5 {
            let mut n = 0;
            while n < 5000 {
                let how = *r.pick(&hows);
                let (mut want, mut keys) = (String::new(), String::new());
                // level 5 is a paragraph of three to five sentences, with extra letters that are deleted. Lower levels have
                // lowercase sentences, a leading capital, and all capitals
                for _ in 0..if lv == 5 { r.next(3) + 3 } else { 1 } {
                    let from = if lv == 5 { r.next(3) + 2 } else { lv };
                    let s = fill(&mut r, en, from);
                    let mut k = if en {
                        s.clone()
                    } else {
                        keys_of(&rules, &s, how)
                    };
                    let (s, up) = match if lv == 5 { 1 } else { r.next(10) } {
                        0 => (s.to_uppercase(), 2),
                        1..=5 => (title(&s), 1),
                        _ => (s, 0),
                    };
                    if up == 2 {
                        k = k.to_uppercase();
                    } else if up == 1 {
                        k = title(&k);
                    }
                    if lv == 5 {
                        let spots: Vec<usize> = k
                            .char_indices()
                            .filter(|c| c.1 == ' ')
                            .map(|c| c.0)
                            .collect();
                        let i = spots[r.next(spots.len())];
                        let junk = *r.pick(&["k", "bn", "th", "m", "gh"]);
                        k.insert_str(
                            i + 1,
                            &format!("{junk}{}", String::from(BACK).repeat(junk.len())),
                        );
                    }
                    let e = *r.pick(
                        &[". ", "? ", "! ", "\n", " ", "... "][if lv == 5 { 0..4 } else { 0..6 }],
                    );
                    want += &s;
                    want += e;
                    keys += &k;
                    keys += e;
                }
                if seen.insert(keys.clone()) {
                    o.push((en, lv, want, keys));
                    n += 1;
                }
            }
        }
    }
    o
}

#[test]
fn whole_vietnamese_and_whole_english() {
    let all = pure();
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
                            let g = typed(&mut e, &all[i].3);
                            (g != all[i].2).then_some((i, g))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut sum: BTreeMap<(bool, usize), [usize; 4]> = BTreeMap::new();
    let mut wrong: BTreeMap<String, usize> = BTreeMap::new();
    let mut log = String::new();
    for (en, l, w, _) in &all {
        let s = sum.entry((*en, *l)).or_default();
        s[1] += 1;
        s[3] += w.split_whitespace().count();
    }
    for (i, g) in &bad {
        let (en, l, w, k) = &all[*i];
        let s = sum.get_mut(&(*en, *l)).unwrap();
        s[0] += 1;
        log += &format!("{en} {l}\t{k:?}\t{g:?}\t{w:?}\n");
        for (a, b) in g
            .split_whitespace()
            .zip(w.split_whitespace())
            .filter(|x| x.0 != x.1)
        {
            s[2] += 1;
            let t = |x: &str| x.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
            *wrong.entry(format!("{} ra {}", t(b), t(a))).or_default() += 1;
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f + ".thuan", log).unwrap();
    }
    let mut w: Vec<_> = wrong.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!(
        "single language, most often wrong: {}",
        w.iter()
            .take(70)
            .map(|x| format!("{} ({})", x.0, x.1))
            .collect::<Vec<_>>()
            .join(", ")
    );
    for ((en, l), [a, b, c, d]) in &sum {
        println!(
            "Only {}, level {l}: {a} of {b} sentences wrong, {c} of {d} words wrong, {:.3}% right",
            if *en { "English" } else { "Vietnamese" },
            100.0 - 100.0 * *c as f64 / *d as f64
        );
    }
    for en in [false, true] {
        let (c, d) = sum
            .iter()
            .filter(|x| x.0 .0 == en)
            .fold((0, 0), |a, s| (a.0 + s.1[2], a.1 + s.1[3]));
        println!(
            "All {}: {c} of {d} words wrong, {:.3}% right",
            if en { "English" } else { "Vietnamese" },
            100.0 - 100.0 * c as f64 / d as f64
        );
        assert!(c * 1000 < d, "at least 99.9% of words must be right");
    }
}

/// Telex or VNI chosen on its own: the right method gives all marks, marks of the other method and English stay
/// as typed
#[test]
fn one_method_at_a_time() {
    let e = engine();
    let d = data(&e);
    let rules = Rules::new();
    let pure = pure();
    use How::*;
    std::thread::scope(|s| {
        for m in [Method::Telex, Method::Vni] {
            let (d, rules, pure) = (&d, &rules, &pure);
            s.spawn(move || {
                let mut e = engine();
                e.method = m;
                let (mine, other): (&[How], &[How]) = if m == Method::Vni {
                    (&[VniEnd, VniInline, VniHatLast], &[TelexEnd, TelexInline])
                } else {
                    (
                        &[TelexEnd, TelexInline, TelexHatLast, TelexToneFirst],
                        &[VniEnd, VniInline],
                    )
                };
                let (mut n, mut bad) = ([0usize; 4], [0usize; 4]);
                let mut log: Vec<String> = vec![];
                let mut one = |i: usize, k: String, w: String| {
                    n[i] += 1;
                    let g = typed(&mut e, &k);
                    if g != w {
                        bad[i] += 1;
                        if bad[i] < 40 {
                            log.push(format!("{i} {k} gives {g}, expected {w}").replace('\n', " "));
                        }
                    }
                };
                for (i, (b, t)) in d.syl.iter().enumerate() {
                    for h in mine {
                        let k = type_word(b, *t, *h);
                        if !k.ends_with(|c: char| c.is_ascii_digit()) && e_has(d, &k) {
                            continue;
                        }
                        one(0, k + " ", compose(b, *t, false) + " ");
                    }
                    let k = type_word(b, *t, other[i % 2]);
                    if m == Method::Vni || k.contains(|c: char| c.is_ascii_digit()) {
                        one(1, k.clone() + " ", k + " ");
                    }
                }
                let mixed_case = pure.iter().filter(|x| x.2 != x.2.to_uppercase());
                for (en, _, want, _) in mixed_case.step_by(16) {
                    if *en {
                        one(3, want.clone(), want.clone());
                    } else {
                        for h in mine {
                            one(2, keys_of(rules, want, *h), want.clone());
                        }
                    }
                }
                let counts = ["syllables", "other method's marks", "Vietnamese", "English"]
                    .iter()
                    .zip(bad.iter().zip(&n))
                    .map(|(name, (bad, n))| format!("{name} {bad} of {n} wrong"))
                    .collect::<Vec<_>>();
                println!("{m:?}: {}\n{}", counts.join(", "), log.join("\n"));
                // Telex still has a few words with two readings: queen, max, cow, car.
                // VNI shares no keys with English, so everything must be right
                let most = if m == Method::Vni {
                    [0; 4]
                } else {
                    [11, 0, 17, 2]
                };
                assert!(
                    bad.iter().zip(most).all(|(b, m)| *b <= m),
                    "{m:?} has more failures than before: {bad:?}"
                );
            });
        }
    });
}

/// keys that are also an English word have two readings on their own
fn e_has(d: &Data, k: &str) -> bool {
    d.en.contains(&k) || COMMANDS.contains(&k)
}

/// Types through the system input layer: only backspace and insert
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
                assert!(r.delete <= app.len(), "deleted past the start: {keys:?}");
                app.truncate(app.len() - r.delete);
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

#[test]
fn many_cases() {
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
                            let g = typed(&mut e, &all[i].keys);
                            (g != all[i].want).then_some((i, g))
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
    let mut log = String::new();
    let mut bad = bad;
    bad.sort();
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
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f, log).unwrap();
    }
    for (g, (b, n)) in &sum {
        println!("{g}: {b} of {n} wrong");
    }
    let (v, vn) = sum.remove(VAGUE).unwrap();
    println!("total: {} of {} wrong", bad.len() - v, all.len() - vn);
    // may only go down. The remaining cases have two readings, such as ddeen (đên or đến), dad, co2
    let real = sum.get("Real sentences, all marks").map_or(0, |x| x.0);
    assert!(bad.len() - v - real <= 40, "more failures than before");
}

#[test]
fn random_keys_never_break() {
    let e = engine();
    let d = data(&e);
    let mut r = Rnd(99);
    let mut lines = vec![];
    let other: Vec<char> =
        "\u{8}\u{8}\u{8}\u{8}\u{e}\u{e}  <^.,-/@:_#()\"'\n0123456789swfrxjzaeodAĐđế😀"
            .chars()
            .collect();
    for _ in 0..12000 {
        let mut k = String::new();
        for _ in 0..r.next(14) + 2 {
            match r.next(5) {
                0 => {
                    let x = r.pick(&d.syl);
                    k += &type_word(&x.0, x.1, HOWS[r.next(8)].0);
                }
                1 => k += d.en[r.next(5000)],
                2 => k.push(' '),
                _ => k.push(*r.pick(&other)),
            }
        }
        lines.push(k);
    }
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<String> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|q| {
                let l = &lines;
                s.spawn(move || {
                    let mut e = engine();
                    l.iter()
                        .skip(q)
                        .step_by(n)
                        .filter_map(|k| {
                            let a = typed(&mut e, k);
                            let b = through_edits(&mut e, k);
                            (a != b).then(|| format!("{k:?} input box {a:?} system {b:?}"))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    println!("random: {} of {} differ", bad.len(), lines.len());
    for b in bad.iter().take(12) {
        println!("  {b}");
    }
    assert!(bad.is_empty());
}
