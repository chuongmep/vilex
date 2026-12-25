//! Mô phỏng người gõ và các kiểu gõ đối chứng. Chỉ dùng để đo, không đưa vào bản gõ.
use crate::syl::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Telex,
    TelexInline,
    Vni,
    Tone,
    ToneVni,
    Bare,
    Dw,
    Mixed,
}
pub const ALL: [Style; 8] = [
    Style::Telex,
    Style::TelexInline,
    Style::Vni,
    Style::Tone,
    Style::ToneVni,
    Style::Bare,
    Style::Dw,
    Style::Mixed,
];
pub fn is_vi(w: &str, r: &Rules) -> Option<(String, u8)> {
    let l = w.to_lowercase();
    let (b, t) = parse(&l)?;
    if r.level(&b, t) > 0 {
        Some((b, t))
    } else {
        None
    }
}
/// đổi một từ đúng thành chuỗi phím. Từ không phải tiếng Việt thì gõ nguyên
pub fn keys(w: &str, s: Style, r: &Rules, rnd: &mut u32) -> String {
    let Some((b, t)) = is_vi(w, r) else {
        return w.to_string();
    };
    *rnd = rnd.wrapping_mul(1664525).wrapping_add(1013904223);
    let x = *rnd >> 16;
    let s = if s == Style::Mixed {
        [
            Style::Telex,
            Style::TelexInline,
            Style::Vni,
            Style::Tone,
            Style::Bare,
            Style::Dw,
        ][(x % 6) as usize]
    } else {
        s
    };
    let v: Vec<char> = b.chars().collect();
    let mut o = String::new();
    let n = v.len();
    let hats = !matches!(s, Style::Tone | Style::ToneVni | Style::Bare);
    let vni = matches!(s, Style::Vni | Style::ToneVni);
    let tk = |t: u8| {
        if t == 0 {
            None
        } else {
            Some(if vni {
                (b'0' + t) as char
            } else {
                [' ', 's', 'f', 'r', 'x', 'j'][t as usize]
            })
        }
    };
    let p = tone_pos(&v, false);
    let up: Vec<bool> = w.chars().map(|c| c.is_uppercase()).collect();
    for i in 0..n {
        let c = v[i];
        let q = plain(c);
        let mut push = |k: char| {
            if up.get(i).copied().unwrap_or(false) {
                o.extend(k.to_uppercase())
            } else {
                o.push(k)
            }
        };
        let pair = c == 'ư' && i + 1 < n && v[i + 1] == 'ơ';
        if s == Style::Dw && c == 'ư' && hats {
            push('w');
        } else {
            push(q);
            if hats && !pair {
                let k = match (c, vni) {
                    ('â' | 'ê' | 'ô', false) => Some(q),
                    ('â' | 'ê' | 'ô', true) => Some('6'),
                    ('ă', true) => Some('8'),
                    ('ơ' | 'ư', true) => Some('7'),
                    ('ă' | 'ơ' | 'ư', false) => Some('w'),
                    ('đ', false) => Some('d'),
                    ('đ', true) => Some('9'),
                    _ => None,
                };
                if let Some(k) = k {
                    push(k);
                }
            }
        }
        if s == Style::TelexInline && Some(i) == p {
            if let Some(k) = tk(t) {
                o.push(k);
            }
        }
    }
    if !matches!(s, Style::TelexInline | Style::Bare) {
        if let Some(k) = tk(t) {
            o.push(k);
        }
    }
    o
}
/// Telex hoặc VNI theo luật cũ, làm từng phím một, cho bỏ dấu tự do. check: kết quả không phải âm tiết thì trả lại phím thô
pub fn classic(raw: &str, vni: bool, check: bool, r: &Rules) -> String {
    let mut b: Vec<char> = vec![];
    let mut tone = 0u8;
    let mut stop = false;
    let mut hit = false;
    for c in raw.to_lowercase().chars() {
        if stop {
            b.push(c);
            continue;
        }
        let vow = b.iter().any(|c| is_vowel(*c));
        let t = if vni {
            "012345".find(c)
        } else {
            "zsfrxj".find(c)
        }
        .map(|x| x as u8);
        if let Some(t) = t {
            if vow {
                if t == tone && t > 0 {
                    tone = 0;
                    b.push(c);
                    stop = true;
                } else if t == 0 && tone == 0 {
                    b.push(c);
                } else {
                    tone = t;
                    hit = true;
                }
                continue;
            }
        }
        let find = |b: &Vec<char>, f: &dyn Fn(char) -> Option<char>| {
            (0..b.len()).rev().find_map(|i| f(b[i]).map(|m| (i, m)))
        };
        let h: Option<Box<dyn Fn(char) -> Option<char>>> = match (c, vni) {
            ('a' | 'e' | 'o', false) => Some(Box::new(move |x| {
                if x == c {
                    Some(match c {
                        'a' => 'â',
                        'e' => 'ê',
                        _ => 'ô',
                    })
                } else {
                    None
                }
            })),
            ('6', true) => Some(Box::new(|x| match x {
                'a' => Some('â'),
                'e' => Some('ê'),
                'o' => Some('ô'),
                _ => None,
            })),
            ('w', false) => Some(Box::new(|x| match x {
                'a' => Some('ă'),
                'o' => Some('ơ'),
                'u' => Some('ư'),
                _ => None,
            })),
            ('7', true) => Some(Box::new(|x| match x {
                'o' => Some('ơ'),
                'u' => Some('ư'),
                _ => None,
            })),
            ('8', true) => Some(Box::new(|x| if x == 'a' { Some('ă') } else { None })),
            ('d', false) | ('9', true) => {
                Some(Box::new(|x| if x == 'd' { Some('đ') } else { None }))
            }
            _ => None,
        };
        let mut done = false;
        if let Some(f) = h {
            if let Some((i, m)) = find(&b, &*f) {
                b[i] = m;
                if matches!(c, 'w' | '7') && m == 'ơ' && i > 0 && b[i - 1] == 'u' {
                    b[i - 1] = 'ư';
                }
                if matches!(c, 'w' | '7') && m == 'ư' && i + 1 < b.len() && b[i + 1] == 'o' {
                    b[i + 1] = 'ơ';
                }
                done = true;
            } else if c == 'w' && !vow {
                b.push('ư');
                done = true;
            }
        }
        if done {
            hit = true;
        } else {
            b.push(c);
        }
    }
    if !hit {
        return raw.to_string();
    }
    let s: String = b.iter().collect();
    if check && r.level(&s, tone) == 0 {
        return raw.to_string();
    }
    let t = compose(&s, tone, false);
    if raw.starts_with(|c: char| c.is_uppercase()) {
        let mut c = t.chars();
        c.next().map_or(String::new(), |f| {
            f.to_uppercase().collect::<String>() + c.as_str()
        })
    } else {
        t
    }
}
