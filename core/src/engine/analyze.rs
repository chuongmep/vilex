//! Lists every reading of a word: Vietnamese, English, loanword, code. Does not look at neighbours yet.
use super::{
    keys::{is_tone_letter, to_keys},
    lexicon::{
        find_hint, listed, CAPITAL_VNI, CODES, CODE_NAMES, DIGIT_TERMS, ENGLISH_ACRONYMS,
        FOREIGN_NAMES, NAMES_BESIDE_CODE, TOOL_NAMES,
    },
    params::*,
    readings::{readings, Reading, TypedMarks},
    Candidate, Engine, Evidence, Lang, Method,
};
use crate::model::{NONE, UNKNOWN};
use crate::syl::{compose, is_vowel};

/// A word as keys, with everything that can be seen at a glance
pub(super) struct Keys<'a> {
    /// exactly as the user entered it
    shown: &'a str,
    pub raw: String,
    pub low: String,
    pub chars: Vec<char>,
    pub has_digit: bool,
    /// letters only
    pub all_caps: bool,
    /// has a capital inside the word: MacBook, iPhone
    inner_caps: bool,
    first_cap: bool,
}

impl<'a> Keys<'a> {
    pub fn new(shown: &'a str, vni: bool) -> Keys<'a> {
        let raw = if shown.is_ascii() {
            shown.to_string()
        } else {
            to_keys(shown, vni)
        };
        let low = raw.to_ascii_lowercase();
        let chars: Vec<char> = low.chars().collect();
        let caps: Vec<bool> = raw
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .map(|c| c.is_ascii_uppercase())
            .collect();
        Keys {
            shown,
            has_digit: chars.iter().any(|c| c.is_ascii_digit()),
            all_caps: caps.iter().all(|x| *x),
            inner_caps: caps.iter().skip(1).any(|x| *x) && !held_shift(&chars, &caps),
            first_cap: caps.first() == Some(&true),
            raw,
            low,
            chars,
        }
    }

    fn letter_count(&self) -> usize {
        self.chars
            .iter()
            .filter(|c| c.is_ascii_alphabetic())
            .count()
    }

    /// The text left as typed
    fn literal(&self, lang: Lang, id: u16, cost: f32) -> Candidate {
        Candidate {
            lang,
            id,
            text: self.shown.to_string(),
            cost,
            marks: Evidence::default(),
        }
    }
}

/// DDi, AAm, OWr: Shift was held through the mark key of the first letter
fn held_shift(chars: &[char], caps: &[bool]) -> bool {
    if caps.len() < 2 || chars.len() != caps.len() {
        return false;
    }
    let only_first_two = caps[0] && caps[1] && !caps[2..].iter().any(|x| *x);
    let doubled = chars[0] == chars[1] && matches!(chars[0], 'd' | 'a' | 'e' | 'o');
    let hooked = chars[1] == 'w' && matches!(chars[0], 'a' | 'o' | 'u');
    only_first_two && (doubled || hooked)
}

/// ip15, ip11 are iPhone generations. Nobody types ịp by correcting a tone like that
fn is_iphone(low: &str) -> bool {
    low.strip_prefix("ip")
        .is_some_and(|n| n.len() == 2 && n.bytes().all(|c| c.is_ascii_digit()))
}

/// e2e, a2a, e3e: a tone digit between two equal vowels is a code. Digits and letters are rarely mixed that
/// way. 6 to 9 are not here, because u7u is ưu
fn is_vowel_code(chars: &[char]) -> bool {
    matches!(chars, [a, digit, b] if a == b && is_vowel(*a) && matches!(digit, '0'..='5'))
}

/// A320, U20, U23: one capital and a number that has only tone digits. As VNI keys that would be a tone typed two or three
/// times over. O73 is Ở, because 7 is a vowel mark
fn is_capital_with_number(raw: &str) -> bool {
    let mut chars = raw.chars();
    let capital = chars.next().is_some_and(|c| c.is_ascii_uppercase());
    let digits = chars.as_str();
    capital && digits.len() > 1 && digits.chars().all(|c| matches!(c, '0'..='5'))
}

/// Capitalizes the output the way the user typed it
pub(super) fn match_case(raw: &str, text: String) -> String {
    let letters: Vec<char> = raw.chars().filter(|c| c.is_alphabetic()).collect();
    let all_caps = letters.len() > 1 && letters.iter().all(|c| c.is_uppercase());
    if all_caps && text.chars().count() > 1 {
        return text.to_uppercase();
    }
    if letters.first().is_some_and(|c| c.is_uppercase()) {
        return capitalize(&text);
    }
    text
}

pub(crate) fn capitalize(text: &str) -> String {
    let mut rest = text.chars();
    let first = rest.next().into_iter().flat_map(char::to_uppercase);
    first.collect::<String>() + rest.as_str()
}

/// Puts the typed marks on the letters when the model does not have this syllable.
/// None: some mark has nowhere to go
fn place_marks(r: &Reading) -> Option<String> {
    let mut b = r.letters.clone();
    let marks = &r.marks;
    let vowel = (0..b.len()).find(|&i| is_vowel(b[i]) && !(i == 1 && b[0] == 'q'))?;
    // looongf: three o's are the vowel oo of xoong, not ô
    let long_o = marks.doubled[2] > 0 && b.windows(2).any(|w| w == ['o', 'o']);
    let find = |b: &[char], want: &[char]| (vowel..b.len()).find(|&i| want.contains(&b[i]));

    if marks.bar > 0 {
        b[0] = 'đ';
    }
    for (count, plain, hat) in [
        (marks.doubled[0], 'a', 'â'),
        (marks.doubled[1], 'e', 'ê'),
        (marks.doubled[2], 'o', 'ô'),
    ] {
        if count > 0 && !(plain == 'o' && long_o) {
            let i = find(&b, &[plain])?;
            b[i] = hat;
        }
    }
    if marks.w > 0 || marks.horn > 0 {
        place_horn(&mut b, vowel)?;
    }
    if marks.hat > 0 {
        let i = find(&b, &['a', 'e', 'o'])?;
        b[i] = match b[i] {
            'a' => 'â',
            'e' => 'ê',
            _ => 'ô',
        };
    }
    if marks.breve > 0 {
        let i = b.iter().position(|c| *c == 'a')?;
        b[i] = 'ă';
    }
    Some(b.into_iter().collect())
}

/// Places a horn or breve: uo becomes ươ (uơ at the end of a word), oa becomes oă, otherwise the
/// first o or u, then a
fn place_horn(b: &mut [char], vowel: usize) -> Option<()> {
    let round: Vec<usize> = (vowel..b.len())
        .filter(|&i| matches!(b[i], 'o' | 'u'))
        .collect();
    match round[..] {
        [u, o, ..] if b[u] == 'u' && b[o] == 'o' => {
            if o + 1 < b.len() {
                b[u] = 'ư';
            }
            b[o] = 'ơ';
        }
        [o, ..] if b[o] == 'o' && b.get(o + 1) == Some(&'a') => b[o + 1] = 'ă',
        [i, ..] => b[i] = if b[i] == 'o' { 'ơ' } else { 'ư' },
        [] => {
            let a = b.iter().position(|c| *c == 'a')?;
            b[a] = 'ă';
        }
    }
    Some(())
}

impl Engine {
    pub fn analyze(&self, shown: &str) -> Vec<Candidate> {
        let keys = Keys::new(shown, self.method == Method::Vni);
        if !keys.chars.iter().any(|c| c.is_ascii_alphabetic()) {
            return vec![keys.literal(Lang::Neutral, NONE, 0.0)];
        }
        if !keys.chars.iter().all(|c| c.is_ascii_alphanumeric()) {
            let cost = if keys.low.contains('\'') { 6.0 } else { 0.0 };
            return vec![keys.literal(Lang::En, UNKNOWN, cost)];
        }

        let mut found = self.literals(&keys);
        self.add_cancelled_marks(&keys, &mut found);
        // names with capitals inside, such as MacBook, iPhone, ChatGPT, fit into sentences of both
        // languages:
        // they do not change the language of the sentence, so bang2 MacBook is still bàng MacBook
        if keys.inner_caps && !keys.all_caps {
            for c in found.iter_mut().filter(|c| c.lang == Lang::En) {
                c.lang = Lang::Neutral;
            }
            self.add_name_with_initials(&keys, &mut found);
            return found;
        }

        if is_iphone(&keys.low) || listed(DIGIT_TERMS, &keys.low) || is_vowel_code(&keys.chars) {
            return found;
        }
        // Mix weighs these against the way the typist types marks, the VNI method has nothing to weigh
        if self.method == Method::Vni && is_capital_with_number(&keys.raw) {
            return found;
        }

        let mut readings = readings(&self.params, self.method, &keys.chars);
        // anwar, swoon: changing a vowel mark is rarer than writing English
        if self.model.en.contains_key(keys.low.as_str()) {
            readings.retain(|r| !r.marks.swapped);
        }
        self.add_known_syllables(&keys, &readings, &mut found);
        self.add_rare_syllables(&keys, &readings, &mut found);
        self.add_extended(&keys, &mut found);
        self.weigh_vni_against_codes(&keys, &mut found);
        self.weigh_against_foreign_words(&keys, &mut found);
        self.weigh_against_names(&keys, &mut found);
        // IMS in capitals, not ÍM
        if keys.all_caps && listed(ENGLISH_ACRONYMS, &keys.low) {
            for c in found.iter_mut().filter(|c| c.text != keys.raw) {
                c.cost += ACRONYM;
            }
        }
        // params, not phấm. PARAM and Param are the same name. jira, not jỉa
        let code = listed(CODE_NAMES, &keys.low) && !(keys.all_caps && keys.chars.len() <= 3);
        if code || listed(TOOL_NAMES, &keys.low) {
            found[0].cost = found[0].cost.min(KNOWN_NAME);
            for c in found.iter_mut().filter(|c| c.text != keys.raw) {
                c.cost += CODE_NAME;
            }
        }
        // IT aj, thanks aj: ends a polite sentence, and no English word is written like that
        let polite = keys.raw == "aj" || (keys.raw == "a5" && self.types_digits() == Some(true));
        if polite && found.len() > 1 {
            found[0].cost = found[0].cost.max(POLITE_WORD);
        }
        self.apply_user_choices(&keys, &mut found);
        found
    }

