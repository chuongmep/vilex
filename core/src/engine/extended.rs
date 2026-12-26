//! Words that no syllable list can hold: a marked syllable with something after it (vàooo, KiênTV),
//! abbreviations (ĐL) and loanwords written as one word (ôtô).
use super::{
    analyze::{match_case, Keys},
    keys::{is_tone_letter, to_keys},
    lexicon::{
        listed, ENGLISH_INITIALS, ENGLISH_SHORT_FORMS, JOINED_WORDS, LATE_BAR_FORMS, LATE_BAR_VNI,
        SHORT_FORMS,
    },
    params::*,
    readings::readings,
    Candidate, Engine, Evidence, Lang, Method,
};
use crate::model::UNKNOWN;
use crate::syl::{is_vowel, plain};

/// Syllables that cost more than this to spell were typed in a very unusual order
const UNUSUAL_ORDER: f32 = 4.0;
/// Initials longer than this are not real: HĐND, ĐHQGHN
const MAX_INITIALS: usize = 8;

impl Engine {
    /// Every way to read these keys as one whole syllable with marks, and nothing left over
    fn marked_syllables(&self, shown: &str, long_tail: bool) -> Vec<Candidate> {
        let keys = Keys::new(shown, self.method == Method::Vni);
        let readings = readings(&self.params, self.method, &keys.chars);
        let mut found = vec![];
        self.add_known_syllables(&keys, &readings, &mut found);
        self.add_rare_syllables(&keys, &readings, &mut found);
        // a missing h may be filled in for a whole word, not here: poo is not phô
        let filled_in = |text: &str| !keys.low.starts_with("ph") && lower(text).starts_with("ph");
        found.retain(|c| {
            // detest is not dết followed by t: with little after the syllable, its marks must be typed
            // in the usual places
            let usual = c.id == UNKNOWN || c.cost < 1.0 || (long_tail && c.cost < UNUSUAL_ORDER);
            usual && c.marks.typed() > 0 && c.marks.is_full() && !filled_in(&c.text)
        });
        found
    }

    /// Adds the readings of head as a syllable, followed by tail as typed
    fn add_with_tail(&self, head: &str, tail: &str, extra: f32, found: &mut Vec<Candidate>) {
        for c in self.marked_syllables(head, tail.len() > 1) {
            found.push(Candidate {
                lang: Lang::Vi,
                id: UNKNOWN,
                text: c.text + tail,
                cost: c.cost + extra,
                marks: c.marks,
            });
        }
    }

    /// Adds the readings that go past the end of a syllable. English words are left alone
    pub(super) fn add_extended(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        // DD is in the English list because of dates (DD/MM), the typing layer handles those
        if self.model.en.contains_key(keys.low.as_str()) && keys.raw != "DD" {
            // the list also has ddt and other strings that are short forms in Vietnamese
            self.add_short_form(keys, found);
            return;
        }
        self.add_late_bar(keys, found);
        let before = found.len();
        self.add_held_letter(keys, found);
        let held = found[before..].iter().any(|c| c.marks.typed_tone > 0);
        self.add_abbreviation(keys, found);
        self.add_short_form(keys, found);
        self.add_vni_initials(keys, found);
        self.add_money(keys, found);
        // vaofoo is vào held down, not a cancelled mark. Without a tone, dadaa is dada
        if !held {
            self.add_cancelled_far_mark(keys, found);
        }
        self.add_stray_letter(keys, found);
        self.add_joined_word(keys, found);
        self.add_shortened_word(keys, found);
        self.add_number_tail(keys, found);
    }

    /// The last vowel pressed twice to cancel the mark it put on an earlier vowel: toto shows tôt, one
    /// more o gives toto back. Doubled tone keys (torr) stay as typed, because names end like that: Voss
    fn add_cancelled_far_mark(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let n = keys.chars.len();
        if self.method == Method::Vni || keys.has_digit || n < 4 {
            return;
        }
        let vowel = keys.chars[n - 1];
        let pressed_twice = matches!(vowel, 'a' | 'e' | 'o') && keys.chars[n - 2] == vowel;
        // only one vowel to put the mark on: in khoongoo the mark is already typed
        let earlier = keys.chars[..n - 2].iter().filter(|c| **c == vowel).count();
        if !pressed_twice || keys.chars[n - 3] == vowel || earlier != 1 {
            return;
        }
        let once = &keys.raw[..n - 1];
        found.push(Candidate {
            lang: Lang::En,
            id: UNKNOWN,
            text: once.to_string(),
            cost: CANCELLED_FAR_MARK,
            marks: Evidence::default(),
        });
    }

