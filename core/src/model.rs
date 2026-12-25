//! Mô hình ngôn ngữ nhỏ: bộ ba âm tiết đã tỉa, từ điển tần suất tiếng Anh. Chi phí = -ln(xác suất).
use crate::syl::{parse, plain};
use std::collections::HashMap;

pub fn mix(k: u64) -> u64 {
    let mut x = k ^ 0x9E37_79B9_7F4A_7C15;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

struct Table {
    m: usize,
    d: &'static [u8],
}
impl Table {
    fn get(&self, k: u64) -> Option<f32> {
        let h = mix(k);
        let mut i = ((h >> 20) % self.m as u64) as usize;
        let f = (h as u16) | 1;
        loop {
            let g = u16::from_le_bytes([self.d[2 * i], self.d[2 * i + 1]]);
            if g == 0 {
                return None;
            }
            if g == f {
                return Some(self.d[2 * self.m + i] as f32 / 12.0);
            }
            i += 1;
            if i == self.m {
                i = 0;
            }
        }
    }
}
pub struct Syl {
    pub base: Vec<char>,
    pub tone: u8,
}
pub struct Model {
    pub words: Vec<Syl>,
    pub by_plain: HashMap<String, Vec<u16>>,
    pub foreign: HashMap<&'static str, u16>,
    pub ids: HashMap<(String, u8), u16>,
    p1: &'static [u8],
    t2: Table,
    t3: Table,
    pub en: HashMap<&'static str, f32>,
    tri: &'static [u8],
}
pub const F: u16 = 0;
pub const S: u16 = 1;
pub const NO: u16 = u16::MAX;
/// Chi phí của dấu mở câu, không có trong bảng đơn
const START: f32 = 2.7;
/// Chừa chỗ cho sai số, vì bảng đơn trộn thêm phụ đề và wordfreq
const SLACK: f32 = 2.0;
impl Model {
    /// Chép dữ liệu ra một chỗ giữ tới hết chương trình
    pub fn load(d: &[u8]) -> Option<Model> {
        Model::load_static(d.to_vec().leak())
    }
    /// Đọc thẳng từ dữ liệu nằm sẵn trong tệp chạy, không chép
    pub fn load_static(mut d: &'static [u8]) -> Option<Model> {
        let mut s: Vec<&'static [u8]> = vec![];
        while d.len() >= 4 {
            let n = u32::from_le_bytes(d[..4].try_into().ok()?) as usize;
            if d.len() < 4 + n {
                return None;
            }
            s.push(&d[4..4 + n]);
            d = &d[4 + n..];
        }
        if s.len() != 10 {
            return None;
        }
        let nsy = u32::from_le_bytes(s[1].try_into().ok()?) as usize;
        let (mut words, mut by_plain, mut foreign, mut ids) = (
            vec![],
            HashMap::<String, Vec<u16>>::new(),
            HashMap::new(),
            HashMap::new(),
        );
        for (i, w) in std::str::from_utf8(s[0]).ok()?.split('\n').enumerate() {
            if i < 2 {
                words.push(Syl {
                    base: vec![],
                    tone: 0,
                });
            } else if i < 2 + nsy {
                let (b, t) = w.split_at(w.len() - 1);
                let t = t.as_bytes()[0] - b'0';
                let v: Vec<char> = b.chars().collect();
                by_plain
                    .entry(v.iter().map(|c| plain(*c)).collect())
                    .or_default()
                    .push(i as u16);
                ids.insert((b.to_string(), t), i as u16);
                words.push(Syl { base: v, tone: t });
            } else {
                foreign.insert(w, i as u16);
                words.push(Syl {
                    base: w.chars().collect(),
                    tone: 0,
                });
            }
        }
        let tab = |m: &[u8], d: &'static [u8]| Table {
            m: u32::from_le_bytes(m.try_into().unwrap()) as usize,
            d,
        };
        let en = std::str::from_utf8(s[7])
            .ok()?
            .split('\n')
            .zip(s[8])
            .map(|(w, c)| (w, *c as f32 / 12.0))
            .collect();
        Some(Model {
            words,
            by_plain,
            foreign,
            ids,
            p1: s[2],
            t2: tab(s[3], s[4]),
            t3: tab(s[5], s[6]),
            en,
            tri: s[9],
        })
    }
    pub fn uni(&self, w: u16) -> f32 {
        self.p1[w as usize] as f32 / 12.0
    }
    fn own(&self, x: u16) -> f32 {
        if x == S {
            START
        } else {
            self.uni(x)
        }
    }
    fn pair(&self, v: u16, w: u16) -> Option<f32> {
        self.t2
            .get(1 << 60 | (v as u64) << 16 | w as u64)
            .filter(|c| *c > self.uni(w) - self.own(v) - SLACK)
    }
    /// Hai từ này có hay đứng cạnh nhau trong văn bản tiếng Việt không
    pub fn linked(&self, v: u16, w: u16) -> bool {
        v != NO && self.pair(v, w).is_some()
    }
    pub fn lm(&self, u: u16, v: u16, w: u16, a: (f32, f32)) -> f32 {
        if v == NO {
            return self.uni(w);
        }
        // Bảng chỉ giữ 16 bit của khoá nên cứ khoảng 1.000 lần tra có một lần trùng giả. Một cụm không thể gặp nhiều hơn chính từ w,
        // tức p(w|v) <= p(w)/p(v). Điểm nào tốt hơn mức đó là trùng giả, bỏ qua
        let own = |x: u16| self.own(x);
        let two = self.pair(v, w);
        if u != NO {
            if let Some(c) = self
                .t3
                .get(2 << 60 | (u as u64) << 32 | (v as u64) << 16 | w as u64)
            {
                // cũng vậy: cụm ba từ không thể gặp nhiều hơn cụm hai từ nằm trong nó
                let pair = self
                    .t2
                    .get(1 << 60 | (u as u64) << 16 | v as u64)
                    .unwrap_or(self.uni(v) + a.0);
                let part = self.uni(w).max(own(v) + two.unwrap_or(self.uni(w) + a.0));
                if c > part - own(u) - pair - SLACK {
                    return c;
                }
            }
        }
        let b = if u != NO { a.1 } else { 0.0 };
        if let Some(c) = two {
            return c + b;
        }
        self.uni(w) + a.0 + b
    }
    /// chi phí của một từ viết bằng chữ cái Latin, và có trong từ điển Anh hay không
    pub fn en_cost(&self, w: &str) -> (f32, bool) {
        if let Some(c) = self.en.get(w) {
            return (*c, true);
        }
        let (mut a, mut b, mut c) = (0usize, 0usize, 0.0);
        for k in w
            .bytes()
            .filter(|x| x.is_ascii_lowercase())
            .map(|x| (x - b'a' + 1) as usize)
            .chain([0])
        {
            c += self.tri[(a * 27 + b) * 27 + k] as f32 / 24.0;
            a = b;
            b = k;
        }
        (c, false)
    }
    pub fn word_id(&self, w: &str) -> u16 {
        let l = w.to_lowercase();
        parse(&l)
            .and_then(|k| self.ids.get(&k).copied())
            .or_else(|| self.foreign.get(l.as_str()).copied())
            .unwrap_or(F)
    }
}
