//! The word guesser. Each word is a sequence of raw keys.
//! Any key that is not a base letter must be a mark of the syllable.
//!
//! - readings.rs splits a key sequence into letters and marks
//! - analyze.rs lists the readings of one word
//! - extended.rs adds readings that are a syllable and something more
//! - decode.rs picks the best reading for the whole group of words
//! - lexicon.rs holds the hand-written word lists, params.rs holds the numbers
mod analyze;
mod decode;
mod extended;
mod keys;
mod lexicon;
mod params;
mod readings;

pub(crate) use analyze::capitalize;
pub(crate) use keys::mark_key;
use keys::split_quotes;
pub use keys::to_keys;
pub use params::Params;

use crate::model::{Model, NONE, SENTENCE_START, UNKNOWN};
use crate::syl::Rules;
use lexicon::{
    listed, BEFORE_ENGLISH_NOUN, CODE_NAMES, DATABASE_WORDS, LOAN_WORDS, NAMES_BESIDE_CODE,
};
use params::{BASIC_ENGLISH, COMMON_ENGLISH, ENGLISH_STREAK_MAX, SHARED_WORD, SURE_CHANNEL};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Vi,
    En,
    /// punctuation, numbers, names such as MacBook: do not change the language of the sentence
    Neutral,
}

/// The method the user chose. Mix accepts both Telex and VNI, English adds no marks
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Method {
    #[default]
    Mix,
    Telex,
    Vni,
    English,
}

/// Marks typed, marks missing, and which kind of keys typed them
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Evidence {
    pub typed_hats: u8,
    pub missing_hats: u8,
    pub typed_tone: u8,
    pub missing_tone: u8,
    /// number of marks typed as letters and as digits
    pub letters: u8,
    pub digits: u8,
}

impl Evidence {
    pub fn typed(&self) -> u8 {
        self.typed_hats + self.typed_tone
    }

    pub fn missing(&self) -> u8 {
        self.missing_hats + self.missing_tone
    }

    /// No marks are missing
    pub fn is_full(&self) -> bool {
        self.missing() == 0
    }

    /// Every mark would be a guess: chuong read as chương
    pub fn only_missing(&self) -> bool {
        self.typed() == 0 && !self.is_full()
    }

    /// Number of mark keys, whether letters or digits
    pub fn mark_keys(&self) -> u8 {
        self.letters + self.digits
    }
}

/// One reading of a word
#[derive(Clone, Debug)]
pub struct Candidate {
    pub lang: Lang,
    pub id: u16,
    pub text: String,
    pub cost: f32,
    pub marks: Evidence,
}

impl Candidate {
    fn is_known_syllable(&self) -> bool {
        self.lang == Lang::Vi && self.id != UNKNOWN
    }
}

/// A word that has been guessed
#[derive(Clone, Debug)]
pub struct Token {
    pub raw: String,
    pub text: String,
    pub lang: Lang,
    /// how much worse the next reading is
    pub margin: f32,
    /// (text, language, how much worse than the best reading)
    pub alts: Vec<(String, Lang, f32)>,
    pub marks: Evidence,
}

impl Token {
    /// A final word, used only as context
    pub fn settled(text: String, lang: Lang) -> Token {
        Token {
            raw: String::new(),
            text,
            lang,
            margin: 0.0,
            alts: vec![],
            marks: Evidence::default(),
        }
    }

    /// Puts the quotes back at both ends
    fn in_quotes(mut self, open: &str, close: &str) -> Token {
        let alts = self.alts.iter_mut().map(|a| &mut a.0);
        for text in alts.chain([&mut self.raw, &mut self.text]) {
            *text = format!("{open}{text}{close}");
        }
        self
    }
}