    /// One extra letter at the end of a word that is certainly Vietnamese does not undo its marks:
    /// dduowcjd gives đượcd, so the typist only has to delete the d
    fn add_stray_letter(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let already = found
            .iter()
            .any(|c| c.lang == Lang::Vi && c.marks.is_full());
        if already || keys.raw.len() < 6 {
            return;
        }
        let (head, tail) = keys.raw.split_at(keys.raw.len() - 1);
        let mut stray = vec![];
        self.add_with_tail(head, tail, STRAY_LETTER, &mut stray);
        stray.retain(|c| c.marks.mark_keys() >= 3);
        found.append(&mut stray);
    }

    /// Two words shortened into one: khphas gives khphá (khám phá), qcaos gives qcáo (quảng cáo).
    /// Only kh and q with another consonant after them, because no English word starts like that.
    /// Also quá, quà, quả written without u: qas gives qá
    fn add_shortened_word(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let first = if keys.low.starts_with("kh") { 2 } else { 1 };
        let next = keys.chars.get(first);
        let consonant = next.is_some_and(|c| c.is_ascii_alphabetic() && !is_vowel(*c) && *c != 'w');
        let shortened = (first == 2 || keys.low.starts_with('q')) && consonant;
        let cost = if shortened {
            SHORTENED
        } else if self.is_qua_without_u(keys) {
            QUA_WITHOUT_U
        } else {
            return;
        };
        if !shortened {
            // qas is also the plural of qa, so an English sentence keeps it
            found[0].cost = found[0].cost.min(PLAIN_QAS);
        }
        for c in self.marked_syllables(&keys.raw[first..], false) {
            found.push(Candidate {
                lang: Lang::Vi,
                id: UNKNOWN,
                text: format!("{}{}", &keys.raw[..first], c.text),
                cost: c.cost + cost,
                marks: c.marks,
            });
        }
    }

    /// qas, qaf, qar, or qa1, qa2, qa3 in VNI. In Mix qa1 is a code, and QAs is English
    fn is_qua_without_u(&self, keys: &Keys) -> bool {
        let small = !keys.raw[1..].contains(|c: char| c.is_ascii_uppercase());
        let typed: &[&str] = match self.method {
            Method::Vni => &["qa1", "qa2", "qa3"],
            _ => &["qas", "qaf", "qar"],
        };
        small && typed.contains(&keys.low.as_str())
    }

    /// ootoo gives ôtô, mo6to6 gives môtô, vacxinw gives văcxin
    fn add_joined_word(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        for vni in [false, true] {
            if (vni && self.method == Method::Telex) || (!vni && self.method == Method::Vni) {
                continue;
            }
            let Some(word) = JOINED_WORDS
                .iter()
                .find(|w| spells_late(w, &keys.chars, vni))
            else {
                continue;
            };
            found.push(Candidate {
                lang: Lang::Vi,
                id: UNKNOWN,
                text: match_case(&keys.raw, word.to_string()),
                cost: JOINED_WORD,
                marks: Evidence {
                    letters: !vni as u8,
                    digits: vni as u8,
                    ..one_mark()
                },
            });
            if vni {
                // the digits are marks, so this is not a code
                found[0].cost = found[0].cost.max(13.0);
            }
        }
    }

