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
/// paper/experiments/information.py đọc thẳng dòng này
pub const RHYMES: &str = "a ac ach ai am an ang anh ao ap at au ay ăc ăm ăn ăng ăp ăt âc âm ân âng âp ât âu ây e ec em en eng eo ep et ê êch êm ên ênh êp êt êu i ia ich im in inh ip it iu iêc iêm iên iêng iêp iêt iêu yêm yên yêng yêt yêu o oc oi om on ong op ot oa oac oach oai oam oan oang oanh oao oap oat oay oăc oăm oăn oăng oăt oe oen oeo oet ooc oong ô ôc ôi ôm ôn ông ôp ôt ơ ơi ơm ơn ơp ơt u ua uc ui um un ung up ut uân uâng uât uây uê uêch uênh uơ uôc uôi uôm uôn uông uôt uy uya uych uyn uynh uyp uyt uyu uyên uyêt ư ưa ưc ưi ưm ưn ưng ưt ưu ươc ươi ươm ươn ương ươp ươt ươu y yt ynh ych";
/// Vần có k cuối trong địa danh Tây Nguyên: Đắk Lắk, Búk.
pub const RHYMES_K: &str = "ăk âk ak uk ôk ok êk ek ik ưk";

/// Mỗi nguyên âm với sáu thanh: ngang, sắc, huyền, hỏi, ngã, nặng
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

/// Bỏ mũ, móc, trăng và gạch của đ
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

/// Đặt thanh lên một nguyên âm: ơ và 4 ra ỡ
pub fn put_tone(c: char, t: u8) -> char {
    TONED
        .iter()
        .find(|x| x.1 == c)
        .and_then(|x| x.0.chars().nth(t as usize))
        .unwrap_or(c)
}

/// Tách "được" thành ("đươc", 5). None nếu có hai dấu thanh hoặc ký tự lạ.
pub fn parse(word: &str) -> Option<(String, u8)> {
    let mut base = String::with_capacity(word.len());
    let mut tone = 0;
    for c in word.chars() {
        if c.is_ascii_lowercase() || matches!(c, 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư' | 'đ') {
            base.push(c);
            continue;
        }
        let (vowel, t) = TONED
            .iter()
            .find_map(|(row, vowel)| Some((*vowel, row.chars().position(|x| x == c)?)))?;
        if tone > 0 {
            return None;
        }
        tone = t as u8;
        base.push(vowel);
    }
    Some((base, tone))
}

/// Số chữ của phụ âm đầu, tính cả qu và gi
pub fn onset_len(letters: &[char]) -> usize {
    match letters {
        ['q', 'u', ..] => 2,
        ['g', 'i', next, ..] if is_vowel(*next) && *next != 'ê' => 2,
        _ => letters
            .iter()
            .position(|c| is_vowel(*c))
            .unwrap_or(letters.len()),
    }
}

/// Vị trí đặt dấu thanh. new_style: hoà, thuý. Ngược lại: hòa, thúy.
pub fn tone_pos(letters: &[char], new_style: bool) -> Option<usize> {
    let start = onset_len(letters);
    let vowels = letters[start..].iter().take_while(|c| is_vowel(**c));
    let end = start + vowels.count();
    if start == end {
        return letters.iter().position(|c| is_vowel(*c));
    }
    // chữ có mũ, móc hay trăng thì mang thanh: tiếng, được
    if let Some(i) = (start..end).rfind(|&i| plain(letters[i]) != letters[i]) {
        return Some(i);
    }
    let has_coda = end < letters.len();
    Some(match letters[start..end] {
        [_] => start,
        [a, b] if !has_coda => {
            let open = matches!((a, b), ('o', 'a') | ('o', 'e') | ('u', 'y'));
            start + (new_style && open) as usize
        }
        _ => start + 1,
    })
}

/// Ghép lại âm tiết: ("đươc", 5) thành "được"
pub fn compose(base: &str, tone: u8, new_style: bool) -> String {
    if tone == 0 {
        return base.to_string();
    }
    let mut letters: Vec<char> = base.chars().collect();
    if let Some(i) = tone_pos(&letters, new_style) {
        letters[i] = put_tone(letters[i], tone);
    }
    letters.into_iter().collect()
}

/// Luật ghép phụ âm đầu, vần và thanh
pub struct Rules {
    rhymes: HashSet<&'static str>,
    rhymes_k: HashSet<&'static str>,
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
            rhymes_k: RHYMES_K.split(' ').collect(),
        }
    }

    /// 2: âm tiết chuẩn, 1: địa danh hoặc tiếng lóng đọc được, 0: không phải
    pub fn level(&self, base: &str, tone: u8) -> u8 {
        if base == "gi" {
            return 2;
        }
        let letters: Vec<char> = base.chars().collect();
        let split = onset_len(&letters);
        if split == letters.len() {
            return 0;
        }
        let onset: String = letters[..split].iter().collect();
        let rhyme: String = letters[split..].iter().collect();
        let (onset, rhyme) = (onset.as_str(), rhyme.as_str());

        // vần tắc chỉ đi với sắc và nặng
        let stop = rhyme.ends_with(['c', 'p', 't', 'k']) || rhyme.ends_with("ch");
        if stop && !matches!(tone, 1 | 5) {
            return 0;
        }
        let standard = onset.is_empty() || ONSETS.contains(&onset);
        let extra = ONSETS_EXTRA.contains(&onset);
        if self.rhymes_k.contains(rhyme) {
            return (standard || extra) as u8;
        }
        if !self.rhymes.contains(rhyme) {
            return 0;
        }
        if !standard {
            return extra as u8;
        }
        let first = letters[split];
        let front = matches!(plain(first), 'i' | 'e' | 'y');
        match onset {
            "k" | "gh" | "ngh" if !front => 1,
            "c" | "ng" if front => 0,
            "g" if front && first != 'i' => 0,
            _ => 2,
        }
    }
}
