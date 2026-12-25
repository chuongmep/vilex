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

    /// Does this to the end of a piece of text
    pub fn apply(&self, text: &mut Vec<char>) {
        text.truncate(text.len().saturating_sub(self.delete));
        text.extend(self.insert.chars());
    }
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
        self.skip = false;
        self.forget_words();
    }

    pub fn edit_key(&mut self, engine: &mut Engine, c: char) -> Edit {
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
        let edit = self.edit(|t| {
            t.finish(engine, '\n');
            t.text.pop();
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
        Some(self.edit(|t| t.backspace()))
    }

    pub fn edit_switch(&mut self, engine: &mut Engine) -> Option<Edit> {
        let mut done = false;
        let edit = self.edit(|t| done = t.switch(engine, None).is_some());
        done.then_some(edit)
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
        }
    }
}
