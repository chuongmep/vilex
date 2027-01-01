//! A word in the typing layer, and small functions that check characters.
use crate::engine::{to_keys, Lang};
use crate::syl::{compose, is_vowel, parse, plain, TONED};

/// A word right after a period: only the keys can tell whether it is code or Vietnamese
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum AfterDot {
    No,
    /// nothing certain before the period: xong.rồi, foo.bar
    Maybe,
    /// before the period is a list number, an abbreviation or marked text: 2.1. TP. học.
    Likely,
}

#[derive(Clone, Debug)]
pub(super) struct BeforeDot {
    pub raw: String,
    pub text: String,
    /// showing raw keys
    pub shows_raw: bool,
}

impl BeforeDot {
    /// The text on screen now
    pub fn shown(&self) -> &str {
        if self.shows_raw {
            &self.raw
        } else {
            &self.text
        }
    }
}

/// The text before the first letter of a word that gave raw keys back: đi. before the n of ddi.n
#[derive(Clone, Debug)]
pub(super) struct Opened {
    /// the word and everything attached before it, up to and with the punctuation
    pub shown: Vec<char>,
    /// where that part starts
    pub from: usize,
    pub last: Word,
}

/// The word before one more letter was typed
#[derive(Clone, Debug)]
pub(super) struct Earlier {
    /// the letter typed next
    key: char,
    raw: String,
    out: Vec<char>,
    toned: bool,
    /// a word without marks: tranh
    plain_word: bool,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub start: usize,
    /// raw keys before and after the cursor
    pub raw: String,
    pub rest: String,
    pub out: Vec<char>,
    /// the text once the word ends
    pub guess: String,
    pub lang: Lang,
    /// address, path, code: keep the raw keys
    pub code: bool,
    pub(super) after_dot: AfterDot,
    /// the word attached before the period. If this word is code, that one goes back to raw keys too
    pub(super) before_dot: Option<BeforeDot>,
    /// what this word changed before it when it began, to be undone if all its letters are deleted
    pub(super) opened: Option<Box<Opened>>,
    /// raw comes from marked text, with the tone key last: more letters must go before that key
    pub(super) toned: bool,
    /// the cursor came back to letters that were there already
    pub(super) continues: bool,
    /// the marked text that was there then, and the keys typed right after it. Empty: no such text
    pub(super) found: String,
    pub(super) added: String,
    /// those keys make no syllable with that text, so the text stays as it is: cà before phee
    pub(super) apart: bool,
    /// it makes one word with the letters after the cursor, so it is no word of its own to put right at the end
    pub(super) fits_after: bool,
    /// the typist chose this, the machine no longer changes it
    pub locked: bool,
    /// exactly one space from the next word, so it can still be revised
    pub joined: bool,
    /// just after a backspace with nothing typed since: when the word ends keep the text shown, such as đầ, trướ
    pub(super) kept: bool,
    /// the word before each of the last plain letters, so that deleting one of them brings back the exact keys
    pub(super) earlier: Vec<Earlier>,
    /// the keys before the last letter, when they are a very common English word: this in thisk
    pub(super) english_before: Option<String>,
    pub choices: Vec<String>,
    pub(super) pick: usize,
    pub(super) ja: Vec<String>,
    /// the word was shorthand: the longer text, then the word as it was. Empty: it was not
    pub(super) shorthand: Vec<String>,
}

impl Word {
    pub(super) fn new(start: usize, raw: String, rest: String, out: Vec<char>, code: bool) -> Word {
        Word {
            start,
            raw,
            rest,
            out,
            guess: String::new(),
            lang: Lang::Neutral,
            toned: false,
            continues: false,
            found: String::new(),
            added: String::new(),
            apart: false,
            fits_after: false,
            code,
            after_dot: AfterDot::No,
            before_dot: None,
            opened: None,
            locked: false,
            joined: false,
            kept: false,
            earlier: vec![],
            english_before: None,
            choices: vec![],
            pick: 0,
            ja: vec![],
            shorthand: vec![],
        }
    }

    pub fn end(&self) -> usize {
        self.start + self.out.len()
    }

    /// The first place that can still change because of this word, including the word before the period
    pub(super) fn first(&self) -> usize {
        match &self.before_dot {
            Some(BeforeDot { raw, text, .. }) => {
                let longest = raw.chars().count().max(text.chars().count());
                self.start.saturating_sub(longest + 1)
            }
            None => self.start,
        }
    }

    pub fn keys(&self) -> String {
        format!("{}{}", self.raw, self.rest)
    }

    pub fn text(&self) -> String {
        string(&self.out)
    }

