//! More than 50,000 cases of everyday conversation: dialogues, messages and chat spelling, each word typed in one of the
//! many key orders people really use, not only the textbook ones. The answer is the original sentence. The keys come
//! from the letter table below, without any Vilex function.
//!
//! - conversations.txt: 11,818 lines of daily dialogue, Everyday English Conversations by Lin Says, CC BY 4.0
//! - spoken.txt and slang.txt: hand-written sentences and chat spelling
//!
//! To see every wrong word: VILEX_LOI=loi.txt cargo test --test spoken -- --nocapture
//! To add your own sentences, one per line, which are only printed: VILEX_CAU=a.txt,b.txt
use std::collections::BTreeMap;
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::*,
};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");

/// each row: the vowel without a tone, then sắc, huyền, hỏi, ngã, nặng
const TONES: [&str; 12] = [
    "aáàảãạ",
    "ăắằẳẵặ",
    "âấầẩẫậ",
    "eéèẻẽẹ",
    "êếềểễệ",
    "iíìỉĩị",
    "oóòỏõọ",
    "ôốồổỗộ",
    "ơớờởỡợ",
    "uúùủũụ",
    "ưứừửữự",
    "yýỳỷỹỵ",
];

/// Telex keys that are also a common English word or name: these is thế, its is ít. Either reading can be meant, so
/// they are counted apart
const TWINS: &str = " as been boost boots bus caro chef did gas has its last laura lee loops los mari max maya musa \
    nero queen quest rats room seen theme there these too visa was wu ";
/// Wrong words with one certain answer. This may only go down
const MAX_WRONG: usize = 248;

