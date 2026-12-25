//! Trains the model: counts syllable trigrams in text, prunes them by information, and writes a
//! compact binary file.
//! Run: train <data folder> <output file> <bigrams> <trigrams> <weight of spoken text>
use std::collections::HashMap;
use std::fs;
use vilex_core::model::{hash, pair_key, triple_key};
use vilex_core::syl::{parse, Rules};

const DIGITS: [&str; 11] = [
    "không", "một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín", "mốt",
];
/// How many of the most common foreign words go into the vocabulary
const MAX_FOREIGN: usize = 6000;
const SORT_THREADS: usize = 4;
/// A syllable enters the vocabulary when seen at least this often in the text, or in the subtitles
const MIN_COUNT: f32 = 12.0;
const MIN_SUBTITLE_COUNT: f64 = 40.0;
/// Backoff factor when working out how much a group helps compared with a shorter one
const BACKOFF: f64 = 0.4;
/// How full the hash table gets
const TABLE_LOAD: f64 = 0.88;
/// Avoids ln(0) for words never seen
const FLOOR: f64 = 1e-9;

/// Keys of the groups and their counts, sorted by key
type Counts = Vec<(u64, f32)>;

/// A group worth keeping
struct Gram {
    /// how much it improves guessing
    gain: f64,
    key: u64,
    cost: u8,
}

// ---- counting

fn sort_and_count(mut keys: Vec<u64>) -> Vec<(u64, u32)> {
    let size = keys.len().div_ceil(SORT_THREADS).max(1);
    std::thread::scope(|scope| {
        for chunk in keys.chunks_mut(size) {
            scope.spawn(move || chunk.sort_unstable());
        }
    });
    // merge the sorted parts
    let mut parts: Vec<&[u64]> = keys.chunks(size).collect();
    let mut counts = vec![];
    while let Some(key) = parts.iter().filter_map(|p| p.first()).min().copied() {
        let mut count = 0;
        for part in &mut parts {
            let same = part.iter().take_while(|k| **k == key).count();
            *part = &part[same..];
            count += same as u32;
        }
        counts.push((key, count));
    }
    counts
}

/// Adds two count tables, the second one multiplied by weight
fn merge(first: &[(u64, u32)], second: &[(u64, u32)], weight: f32) -> Counts {
    let mut parts = [(first, 1.0), (second, weight)];
    let mut merged = vec![];
    while let Some(key) = parts
        .iter()
        .filter_map(|(p, _)| p.first())
        .map(|x| x.0)
        .min()
    {
        let mut count = 0.0;
        for (part, weight) in &mut parts {
            if let Some((first, rest)) = part.split_first().filter(|(first, _)| first.0 == key) {
                count += first.1 as f32 * *weight;
                *part = rest;
            }
        }
        merged.push((key, count));
    }
    merged
}

/// A well-formed syllable as its letters without the tone, then the tone number: đươc5
fn canonical(rules: &Rules, word: &str) -> Option<String> {
    let (base, tone) = parse(word)?;
    (rules.level(&base, tone) > 0).then(|| format!("{base}{tone}"))
}

/// Splits the text into passages and passes each one to f.
/// For wiki, drops the digit sequences that viwik18 spelled out as words
fn for_each_segment<'a>(text: &'a str, wiki: bool, f: &mut dyn FnMut(&[&'a str])) {
    for part in text.split(if wiki { "  " } else { "\n" }) {
        let words: Vec<&str> = part.split_whitespace().collect();
        if wiki {
            without_spoken_numbers(&words, f);
        } else {
            let not_a_word = |w: &&str| !w.chars().all(char::is_alphabetic);
            words
                .split(not_a_word)
                .filter(|s| !s.is_empty())
                .for_each(&mut *f);
        }
    }
}

fn without_spoken_numbers<'a>(words: &[&'a str], f: &mut dyn FnMut(&[&'a str])) {
    let (mut start, mut i) = (0, 0);
    while i < words.len() {
        let digits = words[i..].iter().take_while(|w| DIGITS.contains(w)).count();
        if digits >= 2 {
            if i > start {
                f(&words[start..i]);
            }
            start = i + digits;
        }
        i += digits.max(1);
    }
    if start < words.len() {
        f(&words[start..]);
    }
}

fn count_words(text: &str, wiki: bool) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for_each_segment(text, wiki, &mut |segment| {
        for word in segment {
            match counts.get_mut(*word) {
                Some(count) => *count += 1,
                None => {
                    counts.insert(word.to_string(), 1);
                }
            }
        }
    });
    counts
}

