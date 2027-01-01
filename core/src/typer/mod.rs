//! The typing layer: takes keys, returns text and the cursor position. Shared by the web page, Windows, macOS and Linux.
//! Makes no operating system calls, so it can be tested anywhere.
//!
//! - mod.rs handles typing, finishing words and backspace
//! - choices.rs handles the switch key
//! - code.rs keeps names such as char and buf as typed inside code
//! - shorthand.rs replaces the short words the user defined
//! - system.rs turns the result into what a system input method has to do
//! - word.rs is one word, and small functions that check characters
mod choices;
mod code;
mod shorthand;
mod system;
mod word;

pub use choices::Place;
pub use system::Edit;
pub use word::{is_word, Word};

use crate::engine::{to_keys, Context, Engine, Lang, Method, Token};
use crate::model::UNKNOWN;
use crate::sim;
use crate::syl::{is_vowel, parse};
use std::collections::BTreeSet;
use word::{
    after_dot, bare, has_tone, is_letter, looks_like_code, place_tone, string, AfterDot, BeforeDot,
    Opened,
};

/// From this much English on, wait for the end of the word before adding marks
const CALM: u8 = 3;
const MAX_UNDO: usize = 200;
/// Beyond this length stop guessing: no real word is this long, and every key would guess the whole word
/// again.
/// Holding a key in a game for a few minutes makes a word of thousands of letters, and Windows removes
/// a keyboard hook that answers slowly
const MAX_WORD: usize = 64;
/// English words more common than this are not turned into Japanese
const COMMON_ENGLISH: f32 = 13.0;
/// English words more common than this may be the name of a class or a function after a period: JS.Max
const SURE_ENGLISH: f32 = 12.0;
/// Vietnamese syllables more common than this are words people type on purpose
const COMMON_SYLLABLE: f32 = 9.0;
/// File extensions and codes that share keys with a Vietnamese word but are rare or missing in the English dictionary: 1.exe, 2.tif
const CODE_ENDINGS: [&str; 4] = ["aif", "eof", "exe", "tif"];

/// Vilex is the new method. Telex and VNI are the classic rules, for comparison
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Vilex,
    Telex,
    Vni,
}

#[derive(Default)]
pub struct Typer {
    pub kind: Kind,
    pub text: Vec<char>,
    pub pos: usize,
    /// the word being typed and the word just finished
    pub cur: Option<Word>,
    pub last: Option<Word>,
    /// the words before last
    ctx: Vec<(String, Lang)>,
    /// the method of the guesser at the latest key
    method: Method,
    /// This person types marks as digits
    digits: bool,
    /// how long this has been English, kept across punctuation
    english: u8,
    /// None: nothing is saved for undo
    undo: Option<Vec<(Vec<char>, usize)>>,
    /// the part before this point was handed to the app and cannot be changed (IBus only)
    sent: usize,
    /// this many letters after sent are in the app too, because no later key changes them
    given: usize,
    /// Japanese spellings of the word about to finish, passed in by the caller
    pub ja: Vec<String>,
    /// short words and the text they stand for
    pub shorthand: Vec<(String, String)>,
    /// the letters of the word right after the cursor. Vilex cannot change them, only fit the letters before them
    after: String,
    /// inside a word that is too long: letters go straight through until the word ends
    skip: bool,
}

/// A Vietnamese word people type on purpose: nơi, not thím or ím
fn is_common_syllable(engine: &Engine, text: &str) -> bool {
    let id = engine.model.word_id(&text.to_lowercase());
    id != UNKNOWN && engine.model.uni(id) < COMMON_SYLLABLE
}

/// Punctuation right after a word shows that it was code.
/// max-width, max(a, b): a loanword attached to code punctuation keeps its raw keys
fn marks_code(engine: &Engine, sep: char, keys: &str) -> bool {
    match sep {
        '@' | '_' | '\\' => true,
        // DD/MM/YYYY, DD-MM: the day in a date, not Đ
        '/' | '-' if keys.eq_ignore_ascii_case("dd") => true,
        '.' if keys == "DD" => true,
        '-' | '(' | '[' | '=' => engine.is_loan(keys),
        _ => false,
    }
}

