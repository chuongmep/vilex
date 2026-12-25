//! Bộ đoán chữ. Mỗi từ là một chuỗi phím thô.
//! Phím nào không phải chữ cái gốc thì phải là một dấu của âm tiết.
//!
//! - readings.rs tách chuỗi phím thành chữ cái và dấu
//! - analyze.rs lập các cách hiểu của một từ
//! - decode.rs chọn cách hiểu hợp nhất cho cả cụm từ
//! - lexicon.rs giữ các danh sách từ tự soạn, params.rs giữ các con số
mod analyze;
mod decode;
mod keys;
mod lexicon;
mod params;
mod readings;

pub(crate) use analyze::capitalize;
pub(crate) use keys::mark_key;
use keys::split_quotes;
pub use keys::to_keys;
pub use params::Params;

use crate::model::{Model, NONE, SENTENCE_START, UNKNOWN};
use crate::syl::Rules;
use lexicon::{listed, LOAN_WORDS};
use params::{BASIC_ENGLISH, COMMON_ENGLISH, ENGLISH_STREAK_MAX, SHARED_WORD};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Vi,
    En,
    /// dấu câu, số, tên riêng như MacBook: không đổi thứ tiếng của câu
    Neutral,
}

/// Kiểu gõ người dùng chọn. Mix nhận cả Telex lẫn VNI, English thì không thêm dấu
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Method {
    #[default]
    Mix,
    Telex,
    Vni,
    English,
}

/// Dấu đã gõ, dấu còn thiếu, và kênh phím dùng để gõ dấu
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Evidence {
    pub typed_hats: u8,
    pub missing_hats: u8,
    pub typed_tone: u8,
    pub missing_tone: u8,
    /// số dấu gõ bằng chữ và bằng số
    pub letters: u8,
    pub digits: u8,
}

impl Evidence {
    pub fn typed(&self) -> u8 {
        self.typed_hats + self.typed_tone
    }

    pub fn missing(&self) -> u8 {
        self.missing_hats + self.missing_tone
    }

    /// Không thiếu dấu nào
    pub fn is_full(&self) -> bool {
        self.missing() == 0
    }

    /// Số phím dấu, dù bằng chữ hay bằng số
    pub fn mark_keys(&self) -> u8 {
        self.letters + self.digits
    }
}

/// Một cách hiểu của một từ
#[derive(Clone, Debug)]
pub struct Candidate {
    pub lang: Lang,
    pub id: u16,
    pub text: String,
    pub cost: f32,
    pub marks: Evidence,
}

impl Candidate {
    fn is_known_syllable(&self) -> bool {
        self.lang == Lang::Vi && self.id != UNKNOWN
    }
}

/// Một từ đã đoán xong
#[derive(Clone, Debug)]
pub struct Token {
    pub raw: String,
    pub text: String,
    pub lang: Lang,
    /// cách hiểu kế tiếp tệ hơn bao nhiêu
    pub margin: f32,
    /// (chữ, thứ tiếng, tệ hơn cách tốt nhất bao nhiêu)
    pub alts: Vec<(String, Lang, f32)>,
    pub marks: Evidence,
}

impl Token {
    /// Từ đã chốt, chỉ dùng làm ngữ cảnh
    pub fn settled(text: String, lang: Lang) -> Token {
        Token {
            raw: String::new(),
            text,
            lang,
            margin: 0.0,
            alts: vec![],
            marks: Evidence::default(),
        }
    }

    /// Gắn lại dấu nháy ở hai đầu
    fn in_quotes(mut self, open: &str, close: &str) -> Token {
        let alts = self.alts.iter_mut().map(|a| &mut a.0);
        for text in alts.chain([&mut self.raw, &mut self.text]) {
            *text = format!("{open}{text}{close}");
        }
        self
    }
}

/// Những gì đứng trước từ đang đoán
#[derive(Clone, Copy, Debug)]
pub struct Context {
    /// hai từ liền trước, từ xa rồi tới từ gần
    pub before_last: u16,
    pub last: u16,
    pub lang: Lang,
    /// số từ Anh liền ngay trước
    pub english_run: u8,
}

impl Default for Context {
    fn default() -> Self {
        Context {
            before_last: NONE,
            last: SENTENCE_START,
            lang: Lang::Neutral,
            english_run: 0,
        }
    }
}

/// Năm thói quen gõ: đủ dấu bằng chữ, chỉ thanh bằng chữ, đủ dấu bằng số, chỉ thanh bằng số, không
/// dấu
pub const STYLES: usize = 5;
/// Số từ người dùng tự đổi được nhớ
const MAX_FIXED: usize = 500;

pub struct Engine {
    pub model: Model,
    pub params: Params,
    pub rules: Rules,
    /// đặt dấu kiểu mới: hoà, thuý
    pub new_style: bool,
    /// tự thêm dấu còn thiếu
    pub guess: bool,
    pub method: Method,
    /// chi phí của từng thói quen gõ, 0 là thói quen khớp nhất
    pub habits: [f32; STYLES],
    /// phím thô, chữ người dùng đã chọn, và mức thưởng
    pub fixed: Vec<(String, String, f32)>,
}