struct Rnd(u64);
impl Rnd {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

/// How one person types
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Hand {
    /// Telex, every word in another order
    Telex,
    /// VNI, every word in another order
    Vni,
    /// the same as Telex, with Vilex set to Telex only
    TelexOnly,
    /// the same as Vni, with Vilex set to VNI only
    VniOnly,
    /// Telex in another order, with a wrong key now and then, deleted at once
    TelexSlips,
    /// VNI in another order, with a wrong key now and then, deleted at once
    VniSlips,
}
const HANDS: [Hand; 6] = [
    Hand::Telex,
    Hand::Vni,
    Hand::TelexOnly,
    Hand::VniOnly,
    Hand::TelexSlips,
    Hand::VniSlips,
];
/// Backspace
const BACK: char = '\u{8}';

/// The letter without its tone, and the tone from 0 to 5
fn split_tone(c: char) -> (char, usize) {
    for row in TONES {
        if let Some(t) = row.chars().position(|x| x == c) {
            return (row.chars().next().unwrap(), t);
        }
    }
    (c, 0)
}

/// The keys of one word. Each mark key goes to a random place where people put it: right after its letter, after the
/// vowels, or at the end of the word
fn word_keys(word: &str, vni: bool, rnd: &mut Rnd) -> String {
    let letters: Vec<char> = word.chars().collect();
    let all_up = letters.len() > 1 && letters.iter().all(|c| c.is_uppercase());
    let vowel = |c: char| "aăâeêioôơuưy".contains(c);
    let bases: Vec<(char, usize)> = letters
        .iter()
        .map(|c| split_tone(c.to_lowercase().next().unwrap()))
        .collect();
    let last = letters.len() - 1;
    // the last letter of the vowel group, a final consonant comes after it
    let nucleus = bases.iter().rposition(|b| vowel(b.0)).unwrap_or(last);
    // (goes after this letter, key), in the order typed
    let mut marks: Vec<(usize, char)> = vec![];
    let mut horn_done = false;
    for (i, (base, _)) in bases.iter().enumerate() {
        let key = match base {
            'â' if !vni => 'a',
            'ê' if !vni => 'e',
            'ô' if !vni => 'o',
            'đ' => ['d', '9'][vni as usize],
            'ă' => ['w', '8'][vni as usize],
            'ơ' | 'ư' => ['w', '7'][vni as usize],
            'â' | 'ê' | 'ô' => '6',
            _ => continue,
        };
        // one key gives both letters of ươ
        let pair = *base == 'ư' && bases.get(i + 1).is_some_and(|b| b.0 == 'ơ');
        if pair {
            horn_done = true;
            marks.push(([i + 1, nucleus, last][rnd.next(3)], key));
            continue;
        }
        if horn_done && *base == 'ơ' {
            continue;
        }
        let at = match *base {
            'đ' => [i, i, i, last][rnd.next(4)],
            _ => [i, i, nucleus, last][rnd.next(4)],
        };
        marks.push((at, key));
    }
    if let Some(at) = bases.iter().position(|b| b.1 > 0) {
        let key = if vni {
            ['1', '2', '3', '4', '5'][bases[at].1 - 1]
        } else {
            ['s', 'f', 'r', 'x', 'j'][bases[at].1 - 1]
        };
        let place = ([at, nucleus, last, last][rnd.next(4)], key);
        // the tone before or after a vowel mark typed at the same place
        if rnd.next(4) == 0 && marks.last().is_some_and(|m| m.0 == place.0 && m.1 != 'd') {
            marks.insert(marks.len() - 1, place);
        } else {
            marks.push(place);
        }
    }
    let mut out = String::new();
    for (i, letter) in letters.iter().enumerate() {
        let plain = match bases[i].0 {
            'ă' | 'â' => 'a',
            'ê' => 'e',
            'ô' | 'ơ' => 'o',
            'ư' => 'u',
            'đ' => 'd',
            c => c,
        };
        out.push(if letter.is_uppercase() {
            plain.to_ascii_uppercase()
        } else {
            plain
        });
        for (_, key) in marks.iter().filter(|m| m.0 == i) {
            out.push(if all_up {
                key.to_ascii_uppercase()
            } else {
                *key
            });
        }
    }
    out
}

/// The sentence cut into words and the characters between them
fn pieces(text: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = vec![];
    for c in text.chars() {
        let word = c.is_alphanumeric();
        match out.last_mut() {
            Some((kind, s)) if *kind == word => s.push(c),
            _ => out.push((word, c.to_string())),
        }
    }
    out
}

/// khoẻ and khỏe are the same word. Vilex writes the second unless set otherwise
fn same_style(word: &str) -> String {
    let low = word.to_lowercase();
    let letters: Vec<char> = word.chars().collect();
    let n = letters.len();
    if n < 2 || low.starts_with("qu") {
        return word.to_string();
    }
    let split = |c: char| {
        let (base, tone) = split_tone(c.to_lowercase().next().unwrap());
        (base, tone, c.is_uppercase())
    };
    let ((a, ta, up_a), (b, tb, up_b)) = (split(letters[n - 2]), split(letters[n - 1]));
    let pair: String = [a, b].iter().collect();
    if ta > 0 || tb == 0 || !["oa", "oe", "uy"].contains(&pair.as_str()) {
        return word.to_string();
    }
    let toned = TONES.iter().find(|r| r.starts_with(a)).unwrap();
    let mut out: String = letters[..n - 2].iter().collect();
    let put = |c: char, up: bool| -> String {
        if up {
            c.to_uppercase().collect()
        } else {
            c.to_string()
        }
    };
    out += &put(toned.chars().nth(tb).unwrap(), up_a);
    out += &put(b, up_b);
    out
}

/// The keys of a word, what came out and what should have come out
struct Wrong {
    keys: String,
    got: String,
    want: String,
}

fn is_twin(keys: &str) -> bool {
    TWINS.contains(&format!(" {} ", keys.to_lowercase()))
}

struct Outcome {
    words: usize,
    wrong: Vec<Wrong>,
    /// words that were right on screen and then changed while a later word was typed
    undone: Vec<Wrong>,
    keys: String,
}

/// Like Linux with temporary text: the app gets only what no later key changes
fn hand_over_all(e: &mut Engine, keys: &str) -> Vec<String> {
    e.reset();
    let (mut t, mut shown) = (Typer::tail(), vec![]);
    let (mut app, mut waiting) = (String::new(), String::new());
    for c in keys.chars() {
        if c == BACK {
            t.edit_backspace();
            // the app deletes by itself when no temporary text is left
            if waiting.is_empty() {
                app.pop();
            }
        } else {
            t.edit_key(e, c);
        }
        let (ready, rest) = t.hand_over();
        app += &ready;
        waiting = rest;
        if !c.is_alphanumeric() && c != BACK {
            shown.push(format!("{app}{waiting}"));
        }
    }
    shown
}

fn type_all(e: &mut Engine, keys: &str, system: bool) -> Vec<String> {
    e.reset();
    let mut shown = vec![];
    let (mut t, mut app) = (
        if system {
            Typer::tail()
        } else {
            Typer::new(Kind::Vilex)
        },
        Vec::<char>::new(),
    );
    for c in keys.chars() {
        if system {
            let edit = match c {
                BACK => t.edit_backspace(),
                c => Some(t.edit_key(e, c)),
            };
            match edit {
                Some(edit) => edit.apply(&mut app),
                None => {
                    app.pop();
                }
            }
        } else if c == BACK {
            t.backspace();
        } else {
            t.key(e, c);
        }
        if !c.is_alphanumeric() && c != BACK {
            shown.push(if system {
                app.iter().collect()
            } else {
                t.text.iter().collect()
            });
        }
    }
    shown
}

fn run(e: &mut Engine, text: &str, hand: Hand, seed: u64) -> Outcome {
    let mut rnd = Rnd(seed);
    let vni = matches!(hand, Hand::Vni | Hand::VniOnly | Hand::VniSlips);
    let slips = matches!(hand, Hand::TelexSlips | Hand::VniSlips);
    e.method = match hand {
        Hand::TelexOnly => Method::Telex,
        Hand::VniOnly => Method::Vni,
        _ => Method::Mix,
    };
    let parts = pieces(text);
    let mut typed: Vec<(String, String)> = vec![];
    let mut keys = String::new();
    for (word, part) in &parts {
        if !word {
            keys += part;
            continue;
        }
        let own = if part.is_ascii() {
            part.clone()
        } else {
            word_keys(part, vni, &mut rnd)
        };
        typed.push((own.clone(), same_style(part)));
        if slips && rnd.next(6) == 0 {
            // a neighbour key hit after the word, noticed at once
            keys += &own;
            keys.push(['g', 'h', 'k', 'm', 'b', 'v'][rnd.next(6)]);
            keys.push(BACK);
        } else {
            keys += &own;
        }
    }
    keys.push(' ');
    let shown = type_all(e, &keys, seed % 2 == 0);
    if seed.is_multiple_of(4) {
        let handed = hand_over_all(e, &keys);
        assert_eq!(handed.last(), shown.last(), "handed over early: {keys}");
    }
    let words = |s: &str| -> Vec<String> {
        let words = pieces(s).into_iter().filter(|p| p.0);
        words.map(|p| p.1).collect()
    };
    let last = words(shown.last().unwrap());
    let mut out = Outcome {
        words: typed.len(),
        wrong: vec![],
        undone: vec![],
        keys: keys.clone(),
    };
    for (i, (own, want)) in typed.iter().enumerate() {
        let got = last.get(i).cloned().unwrap_or_default();
        if got != *want {
            out.wrong.push(Wrong {
                keys: own.clone(),
                got,
                want: want.clone(),
            });
        }
        let mut was_right = false;
        for text in &shown {
            let now = words(text).get(i).cloned();
            let right = now.as_deref() == Some(want.as_str());
            if was_right && !right {
                out.undone.push(Wrong {
                    keys: own.clone(),
                    got: now.unwrap_or_default(),
                    want: want.clone(),
                });
                break;
            }
            was_right |= right;
        }
    }
    out
}

/// (text, group, how many times each hand types it)
fn sentences() -> Vec<(String, String, usize)> {
    let own = |text: &'static str| {
        text.lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
    };
    let mut out = vec![];
    for (text, group, times) in [
        (include_str!("conversations.txt"), "daily dialogues", 1),
        (include_str!("spoken.txt"), "spoken sentences", 8),
        (include_str!("slang.txt"), "chat spelling", 8),
    ] {
        out.extend(own(text).map(|l| (l.to_string(), group.to_string(), times)));
    }
    for file in std::env::var("VILEX_CAU").unwrap_or_default().split(',') {
        if let Ok(text) = std::fs::read_to_string(file) {
            out.extend(text.lines().map(|l| (l.to_string(), file.to_string(), 1)));
        }
    }
    out
}

