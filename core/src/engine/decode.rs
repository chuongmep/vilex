//! Picks the best reading for a group of words: beam search, scoring each reading by the two words
//! before it, the typing habit and the chance that this is English.
use super::{
    keys::split_quotes,
    lexicon::{
        find_hint, listed, Hint, ACRONYMS_BESIDE_SMALL, ACRONYMS_NOT_IN_CAPITALS, CODES,
        HAT_AFTER_TONE_WORDS, LONE_CODES, NAMES_IN_SMALL, OPENING_VNI, OPENING_VOWELS,
    },
    next_english_run,
    params::*,
    Candidate, Context, Engine, Evidence, Lang, Method, Token, STYLES,
};
use crate::model::{NONE, SENTENCE_START, UNKNOWN};
use crate::syl::{compose, parse};

/// Groups this short do not merge equal hypotheses, and keep a beam three times as wide
const SHORT_PHRASE: usize = 4;
/// Number of other readings returned for each word
const MAX_ALTS: usize = 8;
/// The gap when there is no other reading
const NO_RIVAL: f32 = 30.0;
/// Readings dropped from the beam count as at least this far away
const OUT_OF_BEAM: f32 = 25.0;

/// Everything needed about a word before searching. The lists run in parallel with candidates
struct Slot {
    candidates: Vec<Candidate>,
    /// the keys are one of the basic English words: the, my, is
    basic: bool,
    /// the keys give a very common Vietnamese word that is also an English word
    twin: f32,
    /// penalty for syllables much rarer than the English word with the same keys
    rare: Vec<f32>,
    /// common English word that is also in the list of foreign names: after it, still English
    is_name: Vec<bool>,
    /// text left as typed that both languages use
    is_shared: Vec<bool>,
    doubts: Vec<Doubt>,
    /// all marks would be a guess while guessing is off: offered by the switch key, never chosen by itself
    offered: Vec<bool>,
    /// bonus for each pair (previous word, this word), ordered by previous word. Empty: no word in
    /// HINTS
    hints: Vec<f32>,
}

/// Penalty for reading as Vietnamese when the keys are also a common English word
#[derive(Clone, Copy, Default)]
struct Doubt {
    /// when next to an unfamiliar word
    alone: f32,
    /// when a tone was typed over another
    retyped: f32,
}

#[derive(Clone, Copy)]
struct Hypothesis {
    cost: f32,
    /// penalty because the previous word stands alone, returned if the next word often goes with it; negative: not counted yet
    alone: f32,
    context: Context,
    /// goes through a reading in Slot::offered
    offered: bool,
    /// the hypothesis of the previous step, and the reading chosen at this step
    from: usize,
    candidate: usize,
}

/// Search result, all typing habits combined
struct Search {
    best: f32,
    /// the reading chosen for each word
    path: Vec<usize>,
    /// the best cost that passes through each reading
    through: Vec<Vec<f32>>,
}

impl Engine {
    /// Decodes a group. locked: the final text of each word (empty if not final)
    pub fn decode(&self, words: &[&str], locked: &[&str], before: Context) -> Vec<Token> {
        if words.is_empty() {
            return vec![];
        }
        // quotes around a word are punctuation: guess the letters, then put the quotes back
        let quoted: Vec<_> = words.iter().map(|word| split_quotes(word)).collect();
        let words: Vec<&str> = quoted.iter().map(|q| q.1).collect();
        let locked: Vec<&str> = locked.iter().map(|text| split_quotes(text).1).collect();
        let slots = self.slots(&words, &locked, before);
        let mut search = Search {
            best: f32::MAX,
            path: vec![0; slots.len()],
            through: slots
                .iter()
                .map(|s| vec![f32::MAX; s.candidates.len()])
                .collect(),
        };
        for style in 0..STYLES {
            self.search_style(style, &slots, before, &mut search);
        }
        (0..words.len())
            .map(|i| {
                let (open, word, close) = quoted[i];
                let token = self.token(word, &slots[i].candidates, i, &search);
                if open.is_empty() && close.is_empty() {
                    token
                } else {
                    token.in_quotes(open, close)
                }
            })
            .collect()
    }