    /// Leaves the keys alone. The first item is always the reading as English, a name or code
    fn literals(&self, keys: &Keys) -> Vec<Candidate> {
        let foreign = self.model.foreign.get(keys.low.as_str()).copied();
        let english = keys.literal(
            Lang::En,
            foreign.unwrap_or(UNKNOWN),
            self.literal_cost(keys),
        );
        let mut found = vec![english];
        if let Some(id) = foreign {
            found.push(keys.literal(Lang::Vi, id, 0.3));
        }
        let bound = find_hint(&keys.low).is_some_and(|h| h.bound);
        if self.is_loan(&keys.low) || bound {
            found.push(keys.literal(Lang::Vi, UNKNOWN, self.params.loan_word));
        } else if listed(NAMES_BESIDE_CODE, &keys.low) {
            // file conf: only when the word before asks for it
            found.push(keys.literal(Lang::Vi, UNKNOWN, NAME_ASKED_FOR));
        }
        found
    }

    fn literal_cost(&self, keys: &Keys) -> f32 {
        let len = keys.chars.len();
        if keys.has_digit {
            let code = keys.chars[0].is_ascii_digit() || keys.inner_caps || keys.all_caps;
            return if code { 2.0 } else { 13.0 };
        }
        if len == 1 {
            let word = matches!(keys.chars[0], 'a' | 'i');
            return if word {
                self.model.en_cost(&keys.low).0
            } else {
                7.0
            };
        }
        let (cost, known) = self.model.en_cost(&keys.low);
        if known {
            return cost + self.params.en_bias;
        }
        let cost = cost + self.params.unknown_english;
        if keys.all_caps && len <= 3 {
            cost.min(10.0)
        } else if keys.inner_caps && !keys.all_caps {
            cost.min(9.0)
        } else if keys.first_cap {
            (cost - 2.0).max(8.0)
        } else {
            cost
        }
    }