/// The keys are exactly the letters and marks of this word, in Telex or VNI, in any order.
/// params giving phấm or dirs giving dí are far guesses, not accepted in code
fn spells(keys: &str, text: &str) -> bool {
    let set = |s: &str| s.chars().collect::<BTreeSet<char>>();
    [false, true]
        .iter()
        .any(|vni| set(&to_keys(text, *vni)) == set(keys))
}

/// The last three digits of an amount of money: 000đ
fn is_thousands(text: &str) -> bool {
    let number = text.strip_suffix('đ').unwrap_or("");
    number.len() == 3 && number.bytes().all(|c| c.is_ascii_digit())
}

// ---- for input boxes
impl Typer {
    /// For input boxes with a free cursor and undo
    pub fn new(kind: Kind) -> Typer {
        Typer {
            kind,
            undo: Some(vec![]),
            ..Typer::default()
        }
    }

    /// The text or cursor of the box changed without going through the input method
    pub fn set(&mut self, text: Vec<char>, pos: usize) {
        if text != self.text || pos != self.pos {
            self.pos = pos.min(text.len());
            self.text = text;
            self.forget_words();
        }
    }

    pub fn undo(&mut self) {
        if let Some((text, pos)) = self.undo.as_mut().and_then(|u| u.pop()) {
            self.text = text;
            self.pos = pos;
            self.forget_words();
        }
    }

    /// Saves the current text for undo
    pub fn save(&mut self) {
        let Some(undo) = &mut self.undo else { return };
        if undo.last().is_some_and(|(text, _)| *text == self.text) {
            return;
        }
        undo.push((self.text.clone(), self.pos));
        if undo.len() > MAX_UNDO {
            undo.remove(0);
        }
    }

    pub fn forget_words(&mut self) {
        self.english = 0;
        self.drop_words();
    }

    /// Like forget_words, but still remembers that this is English
    fn drop_words(&mut self) {
        self.cur = None;
        self.last = None;
        self.ctx.clear();
    }
}

// ---- typing
impl Typer {
    pub fn key(&mut self, engine: &mut Engine, c: char) {
        if !is_word(c) || self.closes_quote(c) {
            return self.finish(engine, c);
        }
        // inside a word that is too long: letters go straight in without guessing again (see MAX_WORD)
        let (start, end) = self.word_at_cursor();
        if end - start >= MAX_WORD {
            self.save();
            self.drop_words();
            return self.insert(c);
        }
        self.letter(engine, c)
    }

    /// A single quote right after a period ends a quotation: 'dduwowcj.' is not code and starts no word
    fn closes_quote(&self, c: char) -> bool {
        let before = self.pos.checked_sub(1).map(|i| self.text[i]);
        let after = self.text.get(self.pos).copied();
        c == '\'' && before == Some('.') && !after.is_some_and(is_word)
    }

    fn insert(&mut self, c: char) {
        self.text.insert(self.pos, c);
        self.pos += 1;
    }

    /// Replaces the text of a word, in the document too
    fn put(&mut self, word: &mut Word, out: &str) {
        let new: Vec<char> = out.chars().collect();
        self.text
            .splice(word.start..word.end(), new.iter().copied());
        word.out = new;
    }

    /// words: (raw keys, final text or empty).
    /// english: how long this has been English, see Engine::english_streak.
    /// 2 or more counts as still inside an English passage
    /// opens: the first word starts a sentence
    fn decode(
        engine: &Engine,
        english: u8,
        opens: bool,
        before: &[(String, Lang)],
        words: &[(&str, &str)],
    ) -> Vec<Token> {
        let mut context = Context {
            opens,
            ..Context::default()
        };
        if english > 1 {
            context.lang = Lang::En;
            context.english_run = english;
        }
        for (text, lang) in before {
            context = engine.push(context, &Token::settled(text.clone(), *lang));
        }
        let (raw, locked): (Vec<&str>, Vec<&str>) = words.iter().copied().unzip();
        engine.decode(&raw, &locked, context)
    }

    /// Whether a word at this place starts a sentence. After a comma it does not: A1, A2
    fn opens(&self, start: usize) -> bool {
        let before = self.text[..start].iter().rev().find(|c| **c != ' ');
        before.is_none_or(|c| "\n.!?…:\"'“‘([-–—*".contains(*c))
    }

