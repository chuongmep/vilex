//! Vietnamese syllables: onset + rhyme + tone. The rhyme list comes from the project's old core.
use std::collections::HashSet;

pub const ONSETS: [&str; 27] = [
    "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh",
    "p", "ph", "r", "s", "t", "th", "tr", "v", "x", "qu",
];
/// Onsets of place names, ethnic group names and slang: Krông, Đrăk, Kpăng, zậy, dzũng, Pleiku, Hmông.
pub const ONSETS_EXTRA: [&str; 21] = [
    "kr", "đr", "br", "pl", "hr", "sr", "kl", "bl", "hm", "z", "j", "w", "f", "gr", "dr", "ch'",
    "st", "cr", "pr", "kp", "dz",
];
/// paper/experiments/information.py reads this line directly
pub const RHYMES: &str = "a ac ach ai am an ang anh ao ap at au ay ăc ăm ăn ăng ăp ăt âc âm ân âng âp ât âu ây e ec em en eng eo ep et ê êch êm ên ênh êp êt êu i ia ich im in inh ip it iu iêc iêm iên iêng iêp iêt iêu yêm yên yêng yêt yêu o oc oi om on ong op ot oa oac oach oai oam oan oang oanh oao oap oat oay oăc oăm oăn oăng oăt oe oen oeo oet ooc oong ô ôc ôi ôm ôn ông ôp ôt ơ ơi ơm ơn ơp ơt u ua uc ui um un ung up ut uân uâng uât uây uê uêch uênh uơ uôc uôi uôm uôn uông uôt uy uya uych uyn uynh uyp uyt uyu uyên uyêt ư ưa ưc ưi ưm ưn ưng ưt ưu ươc ươi ươm ươn ương ươp ươt ươu y yt ynh ych";
/// Rhymes ending in k in Central Highlands place names: Đắk Lắk, Búk.
pub const RHYMES_K: &str = "ăk âk ak uk ôk ok êk ek ik ưk";

/// Each vowel with six tones: ngang, sắc, huyền, hỏi, ngã, nặng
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

/// Removes the circumflex, horn, breve and the bar of đ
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

/// Puts a tone on a vowel: ơ and 4 give ỡ
pub fn put_tone(c: char, t: u8) -> char {
    TONED
        .iter()
        .find(|x| x.1 == c)
        .and_then(|x| x.0.chars().nth(t as usize))
        .unwrap_or(c)
}

/// Splits "được" into ("đươc", 5). None if there are two tones or an unknown character.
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

/// Number of letters in the onset, counting qu and gi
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

/// Where the tone mark goes. new_style: hoà, thuý. Otherwise: hòa, thúy.
pub fn tone_pos(letters: &[char], new_style: bool) -> Option<usize> {
    let start = onset_len(letters);
    let vowels = letters[start..].iter().take_while(|c| is_vowel(**c));
    let end = start + vowels.count();
    if start == end {
        return letters.iter().position(|c| is_vowel(*c));
    }
    // a letter with a circumflex, horn or breve carries the tone: tiếng, được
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

/// Joins a syllable again: ("đươc", 5) becomes "được"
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

/// Rules for combining onset, rhyme and tone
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

    /// 2: standard syllable, 1: readable place name or slang, 0: not a syllable
    pub fn level(&self, base: &str, tone: u8) -> u8 {
        if base == "gi" {
            return 2;
        }
        // the only word with the rhyme ic, the sound of a hiccup: hịc
        if base == "hic" {
            return matches!(tone, 1 | 5) as u8;
        }
        let letters: Vec<char> = base.chars().collect();
        let split = onset_len(&letters);
        if split == letters.len() {
            return 0;
        }
        let onset: String = letters[..split].iter().collect();
        let rhyme: String = letters[split..].iter().collect();
        let (onset, rhyme) = (onset.as_str(), rhyme.as_str());

        // stop rhymes only go with sắc and nặng
        let stop = rhyme.ends_with(['c', 'p', 't', 'k']) || rhyme.ends_with("ch");
        // place names are also written without a tone: Đăk Lăk, Đrăk. Only after đ, because English has
        // hawk
        let place = tone == 0 && onset.starts_with('đ') && rhyme == "ăk";
        if stop && !place && !matches!(tone, 1 | 5) {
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
