//! Mô hình ngôn ngữ nhỏ: bộ ba âm tiết đã tỉa, từ điển tần suất tiếng Anh. Chi phí = -ln(xác suất).
use crate::syl::{parse, plain};
use std::collections::HashMap;

/// Từ không có trong từ vựng
pub const UNKNOWN: u16 = 0;
/// Dấu mở câu
pub const SENTENCE_START: u16 = 1;
/// Không biết từ này là gì, hoặc không có từ nào
pub const NONE: u16 = u16::MAX;
/// UNKNOWN và SENTENCE_START chiếm hai số hiệu đầu
const RESERVED_IDS: usize = 2;

/// Số phần trong tệp mô hình
const SECTIONS: usize = 10;
/// Chi phí trong tệp là một byte, chia cho số này ra chi phí thật
const COST_SCALE: f32 = 12.0;
const LETTER_COST_SCALE: f32 = 24.0;
/// Chi phí của dấu mở câu, không có trong bảng đơn
const START: f32 = 2.7;
/// Chừa chỗ cho sai số, vì bảng đơn trộn thêm phụ đề và wordfreq
const SLACK: f32 = 2.0;

/// Trộn đều các bit của khoá (splitmix64)
pub fn hash(key: u64) -> u64 {
    let mut x = key ^ 0x9E37_79B9_7F4A_7C15;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

pub fn pair_key(a: u16, b: u16) -> u64 {
    1 << 60 | (a as u64) << 16 | b as u64
}

pub fn triple_key(a: u16, b: u16, c: u16) -> u64 {
    2 << 60 | (a as u64) << 32 | (b as u64) << 16 | c as u64
}

/// Bảng băm dò tuyến tính: size dấu vân tay 16 bit, rồi tới size chi phí một byte
struct Table {
    size: usize,
    data: &'static [u8],
}

impl Table {
    fn new(size: &[u8], data: &'static [u8]) -> Option<Table> {
        let size = u32::from_le_bytes(size.try_into().ok()?) as usize;
        Some(Table { size, data })
    }

    fn get(&self, key: u64) -> Option<f32> {
        let h = hash(key);
        let mut i = ((h >> 20) % self.size as u64) as usize;
        let wanted = (h as u16) | 1;
        loop {
            match u16::from_le_bytes([self.data[2 * i], self.data[2 * i + 1]]) {
                0 => return None,
                found if found == wanted => {
                    return Some(self.data[2 * self.size + i] as f32 / COST_SCALE)
                }
                _ => i = (i + 1) % self.size,
            }
        }
    }
}

pub struct Syllable {
    pub base: Vec<char>,
    pub tone: u8,
}

pub struct Model {
    pub words: Vec<Syllable>,
    /// chữ không dấu sang các âm tiết viết ra từ nó
    pub by_plain: HashMap<String, Vec<u16>>,
    /// từ nước ngoài hay gặp trong văn bản tiếng Việt
    pub foreign: HashMap<&'static str, u16>,
    pub ids: HashMap<(String, u8), u16>,
    /// từ điển tiếng Anh kèm chi phí
    pub en: HashMap<&'static str, f32>,
    singles: &'static [u8],
    pairs: Table,
    triples: Table,
    /// chi phí của từng bộ ba chữ cái, để chấm từ Anh lạ
    letters: &'static [u8],
}

/// Tách tệp thành các phần, mỗi phần có 4 byte độ dài đứng trước
fn sections(mut data: &'static [u8]) -> Option<Vec<&'static [u8]>> {
    let mut found = vec![];
    while data.len() >= 4 {
        let end = 4 + u32::from_le_bytes(data[..4].try_into().ok()?) as usize;
        found.push(data.get(4..end)?);
        data = &data[end..];
    }
    Some(found)
}

impl Model {
    /// Chép dữ liệu ra một chỗ giữ tới hết chương trình
    pub fn load(data: &[u8]) -> Option<Model> {
        Model::load_static(data.to_vec().leak())
    }

    /// Đọc thẳng từ dữ liệu nằm sẵn trong tệp chạy, không chép
    pub fn load_static(data: &'static [u8]) -> Option<Model> {
        let s: [&'static [u8]; SECTIONS] = sections(data)?.try_into().ok()?;
        let [names, syllables, singles, pair_size, pairs, triple_size, triples, en_words, en_costs, letters] =
            s;
        let syllable_count = u32::from_le_bytes(syllables.try_into().ok()?) as usize;
        let mut model = Model {
            words: vec![],
            by_plain: HashMap::new(),
            foreign: HashMap::new(),
            ids: HashMap::new(),
            en: std::str::from_utf8(en_words)
                .ok()?
                .split('\n')
                .zip(en_costs)
                .map(|(word, cost)| (word, *cost as f32 / COST_SCALE))
                .collect(),
            singles,
            pairs: Table::new(pair_size, pairs)?,
            triples: Table::new(triple_size, triples)?,
            letters,
        };
        for (i, name) in std::str::from_utf8(names).ok()?.split('\n').enumerate() {
            if i < RESERVED_IDS {
                model.words.push(Syllable {
                    base: vec![],
                    tone: 0,
                });
            } else if i < RESERVED_IDS + syllable_count {
                model.add_syllable(i as u16, name);
            } else {
                model.foreign.insert(name, i as u16);
                model.words.push(Syllable {
                    base: name.chars().collect(),
                    tone: 0,
                });
            }
        }
        Some(model)
    }

    /// name: chữ có mũ nhưng chưa có thanh, rồi tới số thanh, như đươc5
    fn add_syllable(&mut self, id: u16, name: &str) {
        let (base, tone) = name.split_at(name.len() - 1);
        let tone = tone.as_bytes()[0] - b'0';
        let without_marks = base.chars().map(plain).collect();
        self.by_plain.entry(without_marks).or_default().push(id);
        self.ids.insert((base.to_string(), tone), id);
        self.words.push(Syllable {
            base: base.chars().collect(),
            tone,
        });
    }

    /// Chi phí của một từ đứng một mình
    pub fn uni(&self, word: u16) -> f32 {
        self.singles[word as usize] as f32 / COST_SCALE
    }

    fn uni_or_start(&self, word: u16) -> f32 {
        if word == SENTENCE_START {
            START
        } else {
            self.uni(word)
        }
    }

    /// Bảng chỉ giữ 16 bit của khoá nên cứ khoảng 1.000 lần tra có một lần trùng giả.
    /// Một cụm không thể gặp nhiều hơn chính từ sau, tức p(sau|trước) <= p(sau)/p(trước).
    /// Điểm nào tốt hơn mức đó là trùng giả, bỏ qua
    fn pair(&self, before: u16, word: u16) -> Option<f32> {
        let floor = self.uni(word) - self.uni_or_start(before) - SLACK;
        self.pairs
            .get(pair_key(before, word))
            .filter(|cost| *cost > floor)
    }

    /// Hai từ này có hay đứng cạnh nhau trong văn bản tiếng Việt không
    pub fn linked(&self, before: u16, word: u16) -> bool {
        before != NONE && self.pair(before, word).is_some()
    }

    /// Chi phí của word khi đứng sau first và second.
    /// backoff: cộng thêm khi không có cặp, và khi không có bộ ba
    pub fn lm(&self, first: u16, second: u16, word: u16, backoff: (f32, f32)) -> f32 {
        if second == NONE {
            return self.uni(word);
        }
        let (no_pair, no_triple) = backoff;
        let pair = self.pair(second, word);
        let mut extra = 0.0;
        if first != NONE {
            if let Some(cost) = self.triples.get(triple_key(first, second, word)) {
                // cũng như ở pair: cụm ba từ không thể gặp nhiều hơn cụm hai từ nằm trong nó
                let first_pair = self.pairs.get(pair_key(first, second));
                let first_pair = first_pair.unwrap_or(self.uni(second) + no_pair);
                let last_pair =
                    self.uni_or_start(second) + pair.unwrap_or(self.uni(word) + no_pair);
                let part = self.uni(word).max(last_pair);
                if cost > part - self.uni_or_start(first) - first_pair - SLACK {
                    return cost;
                }
            }
            extra = no_triple;
        }
        match pair {
            Some(cost) => cost + extra,
            None => self.uni(word) + no_pair + extra,
        }
    }

    /// Chi phí của một từ viết bằng chữ cái Latin, và có trong từ điển Anh hay không
    pub fn en_cost(&self, word: &str) -> (f32, bool) {
        if let Some(cost) = self.en.get(word) {
            return (*cost, true);
        }
        let letters = word.bytes().filter(|b| b.is_ascii_lowercase());
        let codes = letters.map(|b| (b - b'a' + 1) as usize);
        let (mut a, mut b, mut cost) = (0, 0, 0.0);
        for c in codes.chain([0]) {
            cost += self.letters[(a * 27 + b) * 27 + c] as f32 / LETTER_COST_SCALE;
            (a, b) = (b, c);
        }
        (cost, false)
    }

    pub fn word_id(&self, word: &str) -> u16 {
        let low = word.to_lowercase();
        let syllable = parse(&low).and_then(|key| self.ids.get(&key));
        let id = syllable.or_else(|| self.foreign.get(low.as_str()));
        id.copied().unwrap_or(UNKNOWN)
    }
}