/// What comes before the word being guessed
#[derive(Clone, Copy, Debug)]
pub struct Context {
    /// the two words right before, the far one then the near one
    pub before_last: u16,
    pub last: u16,
    pub lang: Lang,
    /// number of English words right before
    pub english_run: u8,
    /// the last word in the word lists of lexicon.rs, when the model does not know it: sql stands for all of
    /// DATABASE_WORDS, the for all of BEFORE_ENGLISH_NOUN. Empty: none of them
    pub clue: &'static str,
    /// the next word starts a sentence, not only a part of one after a comma
    pub opens: bool,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            before_last: NONE,
            last: SENTENCE_START,
            lang: Lang::Neutral,
            english_run: 0,
            clue: "",
            opens: false,
        }
    }
}

/// Five typing habits: all marks as letters, tones only as letters, all marks as digits, tones only as
/// digits, no marks
pub const STYLES: usize = 5;
/// Number of user-changed words that are remembered
const MAX_FIXED: usize = 500;

pub struct Engine {
    pub model: Model,
    pub params: Params,
    pub rules: Rules,
    /// new tone placement: hoà, thuý
    pub new_style: bool,
    /// add missing marks
    pub guess: bool,
    pub method: Method,
    /// cost of each typing habit, 0 is the habit that fits best
    pub habits: [f32; STYLES],
    /// raw keys, the text the user chose, and the bonus
    pub fixed: Vec<(String, String, f32)>,
}

/// Number of English words in a row after adding a word. Punctuation and numbers do not count.
/// basic: words such as the, my, is almost surely mean English, and count as three words
fn next_english_run(run: u8, now: Lang, word: Lang, basic: bool) -> u8 {
    match (word, now) {
        (Lang::Neutral, _) => run,
        (_, Lang::En) => run.saturating_add(1 + 2 * basic as u8),
        _ => 0,
    }
}

/// Names in code whose keys also give a Vietnamese word: char, buf, param
pub(crate) fn is_code_name(word: &str) -> bool {
    listed(CODE_NAMES, word) || listed(NAMES_BESIDE_CODE, word)
}

impl Engine {
    pub fn new(model: Model) -> Engine {
        Engine {
            model,
            params: Params::default(),
            rules: Rules::new(),
            new_style: false,
            guess: false,
            method: Method::Mix,
            habits: [0.0; STYLES],
            fixed: vec![],
        }
    }

    pub fn is_loan(&self, raw: &str) -> bool {
        listed(LOAN_WORDS, split_quotes(raw).1)
    }

    /// Common English words, or shared ones: see SHARED_WORD, BASIC_ENGLISH and COMMON_ENGLISH
    fn is_english(&self, word: &str, rarer_than: f32) -> bool {
        let cost = self.model.en.get(word.to_ascii_lowercase().as_str());
        cost.is_some_and(|c| *c < rarer_than)
    }

    fn is_shared(&self, word: &str) -> bool {
        self.is_english(word, SHARED_WORD)
    }

    pub(crate) fn is_plain_english(&self, word: &str) -> bool {
        self.is_english(word, COMMON_ENGLISH)
    }

    /// The user picked a reading for these keys with the switch key
    pub(crate) fn is_changed(&self, word: &str) -> bool {
        self.fixed.iter().any(|f| f.0.eq_ignore_ascii_case(word))
    }

    pub(crate) fn is_basic(&self, word: &str) -> bool {
        self.is_english(word, BASIC_ENGLISH)
    }

    /// Common English words the model also knows: foreign names (been, there),
    /// and the, which is also a silk fabric that people rarely mention
    fn foreign_name(&self, low: &str) -> Option<u16> {
        if low == "the" {
            return Some(self.model.word_id(low));
        }
        let id = self.model.foreign.get(low).copied()?;
        self.is_english(low, COMMON_ENGLISH).then_some(id)
    }