    /// A real number right after a word whose vowel marks were typed as digits: to6i2024 gives tôi2024.
    /// The digits must fit no reading of the whole word: mo621 is still mố
    fn add_number_tail(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let head = keys.raw.trim_end_matches(|c: char| c.is_ascii_digit());
        let number = &keys.raw[head.len()..];
        // 6 to 9 inside the word: e5p20 and the like could be a code
        let marked = head.contains(|c| matches!(c, '6'..='9'));
        let already = found
            .iter()
            .any(|c| c.lang == Lang::Vi && c.marks.is_full() && c.marks.typed() > 0);
        if self.method == Method::Telex || number.len() < 2 || !marked || already {
            return;
        }
        self.add_with_tail(head, number, NUMBER_TAIL, found);
        if found.iter().any(|c| c.marks.digits > 0) {
            found[0].cost = found[0].cost.max(13.0);
        }
    }

    /// Initials in capitals keep đ and ư: DDL gives ĐL, SDDT gives SĐT, UWBND gives ƯBND.
    /// Nothing else can be a vowel, so real words and code such as ADD stay as typed
    fn add_abbreviation(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let len = keys.chars.len();
        if self.method == Method::Vni || !keys.all_caps || len < 2 || len > MAX_INITIALS {
            return;
        }
        let bars = keys.low.matches("dd").count();
        let horns = keys.low.starts_with("uw") as usize;
        // UWB and the like are English, ư only starts longer initials: ƯCLN, ƯBND
        let enough = bars > 0 || len >= 4;
        // two bars only in longer initials: HĐLĐ, or ĐVĐ
        let marks = bars + horns;
        let long = len >= 6 || (len == 5 && keys.low.starts_with("dd"));
        let few = marks == 1 || (marks == 2 && long);
        if keys.has_digit || !few || !enough || listed(ENGLISH_INITIALS, &keys.low) {
            return;
        }
        // GDDDT is GĐ&ĐT without the sign: three d's inside a word are a d and then đ
        let inside = keys.raw[1..].to_ascii_lowercase().replacen("ddd", "dđ", 1);
        let text = format!("{}{inside}", &keys.low[..1]);
        let text = text.replace("dd", "đ").replacen("uw", "ư", horns);
        if !are_initials(&text) || text.contains('w') {
            return;
        }
        self.add_initials(keys, text, INITIALS, false, found);
    }

    /// Short forms in small letters: ddc gives đc, ddt gives đt, sddt gives sđt. Only words that start
    /// with đ and the forms in SHORT_FORMS, because hdd and tdd are English
    fn add_short_form(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let low = &keys.low;
        // DDT is in the dictionary, so add_abbreviation never sees it
        let capitals = keys.all_caps && low != "ddt";
        if self.method == Method::Vni || capitals || keys.has_digit {
            return;
        }
        let Some(rest) = low.strip_prefix("dd") else {
            if listed(SHORT_FORMS, low) {
                self.add_initials(keys, low.replace("dd", "đ"), SHORT_FORM, false, found);
            }
            return;
        };
        // ddmm, ddyy are dates
        let consonants = rest.len() <= 2 && !rest.contains(|c| is_vowel(c) || c == 'w' || c == 'd');
        if consonants && rest != "mm" && rest != "yy" && !listed(ENGLISH_SHORT_FORMS, low) {
            self.add_initials(keys, low.replacen("dd", "đ", 1), SHORT_FORM, false, found);
            // as likely in an English sentence as dd and ddt, which the dictionary has
            found[0].cost = found[0].cost.min(12.0);
        }
    }

    /// Chat spelling with the bar typed anywhere: dcd and dc9 give đc, qtqd9 gives qtqđ, dagd and d9ag give đag (đang)
    fn add_late_bar(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        if keys.raw != keys.low {
            return;
        }
        let low = keys.low.as_str();
        let short_form = low.replace("d9", "dd");
        let (text, digits) = match low {
            "ddag" | "dagd" => ("đag".to_string(), false),
            "d9ag" | "dag9" => ("đag".to_string(), true),
            _ if listed(LATE_BAR_FORMS, low) || listed(LATE_BAR_VNI, low) => {
                let rest = &low[1..low.len() - 1];
                (format!("đ{rest}"), keys.has_digit)
            }
            _ if keys.has_digit && listed(SHORT_FORMS, &short_form) => {
                (short_form.replace("dd", "đ"), true)
            }
            _ => return,
        };
        let other_method = if digits { Method::Telex } else { Method::Vni };
        if self.method != other_method {
            self.add_initials(keys, text, SHORT_FORM, digits, found);
            if !digits {
                found[0].cost = found[0].cost.min(PLAIN_LATE_BAR);
            }
        }
    }