    /// The two words right before the word being typed
    fn context(&self) -> Vec<(String, Lang)> {
        let last = self.last.as_ref().filter(|w| w.joined);
        if let Some(last) = last.filter(|w| !w.shorthand.is_empty()) {
            return self.words_of_shorthand(last);
        }
        let mut words = self.ctx.clone();
        if let Some(last) = last {
            words.push((last.text(), last.lang));
        }
        words.split_off(words.len().saturating_sub(2))
    }

    fn keys_of(&self, text: &str) -> String {
        if text.is_ascii() {
            return text.to_string();
        }
        let vni = self.kind == Kind::Vni || self.method == Method::Vni || self.digits;
        to_keys(text, vni)
    }

    /// Start and end of the word with the cursor, not reaching into the part handed to the app
    fn word_at_cursor(&self) -> (usize, usize) {
        let before = &self.text[self.sent.min(self.pos)..self.pos];
        let after = &self.text[self.pos..];
        let left = before.iter().rev().take_while(|c| is_word(**c)).count();
        let right = after.iter().take_while(|c| is_word(**c)).count();
        (self.pos - left, self.pos + right)
    }

    /// Starts a word, or goes back to the word at the cursor
    fn open(&mut self, engine: &Engine) -> Word {
        let (start, end) = self.word_at_cursor();
        let run = self.text[..start]
            .iter()
            .rev()
            .take_while(|c| !c.is_whitespace())
            .count();
        let from = start - run;
        let run = &self.text[from..start];
        let code = looks_like_code(run);
        // text with marks is not code, keep typing it as a normal word
        let marked = !self.text[start..end].iter().all(char::is_ascii);
        let dot = if code && self.kind == Kind::Vilex && self.method != Method::English {
            after_dot(run)
        } else {
            AfterDot::No
        };
        let before = start.checked_sub(1).map(|i| self.text[i]);
        if let Some(mut last) = self.last.take() {
            let touching = last.end() + 1 == start;
            if code && touching && last.text() != last.raw && before != Some('/') {
                // "tôi@" turns out to be an address: give the raw keys back
                let (raw, text) = (last.raw.clone(), last.text());
                let (after, inside) = (self.text.len() - start, self.pos - start);
                let end_inside = end - start;
                // a.b.c: the word before b changes too, unless the app has it already
                let attached = last
                    .before_dot
                    .as_ref()
                    .map_or(0, |dot| dot.shown().chars().count() + 1);
                let from = last.start.checked_sub(attached);
                let from = from.filter(|at| *at >= self.sent).unwrap_or(last.start);
                let shown = self.text[from..start].to_vec();
                let before = last.clone();
                self.put(&mut last, &raw);
                self.show_before_dot(&mut last, true);
                let start = self.text.len() - after;
                self.pos = start + inside;
                // a quote may be there already: ddc.'com
                let (left, right) = (&self.text[start..self.pos], &self.text[self.pos..]);
                let right = &right[..end_inside - inside];
                let out = [left, right].concat();
                let mut word = Word::new(start, string(left), string(right), out, code);
                word.opened = Some(Box::new(Opened {
                    from,
                    shown,
                    last: before,
                }));
                if dot != AfterDot::No {
                    // học.rồi: the first word has marks and is not an English word with the same keys, as in os.path
                    let english = engine.model.en.contains_key(raw.to_lowercase().as_str());
                    word.after_dot = if !text.is_ascii() && !english {
                        AfterDot::Likely
                    } else {
                        // the text of a shorthand word may have spaces, and then it starts before this run
                        after_dot(&self.text[from.min(last.start)..start])
                    };
                    word.before_dot = Some(BeforeDot {
                        raw,
                        text,
                        shows_raw: true,
                    });
                }
                return word;
            }
            if last.joined && touching && before == Some(' ') {
                self.last = Some(last);
            } else if end > start || before != Some(' ') {
                self.ctx.clear();
            }
        }
        let code = (code && (dot == AfterDot::No || !marked)) || self.method == Method::English;
        let left = string(&self.text[start..self.pos]);
        let right = string(&self.text[self.pos..end]);
        let toned = !code && has_tone(&left);
        let (raw, rest) = if code {
            (left, right)
        } else {
            (self.keys_of(&left), self.keys_of(&right))
        };
        let mut word = Word::new(start, raw, rest, self.text[start..end].to_vec(), code);
        word.toned = toned;
        word.continues = start < self.pos;
        if word.continues && marked && !code {
            word.found = word.text();
        }
        if code {
            word.after_dot = dot;
        }
        word
    }

