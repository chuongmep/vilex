//! Every way to split a key sequence into letters and mark keys. "tes" has two: the letters tes, or te with
//! a sắc tone.
use super::{keys::is_tone_letter, params::Params, Method};
use crate::syl::is_vowel;

/// No Vietnamese word matches a key sequence longer than this
const MAX_KEYS: usize = 14;
/// a lone w is ư
const LONE_W: f32 = 0.7;
/// The bar of đ typed late: dod
const LATE_BAR: f32 = 0.4;

/// The marks typed in one split
#[derive(Clone, Copy, Default)]
pub(super) struct TypedMarks {
    /// tone 0 to 5. None: no tone key typed yet
    pub tone: Option<u8>,
    /// doubled a, e, o in Telex
    pub doubled: [u8; 3],
    /// key 6 in VNI
    pub hat: u8,
    /// key w in Telex
    pub w: u8,
    /// key 7 in VNI
    pub horn: u8,
    /// key 8 in VNI
    pub breve: u8,
    /// the bar of đ
    pub bar: u8,
    /// number of marks typed as letters and as digits
    pub letters: u8,
    pub digits: u8,
    /// tone just removed by digit 0 in VNI. It is only a correction if the word with that tone is a real syllable,
    /// otherwise it is a number: win10
    pub dropped_tone: u8,
    /// a circumflex was replaced by a horn or breve, or the other way round
    pub swapped: bool,
    pub cost: f32,
}

impl TypedMarks {
    pub fn count(&self) -> u8 {
        self.letters + self.digits
    }

    pub fn has_doubled(&self) -> bool {
        self.doubled != [0; 3]
    }

    /// Whether the typed marks fit this syllable. Returns (vowel marks typed, vowel marks missing)
    pub fn fit(&self, base: &[char]) -> Option<(u8, u8)> {
        let has = |c: char| base.contains(&c) as u8;
        let (a, e, o, breve, bar) = (has('â'), has('ê'), has('ô'), has('ă'), has('đ'));
        let horn = has('ơ') | has('ư');
        let double_o = base.windows(2).any(|w| w == ['o', 'o']);
        let [aa, ee, oo] = self.doubled;

        let extra_letter = aa > a || ee > e || (oo > o && !double_o) || self.bar > bar;
        let extra_digit = self.horn.min(1) > horn || self.breve > breve || self.hat > a + e + o;
        let extra_w = self.w > 0 && breve + horn == 0;
        // two horns typed must be ươ
        let lone_horn = self.w.max(self.horn) > 1 && !(has('ơ') == 1 && has('ư') == 1);
        if extra_letter || extra_digit || extra_w || lone_horn {
            return None;
        }

        let hooks = (self.w > 0 || self.horn > 0 || self.breve > 0) as u8;
        let typed = aa + ee + if double_o { 0 } else { oo } + self.bar + self.hat + hooks;
        let total = a + e + o + breve + bar + horn;
        Some((typed.min(total), total - typed.min(total)))
    }
}

/// One split: the letters kept, and the marks
pub(super) struct Reading {
    pub letters: Vec<char>,
    pub marks: TypedMarks,
}

/// Depth-first search: each key is either a letter or a mark
struct Search<'a> {
    params: &'a Params,
    method: Method,
    keys: &'a [char],
    found: Vec<Reading>,
}

