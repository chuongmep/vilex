//! Simulates typists and the methods used for comparison. Mostly for measuring;
//! only classic is also used by the typing layer, for the classic methods and to place the cursor.
use crate::engine::{capitalize, mark_key, Context, Engine, Token};
use crate::syl::*;

/// How a person types marks
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    /// all marks, tone key at the end
    Telex,
    /// all marks, tone key right after the vowel that carries the tone
    TelexInline,
    Vni,
    /// tones only, no vowel marks
    Tone,
    ToneVni,
    /// no marks
    Bare,
    /// like Telex, with ư typed as a single w
    Dw,
    /// a different style for each word
    Mixed,
}

pub const ALL: [Style; 8] = [
    Style::Telex,
    Style::TelexInline,
    Style::Vni,
    Style::Tone,
    Style::ToneVni,
    Style::Bare,
    Style::Dw,
    Style::Mixed,
];

const MIXED: [Style; 6] = [
    Style::Telex,
    Style::TelexInline,
    Style::Vni,
    Style::Tone,
    Style::Bare,
    Style::Dw,
];

pub fn is_vi(word: &str, rules: &Rules) -> Option<(String, u8)> {
    let (base, tone) = parse(&word.to_lowercase())?;
    (rules.level(&base, tone) > 0).then_some((base, tone))
}

/// Lowercase with the old tone placement: to compare two spellings of the same word
pub fn normalize(word: &str) -> String {
    let low = word.to_lowercase();
    match parse(&low) {
        Some((base, tone)) if tone > 0 => compose(&base, tone, false),
        _ => low,
    }
}

/// Pseudo-random numbers for the simulations, fixed so that results can be repeated
fn next_random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed >> 16
}

/// Turns a correct word into keys. Words that are not Vietnamese are typed as they are
pub fn keys(word: &str, style: Style, rules: &Rules, seed: &mut u32) -> String {
    let Some((base, tone)) = is_vi(word, rules) else {
        return word.to_string();
    };
    let random = next_random(seed) as usize;
    let style = match style {
        Style::Mixed => MIXED[random % MIXED.len()],
        other => other,
    };
    let vni = matches!(style, Style::Vni | Style::ToneVni);
    let hats = !matches!(style, Style::Tone | Style::ToneVni | Style::Bare);
    let tone_key = match tone {
        0 => None,
        t if vni => Some((b'0' + t) as char),
        t => Some([' ', 's', 'f', 'r', 'x', 'j'][t as usize]),
    };

    let letters: Vec<char> = base.chars().collect();
    let caps: Vec<bool> = word.chars().map(|c| c.is_uppercase()).collect();
    let toned = tone_pos(&letters, false);
    let mut out = String::new();
    for (i, &c) in letters.iter().enumerate() {
        // ươ needs only one horn key, after ơ
        let first_of_pair = c == 'ư' && letters.get(i + 1) == Some(&'ơ');
        let typed = if style == Style::Dw && c == 'ư' {
            [Some('w'), None]
        } else {
            let mark = mark_key(c, vni).filter(|_| hats && !first_of_pair);
            [Some(plain(c)), mark]
        };
        for key in typed.into_iter().flatten() {
            if caps.get(i) == Some(&true) {
                out.extend(key.to_uppercase());
            } else {
                out.push(key);
            }
        }
        if style == Style::TelexInline && Some(i) == toned {
            out.extend(tone_key);
        }
    }
    if !matches!(style, Style::TelexInline | Style::Bare) {
        out.extend(tone_key);
    }
    out
}

/// The letter a circumflex, horn, breve or bar key turns into. None: the key cannot change that letter
fn classic_mark(key: char, vni: bool, letter: char) -> Option<char> {
    Some(match (key, vni, letter) {
        ('a', false, 'a') | ('6', true, 'a') => 'â',
        ('e', false, 'e') | ('6', true, 'e') => 'ê',
        ('o', false, 'o') | ('6', true, 'o') => 'ô',
        ('w', false, 'a') | ('8', true, 'a') => 'ă',
        ('w', false, 'o') | ('7', true, 'o') => 'ơ',
        ('w', false, 'u') | ('7', true, 'u') => 'ư',
        ('d', false, 'd') | ('9', true, 'd') => 'đ',
        _ => return None,
    })
}

/// Classic Telex or VNI, one key at a time, with free mark placement.
/// check: if the result is not a syllable, give the raw keys back
pub fn classic(raw: &str, vni: bool, check: bool, rules: &Rules) -> String {
    let tone_keys = if vni { "012345" } else { "zsfrxj" };
    let mut base: Vec<char> = vec![];
    let mut tone = 0;
    let mut changed = false;
    let low = raw.to_lowercase();
    let mut keys = low.chars();
    for key in keys.by_ref() {
        let has_vowel = base.iter().any(|c| is_vowel(*c));
        if let Some(t) = tone_keys.find(key).filter(|_| has_vowel) {
            // typing the same tone key again cancels the mark, the rest of the word stays as typed
            if t == tone && t > 0 {
                tone = 0;
                base.push(key);
                break;
            }
            if t == 0 && tone == 0 {
                base.push(key);
            } else {
                tone = t;
                changed = true;
            }
            continue;
        }
        let marked = (0..base.len())
            .rev()
            .find_map(|i| Some((i, classic_mark(key, vni, base[i])?)));
        if let Some((i, letter)) = marked {
            base[i] = letter;
            // uo becomes ươ whichever letter gets the horn
            if letter == 'ơ' && i > 0 && base[i - 1] == 'u' {
                base[i - 1] = 'ư';
            }
            if letter == 'ư' && base.get(i + 1) == Some(&'o') {
                base[i + 1] = 'ơ';
            }
            changed = true;
        } else if key == 'w' && !vni && !has_vowel {
            base.push('ư');
            changed = true;
        } else {
            base.push(key);
        }
    }
    base.extend(keys);
    if !changed {
        return raw.to_string();
    }
    let base: String = base.into_iter().collect();
    if check && rules.level(&base, tone as u8) == 0 {
        return raw.to_string();
    }
    let text = compose(&base, tone as u8, false);
    if raw.starts_with(char::is_uppercase) {
        capitalize(&text)
    } else {
        text
    }
}

/// Types a whole sentence as in real use: each new word decodes the window words before it again,
/// and older words are locked. Returns each locked word with the text shown right after it was typed
pub fn type_sentence(
    engine: &mut Engine,
    words: &[String],
    window: usize,
    learn: bool,
) -> Vec<(Token, String)> {
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut context = Context::default();
    let mut first_guess: Vec<String> = vec![];
    let mut done: Vec<Token> = vec![];
    for i in 0..words.len() {
        let pending = engine.decode(&words[done.len()..=i], &[], context);
        first_guess.push(pending[pending.len() - 1].text.clone());
        let settled = if i + 1 == words.len() {
            pending.len()
        } else {
            (pending.len() > window) as usize
        };
        for token in pending.into_iter().take(settled) {
            context = engine.push(context, &token);
            if learn {
                engine.learn(&token);
            }
            done.push(token);
        }
    }
    done.into_iter().zip(first_guess).collect()
}