#[test]
fn everyday_conversations() {
    let sentences = sentences();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let parts: Vec<_> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let sentences = &sentences;
                s.spawn(move || {
                    let mut e = Engine::new(Model::load_static(MODEL).unwrap());
                    let mut out = vec![];
                    for (i, (text, group, times)) in sentences.iter().enumerate() {
                        if i % threads != t {
                            continue;
                        }
                        for (h, hand) in HANDS.iter().enumerate() {
                            for n in 0..*times {
                                let seed = (i * 64 + h * 16 + n) as u64;
                                out.push((group, *hand, text, run(&mut e, text, *hand, seed)));
                            }
                        }
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });

    let mut table: BTreeMap<(&str, Hand), [usize; 6]> = BTreeMap::new();
    let mut log = String::new();
    for (group, hand, text, o) in &parts {
        let row = table.entry((group, *hand)).or_default();
        row[0] += 1;
        row[1] += !o.wrong.is_empty() as usize;
        row[2] += o.words;
        row[3] += o.wrong.len();
        row[4] += o.wrong.iter().filter(|w| is_twin(&w.keys)).count();
        row[5] += o.undone.len();
        for (name, list) in [("wrong", &o.wrong), ("undone", &o.undone)] {
            for w in list {
                log += &format!(
                    "{name}\t{group}\t{}\t{}\t{}\t{text}\t{}\n",
                    w.keys,
                    w.got,
                    w.want,
                    o.keys.replace(BACK, "<")
                );
            }
        }
    }
    for ((group, hand), r) in &table {
        println!(
            "{group}, {hand:?}: {} cases, {} with a wrong word; {} words, {} wrong ({} English twins), {} right and then changed",
            r[0], r[1], r[2], r[3], r[4], r[5]
        );
    }
    if let Ok(file) = std::env::var("VILEX_LOI") {
        std::fs::write(file, log).unwrap();
    }
    // sentences from VILEX_CAU are only printed
    let own = table
        .iter()
        .filter(|((group, _), _)| !group.contains(['/', '.']));
    let (cases, wrong) = own.fold((0, 0), |sum, (_, r)| (sum.0 + r[0], sum.1 + r[3] - r[4]));
    println!("{cases} cases, {wrong} wrong words with one certain answer");
    assert!(cases > 50_000);
    assert!(
        wrong <= MAX_WRONG,
        "{wrong} wrong words, {MAX_WRONG} allowed"
    );
}