    // ---- preparing each word

    fn slots(&self, words: &[&str], locked: &[&str], before: Context) -> Vec<Slot> {
        let mut candidates: Vec<Vec<Candidate>> = words
            .iter()
            .enumerate()
            .map(|(i, word)| {
                let lock = locked.get(i).copied().unwrap_or("");
                let first = i == 0 && before.before_last == NONE;
                self.candidates(word, lock, first)
            })
            .collect();
        self.keep_real_numbers(words, before, &mut candidates);
        if before.opens && self.is_opening_vowel(words[0]) {
            for c in candidates[0].iter_mut().filter(|c| c.lang == Lang::En) {
                c.cost = c.cost.max(OPENING_CODE);
            }
        }
        self.keep_acronyms(words, &mut candidates);
        self.lift_twins(words, before, &mut candidates);
        let hints: Vec<Vec<f32>> = (0..words.len())
            .map(|i| self.hint_scores(words, &candidates, i, before))
            .collect();
        let twins: Vec<f32> = (0..words.len())
            .map(|i| self.twin_penalty(words, &candidates, i))
            .collect();
        words
            .iter()
            .zip(candidates)
            .zip(hints.into_iter().zip(twins))
            .enumerate()
            .map(|(i, ((word, candidates), (hints, twin)))| {
                let locked = locked.get(i).is_some_and(|lock| !lock.is_empty());
                let name = self.foreign_name(&word.to_ascii_lowercase());
                let shared = self.is_shared(word);
                let literal = |c: &Candidate| c.lang == Lang::Vi && c.text == **word;
                Slot {
                    basic: self.is_basic(word),
                    twin,
                    rare: self.rare_penalties(word, &candidates),
                    is_name: candidates
                        .iter()
                        .map(|c| literal(c) && name == Some(c.id))
                        .collect(),
                    is_shared: candidates.iter().map(|c| literal(c) && shared).collect(),
                    doubts: self.doubts(word, &candidates),
                    offered: candidates
                        .iter()
                        .map(|c| !locked && self.is_only_offered(word, c))
                        .collect(),
                    hints,
                    candidates,
                }
            })
            .collect()
    }

    /// See Slot::offered. A word the user picked with the switch key before is no guess
    fn is_only_offered(&self, word: &str, c: &Candidate) -> bool {
        !self.guess && c.marks.only_missing() && self.user_choice(word, &c.text).is_none()
    }

    /// first: there is no word before it yet
    fn candidates(&self, word: &str, lock: &str, first: bool) -> Vec<Candidate> {
        let mut found = self.analyze(word);
        if !lock.is_empty() {
            found.retain(|c| c.text == lock);
            if found.is_empty() {
                found.push(self.locked_candidate(lock));
            }
        }
        // when the letters exactly as typed are already a word, do not rush to add a vowel mark: tes gives té, only kinh tes gives
        // tế.
        // Except for people who type tones and skip vowel marks, and except for the bar of đ: dax is still đã
        let complete =
            |c: &Candidate| c.id != UNKNOWN && c.marks.typed_tone > 0 && c.marks.missing_hats == 0;
        if !self.skips_hats() && found.iter().any(complete) {
            let penalty = if first {
                self.params.add_hat_first
            } else {
                self.params.add_hat
            };
            for c in found.iter_mut().filter(|c| c.marks.typed_tone > 0) {
                let only_bar = c.text.to_lowercase().starts_with('đ') && c.marks.typed_hats == 0;
                if c.marks.missing_hats > only_bar as u8 {
                    c.cost += penalty;
                }
            }
        }
        found
    }