    /// The word before the period follows the word after it: tooi.com goes back to raw keys, học.rồi gets its marks back
    fn show_before_dot(&mut self, word: &mut Word, code: bool) {
        let Some(before) = word.before_dot.as_mut().filter(|b| b.shows_raw != code) else {
            return;
        };
        let (old, new) = if code {
            (&before.text, &before.raw)
        } else {
            (&before.raw, &before.text)
        };
        let end = word.start - 1;
        let Some(start) = end.checked_sub(old.chars().count()) else {
            return;
        };
        if start < self.sent || string(&self.text[start..end]) != *old {
            return;
        }
        self.text.splice(start..end, new.chars());
        word.start = start + new.chars().count() + 1;
        before.shows_raw = code;
    }

    /// Whether the keys after a period give a whole Vietnamese word. If they could be English, a domain or code,
    /// treat them as code
    fn is_vietnamese_after_dot(&self, engine: &Engine, word: &Word) -> bool {
        let keys = word.keys();
        let low = keys.to_lowercase();
        let low = low.trim_matches('\'');
        let opens = self.opens(word.start);
        let done = Self::decode(engine, self.english, opens, &self.context(), &[(&keys, "")]).pop();
        let Some(token) = done.filter(|t| t.lang == Lang::Vi) else {
            return false;
        };
        let text = token.text.to_lowercase();
        let text = text.trim_matches('\'');
        // 10.000d9 is money: three digits right after the period, then đ
        if word.after_dot == AfterDot::Likely && is_thousands(text) {
            return true;
        }
        if CODE_ENDINGS.contains(&low) || low.len() < 3 || !spells(low, text) {
            return false;
        }
        let english = engine.model.en.get(low);
        let likely = word.after_dot == AfterDot::Likely;
        let standard = parse(text).is_some_and(|(base, tone)| engine.rules.level(&base, tone) == 2);
        // tieenf.Mor hofn: a new sentence with the space forgotten. Code writes a small letter there, and after a number
        // the capital may be a list of English words: 1.Max
        let after_number = word.before_dot.is_none()
            && word.start > 1
            && self.text[word.start - 2].is_ascii_digit();
        let mut letters = keys.chars();
        let sentence = likely
            && !after_number
            && letters.next().is_some_and(char::is_uppercase)
            && letters.all(char::is_lowercase);
        let rare_english = english.is_none_or(|cost| *cost >= SURE_ENGLISH);
        match (token.marks.typed(), likely) {
            (0, true) => sentence && standard,
            (0, _) | (1, false) => false,
            (1, true) => standard && (english.is_none() || (sentence && rare_english)),
            (_, false) => standard && token.marks.is_full() && english.is_none(),
            // hoof is English too, but TP.Hoof must be Hồ
            (_, true) => english.is_none_or(|cost| *cost >= COMMON_ENGLISH),
        }
    }

    /// The word being typed if the cursor is still inside it, otherwise a new word
    fn current_or_open(&mut self, engine: &Engine) -> Word {
        let pos = self.pos;
        let fits = |w: &Word| {
            if w.rest.is_empty() {
                w.end() == pos
            } else {
                w.start <= pos
            }
        };
        match self.cur.take().filter(fits) {
            Some(word) => word,
            None => {
                self.save();
                self.open(engine)
            }
        }
    }

