//! Lớp gõ: nhận phím, trả về chữ và vị trí con trỏ. Trang web, Windows, macOS và Linux dùng chung.
//! Không gọi hệ điều hành nên kiểm thử được ở đâu cũng được.
use crate::engine::{to_keys, Ctx, Engine, Ev, Lang, Method, Tok};
use crate::{
    sim,
    syl::{plain, TONED},
};

/// Giữ tối đa chừng này ký tự để nhìn lại ngữ cảnh khi chạy như bộ gõ hệ thống
const CALM: u8 = 3;
const KEEP: usize = 256;
/// Bỏ qua cách hiểu quá xa
const MAX_MARGIN: f32 = 23.95;
const MAX_CHOICES: usize = 8;
const MAX_UNDO: usize = 200;
/// Từ dài hơn chừng này thì thôi đoán: không từ thật nào dài vậy, mà mỗi phím lại phải đoán lại cả từ.
/// Giữ một phím trong game vài phút là ra từ hàng nghìn chữ, và Windows gỡ hook bàn phím nào trả lời chậm
const MAX_WORD: usize = 64;

/// Vilex là kiểu mới. Telex và VNI là luật cũ, dùng để so
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kind {
    #[default]
    Vilex,
    Telex,
    Vni,
}

#[derive(Clone, Debug)]
pub struct Word {
    pub start: usize,
    /// phím thô trước con trỏ và sau con trỏ
    pub raw: String,
    pub rest: String,
    pub out: Vec<char>,
    /// chữ sẽ ra khi hết từ
    pub guess: String,
    pub lang: Lang,
    /// địa chỉ, đường dẫn, mã: để nguyên phím
    pub code: bool,
    /// raw suy ra từ chữ đã có dấu, phím thanh nằm cuối: chữ gõ thêm phải đứng trước phím đó
    toned: bool,
    /// người gõ đã tự chọn, máy không sửa nữa
    pub locked: bool,
    /// chỉ cách từ kế tiếp đúng một dấu cách, nên còn sửa lùi được
    pub joined: bool,
    /// vừa xoá lùi và chưa gõ thêm phím nào: hết từ thì giữ đúng chữ đang thấy, như đầ, trướ
    kept: bool,
    pub choices: Vec<String>,
    pick: usize,
    ja: Vec<String>,
}
impl Word {
    fn new(start: usize, raw: String, rest: String, out: Vec<char>, code: bool) -> Word {
        Word {
            start,
            raw,
            rest,
            out,
            guess: String::new(),
            lang: Lang::Neutral,
            toned: false,
            code,
            locked: false,
            joined: false,
            kept: false,
            choices: vec![],
            pick: 0,
            ja: vec![],
        }
    }
    pub fn end(&self) -> usize {
        self.start + self.out.len()
    }
    pub fn keys(&self) -> String {
        format!("{}{}", self.raw, self.rest)
    }
    pub fn text(&self) -> String {
        string(&self.out)
    }
}

/// Từ đang xét nằm ở đâu: đang gõ, vừa gõ xong, hay một từ cũ mà con trỏ quay lại
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Current,
    Last,
    Old,
}

/// Việc cần làm trên ứng dụng: xoá lùi bao nhiêu chữ rồi chèn gì
#[derive(Debug, PartialEq, Eq)]
pub struct Edit {
    pub delete: usize,
    pub insert: String,
}