    /// GIF next to a word in small letters is the acronym, not GÌ. VIX is too, unless the word next to it is in capitals
    fn keep_acronyms(&self, words: &[&str], candidates: &mut [Vec<Candidate>]) {
        let small = |word: &&str| word.contains(|c: char| c.is_ascii_lowercase());
        for (i, word) in words.iter().enumerate() {
            let capitals = |word: &&str| {
                word.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                    && word.contains(|c: char| c.is_ascii_uppercase())
            };
            let near = |found: &dyn Fn(&&str) -> bool| {
                i.checked_sub(1).is_some_and(|k| found(&words[k]))
                    || words.get(i + 1).is_some_and(found)
            };
            let beside = near(&small);
            let alone = listed(ACRONYMS_NOT_IN_CAPITALS, word) && !near(&capitals);
            if !capitals(word) || !(beside || alone) {
                continue;
            }
            let known = alone || listed(ACRONYMS_BESIDE_SMALL, word);
            if known {
                candidates[i][0].cost = candidates[i][0].cost.min(KNOWN_ACRONYM);
            }
            for c in candidates[i].iter_mut().filter(|c| c.text != **word) {
                if known || self.is_unlikely_in_capitals(word, c) {
                    c.cost += ACRONYM;
                }
            }
        }
    }

    /// these is thế and there is thể next to a Vietnamese word typed with its marks: These thif, nhuw there.
    /// So are names in small letters, also after a Vietnamese word that is already final: hofn maya
    fn lift_twins(&self, words: &[&str], before: Context, candidates: &mut [Vec<Candidate>]) {
        let vietnamese: Vec<bool> = words
            .iter()
            .zip(candidates.iter())
            .map(|(word, found)| {
                !self.is_english(word, COMMON_ENGLISH)
                    && found.iter().any(|c| {
                        c.is_known_syllable()
                            && c.cost < 1.0
                            && c.marks.typed() > 0
                            && c.marks.is_full()
                    })
            })
            .collect();
        for (i, word) in words.iter().enumerate() {
            let beside = i.checked_sub(1).is_some_and(|k| vietnamese[k])
                || vietnamese.get(i + 1).is_some_and(|v| *v);
            let after_vietnamese = i == 0 && before.lang == Lang::Vi;
            // drag queen and queen size stay
            let after_english = i == 0 && before.lang == Lang::En;
            let before_loan = words.get(i + 1).is_some_and(|next| self.is_loan(next));
            let name = word.starts_with(|c: char| c.is_ascii_lowercase())
                && ((beside && !after_english) || after_vietnamese)
                && !before_loan
                && listed(NAMES_IN_SMALL, word);
            if name || (beside && listed(HAT_AFTER_TONE_WORDS, word)) {
                for c in candidates[i].iter_mut() {
                    if c.lang == Lang::Vi && c.text != **word {
                        c.cost -= HAT_AFTER_TONE;
                    }
                }
            }
        }
    }

    /// When someone types marks as letters and writes a4, co2, top1, the digit is a real digit, not a tone.
    /// Mix only. hoc5 is still học, because some people type vowel marks as letters and tones as digits.
    /// Before any marked word shows the style, only the codes in LONE_CODES are real digits
    fn keep_real_numbers(
        &self,
        words: &[&str],
        before: Context,
        candidates: &mut [Vec<Candidate>],
    ) {
        if self.method != Method::Mix {
            return;
        }
        let h = &self.habits;
        // positive: usually types marks as letters, negative: usually as digits
        let habit = h[2].min(h[3]) - h[0].min(h[1]);
        let mut by_letters = habit > SURE_CHANNEL;
        let mut by_digits = habit < -SURE_CHANNEL;
        let mut previous = vec![before.last];
        for (i, word) in words.iter().enumerate() {
            let numbered = self.is_numbered(word);
            let lone = !by_digits && listed(LONE_CODES, word);
            if numbered && (by_letters || lone) {
                for c in candidates[i].iter_mut().filter(|c| c.marks.digits > 0) {
                    // con co2 is still con cò while the style is unknown
                    let usual_pair = previous
                        .iter()
                        .any(|p| *p != SENTENCE_START && self.model.linked(*p, c.id));
                    if by_letters || !usual_pair {
                        c.cost += REAL_NUMBER;
                    }
                }
            }
            by_letters |= habit > -SURE_CHANNEL && self.marked_by_letters(word, &candidates[i]);
            by_digits |= !numbered && self.marked_by_digits(word, &candidates[i]);
            previous = candidates[i].iter().map(|c| c.id).collect();
        }
    }