    fn letter(&mut self, engine: &Engine, key: char) {
        self.method = engine.method;
        self.digits = engine.types_digits() == Some(true);
        let mut word = self.current_or_open(engine);
        if word.locked {
            word.locked = false;
            let after_dot = std::mem::replace(&mut word.after_dot, AfterDot::No);
            if word.text() == word.keys() {
                word.code = true;
            } else {
                word.code &= after_dot == AfterDot::No;
                word.raw = self.keys_of(&word.text());
                word.toned = has_tone(&word.text());
            }
        }
        if self.kind == Kind::Vilex && word.repeats_tone(key) {
            word.toned = false;
            word.kept = false;
            self.cur = Some(word);
            return;
        }
        if self.kind == Kind::Vilex {
            let plain = engine.rules.level(&word.raw.to_lowercase(), 0) == 2;
            word.remember(key, plain);
        }
        word.push_key(key);
        if !word.found.is_empty() {
            word.added.push(key);
        }
        if word.after_dot != AfterDot::No {
            word.code = !self.is_vietnamese_after_dot(engine, &word);
            let code = word.code;
            self.show_before_dot(&mut word, code);
        }
        word.choices.clear();
        word.kept = false;
        let fit = self.fit_after(engine, &word, key);
        word.fits_after = fit.is_some();
        let (mut show, mut guess) = match fit {
            Some(show) => (show.clone(), show),
            None => self.preview(engine, &word),
        };
        // giving the raw keys back would change text that was right: cà and phee gave capheef
        word.apart = self.kind == Kind::Vilex
            && self.after.is_empty()
            && show.is_ascii()
            && word.adds_a_word();
        if word.apart && word.added.chars().any(is_vowel) {
            word = self.stand_alone(word);
            (show, guess) = self.preview(engine, &word);
        } else if word.apart {
            show = format!("{}{}", word.found, word.added);
            guess = show.clone();
        }
        word.guess = guess;
        if self.kind == Kind::Vilex {
            let english = engine.is_basic(&word.raw_before());
            word.remember_english(english && !is_common_syllable(engine, &show));
        }
        self.put(&mut word, &show);
        let rest: Vec<char> = word.rest.chars().collect();
        // the keys after the cursor stay as typed in abc|def, but def alone would count as dè
        let after = if word.out.ends_with(&rest) {
            rest.len()
        } else {
            let vni = self.method == Method::Vni;
            sim::classic(&word.rest, vni, false, &engine.rules)
                .chars()
                .count()
        };
        self.pos = word.start + word.out.len().saturating_sub(after);
        self.cur = Some(word);
    }

    /// The keys added to the text that was there become a word of their own right after it
    fn stand_alone(&mut self, mut word: Word) -> Word {
        let (found, added) = (word.found.clone(), word.added.clone());
        self.put(&mut word, &format!("{found}{added}"));
        self.last = None;
        self.ctx = vec![(found.clone(), Lang::Vi)];
        let start = word.start + found.chars().count();
        self.pos = word.end();
        Word::new(
            start,
            added.clone(),
            String::new(),
            added.chars().collect(),
            false,
        )
    }

    /// The text shown while typing, and the text once the word ends.
    /// Only typed marks are applied, guesses wait until the word ends
    fn preview(&self, engine: &Engine, word: &Word) -> (String, String) {
        let keys = word.keys();
        if word.code {
            return (keys.clone(), keys);
        }
        if self.kind != Kind::Vilex {
            let show = self.classic(engine, &keys, false);
            return (show.clone(), show);
        }
        let opens = self.opens(word.start);
        let done = Self::decode(engine, self.english, opens, &self.context(), &[(&keys, "")]).pop();
        let Some(token) = done else {
            return (keys.clone(), keys);
        };
        // inside English, wait for the end of the word, so that ther does not jump to thẻ and then
        // to there
        let only_guessed =
            token.lang == Lang::Vi && token.marks.mark_keys() == 0 && keys.is_ascii();
        let show = if self.english < CALM && !only_guessed {
            token.text.clone()
        } else {
            keys
        };
        (show, token.text)
    }

    /// The text shown before the cursor while typing in the middle of a word that is on screen. None: preview decides.
    /// aaf before the n of thn gives thầ, although thầ alone is no word. Letters that make no Vietnamese syllable with
    /// the rest stay as typed: this may be code or English, and no end of the word comes to put them right
    fn fit_after(&self, engine: &Engine, word: &Word, key: char) -> Option<String> {
        if self.after.is_empty() || self.kind != Kind::Vilex || word.code {
            return None;
        }
        let typed = word.keys() + &self.keys_of(&self.after);
        let context = self.context();
        let done = Self::decode(engine, self.english, false, &context, &[(&typed, "")]).pop()?;
        let low = done.text.to_lowercase();
        let whole = parse(&low).is_some_and(|(base, tone)| engine.rules.level(&base, tone) == 2);
        let typed = typed.to_lowercase();
        // no mark that was not typed
        let spells = |vni| to_keys(&low, vni).chars().all(|c| typed.contains(c));
        if low != typed && whole && done.lang == Lang::Vi && (spells(false) || spells(true)) {
            // None: the tone belongs on a letter after the cursor, as in ngo|ai
            return done.text.strip_suffix(&self.after).map(str::to_string);
        }
        word.continues.then(|| word.text() + &key.to_string())
    }

