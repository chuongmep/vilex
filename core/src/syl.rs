//! Âm tiết tiếng Việt: phụ âm đầu + vần + thanh. Danh sách vần dùng lại từ lõi cũ của dự án.
use std::collections::HashSet;

pub const ONSETS: [&str; 27] = [
    "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh",
    "p", "ph", "r", "s", "t", "th", "tr", "v", "x", "qu",
];
/// Phụ âm đầu của địa danh, tên dân tộc, tiếng lóng: Krông, Đrăk, zậy, Pleiku, Hmông.
pub const ONSETS_EXTRA: [&str; 19] = [
    "kr", "đr", "br", "pl", "hr", "sr", "kl", "bl", "hm", "z", "j", "w", "f", "gr", "dr", "ch'",
    "st", "cr", "pr",
];
pub const RHYMES: &str = "a ac ach ai am an ang anh ao ap at au ay ăc ăm ăn ăng ăp ăt âc âm ân âng âp ât âu ây e ec em en eng eo ep et ê êch êm ên ênh êp êt êu i ia ich im in inh ip it iu iêc iêm iên iêng iêp iêt iêu yêm yên yêng yêt yêu o oc oi om on ong op ot oa oac oach oai oam oan oang oanh oao oap oat oay oăc oăm oăn oăng oăt oe oen oeo oet ooc oong ô ôc ôi ôm ôn ông ôp ôt ơ ơi ơm ơn ơp ơt u ua uc ui um un ung up ut uân uâng uât uây uê uêch uênh uơ uôc uôi uôm uôn uông uôt uy uya uych uyn uynh uyp uyt uyu uyên uyêt ư ưa ưc ưi ưm ưn ưng ưt ưu ươc ươi ươm ươn ương ươp ươt ươu y yt ynh ych";
/// Vần có k cuối trong địa danh Tây Nguyên: Đắk Lắk, Búk.
pub const RHYMES_K: &str = "ăk âk ak uk ôk ok êk ek ik ưk";

pub const TONED: [(&str, char); 12] = [
    ("aáàảãạ", 'a'),
    ("ăắằẳẵặ", 'ă'),
    ("âấầẩẫậ", 'â'),
    ("eéèẻẽẹ", 'e'),
    ("êếềểễệ", 'ê'),
    ("iíìỉĩị", 'i'),
    ("oóòỏõọ", 'o'),
    ("ôốồổỗộ", 'ô'),
    ("ơớờởỡợ", 'ơ'),
    ("uúùủũụ", 'u'),
    ("ưứừửữự", 'ư'),
    ("yýỳỷỹỵ", 'y'),
];