    /// The same with digits: d9c gives đc, SD9T gives SĐT, HD9LD9 gives HĐLĐ.
    /// In Mix a letter must follow the first 9, because D9 and HD9 are codes, unless this person types marks as digits
    fn add_vni_initials(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let len = keys.chars.len();
        if self.method == Method::Telex || !(2..=MAX_INITIALS).contains(&len) {
            return;
        }
        let text = keys.low.replace("d9", "đ");
        let inside = keys
            .low
            .split_once("d9")
            .is_some_and(|(_, after)| !after.is_empty());
        let letters = text.chars().all(char::is_alphabetic) && are_initials(&text);
        // someone who types marks as digits: GD9 is GĐ, HDXX and D9 stay
        let by_digits = keys.all_caps && len > 2 && self.types_digits() == Some(true);
        if letters && (inside || by_digits || self.method == Method::Vni) {
            self.add_initials(keys, text, INITIALS, true, found);
        }
    }

    fn add_initials(
        &self,
        keys: &Keys,
        text: String,
        cost: f32,
        digits: bool,
        found: &mut Vec<Candidate>,
    ) {
        // CHUWX is chữ in capitals
        let word = |c: &Candidate| c.lang == Lang::Vi && c.marks.typed() > 0;
        if found.iter().any(word) {
            return;
        }
        if digits {
            // the digits are marks, so this is not a code
            found[0].cost = found[0].cost.max(18.0);
        }
        found.push(Candidate {
            lang: Lang::Vi,
            id: UNKNOWN,
            text: match_case(&keys.raw, text),
            cost,
            marks: Evidence {
                letters: !digits as u8,
                digits: digits as u8,
                ..one_mark()
            },
        });
    }

    /// An amount of money, two digits or more: 50dd and 50d9 give 50đ. The part of 10.000d9 after the period comes here as 000d9
    fn add_money(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let by_letters = self.method != Method::Vni && keys.low.ends_with("dd");
        let by_digits = self.method != Method::Telex && keys.low.ends_with("d9");
        let number = &keys.raw[..keys.raw.len().saturating_sub(2)];
        let is_number = number.len() > 1 && number.bytes().all(|c| c.is_ascii_digit());
        if !is_number || !(by_letters || by_digits) {
            return;
        }
        found[0].cost = found[0].cost.max(18.0);
        found.push(Candidate {
            lang: Lang::Vi,
            id: UNKNOWN,
            text: format!("{number}đ"),
            cost: 0.0,
            marks: Evidence {
                letters: by_letters as u8,
                digits: by_digits as u8,
                ..one_mark()
            },
        });
    }

    /// A name followed by initials: KieenTV gives KiênTV
    pub(super) fn add_name_with_initials(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let name = keys.raw.trim_end_matches(|c: char| c.is_ascii_uppercase());
        let initials = &keys.raw[name.len()..];
        let written = name.starts_with(|c: char| c.is_ascii_uppercase())
            && name
                .chars()
                .skip(1)
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        // DocsVN, FastAPI: an English word in front, not a name
        let english = self
            .model
            .en
            .contains_key(name.to_ascii_lowercase().as_str());
        if written && !english && (1..=3).contains(&initials.len()) {
            self.add_with_tail(name, initials, NAME_INITIALS, found);
            // marks typed as digits also make the whole word look like a code
            if found.iter().any(|c| c.marks.digits > 0) {
                found[0].cost = found[0].cost.max(13.0);
            }
        }
    }