    /// Doubling a mark key cancels the mark: hass gives has
    fn add_cancelled_marks(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        // off is a word people write, not of with a cancelled f
        let common = self.is_english(&keys.low, COMMON_ENGLISH);
        if keys.has_digit || common || self.method == Method::Vni {
            return;
        }
        let k = &keys.chars;
        for i in 2..k.len() {
            let tone_key = is_tone_letter(k[i]) || k[i] == 'w';
            // aaa, eee, ooo, ddd
            let tripled = matches!(k[i], 'a' | 'e' | 'o' | 'd');
            let repeated = k[i] == k[i - 1] && (tone_key || (tripled && k[i - 2] == k[i]));
            let vowel_before = |end: usize| k[..end].iter().any(|c| is_vowel(*c));
            if !repeated || !(k[i] == 'd' || vowel_before(i)) || !(tripled || vowel_before(i - 1)) {
                continue;
            }
            let mut text: Vec<char> = keys.raw.chars().collect();
            text.remove(i);
            let text: String = text.into_iter().collect();
            let (cost, known) = self.model.en_cost(&text.to_ascii_lowercase());
            // sysstat and passthrough really have two letters, systat is no word. AAAA is a date pattern
            let inside = i + 1 < k.len() || k.iter().all(|c| *c == k[0]);
            if inside && !known && k[i] != 'w' {
                continue;
            }
            let unknown = if known {
                0.0
            } else {
                self.params.unknown_english
            };
            // almost no word has ww, so the second w is there to cancel the first. aww is a word
            let word = self.model.en.contains_key(keys.low.as_str()) || keys.low.contains("www");
            let cancel = if k[i] == 'w' && !word {
                -DOUBLED_W
            } else {
                self.params.cancelled_mark
            };
            found.push(Candidate {
                lang: Lang::En,
                id: UNKNOWN,
                text,
                cost: cost + unknown + cancel,
                marks: Evidence::default(),
            });
        }
    }

