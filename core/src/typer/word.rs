//! Một từ trong lớp gõ, và các hàm nhỏ xét ký tự.
use crate::engine::Lang;
use crate::syl::{is_vowel, plain, TONED};

/// Từ đứng ngay sau dấu chấm: là mã hay chữ Việt thì phải nhìn phím mới biết
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum AfterDot {
    No,
    /// trước dấu chấm không có gì chắc chắn: xong.rồi, foo.bar
    Maybe,
    /// trước dấu chấm là số mục, chữ viết tắt hay chữ có dấu: 2.1. TP. học.
    Likely,
}

#[derive(Clone, Debug)]
pub(super) struct BeforeDot {
    pub raw: String,
    pub text: String,
    /// đang hiện phím thô
    pub shows_raw: bool,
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
    pub(super) after_dot: AfterDot,
    /// từ dính liền trước dấu chấm. Từ này là mã thì từ đó cũng về phím thô
    pub(super) before_dot: Option<BeforeDot>,
    /// raw suy ra từ chữ đã có dấu, phím thanh nằm cuối: chữ gõ thêm phải đứng trước phím đó
    pub(super) toned: bool,
    /// người gõ đã tự chọn, máy không sửa nữa
    pub locked: bool,
    /// chỉ cách từ kế tiếp đúng một dấu cách, nên còn sửa lùi được
    pub joined: bool,
    /// vừa xoá lùi và chưa gõ thêm phím nào: hết từ thì giữ đúng chữ đang thấy, như đầ, trướ
    pub(super) kept: bool,
    pub choices: Vec<String>,
    pub(super) pick: usize,
    pub(super) ja: Vec<String>,
}

impl Word {
    pub(super) fn new(start: usize, raw: String, rest: String, out: Vec<char>, code: bool) -> Word {
        Word {
            start,
            raw,
            rest,
            out,
            guess: String::new(),
            lang: Lang::Neutral,
            toned: false,
            code,
            after_dot: AfterDot::No,
            before_dot: None,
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

    /// Chỗ đầu tiên còn có thể sửa vì từ này, tính cả từ trước dấu chấm
    pub(super) fn first(&self) -> usize {
        match &self.before_dot {
            Some(BeforeDot { raw, text, .. }) => {
                let longest = raw.chars().count().max(text.chars().count());
                self.start.saturating_sub(longest + 1)
            }
            None => self.start,
        }
    }

    pub fn keys(&self) -> String {
        format!("{}{}", self.raw, self.rest)
    }

    pub fn text(&self) -> String {
        string(&self.out)
    }

    /// Thêm một phím vào chỗ con trỏ
    pub(super) fn push_key(&mut self, key: char) {
        let tone_key = matches!(key.to_ascii_lowercase(), 's' | 'f' | 'r' | 'x' | 'j' | 'z');
        // mã rồi gõ i phải ra mãi, không phải maxi. Sau dấu nháy đóng thì không còn là chữ đó nữa
        if self.toned && !self.raw.ends_with('\'') && !self.code && key.is_alphabetic() && !tone_key
        {
            let tone = self.raw.pop();
            self.raw.push(key);
            self.raw.extend(tone);
        } else {
            self.raw.push(key);
            self.toned = false;
        }
    }
}

fn is_combining(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

pub(super) fn is_letter(c: char) -> bool {
    c.is_alphabetic() || is_combining(c)
}

pub fn is_word(c: char) -> bool {
    is_letter(c) || c.is_ascii_digit() || c == '\''
}

pub(super) fn string(chars: &[char]) -> String {
    chars.iter().collect()
}

pub(super) fn has_tone(text: &str) -> bool {
    text.chars().flat_map(char::to_lowercase).any(|c| {
        TONED
            .iter()
            .any(|(row, base)| row.contains(c) && *base != c)
    })
}

/// Bỏ hết dấu: "Đường" thành "Duong"
pub(super) fn bare(text: &str) -> String {
    text.chars()
        .filter(|c| !is_combining(*c))
        .map(|c| {
            let low = c.to_lowercase().next().unwrap_or(c);
            let row = TONED.iter().find(|(row, _)| row.contains(low));
            let base = plain(row.map_or(low, |(_, base)| *base));
            if low == c {
                base
            } else {
                base.to_uppercase().next().unwrap_or(base)
            }
        })
        .collect()
}

/// Đoạn liền trước cho biết đang gõ địa chỉ, đường dẫn hay mã
pub(super) fn looks_like_code(run: &[char]) -> bool {
    let Some(&end) = run.last() else {
        return false;
    };
    let long = run.len() > 1;
    let path_ahead = run.iter().any(|c| matches!(c, '.' | ':' | '~' | '\\'));
    matches!(end, '@' | '_' | '\\' | '#')
        || is_host_with_path(run)
        || run.windows(3).any(|w| w == [':', '/', '/'])
        || (long && run[0] == '/')
        || (long && end == '.' && run[run.len() - 2] != '.')
        || (end == '/' && (run[0] == '/' || path_ahead))
}

/// Đoạn liền trước chỉ giống mã vì kết thúc bằng dấu chấm thì xét thêm phím của từ sau.
/// Địa chỉ, đường dẫn, và www thì luôn là mã
pub(super) fn after_dot(run: &[char]) -> AfterDot {
    let Some((&'.', before)) = run.split_last() else {
        return AfterDot::No;
    };
    let address = |c: &char| matches!(c, '@' | '_' | '\\' | '/' | '#' | '=' | '~');
    let parts = before.rsplit(|c| !c.is_alphanumeric());
    let web = |part: &[char]| string(part).eq_ignore_ascii_case("www");
    if before.iter().any(address) || parts.clone().any(web) {
        return AfterDot::No;
    }
    match parts.clone().next() {
        None | Some([]) => AfterDot::No,
        Some(part) if is_heading(part) || !part.iter().all(char::is_ascii) => AfterDot::Likely,
        Some(_) => AfterDot::Maybe,
    }
}

/// Số mục hoặc chữ viết tắt không có nguyên âm: 1, TP, Q, ThS
fn is_heading(part: &[char]) -> bool {
    let short = part.len() <= 4 && part[0].is_uppercase();
    let consonant = |c: &char| c.is_alphabetic() && !is_vowel(c.to_ascii_lowercase());
    part.iter().all(char::is_ascii_digit) || (short && part.iter().all(consonant))
}

/// Tên miền rồi tới đường dẫn: x.vn/bai-viet
fn is_host_with_path(run: &[char]) -> bool {
    let Some(dot) = run.iter().position(|c| *c == '.') else {
        return false;
    };
    let letter_after = run.get(dot + 1).is_some_and(|c| c.is_ascii_alphabetic());
    run[0].is_ascii_alphabetic() && letter_after && run[dot..].contains(&'/')
}