    /// Saves the word before a letter that is never a mark key. plain_word: the keys are a word without marks
    pub(super) fn remember(&mut self, key: char, plain_word: bool) {
        let plain = matches!(
            key.to_ascii_lowercase(),
            'b' | 'c' | 'g' | 'h' | 'i' | 'k' | 'l' | 'm' | 'n' | 'p' | 'q' | 't' | 'u' | 'v' | 'y'
        );
        if !plain || self.code || !self.rest.is_empty() || self.out.is_empty() {
            self.earlier.clear();
            return;
        }
        self.earlier.push(Earlier {
            key,
            raw: self.raw.clone(),
            out: self.out.clone(),
            toned: self.toned,
            plain_word,
        });
    }

    /// The keys before the letter just typed. Empty if they are not known
    pub(super) fn raw_before(&self) -> String {
        let earlier = self.earlier.last();
        earlier.map_or_else(String::new, |e| e.raw.clone())
    }

    /// The keys before the letter just typed are a very common English word. They come back when that letter is
    /// deleted. Not when it made a common Vietnamese word: nơi without its i is nơ, not now
    pub(super) fn remember_english(&mut self, english: bool) {
        self.english_before = english.then(|| self.raw_before());
    }

    /// Undoes the last letter when the word before it is the text left on screen, so its exact keys come back:
    /// drama is not drâm. Also when that letter turned the letters of a plain word into marks: tranhh shows
    /// tảnhh. False: nothing was done
    pub(super) fn take_back(&mut self) -> bool {
        let Some(earlier) = self.earlier.pop() else {
            return false;
        };
        let left = match self.out.split_last() {
            Some((last, left)) if *last == earlier.key => left,
            _ => &[],
        };
        let same = left == earlier.out;
        // contactlessv shows contactlesv, as if the second s cancelled a tone
        let swallowed = left.iter().all(char::is_ascii);
        let plain = (earlier.plain_word || swallowed) && string(&earlier.out) == earlier.raw;
        // khoot shows khốt, with a tone nobody typed, and uwon shows ươn. Without its last letter khố stays on screen, as
        // one Backspace removes one letter, but the keys are khoo, on the way to không
        let same_letters =
            left.len() == earlier.out.len() && bare(&string(left)) == bare(&string(&earlier.out));
        // tiee shows no marks yet, but tieet shows tiết
        let only_tone = !earlier.toned && {
            let text = string(&without_tone(left));
            let gives = |vni| to_keys(&text, vni).eq_ignore_ascii_case(&earlier.raw);
            gives(false) || gives(true)
        };
        self.kept = false;
        if left.is_empty() {
            self.earlier.clear();
            return false;
        } else if same || (plain && left.len() < earlier.out.len() && !only_tone) {
            self.out = earlier.out;
        } else if same_letters || only_tone {
            self.out.pop();
            self.kept = true;
        } else {
            self.earlier.clear();
            return false;
        }
        self.raw = earlier.raw;
        self.toned = earlier.toned;
        true
    }

    /// This key only repeats the tone of a word like việt. Such a word gets its tone as soon as it ends in t, so the
    /// typist may still be on the way to vieetj, after a click or a backspace that lost the keys
    pub(super) fn repeats_tone(&self, key: char) -> bool {
        let keys = self.raw.to_lowercase();
        let mut from_end = keys.chars().rev();
        let tone = from_end.next();
        let stops = matches!(from_end.next(), Some('c' | 'h' | 'p' | 't'));
        self.toned
            && !self.code
            && self.rest.is_empty()
            && stops
            && tone == key.to_lowercase().next()
            && matches!(tone, Some('s' | 'j' | '1' | '5'))
    }

    /// After a backspace the text on screen is what later keys are added to
    pub(super) fn found_again(&mut self) {
        if !self.found.is_empty() {
            let text = self.text();
            self.found = if text.is_ascii() { String::new() } else { text };
        }
    }

    /// The keys added to the text that was there begin a word of their own, and no mark for that text
    pub(super) fn adds_a_word(&self) -> bool {
        let mut keys = self.added.chars().map(|c| c.to_ascii_lowercase());
        let first = keys.next();
        !self.found.is_empty()
            && !self.code
            && self.rest.is_empty()
            && match first {
                Some('f' | 'j' | 'w' | 'z') | None => false,
                Some('a' | 'd' | 'e' | 'o' | 'r' | 's' | 'x') => {
                    self.added.len() > 1 && (first.is_some_and(is_vowel) || keys.any(is_vowel))
                }
                Some(c) => c.is_ascii_alphabetic(),
            }
    }

    /// Adds a key at the cursor
    pub(super) fn push_key(&mut self, key: char) {
        let tone_key = matches!(key.to_ascii_lowercase(), 's' | 'f' | 'r' | 'x' | 'j' | 'z');
        // mã followed by i must give mãi, not maxi. After a closing quote it is no longer that word
        if self.toned && !self.raw.ends_with('\'') && !self.code && key.is_alphabetic() && !tone_key
        {
            let tone = self.raw.pop();
            self.raw.push(key);
            self.raw.extend(tone);
        } else {
            self.raw.push(key);
            self.toned = false;
        }
    }
}