    /// Syllables in the model
    pub(super) fn add_known_syllables(
        &self,
        keys: &Keys,
        readings: &[Reading],
        found: &mut Vec<Candidate>,
    ) {
        // (syllable, cost of the cheapest way to type it, position in found)
        let mut seen: Vec<(u16, f32, usize)> = vec![];
        for r in readings {
            let marks = &r.marks;
            let plain: String = r.letters.iter().collect();
            let direct = self
                .model
                .by_plain
                .get(&plain)
                .map_or(&[][..], |v| v.as_slice());
            // a lone p with marks typed, where no syllable starting with p fits (pố and pía are real, so they
            // stay): also read it as ph with a missing h. Without marks pan, pin, pass are still English,
            // and common English words such as poor (pổ) are not read as phổ either
            let real_p = direct.iter().any(|&id| {
                let s = &self.model.words[id as usize];
                marks.tone.is_none_or(|t| t == s.tone) && marks.fit(&s.base).is_some()
            });
            let ph = (plain.starts_with('p')
                && !plain.starts_with("ph")
                && marks.letters + marks.digits > 0
                && !real_p
                && !self.is_english(&keys.low, COMMON_ENGLISH))
            .then(|| format!("ph{}", &plain[1..]));
            let ph_ids = ph
                .as_ref()
                .and_then(|p| self.model.by_plain.get(p))
                .map_or(&[][..], |v| v.as_slice());
            let ids = direct.iter().map(|&id| (id, 0.0));
            let foreign = self.is_foreign_name(keys, marks, ODD_ORDER);
            for (id, extra) in ids.chain(ph_ids.iter().map(|&id| (id, MISSING_H))) {
                if foreign && self.model.uni(id) > SCARCE_SYLLABLE {
                    continue;
                }
                let reading_cost = marks.cost + extra;
                let syllable = &self.model.words[id as usize];
                if marks.tone.is_some_and(|t| t != syllable.tone) {
                    continue;
                }
                let Some((typed_hats, missing_hats)) = marks.fit(&syllable.base) else {
                    continue;
                };
                let typed_tone = (marks.tone.unwrap_or(0) > 0) as u8;
                let evidence = Evidence {
                    typed_hats,
                    missing_hats,
                    typed_tone,
                    missing_tone: (syllable.tone > 0) as u8 - typed_tone,
                    letters: marks.letters,
                    digits: marks.digits,
                };
                if let Some((_, best, at)) = seen.iter_mut().find(|s| s.0 == id) {
                    if reading_cost < *best {
                        *best = reading_cost;
                        found[*at].cost = reading_cost;
                        found[*at].marks = evidence;
                    }
                    continue;
                }
                let base: String = syllable.base.iter().collect();
                let dropped = (base.clone(), marks.dropped_tone);
                if marks.dropped_tone > 0 && !self.model.ids.contains_key(&dropped) {
                    continue;
                }
                let cost = self.spelling_cost(marks, id, &base) + extra;
                seen.push((id, cost, found.len()));
                let text = compose(&base, syllable.tone, self.new_style);
                found.push(Candidate {
                    lang: Lang::Vi,
                    id,
                    text: match_case(&keys.raw, text),
                    cost,
                    marks: evidence,
                });
            }
        }
    }