impl Search<'_> {
    /// last_mark: which mark key came right before, None if it was a letter
    fn visit(&mut self, i: usize, r: &mut Reading, last_mark: Option<char>) {
        let Some(&key) = self.keys.get(i) else {
            self.found.push(Reading {
                letters: r.letters.clone(),
                marks: r.marks,
            });
            return;
        };
        if key.is_ascii_alphabetic() {
            r.letters.push(key);
            self.visit(i + 1, r, None);
            r.letters.pop();
        }
        let before = r.marks;
        if self.method.accepts(key) && self.apply(i, r, last_mark) {
            self.visit(i + 1, r, Some(key));
            r.marks = before;
        }
    }

    /// Reads key i as a mark. false: this key cannot be a mark here.
    /// Costs already added stay even when it returns false, because the parameters were tuned with this
    /// calculation
    fn apply(&self, i: usize, r: &mut Reading, last_mark: Option<char>) -> bool {
        let key = self.keys[i];
        match key {
            's' | 'f' | 'r' | 'x' | 'j' | 'z' => self.tone_letter(i, r, last_mark),
            'a' | 'e' | 'o' => self.doubled_vowel(i, r, last_mark),
            'w' => {
                let hit = r.marks.w < 2 && r.letters.iter().any(|c| matches!(c, 'a' | 'o' | 'u'));
                if hit {
                    // caamsw: no syllable has both â and a horn or breve, so w replaces the circumflex
                    self.replace_circumflex(&mut r.marks);
                    r.marks.w += 1;
                    if r.marks.w == 1 {
                        r.marks.letters += 1;
                    }
                }
                hit
            }
            'd' => self.bar_letter(i, r),
            '0'..='5' => self.tone_digit(key, r, last_mark),
            '6'..='9' => Self::shape_digit(key, r),
            _ => false,
        }
    }

    fn tone_letter(&self, i: usize, r: &mut Reading, last_mark: Option<char>) -> bool {
        let key = self.keys[i];
        let has_vowel = r.letters.iter().any(|c| is_vowel(*c));
        let marks = &mut r.marks;
        if marks.tone.is_some() && (!has_vowel || last_mark == Some(key)) {
            return false;
        }
        // z only removes a typed mark. Without one it is the letter z: Faz, Tuzla
        if key == 'z' && marks.tone.is_none() {
            return false;
        }
        let tone = "zsfrxj".find(key).unwrap_or(0) as u8;
        let next = self.keys.get(i + 1);
        let before_vowel = next.is_some_and(|c| is_vowel(*c));
        // tr is one consonant: truongws is trướng, not tướng with a hỏi tone changed to sắc
        if key == 'r' && !has_vowel && i == 1 && self.keys[0] == 't' {
            return false;
        }
        let hit = if has_vowel {
            if marks.tone.is_some() {
                marks.cost += self.params.retype_mark;
            }
            if before_vowel && next != r.letters.last() {
                marks.cost += self.params.tone_mid_word;
            }
            marks.tone != Some(tone)
        } else if before_vowel && i > 0 {
            marks.cost += self.params.tone_before_vowel;
            true
        } else {
            false
        };
        if hit {
            if marks.tone.is_none() {
                marks.letters += 1;
            }
            marks.tone = Some(tone);
        }
        hit
    }

    fn doubled_vowel(&self, i: usize, r: &mut Reading, last_mark: Option<char>) -> bool {
        let key = self.keys[i];
        let slot = match key {
            'a' => 0,
            'e' => 1,
            _ => 2,
        };
        if r.marks.doubled[slot] > 0 || !r.letters.contains(&key) {
            return false;
        }
        // cawma: the other way round, the circumflex replaces the breve. Only at the end of the word,
        // where people notice the wrong mark: Darwan is a name
        let at_end = self.keys[i + 1..].iter().all(|c| is_tone_letter(*c));
        if slot != 1 && r.marks.w > 0 && at_end {
            r.marks.w = 0;
            r.marks.letters -= 1;
            r.marks.swapped = true;
            r.marks.cost += self.params.retype_mark;
        }
        r.marks.doubled[slot] = 1;
        r.marks.letters += 1;
        if last_mark.is_none() && r.letters.last() != Some(&key) {
            r.marks.cost += self.params.distant_mark;
        }
        true
    }

    fn replace_circumflex(&self, marks: &mut TypedMarks) {
        for slot in [0, 2] {
            if marks.doubled[slot] > 0 {
                marks.doubled[slot] = 0;
                marks.letters -= 1;
                marks.swapped = true;
                marks.cost += self.params.retype_mark;
            }
        }
    }

    fn bar_letter(&self, i: usize, r: &mut Reading) -> bool {
        let marks = &mut r.marks;
        if r.letters.first() != Some(&'d') || (marks.bar > 0 && i != 2) {
            return false;
        }
        if marks.bar == 0 {
            marks.letters += 1;
            if i > 1 {
                marks.cost += LATE_BAR;
                // nobody types the bar between two vowels: Dida
                let vowel = |c: Option<&char>| c.is_some_and(|c| is_vowel(*c));
                if vowel(r.letters.last()) && vowel(self.keys.get(i + 1)) {
                    marks.cost += self.params.tone_before_vowel;
                }
            }
        } else {
            marks.cost += self.params.retype_mark;
        }
        marks.bar = 1;
        true
    }

    /// Typing a tone digit right after another is how VNI changes the tone:
    /// vi2 then 1 gives ví, ma2 then 3 gives mả, ma2 then 0 gives ma.
    /// In Mix, a 0 after a tone digit is a real number (win10, ba10),
    /// and words with a single vowel still get a penalty because they are often codes: u23
    fn tone_digit(&self, key: char, r: &mut Reading, last_mark: Option<char>) -> bool {
        let tone = key as u8 - b'0';
        let vni = self.method == Method::Vni;
        let marks = &mut r.marks;
        // 0 removes a tone. In Mix it is a number even then, and with no tone it is always a number: a0
        let real_zero = tone == 0 && (!vni || marks.tone.is_none());
        let has_vowel = r.letters.iter().any(|c| is_vowel(*c));
        if !has_vowel || marks.tone == Some(tone) || real_zero {
            return false;
        }
        let after_tone = matches!(last_mark, Some('1'..='5'));
        let correction = after_tone && (vni || (tone != 0 && r.letters.len() > 1));
        if marks.tone.is_some() && !correction {
            marks.cost += self.params.retype_mark;
        }
        if correction && tone == 0 {
            marks.dropped_tone = marks.tone.unwrap_or(0);
        }
        marks.tone = Some(tone);
        marks.digits += 1;
        true
    }

    /// 6 is the circumflex, 7 the horn, 8 the breve, 9 the bar of đ
    fn shape_digit(key: char, r: &mut Reading) -> bool {
        let has_vowel = r.letters.iter().any(|c| is_vowel(*c));
        let starts_with_d = r.letters.first() == Some(&'d');
        let marks = &mut r.marks;
        let (count, limit, allowed) = match key {
            '6' => (&mut marks.hat, 1, has_vowel),
            '7' => (&mut marks.horn, 2, has_vowel),
            '8' => (&mut marks.breve, 1, has_vowel),
            _ => (&mut marks.bar, 1, starts_with_d),
        };
        if !allowed || *count >= limit {
            return false;
        }
        *count += 1;
        marks.digits += 1;
        true
    }

    fn run(&mut self) {
        let mut empty = Reading {
            letters: vec![],
            marks: TypedMarks::default(),
        };
        self.visit(0, &mut empty, None);
    }
}

