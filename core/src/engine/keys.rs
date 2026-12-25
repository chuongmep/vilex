//! Turns marked text back into raw keys.
use super::Method;
use crate::syl::{plain, TONED};

const TELEX_TONES: [char; 6] = [' ', 's', 'f', 'r', 'x', 'j'];
const VNI_TONES: [char; 6] = [' ', '1', '2', '3', '4', '5'];

/// The key for the circumflex, horn, breve or bar after a letter. None: the letter needs no mark key
pub(crate) fn mark_key(letter: char, vni: bool) -> Option<char> {
    match (letter, vni) {
        ('ă' | 'ơ' | 'ư', false) => Some('w'),
        ('â' | 'ê' | 'ô' | 'đ', false) => Some(plain(letter)),
        ('ă', true) => Some('8'),
        ('ơ' | 'ư', true) => Some('7'),
        ('â' | 'ê' | 'ô', true) => Some('6'),
        ('đ', true) => Some('9'),
        _ => None,
    }
}

/// Turns marked text back into raw keys, so that typing can go on in an older word:
/// "việ" becomes "vieej", or "vie65" with VNI
pub fn to_keys(text: &str, vni: bool) -> String {
    let mut keys = String::new();
    let mut tone = 0;
    for shown in text.chars() {
        let low = shown.to_lowercase().next().unwrap_or(shown);
        let mut letter = low;
        for (row, base) in TONED.iter() {
            if let Some(t) = row.chars().position(|c| c == low) {
                letter = *base;
                if t > 0 {
                    tone = t;
                }
                break;
            }
        }
        for key in [Some(plain(letter)), mark_key(letter, vni)]
            .into_iter()
            .flatten()
        {
            if shown.is_uppercase() {
                keys.extend(key.to_uppercase());
            } else {
                keys.push(key);
            }
        }
    }
    if tone > 0 {
        // in 'việt' the tone key still belongs to the word and goes before the closing quote
        let end = keys.trim_end_matches('\'').len();
        keys.insert(end, if vni { VNI_TONES } else { TELEX_TONES }[tone]);
    }
    keys
}

/// Splits off single quotes at both ends: 'việt' becomes ', việt and '. A quote between two letters belongs to the word:
/// don't. If there are only quotes, leave them alone
pub(super) fn split_quotes(word: &str) -> (&str, &str, &str) {
    let from_word = word.trim_start_matches('\'');
    let core = from_word.trim_end_matches('\'');
    if core.is_empty() {
        return ("", word, "");
    }
    let start = word.len() - from_word.len();
    (&word[..start], core, &from_word[core.len()..])
}

pub(super) fn is_tone_letter(c: char) -> bool {
    matches!(c, 's' | 'f' | 'r' | 'x' | 'j')
}

impl Method {
    /// In Telex digits are only digits, in VNI letters are only letters
    pub(super) fn accepts(self, key: char) -> bool {
        match self {
            Method::Telex => !key.is_ascii_digit(),
            Method::Vni => key.is_ascii_digit(),
            Method::Mix | Method::English => true,
        }
    }
}
