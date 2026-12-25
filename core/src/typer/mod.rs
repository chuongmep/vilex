//! Lớp gõ: nhận phím, trả về chữ và vị trí con trỏ. Trang web, Windows, macOS và Linux dùng chung.
//! Không gọi hệ điều hành nên kiểm thử được ở đâu cũng được.
//!
//! - mod.rs lo việc gõ, chốt từ và xoá lùi
//! - choices.rs lo phím đổi từ
//! - system.rs đổi kết quả thành việc cần làm cho bộ gõ hệ thống
//! - word.rs là một từ, và các hàm nhỏ xét ký tự
mod choices;
mod system;
mod word;

pub use choices::Place;
pub use system::Edit;
pub use word::{is_word, Word};

use crate::engine::{to_keys, Context, Engine, Lang, Method, Token};
use crate::sim;
use crate::syl::parse;
use std::collections::BTreeSet;
use word::{after_dot, bare, has_tone, is_letter, looks_like_code, string, AfterDot, BeforeDot};

/// Đã viết tiếng Anh từ mức này thì chờ hết từ mới thêm dấu
const CALM: u8 = 3;
const MAX_UNDO: usize = 200;
/// Từ dài hơn chừng này thì thôi đoán: không từ thật nào dài vậy, mà mỗi phím lại phải đoán lại cả
/// từ.
/// Giữ một phím trong game vài phút là ra từ hàng nghìn chữ, và Windows gỡ hook bàn phím nào trả
/// lời chậm
const MAX_WORD: usize = 64;
/// Từ Anh hay gặp hơn mức này thì không bị đổi sang tiếng Nhật
const COMMON_ENGLISH: f32 = 13.0;
/// Đuôi tệp và mã trùng phím với một chữ Việt mà từ điển Anh không có, hoặc ít gặp: 1.exe, 2.tif
const CODE_ENDINGS: [&str; 4] = ["aif", "eof", "exe", "tif"];

/// Vilex là kiểu mới. Telex và VNI là luật cũ, dùng để so
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Vilex,
    Telex,
    Vni,
}

#[derive(Default)]
pub struct Typer {
    pub kind: Kind,
    pub text: Vec<char>,
    pub pos: usize,
    /// từ đang gõ và từ vừa gõ xong
    pub cur: Option<Word>,
    pub last: Option<Word>,
    /// các từ trước last
    ctx: Vec<(String, Lang)>,
    /// kiểu gõ của bộ đoán chữ ở phím gần nhất
    method: Method,
    /// đang viết tiếng Anh được bao lâu, giữ qua dấu câu
    english: u8,
    /// None: không nhớ để hoàn tác
    undo: Option<Vec<(Vec<char>, usize)>>,
    /// phần trước mốc này đã giao hẳn cho ứng dụng, không sửa lại được (chỉ IBus dùng)
    sent: usize,
    /// các cách viết tiếng Nhật của từ sắp chốt, do nơi gọi đưa vào
    pub ja: Vec<String>,
    /// đang ở giữa một từ quá dài: chữ đi thẳng, không đoán, tới hết từ
    skip: bool,
}

/// Dấu câu đứng ngay sau cho biết từ vừa gõ là mã.
/// max-width, max(a, b): từ mượn dính liền với dấu của mã thì để nguyên phím
fn marks_code(engine: &Engine, sep: char, keys: &str) -> bool {
    match sep {
        '@' | '_' | '\\' => true,
        '-' | '(' | '[' | '=' => engine.is_loan(keys),
        _ => false,
    }
}

/// Phím gồm đúng các chữ cái và dấu của chữ này, bằng Telex hoặc VNI, theo thứ tự nào cũng được.
/// params ra phấm hay dirs ra dí là đoán xa, trong mã thì không nhận
fn spells(keys: &str, text: &str) -> bool {
    let set = |s: &str| s.chars().collect::<BTreeSet<char>>();
    [false, true]
        .iter()
        .any(|vni| set(&to_keys(text, *vni)) == set(keys))
}

// ---- cho ô nhập
impl Typer {
    /// Cho ô nhập có con trỏ tự do và hoàn tác
    pub fn new(kind: Kind) -> Typer {
        Typer {
            kind,
            undo: Some(vec![]),
            ..Typer::default()
        }
    }