    /// The last letter held down for emphasis: vaofooo gives vàoooo, mayfy gives màyy, khoonggg gives
    /// khônggg. The marks must all come before the second press of that letter
    fn add_held_letter(&self, keys: &Keys, found: &mut Vec<Candidate>) {
        let k = &keys.chars;
        let Some(&letter) = k.last().filter(|c| can_be_held(**c)) else {
            return;
        };
        let whole = found
            .iter()
            .any(|c| c.lang == Lang::Vi && c.marks.is_full() && c.marks.typed() > 0);
        let run = k.iter().rev().take_while(|c| **c == letter).count();
        let start = k.len() - run;
        // all of the run is extra (vaof ooo), or all but its first letter (chuwa aa)
        for split in [start, start + 1] {
            if split < 2 || split >= k.len() {
                continue;
            }
            let (head, tail) = keys.raw.split_at(split);
            // ddere is để with the tone typed early, not đẻ with one more e
            if whole && tail.len() == 1 {
                continue;
            }
            let mut held = vec![];
            self.add_with_tail(head, tail, HELD_LETTER, &mut held);
            // siri, zara: a letter mark between two equal vowels is more often a name
            let looks_like_name =
                split == start && tail.len() == 1 && matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u');
            // horoo: one o more than horo, but nobody holds a key for hổo
            let k = &keys.chars;
            let tone_between = start >= 2
                && split == start + 1
                && run >= 2
                && is_tone_letter(k[start - 1])
                && k[start - 2] == letter;
            if tone_between {
                for c in held.iter_mut() {
                    c.cost += TONE_BEFORE_HELD;
                }
            }
            held.retain(|c| {
                let syllable = &c.text[..c.text.len() - tail.len()];
                last_letter(syllable) == Some(letter)
                    && (!looks_like_name || c.marks.digits > 0 || c.marks.letters > 1)
            });
            found.append(&mut held);
        }
    }
}

/// No vowel but ư, or a single one after four consonants, which no word has: HĐND, ƯBND, GĐTLA
fn are_initials(text: &str) -> bool {
    let mut vowels = text
        .chars()
        .enumerate()
        .filter(|(_, c)| is_vowel(*c) && *c != 'ư');
    let first = vowels.next();
    first.is_none_or(|(at, _)| at >= 4) && vowels.next().is_none()
}

/// Evidence for a word with exactly one mark, typed as letters
fn one_mark() -> Evidence {
    Evidence {
        typed_hats: 1,
        letters: 1,
        ..Evidence::default()
    }
}

/// Letters that end a Vietnamese syllable, apart from the ones that are mark keys at the end
fn can_be_held(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'n' | 'g' | 'm' | 'h' | 'c' | 't' | 'p'
    )
}

fn lower(text: &str) -> String {
    text.to_lowercase()
}

/// The last letter without its marks
fn last_letter(text: &str) -> Option<char> {
    let (base, _) = crate::syl::parse(&lower(text))?;
    base.chars().last().map(plain)
}

/// Whether these keys are the letters of the word in order, with each mark key anywhere after its letter: ootoo, otooo
fn spells_late(word: &str, keys: &[char], vni: bool) -> bool {
    fn fits(letters: &[Vec<char>], keys: &[char], waiting: &mut Vec<char>) -> bool {
        let Some((key, rest)) = keys.split_first() else {
            return letters.is_empty() && waiting.is_empty();
        };
        if let Some(at) = waiting.iter().position(|mark| mark == key) {
            waiting.remove(at);
            if fits(letters, rest, waiting) {
                return true;
            }
            waiting.insert(at, *key);
        }
        let Some((letter, others)) = letters.split_first().filter(|(l, _)| l[0] == *key) else {
            return false;
        };
        let before = waiting.len();
        waiting.extend(&letter[1..]);
        let found = fits(others, rest, waiting);
        waiting.truncate(before);
        found
    }
    // called for every key pressed, so rule out nearly all words before building anything
    let first = word.chars().next().map(|c| to_keys(&c.to_string(), vni));
    if first.and_then(|k| k.chars().next()) != keys.first().copied()
        || keys.len() <= word.chars().count()
    {
        return false;
    }
    // letter by letter, because ảrập has two tones
    let letters: Vec<Vec<char>> = word
        .chars()
        .map(|c| to_keys(&c.to_string(), vni).chars().collect())
        .collect();
    if letters.iter().map(Vec::len).sum::<usize>() != keys.len() {
        return false;
    }
    fits(&letters, keys, &mut vec![])
}
