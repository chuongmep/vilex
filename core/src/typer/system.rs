//! Phần của lớp gõ dành cho bộ gõ hệ thống: mỗi phím trả về việc cần làm trên ứng dụng.
use super::{is_word, string, Typer};
use crate::engine::Engine;

/// Giữ tối đa chừng này ký tự để nhìn lại ngữ cảnh khi chạy như bộ gõ hệ thống
const KEEP: usize = 256;

/// Việc cần làm trên ứng dụng: xoá lùi bao nhiêu chữ rồi chèn gì
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub delete: usize,
    pub insert: String,
}

impl Edit {
    pub fn is_empty(&self) -> bool {
        self.delete == 0 && self.insert.is_empty()
    }

    /// Làm việc này trên phần cuối của một đoạn chữ
    pub fn apply(&self, text: &mut Vec<char>) {
        text.truncate(text.len().saturating_sub(self.delete));
        text.extend(self.insert.chars());
    }
}

impl Typer {
    /// Chỉ biết đuôi văn bản, không nhớ để hoàn tác
    pub fn tail() -> Typer {
        Typer::default()
    }

    /// Con trỏ đã đi chỗ khác: quên hết chữ xung quanh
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
        // từ quá dài: chốt nguyên như đang thấy, để trim bỏ được nó và split giao nó cho ứng dụng
        let too_long = |w: &super::Word| w.out.len() > super::MAX_WORD;
        if self.cur.as_ref().is_some_and(too_long) {
            self.drop_words();
            self.skip = true;
        }
        edit
    }

    /// Enter, Tab: chốt từ cuối rồi quên, phím đó để ứng dụng tự nhận
    pub fn edit_close(&mut self, engine: &mut Engine) -> Edit {
        let edit = self.edit(|t| {
            t.finish(engine, '\n');
            t.text.pop();
        });
        self.forget();
        edit
    }

    /// None: không biết phía trước là gì, để ứng dụng tự xoá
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

    /// Tách phần đã chắc chắn, cần giao cho ứng dụng, và phần còn sửa được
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

    /// Chạy f rồi so chữ trước và sau để biết ứng dụng phải sửa gì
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

    /// Bỏ bớt phần đầu văn bản, nhưng không bỏ từ nào còn sửa được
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
