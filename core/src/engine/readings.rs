//! Mọi cách tách một chuỗi phím thành chữ cái và phím dấu. "tes" có hai cách: chữ tes, hoặc te với
//! dấu sắc.
use super::{keys::is_tone_letter, params::Params, Method};
use crate::syl::is_vowel;

/// Chuỗi phím dài hơn mức này thì không từ Việt nào khớp
const MAX_KEYS: usize = 14;
/// w đứng một mình là ư
const LONE_W: f32 = 0.7;
/// Gạch của đ gõ muộn: dod
const LATE_BAR: f32 = 0.4;

/// Các dấu đã gõ trong một cách tách
#[derive(Clone, Copy, Default)]
pub(super) struct TypedMarks {
    /// thanh 0 tới 5. None: chưa gõ phím thanh nào
    pub tone: Option<u8>,
    /// gõ đôi a, e, o của Telex
    pub doubled: [u8; 3],
    /// phím 6 của VNI
    pub hat: u8,
    /// phím w của Telex
    pub w: u8,
    /// phím 7 của VNI
    pub horn: u8,
    /// phím 8 của VNI
    pub breve: u8,
    /// gạch của đ
    pub bar: u8,
    /// số dấu gõ bằng chữ và bằng số
    pub letters: u8,
    pub digits: u8,
    /// thanh vừa bị số 0 bỏ ở kiểu VNI. Chỉ là sửa dấu khi chữ có thanh đó là một âm tiết có thật,
    /// nếu không thì là số: win10
    pub dropped_tone: u8,
    pub cost: f32,
}

impl TypedMarks {
    pub fn count(&self) -> u8 {
        self.letters + self.digits
    }

    pub fn has_doubled(&self) -> bool {
        self.doubled != [0; 3]
    }

    /// Các dấu đã gõ có hợp với âm tiết này không. Trả về (dấu mũ đã gõ, dấu mũ còn thiếu)
    pub fn fit(&self, base: &[char]) -> Option<(u8, u8)> {
        let has = |c: char| base.contains(&c) as u8;
        let (a, e, o, breve, bar) = (has('â'), has('ê'), has('ô'), has('ă'), has('đ'));
        let horn = has('ơ') | has('ư');
        let double_o = base.windows(2).any(|w| w == ['o', 'o']);
        let [aa, ee, oo] = self.doubled;

        let extra_letter = aa > a || ee > e || (oo > o && !double_o) || self.bar > bar;
        let extra_digit = self.horn.min(1) > horn || self.breve > breve || self.hat > a + e + o;
        let extra_w = self.w > 0 && breve + horn == 0;
        // gõ hai lần móc thì phải là ươ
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

/// Một cách tách: chữ cái giữ lại, và các dấu
pub(super) struct Reading {
    pub letters: Vec<char>,
    pub marks: TypedMarks,
}

/// Tìm theo chiều sâu: mỗi phím hoặc là chữ cái, hoặc là dấu
struct Search<'a> {
    params: &'a Params,
    method: Method,
    keys: &'a [char],
    found: Vec<Reading>,
}

impl Search<'_> {
    /// last_mark: phím ngay trước là phím dấu nào, None nếu nó là chữ cái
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

    /// Hiểu phím thứ i là một dấu. false: phím này không thể là dấu ở đây.
    /// Chi phí đã cộng thì vẫn giữ kể cả khi trả về false, vì các tham số được chỉnh theo cách tính
    /// này
    fn apply(&self, i: usize, r: &mut Reading, last_mark: Option<char>) -> bool {
        let key = self.keys[i];
        match key {
            's' | 'f' | 'r' | 'x' | 'j' | 'z' => self.tone_letter(i, r, last_mark),
            'a' | 'e' | 'o' => self.doubled_vowel(key, r, last_mark),
            'w' => {
                let hit = r.marks.w < 2 && r.letters.iter().any(|c| matches!(c, 'a' | 'o' | 'u'));
                if hit {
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
        // z chỉ để bỏ dấu đã gõ. Chưa có dấu thì nó là chữ z: Faz, Tuzla
        if key == 'z' && marks.tone.is_none() {
            return false;
        }
        let tone = "zsfrxj".find(key).unwrap_or(0) as u8;
        let next = self.keys.get(i + 1);
        let before_vowel = next.is_some_and(|c| is_vowel(*c));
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

    fn doubled_vowel(&self, key: char, r: &mut Reading, last_mark: Option<char>) -> bool {
        let slot = match key {
            'a' => 0,
            'e' => 1,
            _ => 2,
        };
        if r.marks.doubled[slot] > 0 || !r.letters.contains(&key) {
            return false;
        }
        r.marks.doubled[slot] = 1;
        r.marks.letters += 1;
        if last_mark.is_none() && r.letters.last() != Some(&key) {
            r.marks.cost += self.params.distant_mark;
        }
        true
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
            }
        } else {
            marks.cost += self.params.retype_mark;
        }
        marks.bar = 1;
        true
    }

    /// Gõ số thanh ngay sau một số thanh khác là cách đổi dấu của VNI:
    /// vi2 rồi 1 ra ví, ma2 rồi 3 ra mả, ma2 rồi 0 ra ma.
    /// Ở kiểu Mix, số 0 sau số thanh là số thật (win10, ba10),
    /// còn chữ chỉ có một nguyên âm thì vẫn bị phạt vì hay là mã: u23
    fn tone_digit(&self, key: char, r: &mut Reading, last_mark: Option<char>) -> bool {
        let tone = key as u8 - b'0';
        let vni = self.method == Method::Vni;
        let marks = &mut r.marks;
        let real_zero = tone == 0 && !vni && marks.tone.is_some_and(|t| t > 0);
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

    /// 6 là mũ, 7 là móc, 8 là trăng, 9 là gạch của đ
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

/// w đứng một mình là ư: dw, tw, nhwng. Trả về chỗ cần thêm chữ u.
/// Bỏ qua phím thanh ở giữa: huxw là hữ, w ở đây là móc của u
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