#[derive(Default)]
pub struct Typer {
    pub kind: Kind,
    pub text: Vec<char>,
    pub pos: usize,
    pub cur: Option<Word>,
    pub last: Option<Word>,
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

fn is_mark(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}
fn is_letter(c: char) -> bool {
    c.is_alphabetic() || is_mark(c)
}
pub fn is_word(c: char) -> bool {
    is_letter(c) || c.is_ascii_digit() || c == '\''
}
fn string(v: &[char]) -> String {
    v.iter().collect()
}
fn has_tone(s: &str) -> bool {
    s.chars()
        .flat_map(char::to_lowercase)
        .any(|c| TONED.iter().any(|r| r.0.contains(c) && r.1 != c))
}
/// Bỏ hết dấu: "Đường" thành "Duong"
fn bare(s: &str) -> String {
    s.chars()
        .filter(|c| !is_mark(*c))
        .map(|c| {
            let low = c.to_lowercase().next().unwrap_or(c);
            let base = plain(
                TONED
                    .iter()
                    .find(|r| r.0.contains(low))
                    .map_or(low, |r| r.1),
            );
            if low == c {
                base
            } else {
                base.to_uppercase().next().unwrap_or(base)
            }
        })
        .collect()
}
/// Đoạn liền trước cho biết đang gõ địa chỉ, đường dẫn hay mã
fn looks_like_code(run: &[char]) -> bool {
    let n = run.len();
    let Some(&end) = run.last() else { return false };
    // tên miền rồi tới đường dẫn: x.vn/bai-viet
    let host = run.iter().position(|c| *c == '.').is_some_and(|i| {
        run[0].is_ascii_alphabetic()
            && run.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic())
            && run[i..].contains(&'/')
    });
    host || matches!(end, '@' | '_' | '\\' | '#')
        || run.windows(3).any(|w| w == [':', '/', '/'])
        || (n > 1 && run[0] == '/')
        || (end == '.' && n > 1 && run[n - 2] != '.')
        || (end == '/'
            && (run[0] == '/' || run.iter().any(|c| matches!(c, '.' | ':' | '~' | '\\'))))
}

impl Typer {
    /// Cho ô nhập có con trỏ tự do và hoàn tác
    pub fn new(kind: Kind) -> Typer {
        Typer {
            kind,
            undo: Some(vec![]),
            ..Typer::default()
        }
    }
    /// Cho bộ gõ hệ thống: chỉ biết đuôi văn bản, không nhớ để hoàn tác
    pub fn tail() -> Typer {
        Typer::default()
    }

    // ---- cho ô nhập
    /// Ô nhập vừa đổi chữ hoặc đổi chỗ con trỏ mà không qua bộ gõ
    pub fn set(&mut self, text: Vec<char>, pos: usize) {
        if text != self.text || pos != self.pos {
            self.pos = pos.min(text.len());
            self.text = text;
            self.forget_words();
        }
    }
    pub fn undo(&mut self) {
        if let Some((t, p)) = self.undo.as_mut().and_then(|u| u.pop()) {
            self.text = t;
            self.pos = p;
            self.forget_words();
        }
    }
    pub fn save(&mut self) {
        let Some(u) = &mut self.undo else { return };
        if u.last().map_or(true, |x| x.0 != self.text) {
            u.push((self.text.clone(), self.pos));
            if u.len() > MAX_UNDO {
                u.remove(0);
            }
        }
    }
    pub fn forget_words(&mut self) {
        self.english = 0;
        self.cur = None;
        self.last = None;
        self.ctx.clear();
    }

    // ---- cho bộ gõ hệ thống
    /// Con trỏ đã đi chỗ khác: quên hết chữ xung quanh
    pub fn forget(&mut self) {
        self.text.clear();
        self.pos = 0;
        self.sent = 0;
        self.skip = false;
        self.forget_words();
    }
    pub fn edit_key(&mut self, e: &mut Engine, c: char) -> Edit {
        self.trim();
        if self.skip && is_word(c) {
            self.text.insert(self.pos, c);
            self.pos += 1;
            return Edit {
                delete: 0,
                insert: c.into(),
            };
        }
        self.skip = false;
        let r = self.edit(|t| t.key(e, c));
        // từ quá dài: chốt nguyên như đang thấy, để trim bỏ được nó và split giao nó cho ứng dụng
        if self.cur.as_ref().is_some_and(|w| w.out.len() > MAX_WORD) {
            self.cur = None;
            self.last = None;
            self.ctx.clear();
            self.skip = true;
        }
        r
    }
    /// Enter, Tab: chốt từ cuối rồi quên, phím đó để ứng dụng tự nhận
    pub fn edit_close(&mut self, e: &mut Engine) -> Edit {
        let r = self.edit(|t| {
            t.finish(e, '\n');
            t.text.pop();
        });
        self.forget();
        r
    }
    /// None: không biết phía trước là gì, để ứng dụng tự xoá
    pub fn edit_backspace(&mut self) -> Option<Edit> {
        if self.pos <= self.sent {
            self.forget();
            return None;
        }
        Some(self.edit(|t| t.backspace()))
    }
    pub fn edit_switch(&mut self, e: &mut Engine) -> Option<Edit> {
        let mut done = false;
        let r = self.edit(|t| done = t.switch(e, None).is_some());
        done.then_some(r)
    }
    /// Tách phần đã chắc chắn, cần giao cho ứng dụng, và phần còn sửa được
    pub fn split(&mut self) -> (String, String) {
        let end = self.text.len();
        let from = match (&self.last, &self.cur) {
            (Some(l), Some(_)) => l.start,
            (Some(l), None) if end <= l.end() + 2 => l.start,
            (_, Some(c)) => c.start,
            _ => end,
        }
        .max(self.sent);
        let ready = string(&self.text[self.sent..from]);
        self.sent = from;
        (ready, string(&self.text[from..]))
    }
    fn edit(&mut self, f: impl FnOnce(&mut Self)) -> Edit {
        let old = self.text.clone();
        f(self);
        let same = old
            .iter()
            .zip(&self.text)
            .take_while(|(a, b)| a == b)
            .count();
        Edit {
            delete: old.len() - same,
            insert: string(&self.text[same..]),
        }
    }
    fn trim(&mut self) {
        if self.text.len() < 2 * KEEP {
            return;
        }
        let first = self
            .last
            .iter()
            .chain(&self.cur)
            .map(|w| w.start)
            .min()
            .unwrap_or(self.text.len());
        let cut = (self.text.len() - KEEP).min(first);
        self.text.drain(..cut);
        self.pos -= cut;
        self.sent = self.sent.saturating_sub(cut);
        for w in self.last.iter_mut().chain(&mut self.cur) {
            w.start -= cut;
        }
    }