    /// SARS is not SÁ and REE is not RÊ: a syllable people rarely write even in small letters, or one with a letter filled
    /// in (PIMS, PHÍM). With two marks typed it is still a word: UWF is Ừ. ĐT and other initials are not syllables
    fn is_unlikely_in_capitals(&self, word: &str, c: &Candidate) -> bool {
        let text = c.text.to_lowercase();
        let syllable = c.lang == Lang::Vi && c.marks.letters > 0 && self.is_spelled_right(&text);
        let rare = self.model.uni(c.id) >= RARE_IN_CAPITALS || c.id == UNKNOWN;
        let filled_in = text.starts_with("ph") && !word.starts_with("PH");
        let one_mark = c.marks.typed() == 1 || c.cost >= self.params.distant_mark;
        syllable && one_mark && (rare || filled_in)
    }

    /// Follows the spelling rules of a syllable, also when the model does not have it
    fn is_spelled_right(&self, text: &str) -> bool {
        parse(text).is_some_and(|(base, tone)| self.rules.level(&base, tone) > 0)
    }

    /// Ừ, À, Ê typed with VNI as the first word of a sentence, not a code
    fn is_opening_vowel(&self, word: &str) -> bool {
        let h = &self.habits;
        let by_digits =
            self.method == Method::Vni || h[2].min(h[3]) - h[0].min(h[1]) < -SURE_CHANNEL;
        self.method != Method::Telex
            && (listed(OPENING_VNI, word) || (by_digits && listed(OPENING_VOWELS, word)))
    }

    /// One letter, a loanword or a formula, then a digit: a4, top1, co2.
    /// One letter with both a vowel mark digit and a tone digit is still VNI: o73 is ở.
    /// Words the user changed follow the user's choice
    fn is_numbered(&self, word: &str) -> bool {
        let low = word.to_ascii_lowercase();
        let letters = low.trim_end_matches(|c: char| c.is_ascii_digit());
        let digits = &low[letters.len()..];
        let hat_and_tone = digits.len() == 2 && digits.starts_with(['6', '7', '8']);
        !digits.is_empty()
            && ((letters.len() == 1 && !hat_and_tone)
                || self.is_loan(letters)
                || listed(CODES, &low))
            && !self.fixed.iter().any(|f| f.0 == low)
    }

    /// The keys give a whole Vietnamese word with marks typed as letters. English words such as box, mix say nothing yet
    fn marked_by_letters(&self, word: &str, candidates: &[Candidate]) -> bool {
        let marked = |c: &Candidate| {
            c.is_known_syllable()
                && c.cost < 1.0
                && c.marks.letters > 0
                && c.marks.digits == 0
                && c.marks.is_full()
        };
        !self.is_loan(word)
            && !self.is_english(word, COMMON_ENGLISH)
            && candidates.iter().any(marked)
    }

    /// The keys give a whole Vietnamese word with marks typed as digits
    fn marked_by_digits(&self, word: &str, candidates: &[Candidate]) -> bool {
        let marked = |c: &Candidate| {
            c.is_known_syllable() && c.cost < 1.0 && c.marks.digits > 0 && c.marks.is_full()
        };
        !self.is_loan(word) && candidates.iter().any(marked)
    }

    /// Locked text that is not among the readings
    fn locked_candidate(&self, text: &str) -> Candidate {
        let id = self.model.word_id(text);
        Candidate {
            lang: if id == UNKNOWN { Lang::En } else { Lang::Vi },
            id,
            text: text.to_string(),
            cost: 0.0,
            marks: Evidence::default(),
        }
    }