    fn classic(&self, engine: &Engine, keys: &str, check: bool) -> String {
        sim::classic(keys, self.kind == Kind::Vni, check, &engine.rules)
    }

    /// A word ends: make it final, and exactly one word before it may still be revised
    pub fn finish(&mut self, engine: &mut Engine, sep: char) {
        let ja = std::mem::take(&mut self.ja);
        if let Some(word) = self.cur.take() {
            self.settle(engine, word, sep, ja);
        } else if self.kind == Kind::Vilex {
            self.revise_name(engine, sep);
        }
        self.insert(sep);
        if let Some(last) = &mut self.last {
            last.joined = sep == ' ' && last.end() + 1 == self.pos;
            if !last.joined {
                self.ctx.clear();
            }
        }
    }

    fn settle(&mut self, engine: &mut Engine, mut word: Word, sep: char, ja: Vec<String>) {
        if word.apart {
            word = self.stand_alone(word);
        }
        let previous = self.last.take().filter(|w| w.joined);
        let keys = word.keys();
        // Enter with the cursor in thầ|n: thầ alone is no word and would go back to thaaf
        word.locked |= word.fits_after && !self.after.is_empty();
        let chosen = word.locked;
        let code_after = marks_code(engine, sep, &keys) || self.is_name_in_code(engine, &word, sep);
        if self.kind != Kind::Vilex {
            if !word.code {
                let text = self.classic(engine, &keys, true);
                self.put(&mut word, &text);
            }
            word.lang = Lang::Neutral;
        } else if word.code || code_after {
            if code_after && !word.locked {
                self.put(&mut word, &keys);
                self.show_before_dot(&mut word, true);
            }
            word.lang = Lang::En;
            if let Some(previous) = previous {
                self.ctx.push((previous.text(), previous.lang));
            }
        } else {
            // just after a backspace: raw keys worked out from the remaining letters may form no syllable (ddaaf),
            // so keep exactly the marked text on screen.
            // If the text on screen is the raw keys themselves (an extra q typed and deleted: tooi), decode as usual
            if word.kept && word.text() != keys {
                // khoám without its m is khóa in the old tone style
                let text = place_tone(&word.text(), engine.new_style);
                self.put(&mut word, &text);
                word.locked = true;
            }
            if let Some(token) = self.decode_with_previous(engine, &mut word, previous, &keys) {
                self.accept(engine, &mut word, token, &keys, ja);
            }
        }
        if self.kind == Kind::Vilex && !chosen {
            self.expand_shorthand(&mut word, &keys, sep);
        }
        if !word.code {
            self.english = engine.english_streak(self.english, &word.text(), word.lang);
        }
        self.pos = word.end();
        word.raw = keys;
        word.rest.clear();
        word.choices.clear();
        self.last = Some(word);
        let old = self.ctx.len().saturating_sub(2);
        self.ctx.drain(..old);
    }

    /// Guesses this word together with the previous one, and revises the previous one if needed
    fn decode_with_previous(
        &mut self,
        engine: &mut Engine,
        word: &mut Word,
        previous: Option<Word>,
        keys: &str,
    ) -> Option<Token> {
        let lock = if word.locked {
            word.text()
        } else {
            String::new()
        };
        let Some(mut previous) = previous else {
            let opens = self.opens(word.start);
            return Self::decode(engine, self.english, opens, &[], &[(keys, &lock)]).pop();
        };
        if !previous.shorthand.is_empty() {
            self.ctx = self.words_of_shorthand(&previous);
            let opens = self.opens(word.start);
            return Self::decode(engine, self.english, opens, &self.ctx, &[(keys, &lock)]).pop();
        }
        let old = previous.text();
        let free = !previous.locked && !previous.code;
        let previous_lock = if free { "" } else { old.as_str() };
        let pair = [(previous.raw.as_str(), previous_lock), (keys, &lock)];
        let opens = self.opens(previous.start);
        let mut tokens = Self::decode(engine, self.english, opens, &self.ctx, &pair);
        if free && tokens[0].text != old {
            let old_len = previous.out.len();
            self.put(&mut previous, &tokens[0].text);
            word.start = word.start + previous.out.len() - old_len;
        }
        engine.learn(&tokens[0]);
        self.ctx.push((previous.text(), tokens[0].lang));
        tokens.pop()
    }

