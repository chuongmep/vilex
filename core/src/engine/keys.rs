//! Đổi chữ đã có dấu về phím thô.
use super::Method;
use crate::syl::{plain, TONED};

const TELEX_TONES: [char; 6] = [' ', 's', 'f', 'r', 'x', 'j'];
const VNI_TONES: [char; 6] = [' ', '1', '2', '3', '4', '5'];

/// Phím dấu mũ, móc, trăng, gạch đi sau một chữ cái. None: chữ không cần phím dấu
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

/// Đưa chữ đã có dấu về phím thô, để quay lại sửa một từ cũ vẫn gõ tiếp được:
/// "việ" thành "vieej", kiểu VNI thì thành "vie65"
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
        // 'việt' thì phím thanh vẫn thuộc về chữ, đứng trước dấu nháy đóng
        let end = keys.trim_end_matches('\'').len();
        keys.insert(end, if vni { VNI_TONES } else { TELEX_TONES }[tone]);
    }
    keys
}

/// Tách dấu nháy đơn ở hai đầu: 'việt' thành ', việt và '. Dấu nháy giữa hai chữ cái thuộc về từ:
/// don't. Chỉ có dấu nháy thì để nguyên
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
    /// Telex thì số chỉ là số, VNI thì chữ chỉ là chữ
    pub(super) fn accepts(self, key: char) -> bool {
        match self {
            Method::Telex => !key.is_ascii_digit(),
            Method::Vni => key.is_ascii_digit(),
            Method::Mix | Method::English => true,
        }
    }
}