/// a lone w is ư: dw, tw, nhwng. Returns where to add the letter u.
/// Skips a tone key in between: huxw is hữ, here w is the horn of u
fn lone_w(keys: &[char]) -> Option<usize> {
    let at = keys.iter().position(|c| *c == 'w')?;
    let is_tone_key = |c: char| is_tone_letter(c) || matches!(c, 'z' | '0'..='5');
    let before = keys[..at].iter().rev().find(|c| !is_tone_key(**c));
    (!matches!(before, Some('a' | 'o' | 'u'))).then_some(at)
}

pub(super) fn readings(params: &Params, method: Method, keys: &[char]) -> Vec<Reading> {
    if keys.is_empty() || keys.len() > MAX_KEYS {
        return vec![];
    }
    let mut search = Search {
        params,
        method,
        keys,
        found: vec![],
    };
    search.run();
    let mut found = search.found;
    if let Some(at) = lone_w(keys).filter(|_| method != Method::Vni) {
        let mut with_u = keys.to_vec();
        with_u.insert(at, 'u');
        let mut search = Search {
            params,
            method,
            keys: &with_u,
            found: vec![],
        };
        search.run();
        found.extend(search.found.into_iter().map(|mut r| {
            r.marks.cost += LONE_W;
            r
        }));
    }
    found
}