    // ---- gõ
    pub fn key(&mut self, e: &mut Engine, c: char) {
        if !is_word(c) {
            return self.finish(e, c);
        }
        // giữa một từ quá dài: chữ vào thẳng, không đoán lại cả từ (xem MAX_WORD)
        let (start, end) = self.word_at_cursor();
        if end - start >= MAX_WORD {
            self.save();
            self.cur = None;
            self.last = None;
            self.ctx.clear();
            self.text.insert(self.pos, c);
            self.pos += 1;
            return;
        }
        self.letter(e, c)
    }

    fn put(&mut self, w: &mut Word, out: &str) {
        let new: Vec<char> = out.chars().collect();
        self.text.splice(w.start..w.end(), new.iter().copied());
        w.out = new;
    }
    /// english: đã viết tiếng Anh được bao lâu, xem Engine::english. Từ 2 trở lên thì coi như vẫn trong đoạn tiếng Anh
    fn decode(e: &Engine, english: u8, ctx: &[(String, Lang)], toks: &[(&str, &str)]) -> Vec<Tok> {
        let mut cx = Ctx::default();
        if english > 1 {
            (cx.lang, cx.run) = (Lang::En, english);
        }
        for (text, lang) in ctx {
            cx = e.push(
                cx,
                &Tok {
                    raw: String::new(),
                    text: text.clone(),
                    lang: *lang,
                    margin: 0.0,
                    alts: vec![],
                    ev: Ev::default(),
                },
            );
        }
        let (raw, lock): (Vec<&str>, Vec<&str>) = toks.iter().copied().unzip();
        e.decode(&raw, &lock, cx)
    }
    /// Hai từ ngay trước từ đang gõ
    fn context(&self) -> Vec<(String, Lang)> {
        let mut c = self.ctx.clone();
        if let Some(l) = self.last.as_ref().filter(|l| l.joined) {
            c.push((l.text(), l.lang));
        }
        c.split_off(c.len().saturating_sub(2))
    }
    fn keys_of(&self, s: &str) -> String {
        if s.is_ascii() {
            s.to_string()
        } else {
            to_keys(s, self.kind == Kind::Vni || self.method == Method::Vni)
        }
    }
    fn word_at_cursor(&self) -> (usize, usize) {
        let left = self.text[self.sent.min(self.pos)..self.pos]
            .iter()
            .rev()
            .take_while(|c| is_word(**c))
            .count();
        let right = self.text[self.pos..]
            .iter()
            .take_while(|c| is_word(**c))
            .count();
        (self.pos - left, self.pos + right)
    }