    /// Ô nhập vừa đổi chữ hoặc đổi chỗ con trỏ mà không qua bộ gõ
    pub fn set(&mut self, text: Vec<char>, pos: usize) {
        if text != self.text || pos != self.pos {
            self.pos = pos.min(text.len());
            self.text = text;
            self.forget_words();
        }
    }

    pub fn undo(&mut self) {
        if let Some((text, pos)) = self.undo.as_mut().and_then(|u| u.pop()) {
            self.text = text;
            self.pos = pos;
            self.forget_words();
        }
    }

    /// Nhớ chữ đang có để hoàn tác
    pub fn save(&mut self) {
        let Some(undo) = &mut self.undo else { return };
        if undo.last().is_some_and(|(text, _)| *text == self.text) {
            return;
        }
        undo.push((self.text.clone(), self.pos));
        if undo.len() > MAX_UNDO {
            undo.remove(0);
        }
    }

    pub fn forget_words(&mut self) {
        self.english = 0;
        self.drop_words();
    }

    /// Như forget_words, nhưng vẫn nhớ là đang viết tiếng Anh
    fn drop_words(&mut self) {
        self.cur = None;
        self.last = None;
        self.ctx.clear();
    }
}

// ---- gõ
impl Typer {
    pub fn key(&mut self, engine: &mut Engine, c: char) {
        if !is_word(c) {
            return self.finish(engine, c);
        }
        // giữa một từ quá dài: chữ vào thẳng, không đoán lại cả từ (xem MAX_WORD)
        let (start, end) = self.word_at_cursor();
        if end - start >= MAX_WORD {
            self.save();
            self.drop_words();
            return self.insert(c);
        }
        self.letter(engine, c)
    }

    fn insert(&mut self, c: char) {
        self.text.insert(self.pos, c);
        self.pos += 1;
    }

    /// Thay chữ của một từ, cả trong văn bản
    fn put(&mut self, word: &mut Word, out: &str) {
        let new: Vec<char> = out.chars().collect();
        self.text
            .splice(word.start..word.end(), new.iter().copied());
        word.out = new;
    }

    /// words: (phím thô, chữ đã chốt hoặc rỗng).
    /// english: đã viết tiếng Anh được bao lâu, xem Engine::english_streak.
    /// Từ 2 trở lên thì coi như vẫn trong đoạn tiếng Anh
    fn decode(
        engine: &Engine,
        english: u8,
        before: &[(String, Lang)],
        words: &[(&str, &str)],
    ) -> Vec<Token> {
        let mut context = Context::default();
        if english > 1 {
            context.lang = Lang::En;
            context.english_run = english;
        }
        for (text, lang) in before {
            context = engine.push(context, &Token::settled(text.clone(), *lang));
        }
        let (raw, locked): (Vec<&str>, Vec<&str>) = words.iter().copied().unzip();
        engine.decode(&raw, &locked, context)
    }

    /// Hai từ ngay trước từ đang gõ
    fn context(&self) -> Vec<(String, Lang)> {
        let mut words = self.ctx.clone();
        if let Some(last) = self.last.as_ref().filter(|w| w.joined) {
            words.push((last.text(), last.lang));
        }
        words.split_off(words.len().saturating_sub(2))
    }

    fn keys_of(&self, text: &str) -> String {
        if text.is_ascii() {
            return text.to_string();
        }
        to_keys(text, self.kind == Kind::Vni || self.method == Method::Vni)
    }

    /// Đầu và cuối của từ có con trỏ, không lấn vào phần đã giao cho ứng dụng
    fn word_at_cursor(&self) -> (usize, usize) {
        let before = &self.text[self.sent.min(self.pos)..self.pos];
        let after = &self.text[self.pos..];
        let left = before.iter().rev().take_while(|c| is_word(**c)).count();
        let right = after.iter().take_while(|c| is_word(**c)).count();
        (self.pos - left, self.pos + right)
    }