    /// Context after adding a word
    pub fn push(&self, before: Context, token: &Token) -> Context {
        if token.lang == Lang::Neutral {
            return Context {
                before_last: NONE,
                last: NONE,
                clue: "",
                opens: false,
                ..before
            };
        }
        let text = split_quotes(&token.text).1;
        let low = text.to_lowercase();
        let id = self.model.word_id(text);
        let unmarked_name =
            id != UNKNOWN && self.foreign_name(&low) == Some(id) && token.marks.typed() == 0;
        let still_english = before.lang == Lang::En && self.is_shared(text);
        let lang = if unmarked_name || still_english {
            Lang::En
        } else {
            token.lang
        };
        let last = if token.lang == Lang::En {
            let foreign = self.model.foreign.get(low.as_str());
            foreign.copied().unwrap_or(UNKNOWN)
        } else {
            id
        };
        let basic = self.is_basic(text);
        let clue = if listed(DATABASE_WORDS, &low) && last == UNKNOWN {
            "sql"
        } else if listed(BEFORE_ENGLISH_NOUN, &low) && lang == Lang::En {
            "the"
        } else {
            ""
        };
        Context {
            before_last: before.last,
            last,
            lang,
            english_run: next_english_run(before.english_run, lang, token.lang, basic),
            clue,
            opens: false,
        }
    }

    /// Whether this is still English after this word: 0 is no, higher is more certain.
    /// Used to remember across punctuation
    pub fn english_streak(&self, streak: u8, text: &str, lang: Lang) -> u8 {
        let low = split_quotes(text).1.to_lowercase();
        let common = self.is_english(&low, COMMON_ENGLISH);
        if lang == Lang::Neutral {
            streak
        } else if lang == Lang::En || common && self.foreign_name(&low).is_some() {
            (streak + 1 + 2 * self.is_basic(&low) as u8).min(ENGLISH_STREAK_MAX)
        } else if common && low.is_ascii() {
            streak // an, in, me: words of both languages
        } else {
            0
        }
    }

    /// This person usually types tones and skips vowel marks
    fn skips_hats(&self) -> bool {
        let h = &self.habits;
        h[1].min(h[3]) + 2.0 < h[0].min(h[2])
    }

    /// Notes the typing habit from a locked word
    pub fn learn(&mut self, token: &Token) {
        if token.lang != Lang::Vi || token.marks.typed() + token.marks.missing() == 0 {
            return;
        }
        let costs: [f32; STYLES] = std::array::from_fn(|s| self.style_cost(s, &token.marks));
        let best = lowest(&costs);
        for (habit, cost) in self.habits.iter_mut().zip(costs) {
            *habit = *habit * self.params.habit_decay + (cost - best).min(8.0);
        }
        let best = lowest(&self.habits);
        for habit in &mut self.habits {
            *habit -= best;
        }
    }

    /// Whether this person types marks as digits (VNI) or as letters (Telex). None: not sure yet
    pub fn types_digits(&self) -> Option<bool> {
        let h = &self.habits;
        let lean = h[0].min(h[1]) - h[2].min(h[3]);
        (lean.abs() > SURE_CHANNEL).then_some(lean > 0.0)
    }

    /// Starts from what types_digits said last time. Weak enough that one word typed the other way undoes it
    pub fn expect_digits(&mut self, digits: bool) {
        let other = 2.0 * SURE_CHANNEL;
        self.habits = if digits {
            [other, other, 0.0, 0.0, 0.0]
        } else {
            [0.0, 0.0, other, other, 0.0]
        };
    }

    /// Forgets all habits and changed words
    pub fn reset(&mut self) {
        self.habits = [0.0; STYLES];
        self.fixed.clear();
    }

    /// The entry of a word the user changed, if this is the text they chose for these keys
    fn user_choice(&self, raw: &str, text: &str) -> Option<&(String, String, f32)> {
        let entry = self.fixed.iter().find(|f| f.0.eq_ignore_ascii_case(raw))?;
        (entry.1 == text.to_lowercase()).then_some(entry)
    }

    /// The user just changed a word: remember it at once, forget it if changed back
    pub fn fix(&mut self, raw: &str, text: &str) {
        let raw = split_quotes(raw).1.to_lowercase();
        let text = split_quotes(text).1.to_lowercase();
        self.fixed.retain(|f| f.0 != raw);
        let bonus = self.params.fixed_bonus;
        self.fixed.push((raw, text, bonus));
        if self.fixed.len() > MAX_FIXED {
            self.fixed.remove(0);
        }
    }
}

fn lowest(costs: &[f32]) -> f32 {
    costs.iter().copied().fold(f32::MAX, f32::min)
}