/// Keys of every single word, pair and trigram in the text
fn collect_grams(text: &str, wiki: bool, ids: &HashMap<&str, u16>) -> [Vec<u64>; 3] {
    let [mut singles, mut pairs, mut triples] = [vec![], vec![], vec![]];
    for_each_segment(text, wiki, &mut |segment| {
        // 1 is the sentence start marker
        let (mut a, mut b) = (1u64, 1u64);
        for word in segment {
            let c = ids.get(*word).copied().unwrap_or(0) as u64;
            singles.push(c);
            pairs.push(b << 16 | c);
            triples.push(a << 32 | b << 16 | c);
            (a, b) = (b, c);
        }
    });
    [singles, pairs, triples]
}

/// Runs f on each text, one thread per text
fn in_parallel<T: Send>(texts: &[String], f: impl Fn(&str) -> T + Sync) -> Vec<T> {
    std::thread::scope(|scope| {
        let f = &f;
        let threads: Vec<_> = texts.iter().map(|t| scope.spawn(move || f(t))).collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    })
}

// ---- input data

struct Sources {
    wiki: Vec<String>,
    /// spoken text, optional
    talk: String,
    subtitles: Frequencies,
    wordfreq: Frequencies,
    english: Vec<(String, f64)>,
}

/// Frequencies of the well-formed syllables
struct Frequencies {
    counts: HashMap<String, f64>,
    total: f64,
}

impl Frequencies {
    fn new(lines: impl Iterator<Item = (String, f64)>, rules: &Rules) -> Frequencies {
        let mut counts: HashMap<String, f64> = HashMap::new();
        let mut total = 0.0;
        for (word, count) in lines {
            if let Some(name) = canonical(rules, &word) {
                *counts.entry(name).or_default() += count;
                total += count;
            }
        }
        Frequencies { counts, total }
    }

    fn share(&self, name: &str) -> f64 {
        self.counts.get(name).copied().unwrap_or(0.0) / self.total
    }
}

/// Each line is a word, a separator, then a number
fn read_table(path: &str, separator: char) -> Vec<(String, f64)> {
    let text = fs::read_to_string(path).unwrap();
    text.lines()
        .map(|line| {
            let (word, count) = line.rsplit_once(separator).unwrap();
            (word.to_string(), count.parse().unwrap())
        })
        .collect()
}

impl Sources {
    fn read(dir: &str, rules: &Rules) -> Sources {
        let entries = fs::read_dir(format!("{dir}/wiki")).unwrap();
        let mut paths: Vec<_> = entries.map(|x| x.unwrap().path()).collect();
        paths.sort();
        let read = |path| String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned();
        let subtitles = read_table(&format!("{dir}/vi_sub.txt"), ' ').into_iter();
        let wordfreq = read_table(&format!("{dir}/vi_wf.txt"), '\t').into_iter();
        Sources {
            wiki: paths.iter().map(read).collect(),
            talk: fs::read_to_string(format!("{dir}/talk.txt")).unwrap_or_default(),
            subtitles: Frequencies::new(subtitles.map(|(w, c)| (w.to_lowercase(), c)), rules),
            wordfreq: Frequencies::new(wordfreq, rules),
            english: read_table(&format!("{dir}/en_wf.txt"), '\t'),
        }
    }
}

// ---- vocabulary

struct Vocabulary {
    /// the first two places are for unknown words and the sentence start, then syllables, then foreign words
    names: Vec<String>,
    syllable_count: usize,
}

impl Vocabulary {
    fn build(totals: &HashMap<String, f32>, sources: &Sources, rules: &Rules) -> Vocabulary {
        let mut syllables: HashMap<String, f32> = HashMap::new();
        let mut foreign: Vec<(&String, f32)> = vec![];
        for (word, count) in totals {
            if let Some(name) = canonical(rules, word) {
                *syllables.entry(name).or_default() += count;
            } else if word.len() > 2 && word.bytes().all(|b| b.is_ascii_lowercase()) {
                foreign.push((word, *count));
            }
        }
        let subtitles = &sources.subtitles.counts;
        let mut known: Vec<String> = syllables
            .into_iter()
            .filter(|(name, count)| {
                *count >= MIN_COUNT
                    || subtitles
                        .get(name)
                        .is_some_and(|c| *c >= MIN_SUBTITLE_COUNT)
                    || sources.wordfreq.counts.contains_key(name)
            })
            .map(|(name, _)| name)
            .collect();
        known.sort();
        // equal counts are sorted by text, so that running again gives exactly the same file
        foreign.sort_by(|x, y| y.1.total_cmp(&x.1).then_with(|| x.0.cmp(y.0)));
        foreign.truncate(MAX_FOREIGN);
        eprintln!("syllables {} foreign words {}", known.len(), foreign.len());

        let syllable_count = known.len();
        let mut names = vec!["<f>".to_string(), "<s>".to_string()];
        names.extend(known);
        names.extend(foreign.into_iter().map(|(word, _)| word.clone()));
        Vocabulary {
            names,
            syllable_count,
        }
    }