    /// Bắt đầu một từ, hoặc quay lại một từ tại con trỏ
    fn open(&mut self, engine: &Engine) -> Word {
        let (start, end) = self.word_at_cursor();
        let run = self.text[..start]
            .iter()
            .rev()
            .take_while(|c| !c.is_whitespace())
            .count();
        let from = start - run;
        let run = &self.text[from..start];
        let code = looks_like_code(run);
        // chữ đã có dấu thì không phải mã, cứ gõ tiếp như một từ thường
        let marked = !self.text[start..end].iter().all(char::is_ascii);
        let dot = if code && self.kind == Kind::Vilex && self.method != Method::English {
            after_dot(run)
        } else {
            AfterDot::No
        };
        let before = start.checked_sub(1).map(|i| self.text[i]);
        if let Some(mut last) = self.last.take() {
            let touching = last.end() + 1 == start;
            if code && touching && last.text() != last.raw && before != Some('/') {
                // "tôi@" hoá ra là địa chỉ: trả lại phím thô
                let (raw, text) = (last.raw.clone(), last.text());
                let (after, inside) = (self.text.len() - start, self.pos - start);
                self.put(&mut last, &raw);
                self.show_before_dot(&mut last, true);
                let start = self.text.len() - after;
                self.pos = start + inside;
                let mut word = Word::new(start, String::new(), String::new(), vec![], code);
                if dot != AfterDot::No {
                    // học.rồi: chữ trước có dấu, và không phải từ Anh trùng phím như os.path
                    let english = engine.model.en.contains_key(raw.to_lowercase().as_str());
                    word.after_dot = if !text.is_ascii() && !english {
                        AfterDot::Likely
                    } else {
                        after_dot(&self.text[from..start])
                    };
                    word.before_dot = Some(BeforeDot {
                        raw,
                        text,
                        shows_raw: true,
                    });
                }
                return word;
            }
            if last.joined && touching && before == Some(' ') {
                self.last = Some(last);
            } else if end > start || before != Some(' ') {
                self.ctx.clear();
            }
        }
        let code = (code && (dot == AfterDot::No || !marked)) || self.method == Method::English;
        let left = string(&self.text[start..self.pos]);
        let right = string(&self.text[self.pos..end]);
        let toned = !code && has_tone(&left);
        let (raw, rest) = if code {
            (left, right)
        } else {
            (self.keys_of(&left), self.keys_of(&right))
        };
        let mut word = Word::new(start, raw, rest, self.text[start..end].to_vec(), code);
        word.toned = toned;
        if code {
            word.after_dot = dot;
        }
        word
    }

    /// Từ trước dấu chấm theo từ sau: tooi.com thì về phím thô, học.rồi thì lấy lại chữ có dấu
    fn show_before_dot(&mut self, word: &mut Word, code: bool) {
        let Some(before) = word.before_dot.as_mut().filter(|b| b.shows_raw != code) else {
            return;
        };
        let (old, new) = if code {
            (&before.text, &before.raw)
        } else {
            (&before.raw, &before.text)
        };
        let end = word.start - 1;
        let Some(start) = end.checked_sub(old.chars().count()) else {
            return;
        };
        if start < self.sent || string(&self.text[start..end]) != *old {
            return;
        }
        self.text.splice(start..end, new.chars());
        word.start = start + new.chars().count() + 1;
        before.shows_raw = code;
    }

    /// Phím sau dấu chấm có ra trọn một chữ Việt không. Còn lẫn được với từ Anh, tên miền hay mã
    /// thì coi là mã
    fn is_vietnamese_after_dot(&self, engine: &Engine, word: &Word) -> bool {
        let keys = word.keys();
        let low = keys.to_lowercase();
        let low = low.trim_matches('\'');
        let done = Self::decode(engine, self.english, &self.context(), &[(&keys, "")]).pop();
        let Some(token) = done.filter(|t| t.lang == Lang::Vi) else {
            return false;
        };
        let text = token.text.to_lowercase();
        let text = text.trim_matches('\'');
        if CODE_ENDINGS.contains(&low) || low.len() < 3 || !spells(low, text) {
            return false;
        }
        let english = engine.model.en.get(low);
        let likely = word.after_dot == AfterDot::Likely;
        let standard = parse(text).is_some_and(|(base, tone)| engine.rules.level(&base, tone) == 2);
        match (token.marks.typed(), likely) {
            (0, _) | (1, false) => false,
            (1, true) => standard && english.is_none(),
            (_, false) => standard && token.marks.is_full() && english.is_none(),
            // hoof cũng là từ Anh, nhưng TP.Hoof thì phải là Hồ
            (_, true) => english.is_none_or(|cost| *cost >= COMMON_ENGLISH),
        }
    }