    /// Hofer, Srun, Hermes: a capital, and the marks are in places where people seldom type them. Such a name does not
    /// become a syllable that nobody uses. Sauja, with its marks only late, is still Sậu
    fn is_foreign_name(&self, keys: &Keys, marks: &TypedMarks, least: f32) -> bool {
        keys.first_cap && !keys.all_caps && !keys.low.starts_with("dd") && marks.cost >= least
    }

    /// Cost of the way it was typed, plus a penalty for missing marks that full typists rarely skip
    fn spelling_cost(&self, marks: &TypedMarks, id: u16, base: &str) -> f32 {
        let mut cost = marks.cost;
        // two o's make ô. oo as in xoong, soóc is still possible, but it must fit much better, or be
        // typed with three o's. D9oong2: someone who types đ and the tone as digits would type o6 for ô
        let by_digits = marks.digits > 1 && marks.letters == 0;
        if marks.digits > 1 && marks.doubled[2] > 0 {
            cost += DIGITS_AND_DOUBLE_O;
        }
        if base.contains("oo")
            && !by_digits
            && marks.doubled[2] == 0
            && marks.hat == 0
            && self.method != Method::Vni
        {
            cost += LITERAL_OO;
        }
        // a tone was typed but no vowel mark (ddojc, quen): guess vowel marks less when the word without
        // one is also common
        if marks.tone.is_some() && marks.hat == 0 && !self.skips_hats() {
            let tone = self.model.words[id as usize].tone;
            for (i, (hat, plain)) in [('â', 'a'), ('ê', 'e'), ('ô', 'o')].into_iter().enumerate()
            {
                if marks.doubled[i] > 0 || !base.contains(hat) {
                    continue;
                }
                let without = self
                    .model
                    .ids
                    .get(&(base.replace(hat, &plain.to_string()), tone));
                if without.is_some_and(|w| self.model.uni(*w) < self.model.uni(id) + 3.5) {
                    cost += MISSING_HAT_WITH_TONE;
                    break;
                }
            }
        }
        let Some(rest) = base.strip_prefix('đ').filter(|_| marks.bar == 0) else {
            return cost;
        };
        // a vowel mark was typed but not the bar of đ: almost certainly d
        if marks.has_doubled() || marks.hat + marks.w + marks.horn + marks.breve > 0 {
            cost += MISSING_BAR;
        }
        // a tone was typed on d and the word with d is not much rarer (dạo, đạo): guess đ less. dax is
        // still đã
        else if marks.tone.is_some() && !self.skips_hats() {
            let tone = self.model.words[id as usize].tone;
            let with_d = self.model.ids.get(&(format!("d{rest}"), tone));
            if with_d.is_some_and(|d| self.model.uni(*d) < self.model.uni(id) + 3.5) {
                cost += MISSING_BAR_WITH_TONE;
            }
        }
        cost
    }