    /// Number of each word in the text
    fn ids<'a>(
        &self,
        words: impl Iterator<Item = &'a String>,
        rules: &Rules,
    ) -> HashMap<&'a str, u16> {
        let names: HashMap<&str, u16> = self
            .names
            .iter()
            .enumerate()
            .map(|(i, name)| (name.as_str(), i as u16))
            .collect();
        words
            .map(|word| {
                let syllable = canonical(rules, word).and_then(|name| names.get(name.as_str()));
                let foreign = || names.get(word.as_str()).filter(|_| word.is_ascii());
                let id = syllable.or_else(foreign).copied().unwrap_or(0);
                (word.as_str(), id)
            })
            .collect()
    }

    /// Probability of each word. Syllables blend wiki with spoken text, subtitles and wordfreq
    fn probabilities(&self, singles: &Counts, sources: &Sources) -> Vec<f64> {
        let total: f64 = singles.iter().map(|x| x.1 as f64).sum();
        let counts: HashMap<u64, f64> = singles.iter().map(|x| (x.0, x.1 as f64)).collect();
        self.names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let share = counts.get(&(i as u64)).copied().unwrap_or(0.0) / total;
                if i < 2 + self.syllable_count {
                    0.3 * share
                        + 0.45 * sources.subtitles.share(name)
                        + 0.25 * sources.wordfreq.share(name)
                        + FLOOR
                } else {
                    share + FLOOR
                }
            })
            .collect()
    }
}

// ---- pruning

/// Keeps the groups that help the most
fn keep_best(mut grams: Vec<Gram>, max: usize) -> Vec<Gram> {
    grams.sort_by(|x, y| y.gain.total_cmp(&x.gain));
    grams.truncate(max);
    grams
}

/// How much better this group guesses than the shorter one. None: it does not help
fn gram(key: u64, count: f64, context_total: f64, shorter: f64) -> Option<Gram> {
    let p = count / context_total;
    let gain = count * (p.ln() - (BACKOFF * shorter).ln());
    (gain > 0.0).then(|| Gram {
        gain,
        key,
        cost: quantize(p),
    })
}

/// Total count for each leading part
fn context_totals(counts: &Counts) -> HashMap<u64, f64> {
    let mut totals: HashMap<u64, f64> = HashMap::new();
    for (key, count) in counts {
        *totals.entry(key >> 16).or_default() += *count as f64;
    }
    totals
}

fn prune_pairs(counts: &Counts, singles: &[f64], max: usize) -> Vec<Gram> {
    let totals = context_totals(counts);
    let grams = counts
        .iter()
        .filter(|(_, count)| *count >= 2.0)
        .filter_map(|(key, count)| {
            let word = (key & 0xffff) as usize;
            gram(*key, *count as f64, totals[&(key >> 16)], singles[word])
        });
    keep_best(grams.collect(), max)
}

fn prune_triples(counts: &Counts, pairs: &[Gram], singles: &[f64], max: usize) -> Vec<Gram> {
    let totals = context_totals(counts);
    // the exact probability as it will be read back from the file
    let pairs: HashMap<u64, f32> = pairs
        .iter()
        .map(|g| (g.key, (-(g.cost as f32) / 12.0).exp()))
        .collect();
    let grams = counts
        .iter()
        .filter(|(_, count)| *count >= 3.0)
        .filter_map(|(key, count)| {
            let word = (key & 0xffff) as usize;
            let pair = pairs.get(&(key & 0xffff_ffff));
            let shorter = pair.map_or(BACKOFF * singles[word], |p| *p as f64);
            gram(*key, *count as f64, totals[&(key >> 16)], shorter)
        });
    keep_best(grams.collect(), max)
}

// ---- writing the file. The format matches model.rs

/// A cost -ln(p) as one byte
fn quantize(p: f64) -> u8 {
    (-(p.ln()) * 12.0).round().clamp(0.0, 255.0) as u8
}

/// The parts of the model file, each with its 4-byte length in front
#[derive(Default)]
struct Output(Vec<u8>);

impl Output {
    fn section(&mut self, data: &[u8]) {
        self.0.extend((data.len() as u32).to_le_bytes());
        self.0.extend(data);
    }

    fn number(&mut self, n: usize) {
        self.section(&(n as u32).to_le_bytes());
    }