    /// Từ đang gõ nếu con trỏ vẫn ở trong nó, không thì mở từ mới
    fn current_or_open(&mut self, engine: &Engine) -> Word {
        let pos = self.pos;
        let fits = |w: &Word| {
            if w.rest.is_empty() {
                w.end() == pos
            } else {
                w.start <= pos
            }
        };
        match self.cur.take().filter(fits) {
            Some(word) => word,
            None => {
                self.save();
                self.open(engine)
            }
        }
    }

    fn letter(&mut self, engine: &Engine, key: char) {
        self.method = engine.method;
        let mut word = self.current_or_open(engine);
        if word.locked {
            word.locked = false;
            let after_dot = std::mem::replace(&mut word.after_dot, AfterDot::No);
            if word.text() == word.keys() {
                word.code = true;
            } else {
                word.code &= after_dot == AfterDot::No;
                word.raw = self.keys_of(&word.text());
                word.toned = has_tone(&word.text());
            }
        }
        word.push_key(key);
        if word.after_dot != AfterDot::No {
            word.code = !self.is_vietnamese_after_dot(engine, &word);
            let code = word.code;
            self.show_before_dot(&mut word, code);
        }
        word.choices.clear();
        word.kept = false;
        let (show, guess) = self.preview(engine, &word);
        word.guess = guess;
        self.put(&mut word, &show);
        let after = if word.rest.is_empty() {
            0
        } else {
            let vni = self.method == Method::Vni;
            sim::classic(&word.rest, vni, false, &engine.rules)
                .chars()
                .count()
        };
        self.pos = word.start + word.out.len().saturating_sub(after);
        self.cur = Some(word);
    }

    /// Chữ hiện ra khi đang gõ dở, và chữ sẽ ra khi hết từ.
    /// Chỉ áp những dấu đã gõ, phần đoán chờ tới khi hết từ
    fn preview(&self, engine: &Engine, word: &Word) -> (String, String) {
        let keys = word.keys();
        if word.code {
            return (keys.clone(), keys);
        }
        if self.kind != Kind::Vilex {
            let show = self.classic(engine, &keys, false);
            return (show.clone(), show);
        }
        let done = Self::decode(engine, self.english, &self.context(), &[(&keys, "")]).pop();
        let Some(token) = done else {
            return (keys.clone(), keys);
        };
        // giữa đoạn tiếng Anh thì chờ hết từ mới thêm dấu, để ther không nhảy thành thẻ rồi lại
        // thành there
        let only_guessed =
            token.lang == Lang::Vi && token.marks.mark_keys() == 0 && keys.is_ascii();
        let show = if self.english < CALM && !only_guessed {
            token.text.clone()
        } else {
            keys
        };
        (show, token.text)
    }

    fn classic(&self, engine: &Engine, keys: &str, check: bool) -> String {
        sim::classic(keys, self.kind == Kind::Vni, check, &engine.rules)
    }

    /// Hết một từ: chốt từ đó, và được sửa lại đúng một từ ngay trước nó
    pub fn finish(&mut self, engine: &mut Engine, sep: char) {
        let ja = std::mem::take(&mut self.ja);
        if let Some(word) = self.cur.take() {
            self.settle(engine, word, sep, ja);
        }
        self.insert(sep);
        if let Some(last) = &mut self.last {
            last.joined = sep == ' ' && last.end() + 1 == self.pos;
            if !last.joined {
                self.ctx.clear();
            }
        }
    }

    fn settle(&mut self, engine: &mut Engine, mut word: Word, sep: char, ja: Vec<String>) {
        let previous = self.last.take().filter(|w| w.joined);
        let keys = word.keys();
        let code_after = marks_code(engine, sep, &keys);
        if self.kind != Kind::Vilex {
            if !word.code {
                let text = self.classic(engine, &keys, true);
                self.put(&mut word, &text);
            }
            word.lang = Lang::Neutral;
        } else if word.code || code_after {
            if code_after && !word.locked {
                self.put(&mut word, &keys);
                self.show_before_dot(&mut word, true);
            }
            word.lang = Lang::En;
            if let Some(previous) = previous {
                self.ctx.push((previous.text(), previous.lang));
            }
        } else {
            // vừa xoá lùi: phím thô suy ra từ chữ còn lại có thể không thành âm tiết nào (ddaaf),
            // nên giữ đúng chữ có dấu đang thấy.
            // Chữ đang thấy mà chính là phím thô (gõ dư q rồi xoá: tooi) thì vẫn giải mã như thường
            if word.kept && word.text() != keys {
                word.locked = true;
            }
            if let Some(token) = self.decode_with_previous(engine, &mut word, previous, &keys) {
                self.accept(engine, &mut word, token, &keys, ja);
            }
        }
        if !word.code {
            self.english = engine.english_streak(self.english, &word.text(), word.lang);
        }
        self.pos = word.end();
        word.raw = keys;
        word.rest.clear();
        word.choices.clear();
        self.last = Some(word);
        let old = self.ctx.len().saturating_sub(2);
        self.ctx.drain(..old);
    }