    /// Rare syllables, place names, slang: only accepted when every mark was typed
    pub(super) fn add_rare_syllables(
        &self,
        keys: &Keys,
        readings: &[Reading],
        found: &mut Vec<Candidate>,
    ) {
        for r in readings {
            let marks = &r.marks;
            // names in the Central Highlands end in k: Krông Phốk
            let foreign =
                r.letters.last() != Some(&'k') && self.is_foreign_name(keys, marks, LATE_MARK);
            // digit 0 only removes the tone of a syllable that is in the model: win10 with VNI stays win10
            if marks.count() == 0 || marks.tone == Some(0) || foreign {
                continue;
            }
            let Some(base) = place_marks(r) else { continue };
            // w typed twice fills both letters of ươ, anywhere else it cancels the mark
            if marks.w > 1 && !base.contains("ươ") {
                continue;
            }
            let tone = marks.tone.unwrap_or(0);
            if self.model.ids.contains_key(&(base.clone(), tone)) {
                continue;
            }
            // pận is not real but phận is: that is phận with a missing h, already included
            // add_known_syllables
            let ph = base.strip_prefix('p').filter(|rest| !rest.starts_with('h'));
            if ph.is_some_and(|rest| self.model.ids.contains_key(&(format!("ph{rest}"), tone))) {
                continue;
            }
            let level = self.rules.level(&base, tone);
            if level == 0 {
                continue;
            }
            let text = match_case(&keys.raw, compose(&base, tone, self.new_style));
            if found.iter().any(|c| c.text == text) {
                continue;
            }
            let literal_oo =
                base.contains("oo") && marks.doubled[2] == 0 && self.method != Method::Vni;
            let oo_cost = if literal_oo { 2.0 * LITERAL_OO } else { 0.0 };
            let rare_cost = if level == 2 {
                VALID_SYLLABLE
            } else if (marks.tone.is_some() || marks.bar > 0) && marks.count() > 1 {
                FULLY_MARKED_RARE
            } else {
                self.params.rare_syllable
            };
            let typed_tone = (tone > 0) as u8;
            found.push(Candidate {
                lang: Lang::Vi,
                id: UNKNOWN,
                text,
                cost: marks.cost + oo_cost + rare_cost,
                marks: Evidence {
                    typed_hats: marks.count().saturating_sub(typed_tone),
                    missing_hats: 0,
                    typed_tone,
                    missing_tone: 0,
                    letters: marks.letters,
                    digits: marks.digits,
                },
            });
        }
    }

    /// Whether letters with digits are VNI or a code
    fn weigh_vni_against_codes(&self, keys: &Keys, found: &mut [Candidate]) {
        if !keys.has_digit {
            return;
        }
        let vni = self.method == Method::Vni;
        let letters = keys.letter_count();
        // matches a whole syllable, with at least this many marks typed as digits
        let whole = |c: &Candidate, digits: u8| {
            c.is_known_syllable() && c.marks.digits >= digits && c.marks.is_full() && c.cost < 1.0
        };
        let capital_word = letters > 2 || (letters == 2 && !listed(CODES, &keys.low));
        let capital_vowel = letters == 1 && keys.chars.len() == 3 && listed(CAPITAL_VNI, &keys.low);

        // two or more digits that match a whole syllable are VNI: d9u7a1, VIE65T.
        // Codes such as A4, H264, U23 do not match or have only one digit
        if letters > 1 && found.iter().any(|c| whole(c, 2)) {
            found[0].cost = 24.0;
        } else if keys.all_caps
            && ((capital_word && found.iter().any(|c| whole(c, 1))) || capital_vowel)
        {
            found[0].cost = 13.0;
        }
        // one digit that gives a common Vietnamese word is also VNI, even between two English
        // words: le6n, giup1, nay2
        else if !keys.all_caps
            && (letters > 1 || vni)
            && found
                .iter()
                .any(|c| whole(c, 1) && (vni || self.model.uni(c.id) < 10.0))
        {
            found[0].cost = found[0].cost.max(18.0);
        }
    }