    /// Bắt đầu một từ, hoặc quay lại một từ tại con trỏ
    fn open(&mut self) -> Word {
        let (start, end) = self.word_at_cursor();
        let run = self.text[..start]
            .iter()
            .rev()
            .take_while(|c| !c.is_whitespace())
            .count();
        let code = looks_like_code(&self.text[start - run..start]);
        let before = start.checked_sub(1).map(|i| self.text[i]);
        if let Some(mut l) = self.last.take() {
            if code && l.end() + 1 == start && l.text() != l.raw && before != Some('/') {
                // "tôi@" hoá ra là địa chỉ: trả lại phím thô
                let (raw, old) = (l.raw.clone(), l.out.len());
                self.put(&mut l, &raw);
                self.pos = self.pos + l.out.len() - old;
                return Word::new(
                    start + l.out.len() - old,
                    String::new(),
                    String::new(),
                    vec![],
                    code,
                );
            }
            if l.joined && start == l.end() + 1 && before == Some(' ') {
                self.last = Some(l);
            } else if end > start || before != Some(' ') {
                self.ctx.clear();
            }
        }
        let code = code || self.method == Method::English;
        let (l, r) = (
            string(&self.text[start..self.pos]),
            string(&self.text[self.pos..end]),
        );
        let k = |s: String| if code { s } else { self.keys_of(&s) };
        let toned = !code && has_tone(&l);
        let mut w = Word::new(start, k(l), k(r), self.text[start..end].to_vec(), code);
        w.toned = toned;
        w
    }

    fn letter(&mut self, e: &Engine, ch: char) {
        self.method = e.method;
        let fits = |c: &Word| {
            if c.rest.is_empty() {
                c.end() == self.pos
            } else {
                c.start <= self.pos
            }
        };
        let mut c = match self.cur.take() {
            Some(c) if fits(&c) => c,
            _ => {
                self.save();
                self.open()
            }
        };
        if c.locked {
            c.locked = false;
            if c.text() == c.keys() {
                c.code = true
            } else {
                c.raw = self.keys_of(&c.text());
                c.toned = has_tone(&c.text());
            }
        }
        // mã rồi gõ i phải ra mãi, không phải maxi
        if c.toned
            && !c.code
            && ch.is_alphabetic()
            && !matches!(ch.to_ascii_lowercase(), 's' | 'f' | 'r' | 'x' | 'j' | 'z')
        {
            let t = c.raw.pop();
            c.raw.push(ch);
            c.raw.extend(t);
        } else {
            c.raw.push(ch);
            c.toned = false;
        }
        c.choices.clear();
        c.kept = false;
        // chỉ áp những dấu đã gõ, phần đoán chờ tới khi hết từ
        let all = c.keys();
        let mut show = all.clone();
        c.guess = all.clone();
        if c.code {
        } else if self.kind != Kind::Vilex {
            show = self.classic(e, &all, false);
            c.guess = show.clone();
        } else if let Some(t) = Self::decode(e, self.english, &self.context(), &[(&all, "")]).pop()
        {
            // giữa đoạn tiếng Anh thì chờ hết từ mới thêm dấu, để ther không nhảy thành thẻ rồi lại thành there
            if self.english < CALM
                && !(t.lang == Lang::Vi && t.ev.letters + t.ev.digits == 0 && all.is_ascii())
            {
                show = t.text.clone();
            }
            c.guess = t.text;
        }
        self.put(&mut c, &show);
        let after = if c.rest.is_empty() {
            0
        } else {
            sim::classic(&c.rest, self.method == Method::Vni, false, &e.rules)
                .chars()
                .count()
        };
        self.pos = c.start + c.out.len().saturating_sub(after);
        self.cur = Some(c);
    }
    fn classic(&self, e: &Engine, s: &str, check: bool) -> String {
        sim::classic(s, self.kind == Kind::Vni, check, &e.rules)
    }