    fn lines<'a>(&mut self, lines: impl Iterator<Item = &'a str>) {
        self.section(lines.collect::<Vec<_>>().join("\n").as_bytes());
    }

    /// Hash table with linear probing: size 16-bit fingerprints, then size costs
    fn table(&mut self, items: impl ExactSizeIterator<Item = (u64, u8)>) {
        let size = (items.len() as f64 / TABLE_LOAD) as usize + 1;
        let mut fingerprints = vec![0u16; size];
        let mut costs = vec![0u8; size];
        for (key, cost) in items {
            let h = hash(key);
            let mut i = ((h >> 20) % size as u64) as usize;
            while fingerprints[i] != 0 {
                i = (i + 1) % size;
            }
            fingerprints[i] = (h as u16) | 1;
            costs[i] = cost;
        }
        let mut data: Vec<u8> = fingerprints.iter().flat_map(|f| f.to_le_bytes()).collect();
        data.extend(costs);
        self.number(size);
        self.section(&data);
    }
}

/// Cost of each letter trigram, for scoring unknown English words
fn letter_costs(english: &[(String, f64)]) -> Vec<u8> {
    let mut weights = vec![0.02f64; 27 * 27 * 27];
    for (word, p) in english {
        let (mut a, mut b) = (0, 0);
        let codes = word.bytes().map(|c| (c - b'a' + 1) as usize);
        for c in codes.chain([0]) {
            weights[(a * 27 + b) * 27 + c] += p.powf(0.35) * 100.0;
            (a, b) = (b, c);
        }
    }
    let mut costs = vec![];
    for row in weights.chunks(27) {
        let sum: f64 = row.iter().sum();
        costs.extend(
            row.iter()
                .map(|x| (-(x / sum).ln() * 24.0).round().clamp(0.0, 255.0) as u8),
        );
    }
    costs
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let max_pairs: usize = args[3].parse().unwrap();
    let max_triples: usize = args[4].parse().unwrap();
    let talk_weight: f32 = args[5].parse().unwrap();
    let rules = Rules::new();
    let sources = Sources::read(&args[1], &rules);

    let mut totals: HashMap<String, f32> = HashMap::new();
    for counts in in_parallel(&sources.wiki, |text| count_words(text, true)) {
        for (word, count) in counts {
            *totals.entry(word).or_default() += count as f32;
        }
    }
    for (word, count) in count_words(&sources.talk, false) {
        *totals.entry(word).or_default() += count as f32 * talk_weight.max(1.0);
    }
    let vocabulary = Vocabulary::build(&totals, &sources, &rules);
    let ids = vocabulary.ids(totals.keys(), &rules);

    let mut wiki = [vec![], vec![], vec![]];
    for grams in in_parallel(&sources.wiki, |text| collect_grams(text, true, &ids)) {
        for (all, mut some) in wiki.iter_mut().zip(grams) {
            all.append(&mut some);
        }
    }
    let mut talk = collect_grams(&sources.talk, false, &ids);
    let [singles, pairs, triples] = std::array::from_fn(|i| {
        let wiki = sort_and_count(std::mem::take(&mut wiki[i]));
        let talk = sort_and_count(std::mem::take(&mut talk[i]));
        merge(&wiki, &talk, talk_weight)
    });
    eprintln!(
        "counted: {} {} {}",
        singles.len(),
        pairs.len(),
        triples.len()
    );

    let probabilities = vocabulary.probabilities(&singles, &sources);
    let pairs = prune_pairs(&pairs, &probabilities, max_pairs);
    let triples = prune_triples(&triples, &pairs, &probabilities, max_triples);
    eprintln!("kept {} {}", pairs.len(), triples.len());

    let costs = |p: &[f64]| p.iter().map(|p| quantize(*p)).collect::<Vec<u8>>();
    let english = &sources.english;
    let english_probabilities: Vec<f64> = english.iter().map(|x| x.1).collect();
    let mut out = Output::default();
    out.lines(vocabulary.names.iter().map(String::as_str));
    out.number(vocabulary.syllable_count);
    out.section(&costs(&probabilities));
    out.table(pairs.iter().map(|g| {
        let [a, b] = [g.key >> 16, g.key].map(|x| x as u16);
        (pair_key(a, b), g.cost)
    }));
    out.table(triples.iter().map(|g| {
        let [a, b, c] = [g.key >> 32, g.key >> 16, g.key].map(|x| x as u16);
        (triple_key(a, b, c), g.cost)
    }));
    // English: words and frequencies, plus letter trigrams for unknown words
    out.lines(english.iter().map(|x| x.0.as_str()));
    out.section(&costs(&english_probabilities));
    out.section(&letter_costs(english));
    fs::write(&args[2], &out.0).unwrap();
    eprintln!("wrote {} bytes", out.0.len());
}
