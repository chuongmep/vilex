//! Shorthand: short words the user defined, such as vn, give longer text when the word ends.
use super::{bare, string, Typer, Word};
use crate::engine::Lang;

/// Only these end a shorthand word. Others, such as @ / _ ( and =, mean code or an address
const ENDS: &str = " \n\t\u{a0},.;:!?)…";

/// The text for this word, in the same case: Vn gives Việt Nam and VN gives VIỆT NAM.
/// Text with symbols, such as an address, never changes its case, so there the word must match exactly
fn expand(list: &[(String, String)], typed: &str) -> Option<String> {
    if let Some((_, text)) = list.iter().find(|(short, _)| short == typed) {
        return Some(text.clone());
    }
    let low = typed.to_lowercase();
    let (_, text) = list.iter().find(|(short, _)| *short == low)?;
    let is_prose = |c: char| c.is_alphanumeric() || " ,-".contains(c);
    let mut letters = typed.chars().filter(|c| c.is_alphabetic());
    if !text.chars().all(is_prose) || !letters.next()?.is_uppercase() {
        return None;
    }
    let rest: Vec<char> = letters.collect();
    if rest.iter().all(|c| c.is_lowercase()) {
        let mut chars = text.chars();
        let first = chars.next()?;
        return Some(first.to_uppercase().chain(chars).collect());
    }
    let capitals = rest.iter().all(|c| c.is_uppercase());
    capitals.then(|| text.to_uppercase())
}

impl Typer {
    /// The word that just ended is shorthand: puts the longer text there. The switch key gives the short word back
    pub(super) fn expand_shorthand(&mut self, word: &mut Word, keys: &str, sep: char) {
        if self.shorthand.is_empty() || word.code || !ENDS.contains(sep) {
            return;
        }
        // x.vn, /vn, "vn" and f(vn) are code. (vn) is text
        let before = self.text[..word.start].iter().rev();
        let stands_alone = before
            .skip_while(|c| **c == '(')
            .next()
            .is_none_or(|c| c.is_whitespace());
        // letters that the app already has cannot change
        if !stands_alone || word.start < self.sent + self.given {
            return;
        }
        let shown = word.text();
        let found = expand(&self.shorthand, keys).or_else(|| expand(&self.shorthand, &shown));
        let Some(text) = found.filter(|text| *text != shown) else {
            return;
        };
        self.put(word, &text);
        word.lang = if text.is_ascii() {
            Lang::Neutral
        } else {
            Lang::Vi
        };
        word.locked = true;
        word.shorthand = vec![text, shown];
        if !word.shorthand.iter().any(|choice| choice == keys) {
            word.shorthand.push(keys.into());
        }
    }

    /// The word being typed may still become shorthand
    pub(super) fn may_be_shorthand(&self, word: &Word) -> bool {
        if self.shorthand.is_empty() {
            return false;
        }
        // kd may go on to kđ, so marks do not count
        let plain = |text: &str| bare(text).to_lowercase();
        let (keys, shown) = (plain(&word.keys()), plain(&word.text()));
        let mut shorts = self.shorthand.iter().map(|(short, _)| plain(short));
        shorts.any(|short| short.starts_with(&keys) || short.starts_with(&shown))
    }

    /// The last two words of the longer text, as context for the next word
    pub(super) fn words_of_shorthand(&self, word: &Word) -> Vec<(String, Lang)> {
        let text = string(&word.out);
        if text.is_ascii() {
            return vec![];
        }
        let words: Vec<&str> = text.split(' ').collect();
        let last = &words[words.len().saturating_sub(2)..];
        let is_plain = |w: &&&str| !w.is_empty() && w.chars().all(char::is_alphabetic);
        let plain = last.iter().filter(is_plain);
        plain.map(|w| (w.to_string(), Lang::Vi)).collect()
    }
}
