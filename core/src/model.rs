//! A small language model: pruned syllable trigrams and an English frequency dictionary. Cost = -ln(probability).
use crate::syl::{parse, plain};
use std::collections::HashMap;

/// A word outside the vocabulary
pub const UNKNOWN: u16 = 0;
/// Sentence start marker
pub const SENTENCE_START: u16 = 1;
/// The word is unknown, or there is no word
pub const NONE: u16 = u16::MAX;
/// UNKNOWN and SENTENCE_START take the first two numbers
const RESERVED_IDS: usize = 2;

/// Number of parts in the model file
const SECTIONS: usize = 10;
/// A cost in the file is one byte, divide it by this to get the real cost
const COST_SCALE: f32 = 12.0;
const LETTER_COST_SCALE: f32 = 24.0;
/// Cost of the sentence start marker, which is not in the single word table
const START: f32 = 2.7;
/// Leaves room for error, because the single word table also blends subtitles and wordfreq
const SLACK: f32 = 2.0;

/// Spreads the bits of the key evenly (splitmix64)
pub fn hash(key: u64) -> u64 {
    let mut x = key ^ 0x9E37_79B9_7F4A_7C15;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

pub fn pair_key(a: u16, b: u16) -> u64 {
    1 << 60 | (a as u64) << 16 | b as u64
}

pub fn triple_key(a: u16, b: u16, c: u16) -> u64 {
    2 << 60 | (a as u64) << 32 | (b as u64) << 16 | c as u64
}

/// Hash table with linear probing: size 16-bit fingerprints, then size one-byte costs
struct Table {
    size: usize,
    data: &'static [u8],
}

impl Table {
    fn new(size: &[u8], data: &'static [u8]) -> Option<Table> {
        let size = u32::from_le_bytes(size.try_into().ok()?) as usize;
        Some(Table { size, data })
    }

    fn get(&self, key: u64) -> Option<f32> {
        let h = hash(key);
        let mut i = ((h >> 20) % self.size as u64) as usize;
        let wanted = (h as u16) | 1;
        loop {
            match u16::from_le_bytes([self.data[2 * i], self.data[2 * i + 1]]) {
                0 => return None,
                found if found == wanted => {
                    return Some(self.data[2 * self.size + i] as f32 / COST_SCALE)
                }
                _ => i = (i + 1) % self.size,
            }
        }
    }
}

pub struct Syllable {
    pub base: Vec<char>,
    pub tone: u8,
}

pub struct Model {
    pub words: Vec<Syllable>,
    /// text without marks to the syllables written from it
    pub by_plain: HashMap<String, Vec<u16>>,
    /// foreign words common in Vietnamese text
    pub foreign: HashMap<&'static str, u16>,
    pub ids: HashMap<(String, u8), u16>,
    /// English dictionary with costs
    pub en: HashMap<&'static str, f32>,
    singles: &'static [u8],
    pairs: Table,
    triples: Table,
    /// cost of each letter trigram, for scoring unknown English words
    letters: &'static [u8],
}

/// Splits the file into parts, each with its 4-byte length in front
fn sections(mut data: &'static [u8]) -> Option<Vec<&'static [u8]>> {
    let mut found = vec![];
    while data.len() >= 4 {
        let end = 4 + u32::from_le_bytes(data[..4].try_into().ok()?) as usize;
        found.push(data.get(4..end)?);
        data = &data[end..];
    }
    Some(found)
}

impl Model {
    /// Copies the data to a place that lasts until the program ends
    pub fn load(data: &[u8]) -> Option<Model> {
        Model::load_static(data.to_vec().leak())
    }

    /// Reads directly from data embedded in the executable, without copying
    pub fn load_static(data: &'static [u8]) -> Option<Model> {
        let s: [&'static [u8]; SECTIONS] = sections(data)?.try_into().ok()?;
        let [names, syllables, singles, pair_size, pairs, triple_size, triples, en_words, en_costs, letters] =
            s;
        let syllable_count = u32::from_le_bytes(syllables.try_into().ok()?) as usize;
        let mut model = Model {
            words: vec![],
            by_plain: HashMap::new(),
            foreign: HashMap::new(),
            ids: HashMap::new(),
            en: std::str::from_utf8(en_words)
                .ok()?
                .split('\n')
                .zip(en_costs)
                .map(|(word, cost)| (word, *cost as f32 / COST_SCALE))
                .collect(),
            singles,
            pairs: Table::new(pair_size, pairs)?,
            triples: Table::new(triple_size, triples)?,
            letters,
        };
        for (i, name) in std::str::from_utf8(names).ok()?.split('\n').enumerate() {
            if i < RESERVED_IDS {
                model.words.push(Syllable {
                    base: vec![],
                    tone: 0,
                });
            } else if i < RESERVED_IDS + syllable_count {
                model.add_syllable(i as u16, name);
            } else {
                model.foreign.insert(name, i as u16);
                model.words.push(Syllable {
                    base: name.chars().collect(),
                    tone: 0,
                });
            }
        }
        Some(model)
    }

    /// name: letters with vowel marks but no tone, then the tone number, such as đươc5
    fn add_syllable(&mut self, id: u16, name: &str) {
        let (base, tone) = name.split_at(name.len() - 1);
        let tone = tone.as_bytes()[0] - b'0';
        let without_marks = base.chars().map(plain).collect();
        self.by_plain.entry(without_marks).or_default().push(id);
        self.ids.insert((base.to_string(), tone), id);
        self.words.push(Syllable {
            base: base.chars().collect(),
            tone,
        });
    }

    /// Cost of a word on its own
    pub fn uni(&self, word: u16) -> f32 {
        self.singles[word as usize] as f32 / COST_SCALE
    }

    fn uni_or_start(&self, word: u16) -> f32 {
        if word == SENTENCE_START {
            START
        } else {
            self.uni(word)
        }
    }

    /// The table keeps only 16 bits of the key, so about one lookup in 1,000 is a false match.
    /// A group cannot be more common than its last word, so p(next|previous) <= p(next)/p(previous).
    /// Any better score is a false match and is ignored
    fn pair(&self, before: u16, word: u16) -> Option<f32> {
        let floor = self.uni(word) - self.uni_or_start(before) - SLACK;
        self.pairs
            .get(pair_key(before, word))
            .filter(|cost| *cost > floor)
    }

    /// Whether these two words often stand together in Vietnamese text
    pub fn linked(&self, before: u16, word: u16) -> bool {
        before != NONE && self.pair(before, word).is_some()
    }

    /// Cost of word after first and second.
    /// backoff: added when the pair is missing, and when the trigram is missing
    pub fn lm(&self, first: u16, second: u16, word: u16, backoff: (f32, f32)) -> f32 {
        if second == NONE {
            return self.uni(word);
        }
        let (no_pair, no_triple) = backoff;
        let pair = self.pair(second, word);
        let mut extra = 0.0;
        if first != NONE {
            if let Some(cost) = self.triples.get(triple_key(first, second, word)) {
                // as in pair: a trigram cannot be more common than the pair inside it
                let first_pair = self.pairs.get(pair_key(first, second));
                let first_pair = first_pair.unwrap_or(self.uni(second) + no_pair);
                let last_pair =
                    self.uni_or_start(second) + pair.unwrap_or(self.uni(word) + no_pair);
                let part = self.uni(word).max(last_pair);
                if cost > part - self.uni_or_start(first) - first_pair - SLACK {
                    return cost;
                }
            }
            extra = no_triple;
        }
        match pair {
            Some(cost) => cost + extra,
            None => self.uni(word) + no_pair + extra,
        }
    }

    /// Cost of a word in Latin letters, and whether it is in the English dictionary
    pub fn en_cost(&self, word: &str) -> (f32, bool) {
        if let Some(cost) = self.en.get(word) {
            return (*cost, true);
        }
        let letters = word.bytes().filter(|b| b.is_ascii_lowercase());
        let codes = letters.map(|b| (b - b'a' + 1) as usize);
        let (mut a, mut b, mut cost) = (0, 0, 0.0);
        for c in codes.chain([0]) {
            cost += self.letters[(a * 27 + b) * 27 + c] as f32 / LETTER_COST_SCALE;
            (a, b) = (b, c);
        }
        (cost, false)
    }

    pub fn word_id(&self, word: &str) -> u16 {
        let low = word.to_lowercase();
        let syllable = parse(&low).and_then(|key| self.ids.get(&key));
        let id = syllable.or_else(|| self.foreign.get(low.as_str()));
        id.copied().unwrap_or(UNKNOWN)
    }
}
