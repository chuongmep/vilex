//! Phím đổi từ: tìm các cách hiểu khác của một từ và đổi sang cách kế tiếp.
use super::{bare, is_letter, string, Kind, Typer, Word};
use crate::engine::{Engine, Lang, Method};

/// Bỏ qua cách hiểu quá xa
const MAX_MARGIN: f32 = 23.95;
const MAX_CHOICES: usize = 8;
/// Đúng những phím đã gõ luôn nằm trong chừng này cách đầu
const RAW_WITHIN: usize = 3;

/// Từ đang xét nằm ở đâu: đang gõ, vừa gõ xong, hay một từ cũ mà con trỏ quay lại
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Current,
    Last,
    Old,
}

impl Typer {
    /// Phím thô của từ mà tiếng Nhật cần xét
    pub fn target_keys(&mut self) -> Option<String> {
        let (place, word) = self.take_target()?;
        let keys = word.keys();
        self.put_back(place, word);
        Some(keys)
    }

    /// Các cách hiểu khác của từ vừa gõ, từ hợp nhất tới ít hợp hơn, luôn có đúng những phím đã gõ
    pub fn choices(&mut self, engine: &Engine) -> Option<(Place, Word)> {
        self.method = engine.method;
        if self.method == Method::English {
            return None;
        }
        let ja = std::mem::take(&mut self.ja);
        let (place, mut word) = self.take_target()?;
        // trả từ về trước để ngữ cảnh đầy đủ, rồi mới tìm
        self.put_back(place, word.clone());
        self.fill_choices(engine, place, &mut word, ja);
        self.put_back(place, word.clone());
        Some((place, word))
    }

    /// Phím sửa duy nhất: đổi cả từ sang cách hiểu kế tiếp, hết vòng thì về như cũ. Trả về từ đã
    /// đổi
    pub fn switch(&mut self, engine: &mut Engine, pick: Option<usize>) -> Option<Word> {
        if self.kind != Kind::Vilex {
            return None;
        }
        let (place, mut word) = self.choices(engine)?;
        if word.choices.len() < 2 {
            return None;
        }
        word.pick = pick.unwrap_or(word.pick + 1) % word.choices.len();
        self.save();
        let text = word.choices[word.pick].clone();
        let (old_end, old_len) = (word.end(), word.out.len());
        self.put(&mut word, &text);
        self.pos = if self.pos >= old_end {
            self.pos + word.out.len() - old_len
        } else {
            word.end()
        };
        word.locked = true;
        if place == Place::Current {
            word.rest.clear();
        }
        engine.fix(&word.raw, &text);
        self.put_back(place, word.clone());
        if place == Place::Old {
            self.forget_words();
        }
        Some(word)
    }

    /// Từ mà phím đổi sẽ tác động, lấy ra khỏi chỗ của nó
    fn take_target(&mut self) -> Option<(Place, Word)> {
        let (start, end) = self.word_at_cursor();
        let (pos, text) = (self.pos, &self.text);
        let fits = |w: &mut Word| {
            (start == end || start == w.start) && text.get(w.start..w.end()) == Some(&w.out[..])
        };
        if self.cur.is_some() {
            if let Some(word) = self.cur.take_if(fits) {
                return Some((Place::Current, word));
            }
        } else if let Some(word) = self.last.take_if(|w| fits(w) && pos <= w.end() + 2) {
            return Some((Place::Last, word));
        }
        if start == end {
            return None;
        }
        let out = self.text[start..end].to_vec();
        let raw = self.keys_of(&string(&out));
        Some((Place::Old, Word::new(start, raw, String::new(), out, false)))
    }

    fn put_back(&mut self, place: Place, word: Word) {
        match place {
            Place::Current => self.cur = Some(word),
            Place::Last => self.last = Some(word),
            Place::Old => {}
        }
    }

    fn fill_choices(&self, engine: &Engine, place: Place, word: &mut Word, ja: Vec<String>) {
        if !word.choices.is_empty() {
            return;
        }
        let raw = word.keys();
        // từ cũ thì không biết người dùng đã gõ phím nào, nên bắt đầu từ chữ không dấu
        let typed = match place {
            Place::Old => bare(&word.text()),
            _ => raw.clone(),
        };
        let context = match place {
            Place::Current => self.context(),
            Place::Last => self.ctx.clone(),
            Place::Old => self.neighbours(word.start),
        };
        let alts = |keys: &str| {
            let done = Self::decode(engine, self.english, &context, &[(keys, "")]).pop();
            done.map(|t| t.alts).unwrap_or_default()
        };
        let mut found = alts(&typed);
        if raw != typed {
            found.extend(alts(&raw).into_iter().filter(|a| a.0 != raw));
        }
        let near = found.into_iter().filter(|a| a.2 < MAX_MARGIN).map(|a| a.0);
        let more = if word.ja.is_empty() { ja } else { vec![] };

        let mut choices = vec![word.text()];
        for text in word.ja.iter().cloned().chain(near).chain(more) {
            if !choices.contains(&text) {
                choices.push(text);
            }
        }
        if !choices.iter().take(RAW_WITHIN).any(|x| *x == typed) {
            choices.retain(|x| *x != typed);
            choices.insert(choices.len().min(RAW_WITHIN - 1), typed);
        }
        choices.truncate(MAX_CHOICES);
        word.choices = choices;
        word.pick = 0;
    }

    /// Hai từ đứng ngay trước một vị trí, đọc từ văn bản
    fn neighbours(&self, at: usize) -> Vec<(String, Lang)> {
        let mut found = vec![];
        let mut end = at;
        while found.len() < 2 && end > 0 && self.text[end - 1] == ' ' {
            let before = &self.text[..end - 1];
            let count = before.iter().rev().take_while(|c| is_letter(**c)).count();
            if count == 0 {
                break;
            }
            found.insert(0, (string(&before[before.len() - count..]), Lang::Vi));
            end -= count + 1;
        }
        found
    }
}