    /// The keys are a common English word, while the syllable they give is much rarer or needs marks that
    /// do not fit well:
    /// maps, guns, cars. Only counted when the previous word is not Vietnamese,
    /// because inside a Vietnamese sentence the syllable is still more likely
    fn rare_penalties(&self, word: &str, candidates: &[Candidate]) -> Vec<f32> {
        let low = word.to_ascii_lowercase();
        let english = self.model.en.get(low.as_str()).copied();
        let english = english.filter(|c| *c < COMMON_ENGLISH);
        candidates
            .iter()
            .map(|c| {
                let rarer = english.is_some_and(|e| {
                    c.lang == Lang::Vi
                        && c.text != word
                        && (c.cost > 0.0 || self.model.uni(c.id) > e + 1.0)
                });
                if rarer {
                    RARER_THAN_ENGLISH
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// The keys give a very common Vietnamese word that is also English: car is cả, been is bên.
    /// Except inside an English sentence, and except when the next word is a very common English one: cow
    /// and, car or
    fn twin_penalty(&self, words: &[&str], candidates: &[Vec<Candidate>], i: usize) -> f32 {
        let english_next = words.get(i + 1).is_some_and(|next| {
            let vietnamese_too = candidates[i + 1]
                .iter()
                .any(|c| c.is_known_syllable() && c.text == **next);
            self.is_basic(next) && !vietnamese_too
        });
        let word = words[i];
        let common_syllable = |c: &Candidate| {
            c.is_known_syllable()
                && c.cost < 1.0
                && c.text != word
                && c.marks.typed() > 0
                && c.marks.is_full()
                && self.model.uni(c.id) < 7.5
        };
        if !english_next && !self.is_loan(word) && candidates[i].iter().any(common_syllable) {
            TWIN_WORD
        } else {
            0.0
        }
    }

    fn doubts(&self, word: &str, candidates: &[Candidate]) -> Vec<Doubt> {
        let bound = find_hint(word).is_some_and(|h| h.bound);
        let low = word.to_ascii_lowercase();
        let english = self.model.en.get(low.as_str()).copied().unwrap_or(f32::MAX);
        candidates
            .iter()
            .map(|c| {
                if !c.is_known_syllable() || c.text == word || c.marks.letters == 0 {
                    return Doubt::default();
                }
                let rarity = self.model.uni(c.id);
                let english_word =
                    english < COMMON_ENGLISH || (english < KNOWN_ENGLISH && english < rarity);
                if !bound && !english_word {
                    return Doubt::default();
                }
                let letters = self.model.words[c.id as usize].base.len();
                let retyped = word.len() > letters + c.marks.letters as usize;
                Doubt {
                    alone: if bound || rarity > SCARCE_SYLLABLE {
                        ALONE
                    } else {
                        0.0
                    },
                    retyped: if retyped { RETYPED_TONE } else { 0.0 },
                }
            })
            .collect()
    }

    /// Bonus for each pair (previous word, this word), only when one of them is in HINTS
    fn hint_scores(
        &self,
        words: &[&str],
        candidates: &[Vec<Candidate>],
        i: usize,
        before: Context,
    ) -> Vec<f32> {
        let this = find_hint(words[i]);
        let previous = i.checked_sub(1).and_then(|k| find_hint(words[k]));
        if this.is_none() && previous.is_none() {
            return vec![];
        }
        let outside = self
            .model
            .words
            .get(before.last as usize)
            .map_or_else(String::new, |w| {
                compose(&w.base.iter().collect::<String>(), w.tone, false)
            });
        let neighbours: Vec<&str> = match i {
            0 if !before.clue.is_empty() => vec![before.clue],
            0 => vec![&outside],
            _ => candidates[i - 1].iter().map(|c| c.text.as_str()).collect(),
        };
        let alone = i == 0 && matches!(before.last, NONE | SENTENCE_START);
        // a word whose table entry lists no words before it (this), standing after an English word
        // that is more common than the Vietnamese syllable spelled the same (check this, I love
        // this), stays English. A word that lists some (max) already follows the table: queen max
        // số is still quên mã số
        let english = |left: &str| {
            let low = left.to_ascii_lowercase();
            let id = self.model.word_id(&low);
            left.is_ascii()
                && self.model.en.get(low.as_str()).is_some_and(|e| {
                    *e < COMMON_ENGLISH && (id == UNKNOWN || *e < self.model.uni(id))
                })
        };
        let mut scores = Vec::with_capacity(neighbours.len() * candidates[i].len());
        for left in neighbours {
            for c in &candidates[i] {
                let kept =
                    this.is_some_and(|h| h.before.is_empty() && c.text.eq_ignore_ascii_case(h.raw));
                let here = this.map_or(0.0, |h| h.score_after(left, &c.text, alone))
                    + if kept && !alone && english(left) {
                        HINT + 2.0
                    } else {
                        0.0
                    };
                let there = previous.map_or(0.0, |h| h.score_before(left, &c.text));
                scores.push(here + there);
            }
        }
        scores
    }

    // ---- beam search

    /// Cost of the marks that were typed and that are missing, if this person has typing habit style
    pub(super) fn style_cost(&self, style: usize, marks: &Evidence) -> f32 {
        let p = &self.params;
        let times = |n: u8, probability: f32| n as f32 * -probability.ln();
        let (skip_hat, skip_tone) = match style {
            0 | 2 => (0.0003, 0.0001),
            1 | 3 => (p.skip_hat, p.skip_tone),
            _ => (1.0 - p.bare_with_mark, 1.0 - p.bare_with_mark),
        };
        let other_channel = match style {
            0 | 1 => marks.digits,
            2 | 3 => marks.letters,
            _ => 0,
        };
        let half = style == 4 && marks.typed_hats > 0 && marks.missing_tone > 0;
        (if half { p.hat_without_tone } else { 0.0 })
            + times(marks.missing_hats, skip_hat)
            + times(marks.typed_hats, 1.0 - skip_hat)
            + times(marks.missing_tone, skip_tone)
            + times(marks.typed_tone, 1.0 - skip_tone)
            + other_channel as f32 * p.other_channel
    }

    fn search_style(&self, style: usize, slots: &[Slot], before: Context, search: &mut Search) {
        let mut beams: Vec<Vec<Hypothesis>> = Vec::with_capacity(slots.len() + 1);
        beams.push(vec![Hypothesis {
            cost: self.habits[style] + self.params.style_prior[style],
            alone: 0.0,
            context: before,
            offered: false,
            from: 0,
            candidate: 0,
        }]);
        let short = slots.len() <= SHORT_PHRASE;
        for slot in slots {
            let next = self.extend(style, slot, &beams[beams.len() - 1], short);
            beams.push(next);
        }
        search.collect(&beams);
    }

    /// Adds one word to every hypothesis, then keeps the best ones
    fn extend(
        &self,
        style: usize,
        slot: &Slot,
        beam: &[Hypothesis],
        short: bool,
    ) -> Vec<Hypothesis> {
        let count = slot.candidates.len();
        let typing: Vec<f32> = slot
            .candidates
            .iter()
            .map(|c| c.cost + self.style_cost(style, &c.marks))
            .collect();
        let mut next: Vec<Hypothesis> = Vec::with_capacity(beam.len() * count);
        for (from, h) in beam.iter().enumerate() {
            for (k, c) in slot.candidates.iter().enumerate() {
                let hint = slot.hints.get(h.candidate * count + k);
                let hint = hint.copied().unwrap_or(0.0);
                let (language, context) = self.language_cost(slot, k, &h.context);
                let (doubt, alone) = self.doubt_cost(slot.doubts[k], c, h, hint > 0.0);
                let fluent = h.context.lang == Lang::Vi && c.cost < self.params.distant_mark;
                let rare = if fluent { 0.0 } else { slot.rare[k] };
                let new = Hypothesis {
                    cost: h.cost + doubt + typing[k] + language + rare - hint,
                    alone,
                    context,
                    offered: h.offered || slot.offered[k],
                    from,
                    candidate: k,
                };
                let twin = if short {
                    None
                } else {
                    next.iter_mut().find(|y| y.same_state(&new))
                };
                match twin {
                    Some(old) if new.cost < old.cost => {
                        // english_run follows the hypothesis met first
                        let english_run = old.context.english_run;
                        *old = new;
                        old.context.english_run = english_run;
                    }
                    Some(_) => {}
                    None => next.push(new),
                }
            }
        }
        next.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        next.truncate(if short {
            self.params.beam * 3
        } else {
            self.params.beam
        });
        next
    }

    /// Language cost of adding reading k, and the context after it
    fn language_cost(&self, slot: &Slot, k: usize, before: &Context) -> (f32, Context) {
        let p = &self.params;
        let c = &slot.candidates[k];
        let long_english = before.english_run >= 2;
        let (cost, last, lang) = match c.lang {
            Lang::Neutral => (0.0, NONE, before.lang),
            Lang::Vi => {
                let switch = match before.lang {
                    Lang::Vi => p.stay_language,
                    Lang::En => {
                        let run = before.english_run.saturating_sub(1).min(LONG_ENGLISH_MAX);
                        p.switch_to_vietnamese + LONG_ENGLISH * run as f32
                    }
                    Lang::Neutral => 0.35,
                };
                let twin = if slot.is_name[k] && !long_english {
                    slot.twin
                } else {
                    0.0
                };
                let still_english = before.lang == Lang::En && slot.is_shared[k];
                let lang = if slot.is_name[k] || still_english {
                    Lang::En
                } else {
                    Lang::Vi
                };
                (self.sequence_cost(c, before) + switch + twin, c.id, lang)
            }
            Lang::En => {
                let cost = match before.lang {
                    Lang::En => p.stay_language + if long_english { 0.0 } else { slot.twin },
                    Lang::Vi => p.switch_to_english + slot.twin,
                    Lang::Neutral => p.start_english + slot.twin,
                };
                (cost, c.id, Lang::En)
            }
        };
        let context = Context {
            before_last: if c.lang == Lang::Neutral {
                NONE
            } else {
                before.last
            },
            last,
            lang,
            english_run: next_english_run(before.english_run, lang, c.lang, slot.basic),
            // only needed for the word before the group, see Engine::push
            clue: "",
            opens: false,
        };
        (cost, context)
    }

    /// Whether this Vietnamese word often follows the two words before it
    fn sequence_cost(&self, c: &Candidate, before: &Context) -> f32 {
        let p = &self.params;
        let backoff = (p.backoff_bigram, p.backoff_trigram);
        let has_last = !matches!(before.last, UNKNOWN | SENTENCE_START | NONE);
        let odd_pair = c.id == UNKNOWN && has_last && self.model.uni(before.last) > ODD_SYLLABLE;
        let cost = p.lm_weight
            * if odd_pair {
                self.model.uni(UNKNOWN) + p.backoff_bigram
            } else {
                self.model
                    .lm(before.before_last, before.last, c.id, backoff)
            };
        if c.marks.mark_keys() > 0 && c.marks.is_full() {
            cost.min(p.lm_cap)
        } else {
            cost
        }
    }

    /// This word gets a penalty next to an unfamiliar word, returned if the next word often goes with it. At the start, wait for
    /// the next word before counting.
    /// Returns (added cost, penalty carried over to the next word)
    fn doubt_cost(&self, doubt: Doubt, c: &Candidate, h: &Hypothesis, hinted: bool) -> (f32, f32) {
        let (mut cost, mut carried) = (doubt.retyped, 0.0);
        if c.lang == Lang::Neutral || (h.alone == 0.0 && doubt.alone == 0.0) {
            return (cost, carried);
        }
        let last = h.context.last;
        let linked = hinted || (c.id != UNKNOWN && self.model.linked(last, c.id));
        if linked == (h.alone > 0.0) {
            cost -= h.alone;
        }
        if doubt.alone > 0.0 {
            if matches!(last, SENTENCE_START | NONE) {
                carried = -doubt.alone;
            } else if !linked {
                carried = doubt.alone;
                cost += doubt.alone;
            }
        }
        (cost, carried)
    }

    // ---- results

    fn token(&self, raw: &str, candidates: &[Candidate], i: usize, search: &Search) -> Token {
        let mut alts: Vec<(String, Lang, f32)> = vec![];
        for (c, through) in candidates.iter().zip(&search.through[i]) {
            let distance = if *through < f32::MAX {
                through - search.best
            } else {
                let rarity = if c.lang == Lang::Vi {
                    self.model.uni(c.id)
                } else {
                    0.0
                };
                OUT_OF_BEAM + c.cost + self.style_cost(0, &c.marks) + rarity
            };
            match alts.iter_mut().find(|a| a.0 == c.text) {
                Some(a) if distance < a.2 => (a.1, a.2) = (c.lang, distance),
                Some(_) => {}
                None => alts.push((c.text.clone(), c.lang, distance)),
            }
        }
        alts.sort_by(|x, y| x.2.total_cmp(&y.2));
        let chosen = &candidates[search.path[i]];
        let rival = alts.iter().find(|a| a.0 != chosen.text);
        let margin = rival.map_or(NO_RIVAL, |a| a.2);
        alts.truncate(MAX_ALTS);
        Token {
            raw: raw.to_string(),
            text: chosen.text.clone(),
            lang: chosen.lang,
            margin,
            alts,
            marks: chosen.marks,
        }
    }
}

impl Hypothesis {
    fn same_state(&self, other: &Hypothesis) -> bool {
        let (a, b) = (&self.context, &other.context);
        a.before_last == b.before_last
            && a.last == b.last
            && a.lang == b.lang
            && self.candidate == other.candidate
            && self.offered == other.offered
    }
}

impl Search {
    /// Walks back from each final hypothesis to see which readings it went through
    fn collect(&mut self, beams: &[Vec<Hypothesis>]) {
        let count = beams.len() - 1;
        for (end, h) in beams[count].iter().enumerate() {
            let better = h.cost < self.best && !h.offered;
            if better {
                self.best = h.cost;
            }
            let mut at = end;
            for i in (0..count).rev() {
                let step = &beams[i + 1][at];
                let through = &mut self.through[i][step.candidate];
                *through = through.min(h.cost);
                if better {
                    self.path[i] = step.candidate;
                }
                at = step.from;
            }
        }
    }
}

fn is_number(text: &str) -> bool {
    text.bytes().all(|c| c.is_ascii_digit())
}

impl Hint {
    /// How much a neighbour in the table counts
    fn weight(&self) -> f32 {
        if self.raw.contains("oo") {
            HINT_DOUBLE_O
        } else {
            HINT
        }
    }

    /// A word in the table comes after left and is read as text. alone: the previous word is unknown
    fn score_after(&self, left: &str, text: &str, alone: bool) -> f32 {
        if !text.eq_ignore_ascii_case(self.raw) {
            return if listed(self.vi_before, left) {
                self.weight()
            } else {
                0.0
            };
        }
        if alone {
            return if self.bound { 0.0 } else { HINT_ALONE };
        }
        if listed(self.before, left) {
            self.weight() + 2.0
        } else {
            0.0
        }
    }

    /// A word in the table is read as left and comes before text
    fn score_before(&self, left: &str, text: &str) -> f32 {
        let number = is_number(text);
        if left.eq_ignore_ascii_case(self.raw) {
            if listed(self.after, text) {
                self.weight()
            } else if number && text.len() < 4 && !self.raw.contains("oo") {
                HINT / 2.0
            } else {
                0.0
            }
        } else if listed(self.vi_after, text) || (number && text.len() > 3) {
            self.weight()
        } else {
            0.0
        }
    }
}