/// Moves the tone of a whole syllable to where the chosen style puts it: khoá becomes khóa
pub(super) fn place_tone(text: &str, new_style: bool) -> String {
    let low = text.to_lowercase();
    let Some((base, tone)) = parse(&low) else {
        return text.to_string();
    };
    let moved = compose(&base, tone, new_style);
    if moved.chars().count() != text.chars().count() {
        return text.to_string();
    }
    let upper = text.chars().map(char::is_uppercase);
    let letter = |(c, upper): (char, bool)| match upper {
        true => c.to_uppercase().collect::<String>(),
        false => c.to_string(),
    };
    moved.chars().zip(upper).map(letter).collect()
}

fn is_combining(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

pub(super) fn is_letter(c: char) -> bool {
    c.is_alphabetic() || is_combining(c)
}

pub fn is_word(c: char) -> bool {
    is_letter(c) || c.is_ascii_digit() || c == '\''
}

pub(super) fn string(chars: &[char]) -> String {
    chars.iter().collect()
}

pub(super) fn has_tone(text: &str) -> bool {
    text.chars().flat_map(char::to_lowercase).any(|c| {
        TONED
            .iter()
            .any(|(row, base)| row.contains(c) && *base != c)
    })
}

/// Removes the tones only: "Đường" becomes "Đương"
fn without_tone(text: &[char]) -> Vec<char> {
    let level = |c: &char| {
        let low = c.to_lowercase().next().unwrap_or(*c);
        let base = TONED.iter().find(|(row, _)| row.contains(low));
        let base = base.map_or(low, |(_, base)| *base);
        if low == *c {
            base
        } else {
            base.to_uppercase().next().unwrap_or(base)
        }
    };
    text.iter().map(level).collect()
}

/// Removes all marks: "Đường" becomes "Duong"
pub(super) fn bare(text: &str) -> String {
    text.chars()
        .filter(|c| !is_combining(*c))
        .map(|c| {
            let low = c.to_lowercase().next().unwrap_or(c);
            let row = TONED.iter().find(|(row, _)| row.contains(low));
            let base = plain(row.map_or(low, |(_, base)| *base));
            if low == c {
                base
            } else {
                base.to_uppercase().next().unwrap_or(base)
            }
        })
        .collect()
}

/// The text right before shows that an address, a path or code is being typed
pub(super) fn looks_like_code(run: &[char]) -> bool {
    let Some(&end) = run.last() else {
        return false;
    };
    let long = run.len() > 1;
    // YYYY-MM-DD, MM/DD: a date pattern
    let date = matches!(run, [.., 'M', 'M', '-' | '/'] | [.., 'm', 'm', '-' | '/']);
    let path_ahead = run.iter().any(|c| matches!(c, '.' | ':' | '~' | '\\'));
    // $dir, but not 5$thôi
    let variable = end == '$' && !(long && run[run.len() - 2].is_ascii_digit());
    matches!(end, '@' | '_' | '\\' | '#')
        || variable
        || date
        || is_host_with_path(run)
        || run.windows(3).any(|w| w == [':', '/', '/'])
        || (long && run[0] == '/')
        || (long && end == '.' && run[run.len() - 2] != '.')
        || (end == '/' && (run[0] == '/' || path_ahead))
}

/// If the text before only looks like code because it ends with a period, check the keys of the next word too.
/// Addresses, paths and www are always code
pub(super) fn after_dot(run: &[char]) -> AfterDot {
    let Some((&'.', before)) = run.split_last() else {
        return AfterDot::No;
    };
    let address = |c: &char| matches!(c, '@' | '_' | '\\' | '/' | '#' | '=' | '~');
    let parts = before.rsplit(|c| !c.is_alphanumeric());
    let web = |part: &[char]| string(part).eq_ignore_ascii_case("www");
    if before.iter().any(address) || parts.clone().any(web) {
        return AfterDot::No;
    }
    match parts.clone().next() {
        None | Some([]) => AfterDot::No,
        Some(part) if is_heading(part) || !part.iter().all(char::is_ascii) => AfterDot::Likely,
        Some(_) => AfterDot::Maybe,
    }
}

/// List numbers or abbreviations without vowels: 1, TP, Q, ThS
fn is_heading(part: &[char]) -> bool {
    let short = part.len() <= 4 && part[0].is_uppercase();
    let consonant = |c: &char| c.is_alphabetic() && !is_vowel(c.to_ascii_lowercase());
    part.iter().all(char::is_ascii_digit) || (short && part.iter().all(consonant))
}

/// A domain followed by a path: x.vn/bai-viet
fn is_host_with_path(run: &[char]) -> bool {
    let Some(dot) = run.iter().position(|c| *c == '.') else {
        return false;
    };
    let letter_after = run.get(dot + 1).is_some_and(|c| c.is_ascii_alphabetic());
    run[0].is_ascii_alphabetic() && letter_after && run[dot..].contains(&'/')
}