    /// Đoán từ này cùng từ ngay trước, sửa luôn từ trước nếu cần
    fn decode_with_previous(
        &mut self,
        engine: &mut Engine,
        word: &mut Word,
        previous: Option<Word>,
        keys: &str,
    ) -> Option<Token> {
        let lock = if word.locked {
            word.text()
        } else {
            String::new()
        };
        let Some(mut previous) = previous else {
            return Self::decode(engine, self.english, &[], &[(keys, &lock)]).pop();
        };
        let old = previous.text();
        let free = !previous.locked && !previous.code;
        let previous_lock = if free { "" } else { old.as_str() };
        let pair = [(previous.raw.as_str(), previous_lock), (keys, &lock)];
        let mut tokens = Self::decode(engine, self.english, &self.ctx, &pair);
        if free && tokens[0].text != old {
            let old_len = previous.out.len();
            self.put(&mut previous, &tokens[0].text);
            word.start = word.start + previous.out.len() - old_len;
        }
        engine.learn(&tokens[0]);
        self.ctx.push((previous.text(), tokens[0].lang));
        tokens.pop()
    }

    /// Nhận chữ bộ đoán đưa ra, trừ khi từ này là tiếng Nhật
    fn accept(
        &mut self,
        engine: &Engine,
        word: &mut Word,
        token: Token,
        keys: &str,
        ja: Vec<String>,
    ) {
        word.lang = token.lang;
        let english = engine.model.en.get(keys.to_lowercase().as_str());
        let common = english.is_some_and(|c| *c < COMMON_ENGLISH);
        let mut text = token.text;
        if token.lang == Lang::En && !common && !word.locked && !ja.is_empty() {
            text = ja[0].clone();
            word.ja = ja;
            word.locked = true;
        }
        self.put(word, &text);
    }

    pub fn backspace(&mut self) {
        if self.pos == 0 {
            return;
        }
        match self.cur.take() {
            Some(word) if word.end() == self.pos && word.rest.is_empty() => {
                return self.shorten(word);
            }
            Some(_) => {}
            None => {
                // xoá dấu cách sau từ vừa gõ: quay lại gõ tiếp từ đó
                let pos = self.pos;
                let just_after = |w: &mut Word| w.joined && w.end() + 1 == pos;
                if let Some(last) = self.last.take_if(just_after) {
                    self.remove_before_cursor();
                    self.cur = Some(last);
                    return;
                }
            }
        }
        self.save();
        self.remove_before_cursor();
        self.forget_words();
    }

    fn remove_before_cursor(&mut self) {
        self.pos -= 1;
        self.text.remove(self.pos);
    }

    /// Bỏ chữ cuối của từ đang gõ
    fn shorten(&mut self, mut word: Word) {
        self.remove_before_cursor();
        word.out.pop();
        let text = word.text();
        if word.after_dot != AfterDot::No {
            // chữ còn dấu thì từ đây là một từ thường, hết dấu thì xét lại từ đầu
            word.code = text.is_ascii();
            if !word.code {
                word.after_dot = AfterDot::No;
            }
        }
        word.toned = !word.code && has_tone(&text);
        word.raw = if word.code {
            text.clone()
        } else {
            self.keys_of(&text)
        };
        word.guess = text;
        word.locked = false;
        word.kept = !word.code;
        word.choices.clear();
        if !word.out.is_empty() {
            self.cur = Some(word);
        }
    }
}

/// Gõ thử một chuỗi phím: < là xoá lùi, ^ là chạm Shift
pub fn simulate(engine: &mut Engine, kind: Kind, keys: &str) -> String {
    engine.reset();
    let mut typer = Typer::new(kind);
    for c in keys.chars() {
        match c {
            '<' => typer.backspace(),
            '^' => {
                typer.switch(engine, None);
            }
            c => typer.key(engine, c),
        }
    }
    string(&typer.text)
}