    /// Hết một từ: chốt từ đó, và được sửa lại đúng một từ ngay trước nó
    pub fn finish(&mut self, e: &mut Engine, sep: char) {
        let ja = std::mem::take(&mut self.ja);
        if let Some(mut c) = self.cur.take() {
            let joined = self.last.take().filter(|l| l.joined);
            let all = c.keys();
            // max-width, max(a, b): từ mượn dính liền với dấu của mã thì để nguyên phím
            let code_after = matches!(sep, '@' | '_' | '\\')
                || (matches!(sep, '-' | '(' | '[' | '=') && e.is_loan(&all));
            if self.kind != Kind::Vilex {
                if !c.code {
                    let t = self.classic(e, &all, true);
                    self.put(&mut c, &t);
                }
                c.lang = Lang::Neutral;
            } else if c.code || code_after {
                if code_after && !c.locked {
                    self.put(&mut c, &all);
                }
                c.lang = Lang::En;
                if let Some(l) = joined {
                    self.ctx.push((l.text(), l.lang));
                }
            } else {
                // vừa xoá lùi: phím thô suy ra từ chữ còn lại có thể không thành âm tiết nào (ddaaf), nên giữ đúng chữ có dấu đang thấy.
                // Chữ đang thấy mà chính là phím thô (gõ dư q rồi xoá: tooi) thì vẫn giải mã như thường
                if c.kept && c.text() != all {
                    c.locked = true;
                }
                let lock = if c.locked { c.text() } else { String::new() };
                let mut done = if let Some(mut l) = joined {
                    let (free, old) = (!l.locked && !l.code, l.text());
                    let d = Self::decode(
                        e,
                        self.english,
                        &self.ctx,
                        &[(&l.raw, if free { "" } else { &old }), (&all, &lock)],
                    );
                    if free && d[0].text != old {
                        let n = l.out.len();
                        self.put(&mut l, &d[0].text);
                        c.start = c.start + l.out.len() - n;
                    }
                    e.learn(&d[0]);
                    self.ctx.push((l.text(), d[0].lang));
                    d
                } else {
                    Self::decode(e, self.english, &[], &[(&all, &lock)])
                };
                if let Some(t) = done.pop() {
                    c.lang = t.lang;
                    let mut out = t.text;
                    let common =
                        e.m.en
                            .get(all.to_lowercase().as_str())
                            .map_or(false, |c| *c < 13.0);
                    if t.lang == Lang::En && !common && !c.locked && !ja.is_empty() {
                        out = ja[0].clone();
                        c.ja = ja;
                        c.locked = true;
                    }
                    self.put(&mut c, &out);
                }
            }
            self.english = if c.code {
                self.english
            } else {
                e.english(self.english, &c.text(), c.lang)
            };
            self.pos = c.end();
            c.raw = all;
            c.rest.clear();
            c.choices.clear();
            self.last = Some(c);
            let n = self.ctx.len().saturating_sub(2);
            self.ctx.drain(..n);
        }
        self.text.insert(self.pos, sep);
        self.pos += 1;
        if let Some(l) = &mut self.last {
            l.joined = sep == ' ' && l.end() + 1 == self.pos;
            if !l.joined {
                self.ctx.clear();
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.pos == 0 {
            return;
        }
        match self.cur.take() {
            Some(mut c) if c.end() == self.pos && c.rest.is_empty() => {
                self.pos -= 1;
                self.text.remove(self.pos);
                c.out.pop();
                let s = c.text();
                c.toned = !c.code && has_tone(&s);
                c.raw = if c.code { s.clone() } else { self.keys_of(&s) };
                c.guess = s;
                c.locked = false;
                c.choices.clear();
                c.kept = !c.code;
                if !c.out.is_empty() {
                    self.cur = Some(c);
                }
                return;
            }
            Some(_) => {}
            None => {
                if let Some(l) = self.last.take_if(|l| l.joined && l.end() + 1 == self.pos) {
                    self.pos -= 1;
                    self.text.remove(self.pos);
                    self.cur = Some(l);
                    return;
                }
            }
        }
        self.save();
        self.pos -= 1;
        self.text.remove(self.pos);
        self.forget_words();
    }

    /// Từ mà phím đổi sẽ tác động, lấy ra khỏi chỗ của nó
    fn take_target(&mut self) -> Option<(Place, Word)> {
        let (a, b) = self.word_at_cursor();
        let pos = self.pos;
        let text = &self.text;
        let fits = |w: &mut Word| {
            (a == b || a == w.start) && text.get(w.start..w.end()) == Some(&w.out[..])
        };
        if self.cur.is_some() {
            if let Some(c) = self.cur.take_if(fits) {
                return Some((Place::Current, c));
            }
        } else if let Some(l) = self.last.take_if(|l| fits(l) && pos <= l.end() + 2) {
            return Some((Place::Last, l));
        }
        if a == b {
            return None;
        }
        let out = self.text[a..b].to_vec();
        Some((
            Place::Old,
            Word::new(a, self.keys_of(&string(&out)), String::new(), out, false),
        ))
    }
    fn put_back(&mut self, p: Place, w: Word) {
        match p {
            Place::Current => self.cur = Some(w),
            Place::Last => self.last = Some(w),
            Place::Old => {}
        }
    }
    fn fill(&self, e: &Engine, p: Place, w: &mut Word, ja: Vec<String>) {
        if !w.choices.is_empty() {
            return;
        }
        let raw = w.keys();
        let first = if p == Place::Old {
            bare(&w.text())
        } else {
            raw.clone()
        };
        let cx = match p {
            Place::Current => self.context(),
            Place::Last => self.ctx.clone(),
            Place::Old => self.neighbours(w.start),
        };
        let alts = |k: &str| {
            Self::decode(e, self.english, &cx, &[(k, "")])
                .pop()
                .map(|t| t.alts)
                .unwrap_or_default()
        };
        let mut found = alts(&first);
        if raw != first {
            found.extend(alts(&raw).into_iter().filter(|x| x.0 != raw));
        }
        let mut v = vec![w.text()];
        let more = if w.ja.is_empty() { ja } else { vec![] };
        for t in
            w.ja.iter()
                .cloned()
                .chain(found.into_iter().filter(|x| x.2 < MAX_MARGIN).map(|x| x.0))
                .chain(more)
        {
            if !v.contains(&t) {
                v.push(t);
            }
        }
        // đúng những phím đã gõ luôn nằm trong ba cách đầu
        if !v.iter().take(3).any(|x| *x == first) {
            v.retain(|x| *x != first);
            v.insert(v.len().min(2), first);
        }
        v.truncate(MAX_CHOICES);
        w.choices = v;
        w.pick = 0;
    }
    /// Hai từ đứng ngay trước một vị trí, đọc từ văn bản
    fn neighbours(&self, at: usize) -> Vec<(String, Lang)> {
        let mut v = vec![];
        let mut end = at;
        while v.len() < 2 && end > 0 && self.text[end - 1] == ' ' {
            let n = self.text[..end - 1]
                .iter()
                .rev()
                .take_while(|c| is_letter(**c))
                .count();
            if n == 0 {
                break;
            }
            v.insert(0, (string(&self.text[end - 1 - n..end - 1]), Lang::Vi));
            end -= n + 1;
        }
        v
    }
    /// Phím thô của từ mà tiếng Nhật cần xét
    pub fn target_keys(&mut self) -> Option<String> {
        let (p, w) = self.take_target()?;
        let k = w.keys();
        self.put_back(p, w);
        Some(k)
    }
    /// Các cách hiểu khác của từ vừa gõ, từ hợp nhất tới ít hợp hơn, luôn có đúng những phím đã gõ
    pub fn choices(&mut self, e: &Engine) -> Option<(Place, Word)> {
        self.method = e.method;
        if self.method == Method::English {
            return None;
        }
        let ja = std::mem::take(&mut self.ja);
        let (p, mut w) = self.take_target()?;
        // trả từ về trước để ngữ cảnh đầy đủ, rồi mới tìm
        self.put_back(p, w.clone());
        self.fill(e, p, &mut w, ja);
        self.put_back(p, w.clone());
        Some((p, w))
    }
    /// Phím sửa duy nhất: đổi cả từ sang cách hiểu kế tiếp, hết vòng thì về như cũ. Trả về từ đã đổi
    pub fn switch(&mut self, e: &mut Engine, pick: Option<usize>) -> Option<Word> {
        if self.kind != Kind::Vilex {
            return None;
        }
        let (p, mut w) = self.choices(e)?;
        if w.choices.len() < 2 {
            return None;
        }
        w.pick = pick.unwrap_or(w.pick + 1) % w.choices.len();
        self.save();
        let (t, end, n) = (w.choices[w.pick].clone(), w.end(), w.out.len());
        self.put(&mut w, &t);
        self.pos = if self.pos >= end {
            self.pos + w.out.len() - n
        } else {
            w.end()
        };
        w.locked = true;
        if p == Place::Current {
            w.rest.clear();
        }
        e.fix(&w.raw, &t);
        self.put_back(p, w.clone());
        if p == Place::Old {
            self.forget_words();
        }
        Some(w)
    }
}

/// Gõ thử một chuỗi phím: < là xoá lùi, ^ là chạm Shift
pub fn simulate(e: &mut Engine, kind: Kind, keys: &str) -> String {
    e.reset();
    let mut t = Typer::new(kind);
    for c in keys.chars() {
        match c {
            '<' => t.backspace(),
            '^' => {
                t.switch(e, None);
            }
            c => t.key(e, c),
        }
    }
    string(&t.text)
}