    /// Accepts the guesser's text, unless this word is Japanese
    fn accept(
        &mut self,
        engine: &Engine,
        word: &mut Word,
        token: Token,
        keys: &str,
        ja: Vec<String>,
    ) {
        word.lang = token.lang;
        let english = engine.model.en.get(keys.to_lowercase().as_str());
        let common = english.is_some_and(|c| *c < COMMON_ENGLISH);
        let mut text = token.text;
        if token.lang == Lang::En && !common && !word.locked && !ja.is_empty() {
            text = ja[0].clone();
            word.ja = ja;
            word.locked = true;
        }
        self.put(word, &text);
    }

    pub fn backspace(&mut self) {
        if self.pos == 0 {
            return;
        }
        match self.cur.take() {
            Some(word) if word.end() == self.pos && word.rest.is_empty() => {
                return self.shorten(word);
            }
            Some(_) => {}
            None => {
                // deleting the space after the word just typed: go back to typing that word
                let pos = self.pos;
                let just_after =
                    |w: &mut Word| w.shorthand.is_empty() && w.joined && w.end() + 1 == pos;
                if let Some(last) = self.last.take_if(just_after) {
                    self.remove_before_cursor();
                    self.cur = Some(last);
                    return;
                }
            }
        }
        self.save();
        self.remove_before_cursor();
        self.forget_words();
    }

    fn remove_before_cursor(&mut self) {
        self.pos -= 1;
        self.text.remove(self.pos);
    }

    /// Removes the last letter of the word being typed
    fn shorten(&mut self, mut word: Word) {
        let old_len = word.out.len();
        let english_before = word.english_before.take();
        word.apart = false;
        word.added.clear();
        if word.after_dot == AfterDot::No && word.take_back() {
            word.found_again();
            let out = word.out.iter().copied();
            self.text.splice(word.start..word.start + old_len, out);
            self.pos = word.end();
            word.guess = word.text();
            word.locked = false;
            word.choices.clear();
            self.cur = Some(word);
            return;
        }
        self.remove_before_cursor();
        word.out.pop();
        word.found_again();
        let text = word.text();
        if let Some(raw) = english_before.filter(|_| word.after_dot == AfterDot::No) {
            // Thisk shows Thík. Without its k it shows Thí, and the end of the word gives This
            word.guess = raw.clone();
            word.raw = raw;
            word.toned = false;
            word.locked = false;
            word.kept = false;
            word.choices.clear();
            self.cur = Some(word);
            return;
        }
        if word.after_dot != AfterDot::No {
            // if marks remain, this is a normal word from now on, if not, check it again from the start
            word.code = text.is_ascii();
            if !word.code {
                word.after_dot = AfterDot::No;
            }
        }
        word.toned = !word.code && has_tone(&text);
        word.raw = if word.code {
            text.clone()
        } else {
            self.keys_of(&text)
        };
        word.guess = text;
        word.locked = false;
        word.kept = !word.code;
        word.choices.clear();
        if !word.out.is_empty() {
            self.cur = Some(word);
        } else if let Some(opened) = word.opened {
            self.undo_opening(word.start, *opened);
        }
    }

    /// All letters after the period are deleted again: ddi.n becomes đi. as before the n
    fn undo_opening(&mut self, start: usize, opened: Opened) {
        let from = opened.from;
        if from < self.sent || from >= start {
            return;
        }
        self.text.splice(from..start, opened.shown.iter().copied());
        self.pos = from + opened.shown.len();
        let mut last = opened.last;
        last.start = self.pos - 1 - last.out.len();
        self.last = Some(last);
    }
}

/// Tries a key sequence: < is backspace, ^ is a tap on Shift
pub fn simulate(engine: &mut Engine, kind: Kind, keys: &str) -> String {
    engine.reset();
    let mut typer = Typer::new(kind);
    for c in keys.chars() {
        match c {
            '<' => typer.backspace(),
            '^' => {
                typer.switch(engine, None);
            }
            c => typer.key(engine, c),
        }
    }
    string(&typer.text)
}