    /// The keys give a whole Vietnamese word that is also a foreign name or an English word
    fn weigh_against_foreign_words(&self, keys: &Keys, found: &mut [Candidate]) {
        let k = &keys.chars;
        let len = k.len();
        if len <= 3 {
            return;
        }
        // maxi is mãi
        let toned = found.iter().any(|c| {
            c.is_known_syllable()
                && c.text != keys.raw
                && c.marks.typed_tone > 0
                && c.marks.typed_hats == 0
                && c.marks.is_full()
                && self.model.uni(c.id) < 9.0
        });
        if toned {
            for c in found.iter_mut() {
                let rare_name = c.is_known_syllable() && c.text == keys.raw;
                if rare_name && self.model.uni(c.id) > 11.0 {
                    c.cost += TWIN_NAME;
                }
            }
        }
        // these, there, where
        let hat_after_tone =
            is_vowel(k[len - 1]) && k[len - 1] == k[len - 3] && is_tone_letter(k[len - 2]);
        if hat_after_tone && self.is_english(&keys.low, COMMON_ENGLISH) {
            for c in found.iter_mut() {
                if c.lang == Lang::Vi && c.text != keys.raw {
                    c.cost += HAT_AFTER_TONE;
                }
            }
        }
    }

    /// Musk and the other names in the list. Nora, Lora, Dora: a capital, then r between two vowels, is a name when the syllable it gives is unknown.
    /// Gira is still Giả
    fn weigh_against_names(&self, keys: &Keys, found: &mut [Candidate]) {
        if !keys.first_cap || keys.all_caps {
            return;
        }
        if listed(FOREIGN_NAMES, &keys.low) {
            found[0].cost = found[0].cost.min(KNOWN_NAME);
            for c in found.iter_mut().filter(|c| c.text != keys.raw) {
                c.cost += UNKNOWN_NAME;
            }
            return;
        }
        let name = matches!(&keys.chars[..], [first, .., a, 'r', 'a']
            if is_vowel(*a) && !is_vowel(*first));
        if !name {
            return;
        }
        for c in found.iter_mut() {
            if c.lang == Lang::Vi && c.id == UNKNOWN && c.marks.mark_keys() == 1 {
                c.cost += UNKNOWN_NAME;
            }
        }
    }

    /// chuong typed without any mark stays chuong when guessing is off. It is still a Vietnamese word, so it does not
    /// turn the sentence into English. See Slot::offered for the marked readings
    fn keep_unmarked(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let mut syllables = found.iter().filter(|c| c.is_known_syllable()).peekable();
        // anh is a word already, and coong is công typed with its mark, not coóng with one missing
        if syllables.peek().is_some() && syllables.all(|c| c.marks.only_missing()) {
            found.push(keys.literal(Lang::Vi, UNKNOWN, UNMARKED_WORD));
        }
    }

    /// The guessing setting, and the words the user changed
    fn apply_user_choices(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let chosen = |c: &Candidate| self.user_choice(&keys.low, &c.text);
        if !self.guess {
            // a word the user picked with the switch key is not a guess
            for c in found.iter_mut().filter(|c| chosen(c).is_none()) {
                c.cost += GUESS_OFF * c.marks.missing() as f32;
            }
            if !found
                .iter()
                .any(|c| c.text != keys.raw && chosen(c).is_some())
            {
                self.keep_unmarked(keys, found);
            }
        }
        for c in found.iter_mut() {
            if let Some((_, _, bonus)) = chosen(c) {
                c.cost -= bonus;
            }
        }
    }
}