/// Số từ Anh liền nhau sau khi thêm một từ. Dấu câu và số không tính.
/// basic: từ như the, my, is thì gần như chắc là câu tiếng Anh, tính bằng ba từ
fn next_english_run(run: u8, now: Lang, word: Lang, basic: bool) -> u8 {
    match (word, now) {
        (Lang::Neutral, _) => run,
        (_, Lang::En) => run.saturating_add(1 + 2 * basic as u8),
        _ => 0,
    }
}

impl Engine {
    pub fn new(model: Model) -> Engine {
        Engine {
            model,
            params: Params::default(),
            rules: Rules::new(),
            new_style: false,
            guess: false,
            method: Method::Mix,
            habits: [0.0; STYLES],
            fixed: vec![],
        }
    }

    pub fn is_loan(&self, raw: &str) -> bool {
        listed(LOAN_WORDS, split_quotes(raw).1)
    }

    /// Từ Anh hay gặp, hoặc cả hai thứ tiếng: xem SHARED_WORD, BASIC_ENGLISH và COMMON_ENGLISH
    fn is_english(&self, word: &str, rarer_than: f32) -> bool {
        let cost = self.model.en.get(word.to_ascii_lowercase().as_str());
        cost.is_some_and(|c| *c < rarer_than)
    }

    fn is_shared(&self, word: &str) -> bool {
        self.is_english(word, SHARED_WORD)
    }

    fn is_basic(&self, word: &str) -> bool {
        self.is_english(word, BASIC_ENGLISH)
    }

    /// Từ Anh hay gặp mà mô hình cũng biết: tên nước ngoài (been, there),
    /// và the, vốn là một thứ vải hiếm ai nhắc tới
    fn foreign_name(&self, low: &str) -> Option<u16> {
        if low == "the" {
            return Some(self.model.word_id(low));
        }
        let id = self.model.foreign.get(low).copied()?;
        self.is_english(low, COMMON_ENGLISH).then_some(id)
    }

    /// Ngữ cảnh sau khi thêm một từ
    pub fn push(&self, before: Context, token: &Token) -> Context {
        if token.lang == Lang::Neutral {
            return Context {
                before_last: NONE,
                last: NONE,
                ..before
            };
        }
        let text = split_quotes(&token.text).1;
        let low = text.to_lowercase();
        let id = self.model.word_id(text);
        let unmarked_name =
            id != UNKNOWN && self.foreign_name(&low) == Some(id) && token.marks.typed() == 0;
        let still_english = before.lang == Lang::En && self.is_shared(text);
        let lang = if unmarked_name || still_english {
            Lang::En
        } else {
            token.lang
        };
        let last = if token.lang == Lang::En {
            let foreign = self.model.foreign.get(low.as_str());
            foreign.copied().unwrap_or(UNKNOWN)
        } else {
            id
        };
        let basic = self.is_basic(text);
        Context {
            before_last: before.last,
            last,
            lang,
            english_run: next_english_run(before.english_run, lang, token.lang, basic),
        }
    }

    /// Sau từ này còn đang viết tiếng Anh không: 0 là không, càng lớn càng chắc.
    /// Dùng để nhớ qua dấu câu
    pub fn english_streak(&self, streak: u8, text: &str, lang: Lang) -> u8 {
        let low = split_quotes(text).1.to_lowercase();
        let common = self.is_english(&low, COMMON_ENGLISH);
        if lang == Lang::Neutral {
            streak
        } else if lang == Lang::En || common && self.foreign_name(&low).is_some() {
            (streak + 1 + 2 * self.is_basic(&low) as u8).min(ENGLISH_STREAK_MAX)
        } else if common && low.is_ascii() {
            streak // an, in, me: chữ của cả hai thứ tiếng
        } else {
            0
        }
    }

    /// Người này quen gõ thanh mà bỏ mũ
    fn skips_hats(&self) -> bool {
        let h = &self.habits;
        h[1].min(h[3]) + 2.0 < h[0].min(h[2])
    }

    /// Ghi nhận thói quen gõ từ một từ đã khoá
    pub fn learn(&mut self, token: &Token) {
        if token.lang != Lang::Vi || token.marks.typed() + token.marks.missing() == 0 {
            return;
        }
        let costs: [f32; STYLES] = std::array::from_fn(|s| self.style_cost(s, &token.marks));
        let best = lowest(&costs);
        for (habit, cost) in self.habits.iter_mut().zip(costs) {
            *habit = *habit * self.params.habit_decay + (cost - best).min(8.0);
        }
        let best = lowest(&self.habits);
        for habit in &mut self.habits {
            *habit -= best;
        }
    }

    /// Quên mọi thói quen và từ đã đổi
    pub fn reset(&mut self) {
        self.habits = [0.0; STYLES];
        self.fixed.clear();
    }

    /// Người dùng vừa đổi một từ: nhớ ngay, đổi lại thì quên
    pub fn fix(&mut self, raw: &str, text: &str) {
        let raw = split_quotes(raw).1.to_lowercase();
        let text = split_quotes(text).1.to_lowercase();
        self.fixed.retain(|f| f.0 != raw);
        let bonus = self.params.fixed_bonus;
        self.fixed.push((raw, text, bonus));
        if self.fixed.len() > MAX_FIXED {
            self.fixed.remove(0);
        }
    }
}

fn lowest(costs: &[f32]) -> f32 {
    costs.iter().copied().fold(f32::MAX, f32::min)
}