pub fn plain(c: char) -> char {
    match c {
        'ă' | 'â' => 'a',
        'ê' => 'e',
        'ô' | 'ơ' => 'o',
        'ư' => 'u',
        'đ' => 'd',
        c => c,
    }
}
pub fn is_vowel(c: char) -> bool {
    matches!(plain(c), 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}
pub fn put_tone(c: char, t: u8) -> char {
    TONED
        .iter()
        .find(|x| x.1 == c)
        .and_then(|x| x.0.chars().nth(t as usize))
        .unwrap_or(c)
}

/// Tách "được" thành ("đươc", 5). None nếu có hai dấu thanh hoặc ký tự lạ.
pub fn parse(w: &str) -> Option<(String, u8)> {
    let (mut o, mut tone) = (String::with_capacity(w.len()), 0u8);
    for c in w.chars() {
        if c.is_ascii_lowercase() || matches!(c, 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư' | 'đ') {
            o.push(c);
            continue;
        }
        let mut hit = false;
        for (s, b) in TONED.iter() {
            if let Some(t) = s.chars().position(|x| x == c) {
                if tone > 0 {
                    return None;
                }
                tone = t as u8;
                o.push(*b);
                hit = true;
                break;
            }
        }
        if !hit {
            return None;
        }
    }
    Some((o, tone))
}

fn starts_qu(v: &[char]) -> bool {
    v.len() >= 2 && v[0] == 'q' && v[1] == 'u'
}
pub fn onset_len(v: &[char]) -> usize {
    if starts_qu(v) {
        return 2;
    }
    if v.len() >= 3 && v[0] == 'g' && v[1] == 'i' && is_vowel(v[2]) && v[2] != 'ê' {
        return 2;
    }
    v.iter().position(|c| is_vowel(*c)).unwrap_or(v.len())
}
/// Vị trí đặt dấu thanh. new_style: hoà, thuý. Ngược lại: hòa, thúy.
pub fn tone_pos(v: &[char], new_style: bool) -> Option<usize> {
    let n = onset_len(v);
    let vs: Vec<usize> = (n..v.len()).take_while(|&i| is_vowel(v[i])).collect();
    if vs.is_empty() {
        return v.iter().position(|c| is_vowel(*c));
    }
    if let Some(&i) = vs.iter().rev().find(|&&i| plain(v[i]) != v[i]) {
        return Some(i);
    }
    let coda = vs[vs.len() - 1] + 1 < v.len();
    Some(match vs.len() {
        1 => vs[0],
        2 if coda => vs[1],
        2 => {
            if new_style && matches!((v[vs[0]], v[vs[1]]), ('o', 'a') | ('o', 'e') | ('u', 'y')) {
                vs[1]
            } else {
                vs[0]
            }
        }
        _ => vs[1],
    })
}
pub fn compose(base: &str, tone: u8, new_style: bool) -> String {
    let v: Vec<char> = base.chars().collect();
    let p = if tone > 0 {
        tone_pos(&v, new_style)
    } else {
        None
    };
    v.iter()
        .enumerate()
        .map(|(i, &c)| if Some(i) == p { put_tone(c, tone) } else { c })
        .collect()
}

pub struct Rules {
    rhymes: HashSet<&'static str>,
    rk: HashSet<&'static str>,
}
impl Default for Rules {
    fn default() -> Self {
        Self::new()
    }
}
impl Rules {
    pub fn new() -> Self {
        Rules {
            rhymes: RHYMES.split(' ').collect(),
            rk: RHYMES_K.split(' ').collect(),
        }
    }
    /// 2: âm tiết chuẩn, 1: địa danh hoặc tiếng lóng đọc được, 0: không phải
    pub fn level(&self, base: &str, tone: u8) -> u8 {
        let v: Vec<char> = base.chars().collect();
        if base == "gi" {
            return 2;
        }
        let mut n = onset_len(&v);
        if n == v.len() {
            return 0;
        }
        if v[0] == 'g' && v.len() >= 2 && v[1] == 'i' && n == 2 && v.len() == 2 {
            n = 1;
        }
        let on: String = v[..n].iter().collect();
        let rh: String = v[n..].iter().collect();
        let stop = rh.ends_with(['c', 'p', 't', 'k']) || rh.ends_with("ch");
        if stop && !matches!(tone, 1 | 5) {
            return 0;
        }
        if self.rk.contains(rh.as_str()) {
            return if on.is_empty()
                || ONSETS.contains(&on.as_str())
                || ONSETS_EXTRA.contains(&on.as_str())
            {
                1
            } else {
                0
            };
        }
        if !self.rhymes.contains(rh.as_str()) {
            return 0;
        }
        if on.is_empty() {
            return 2;
        }
        if ONSETS.contains(&on.as_str()) {
            let front = matches!(plain(v[n]), 'i' | 'e' | 'y');
            return match on.as_str() {
                "k" | "gh" | "ngh" if !front => 1,
                "c" | "ng" if front => 0,
                "g" if front && v[n] != 'i' => 0,
                _ => 2,
            };
        }
        if ONSETS_EXTRA.contains(&on.as_str()) {
            1
        } else {
            0
        }
    }
}
