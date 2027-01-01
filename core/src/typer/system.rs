//! The part of the typing layer for system input methods: each key returns what to do in the app.
use super::{is_word, string, Typer};
use crate::engine::Engine;

/// Keeps at most this many characters to look back at the context when running as a system input method
const KEEP: usize = 256;

/// What to do in the app: how many letters to delete, then what to insert
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub delete: usize,
    pub insert: String,
}

impl Edit {
    pub fn is_empty(&self) -> bool {
        self.delete == 0 && self.insert.is_empty()
    }

    /// This edit and then another, as one
    pub fn then(mut self, next: Edit) -> Edit {
        let kept = self.insert.chars().count().saturating_sub(next.delete);
        self.delete += next.delete.saturating_sub(self.insert.chars().count());
        self.insert = self.insert.chars().take(kept).collect();
        self.insert.push_str(&next.insert);
        self
    }

    /// Does this to the end of a piece of text
    pub fn apply(&self, text: &mut Vec<char>) {
        text.truncate(text.len().saturating_sub(self.delete));
        text.extend(self.insert.chars());
    }
}

/// How many letters at the start of this text no later key can change: consonants, but not d and w, which give đ and ư.
/// After the first letter s, f, r, x and j may be a tone typed too early, as bfa for bà. Only tr is one consonant
fn certain_start(text: &[char]) -> usize {
    let mut before = ' ';
    let certain = |c: &&char| {
        let low = c.to_ascii_lowercase();
        let before = std::mem::replace(&mut before, low);
        !is_word(low)
            || "bcghklmnpqtvz".contains(low)
            || "sfrxj".contains(low) && !is_word(before)
            || (before, low) == ('t', 'r')
    };
    text.iter().take_while(certain).count()
}

impl Typer {
    /// Only knows the end of the text, saves nothing for undo
    pub fn tail() -> Typer {
        Typer::default()
    }

    /// The cursor went somewhere else: forget all surrounding text
    pub fn forget(&mut self) {
        self.text.clear();
        self.pos = 0;
        self.sent = 0;
        self.given = 0;
        self.skip = false;
        self.forget_words();
    }

    /// An arrow key moves the cursor by one character. false: past the text Vilex knows
    pub fn step(&mut self, right: bool) -> bool {
        let to = if right {
            self.pos + 1
        } else {
            self.pos.wrapping_sub(1)
        };
        // before sent the app has the text already, and there is nothing to go back to
        if self.text.is_empty() || !(self.sent..=self.text.len()).contains(&to) {
            return false;
        }
        self.pos = to;
        true
    }

    /// The cursor stands where Vilex left off, so the next key goes on with the last word
    pub fn is_at_end(&self) -> bool {
        self.pos == self.text.len()
    }

    /// The word being typed ends at the cursor, so the next letter goes on with it
    pub fn is_in_word(&self) -> bool {
        self.cur.as_ref().is_some_and(|w| w.end() == self.pos)
    }

    /// The known text before the cursor
    pub fn before_cursor(&self) -> &[char] {
        &self.text[..self.pos]
    }

