//! Words made of a marked syllable and something after it, which no syllable list can hold: vàooo.
use super::{analyze::Keys, params::*, readings::readings, Candidate, Engine, Lang, Method};
use crate::model::UNKNOWN;
use crate::syl::plain;

/// Syllables that cost more than this to spell were typed in a very unusual order
const UNUSUAL_ORDER: f32 = 4.0;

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
        if self.model.en.contains_key(keys.low.as_str()) {
            return;
        }
        self.add_held_letter(keys, found);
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
            held.retain(|c| {
                let syllable = &c.text[..c.text.len() - tail.len()];
                last_letter(syllable) == Some(letter)
                    && (!looks_like_name || c.marks.digits > 0 || c.marks.letters > 1)
            });
            found.append(&mut held);
        }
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