    /// Runs f as if the text ended at the cursor. An app only lets Vilex change what is before the cursor
    fn before_the_rest<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        // a word that the cursor left behind, also when it came to the end: a period after "và |" follows the space
        if !self.is_in_word() {
            self.cur = None;
        }
        if self.is_at_end() {
            return f(self);
        }
        let rest = self.text.split_off(self.pos);
        self.after = rest.iter().take_while(|c| is_word(**c)).collect();
        if self.last.as_ref().is_some_and(|w| w.end() > self.pos) {
            self.last = None;
            self.ctx.clear();
        }
        let result = f(self);
        self.after.clear();
        self.text.extend(rest);
        result
    }

    pub fn edit_key(&mut self, engine: &mut Engine, c: char) -> Edit {
        self.before_the_rest(|t| t.edit_key_at_end(engine, c))
    }

    fn edit_key_at_end(&mut self, engine: &mut Engine, c: char) -> Edit {
        self.trim();
        if self.skip && is_word(c) {
            self.insert(c);
            return Edit {
                delete: 0,
                insert: c.into(),
            };
        }
        self.skip = false;
        let edit = self.edit(|t| t.key(engine, c));
        // word too long: finish it exactly as shown, so that trim can drop it and split can hand it to the app
        let too_long = |w: &super::Word| w.out.len() > super::MAX_WORD;
        if self.cur.as_ref().is_some_and(too_long) {
            self.drop_words();
            self.skip = true;
        }
        edit
    }

    /// Enter, Tab: finish the last word and forget, the app gets the key itself
    pub fn edit_close(&mut self, engine: &mut Engine) -> Edit {
        let edit = self.before_the_rest(|t| {
            t.edit(|t| {
                t.finish(engine, '\n');
                t.text.pop();
                t.pos = t.text.len();
            })
        });
        self.forget();
        edit
    }

    /// None: what comes before is unknown, let the app delete by itself
    pub fn edit_backspace(&mut self) -> Option<Edit> {
        if self.pos <= self.sent {
            self.forget();
            return None;
        }
        Some(self.before_the_rest(|t| t.edit(|t| t.backspace())))
    }

    pub fn edit_switch(&mut self, engine: &mut Engine) -> Option<Edit> {
        let mut done = false;
        let edit = self.edit(|t| done = t.switch(engine, None).is_some());
        done.then_some(edit)
    }

    /// The app has the text before the word at the cursor. The word itself may still change
    pub fn start_at_word(&mut self) {
        self.sent = 0;
        self.sent = self.word_at_cursor().0;
    }

    /// The text before the cursor that may still change
    pub fn still_open(&self) -> String {
        string(&self.text[self.sent.min(self.pos)..self.pos])
    }

    /// Splits off the part that is certain and goes to the app, from the part that can still change
    pub fn split(&mut self) -> (String, String) {
        let end = self.text.len();
        let from = match (&self.last, &self.cur) {
            (Some(last), Some(_)) => last.first(),
            (Some(last), None) if end <= last.end() + 2 => last.first(),
            (_, Some(cur)) => cur.first(),
            _ => end,
        };
        let from = from.max(self.sent);
        let ready = string(&self.text[self.sent..from]);
        self.sent = from;
        (ready, string(&self.text[from..]))
    }

    /// Like split, but hands over the first consonants of the last words as well. They stay the same whatever comes next,
    /// so an app that waits for a single key gets it: q in less. Do not mix with split
    pub fn hand_over(&mut self) -> (String, String) {
        let before = self.sent;
        let (_, rest) = self.split();
        let rest: Vec<char> = rest.chars().collect();
        // deleting may have taken letters of the app back
        let had = (before + self.given).min(self.text.len());
        // shorthand replaces every letter of a word, the first ones too
        let certain = match (&self.last, &self.cur) {
            (Some(last), _) if !last.shorthand.is_empty() => 0,
            (_, Some(cur)) if self.may_be_shorthand(cur) => cur.first().saturating_sub(self.sent),
            _ => rest.len(),
        };
        let to = (self.sent + certain_start(&rest).min(certain)).max(had);
        self.given = to - self.sent;
        (string(&self.text[had..to]), string(&self.text[to..]))
    }

    /// Runs f, then compares the text before and after to see what the app must change
    fn edit(&mut self, f: impl FnOnce(&mut Self)) -> Edit {
        let old = self.text.clone();
        f(self);
        let pairs = old.iter().zip(&self.text);
        let same = pairs.take_while(|(a, b)| a == b).count();
        Edit {
            delete: old.len() - same,
            insert: string(&self.text[same..]),
        }
    }

    /// Drops the start of the text, but no word that can still change
    fn trim(&mut self) {
        if self.text.len() < 2 * KEEP {
            return;
        }
        let words = self.last.iter().chain(&self.cur);
        let first = words.map(|w| w.first()).min().unwrap_or(self.text.len());
        let cut = (self.text.len() - KEEP).min(first);
        self.text.drain(..cut);
        self.pos -= cut;
        self.sent = self.sent.saturating_sub(cut);
        for word in self.last.iter_mut().chain(&mut self.cur) {
            word.start -= cut;
            word.opened.take_if(|opened| opened.from < cut);
            if let Some(opened) = &mut word.opened {
                opened.from -= cut;
            }
        }
    }
}
