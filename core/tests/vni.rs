//! Hơn 50.000 ca cho kiểu gõ VNI, sinh tự động. Đáp án lấy từ luật chính tả và danh sách âm tiết,
//! không lấy từ Vilex.
//! Trọng tâm là sửa dấu: gõ vi2 rồi bấm 1 phải ra ví, như mọi bộ gõ VNI.
//! Xem từng ca sai: VILEX_LOI=loi.txt cargo test --test vni -- --nocapture
use std::collections::BTreeMap;
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    syl::*,
    typer::*,
};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
fn engine(m: Method) -> Engine {
    let mut e = Engine::new(Model::load_static(MODEL).unwrap());
    e.method = m;
    e
}

const BACK: char = '\u{8}';
/// Ca sai nhiều nhất được phép. Chỉ được giảm
const MOST_BAD: usize = 0;

/// Gõ trong một ô nhập, như trang web
fn typed(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        if c == BACK {
            t.backspace()
        } else {
            t.key(e, c)
        }
    }
    t.text.iter().collect()
}
/// Gõ qua lớp bộ gõ hệ thống như Windows và macOS: chỉ có xoá lùi và chèn
fn through_edits(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
    for c in keys.chars() {
        let r = if c == BACK {
            t.edit_backspace()
        } else {
            Some(t.edit_key(e, c))
        };
        match r {
            Some(r) => {
                app.truncate(app.len().saturating_sub(r.delete));
                app.extend(r.insert.chars());
            }
            None if c == BACK => {
                app.pop();
            }
            None => {}
        }
    }
    app.iter().collect()
}

/// Cách đặt phím dấu
#[derive(Clone, Copy, PartialEq)]
enum How {
    End,
    Inline,
    HatLast,
}
/// Phím VNI của một âm tiết. Thanh đặt theo how, mũ, móc và gạch của đ đặt ngay sau chữ, trừ
/// HatLast
fn vni(base: &str, tone: u8, how: How) -> String {
    let v: Vec<char> = base.chars().collect();
    let at = tone_pos(&v, false);
    let t = (tone > 0).then(|| (b'0' + tone) as char);
    let (mut o, mut late) = (String::new(), String::new());
    for (i, &c) in v.iter().enumerate() {
        o.push(plain(c));
        let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ'); // uo7 cho cả hai chữ
        let hat = match c {
            _ if pair => None,
            'â' | 'ê' | 'ô' => Some('6'),
            'ă' => Some('8'),
            'ơ' | 'ư' => Some('7'),
            'đ' => Some('9'),
            _ => None,
        };
        if let Some(h) = hat {
            if how == How::HatLast && c != 'đ' {
                late.push(h)
            } else {
                o.push(h)
            }
        }
        if how == How::Inline && Some(i) == at {
            o.extend(t);
        }
    }
    o += &late;
    if how != How::Inline {
        o.extend(t);
    }
    o
}
fn digit(t: u8) -> char {
    (b'0' + t) as char
}
fn title(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

struct Rnd(u64);
impl Rnd {
    fn next(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.next(v.len())]
    }
}

#[derive(Clone)]
struct Case {
    group: &'static str,
    method: Method,
    system: bool,
    keys: String,
    want: String,
}

fn cases(e: &Engine) -> Vec<Case> {
    let mut o: Vec<Case> = vec![];
    let mut r = Rnd(2026);
    let push = |o: &mut Vec<Case>, group, keys: String, want: String| {
        o.push(Case {
            group,
            method: Method::Vni,
            system: false,
            keys,
            want,
        })
    };
    // âm tiết trong mô hình, hay gặp trước. Bỏ oo (xoong, soóc): VNI không phân biệt được với ô
    let mut s: Vec<(f32, String, u8)> = e
        .model
        .ids
        .iter()
        .map(|((b, t), id)| (e.model.uni(*id), b.clone(), *t))
        .filter(|x| !x.1.contains("oo"))
        .collect();
    s.sort_by(|a, b| {
        a.0.total_cmp(&b.0)
            .then_with(|| (&a.1, a.2).cmp(&(&b.1, b.2)))
    });
    let syl: Vec<(String, u8)> = s.into_iter().map(|x| (x.1, x.2)).collect();
    let w = |b: &str, t: u8| compose(b, t, false);
    // các thanh có thật của từng phần âm tiết không thanh
    let mut tones: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for (b, t) in &syl {
        tones.entry(b.as_str()).or_default().push(*t);
    }
    for v in tones.values_mut() {
        v.sort();
    }

    // 1. mọi âm tiết, đủ dấu, ba cách đặt phím
    for (how, g) in [
        (How::End, "Đủ dấu, thanh cuối từ"),
        (How::Inline, "Đủ dấu, thanh ngay sau nguyên âm"),
        (How::HatLast, "Đủ dấu, mũ cuối từ rồi thanh"),
    ] {
        for (b, t) in &syl {
            let k = vni(b, *t, how);
            if how != How::End && k == vni(b, *t, How::End) {
                continue;
            }
            push(&mut o, g, k + " ", w(b, *t) + " ");
        }
    }
    // 2. đổi thanh một lần: vi2 rồi 1 ra ví. Mọi cặp thanh mà cả hai đều có thật
    let pairs: Vec<(&str, u8, u8)> = tones
        .iter()
        .flat_map(|(b, ts)| {
            ts.iter().flat_map(move |&a| {
                ts.iter()
                    .filter(move |&&z| z != a && z != 0)
                    .map(move |&z| (*b, a, z))
            })
        })
        .filter(|x| x.1 > 0)
        .collect();
    for &(b, a, z) in &pairs {
        push(
            &mut o,
            "Đổi thanh ngay sau thanh",
            format!("{}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
    }
    // đang gõ dở, chưa cách: chữ trên màn hình phải đổi ngay
    for &(b, a, z) in pairs.iter().step_by(3) {
        push(
            &mut o,
            "Đổi thanh, chưa gõ dấu cách",
            format!("{}{}", vni(b, a, How::End), digit(z)),
            w(b, z),
        );
    }
    // thanh gõ ngay sau nguyên âm rồi đổi luôn tại đó, sau đó mới gõ phần còn lại: ho2 rồi 1 rồi a
    // ra hóa
    for &(b, a, z) in pairs.iter().step_by(4) {
        let k = vni(b, a, How::Inline);
        let Some(i) = k.find(digit(a)) else { continue };
        if i + 1 == k.len() {
            continue;
        }
        push(
            &mut o,
            "Đổi thanh giữa từ",
            format!("{}{}{} ", &k[..=i], digit(z), &k[i + 1..]),
            w(b, z) + " ",
        );
    }
    // 3. đổi hai lần
    for _ in 0..4000 {
        let &(b, a, z) = r.pick(&pairs);
        let ts = &tones[b];
        let y = *r.pick(ts);
        if y == 0 || y == z {
            continue;
        }
        push(
            &mut o,
            "Đổi thanh hai lần",
            format!("{}{}{} ", vni(b, a, How::End), digit(z), digit(y)),
            w(b, y) + " ",
        );
    }
    // 4. bỏ thanh bằng số 0
    for (b, ts) in &tones {
        if !ts.contains(&0) || b.is_ascii() && b.len() < 2 {
            continue;
        }
        for &a in ts.iter().filter(|t| **t > 0) {
            push(
                &mut o,
                "Bỏ thanh bằng số 0",
                format!("{}0 ", vni(b, a, How::End)),
                w(b, 0) + " ",
            );
        }
    }
    // 5. xoá chữ cuối, gõ lại chữ đó rồi gõ số thanh mới. Trên màn hình không có số để xoá: ví chỉ
    // có chữ í
    for &(b, a, z) in pairs.iter().step_by(2) {
        let Some(l) = b.chars().last().filter(|c| c.is_ascii()) else {
            continue;
        };
        push(
            &mut o,
            "Xoá chữ cuối, gõ lại rồi đổi thanh",
            format!("{}{BACK}{l}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
    }
    // 6. gõ xong, cách, xoá dấu cách rồi đổi thanh
    for &(b, a, z) in pairs.iter().step_by(3) {
        push(
            &mut o,
            "Quay lại sau dấu cách rồi đổi thanh",
            format!("{} {BACK}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
    }
    // 7. chữ hoa. Âm tiết một chữ viết hoa trông như mã (A12, B12), nên chỉ lấy từ hai chữ trở lên
    for &(b, a, z) in pairs.iter().step_by(2) {
        let (k, x) = (
            format!("{}{} ", vni(b, a, How::End), digit(z)),
            w(b, z) + " ",
        );
        if b.chars().count() > 1 {
            push(&mut o, "Đổi thanh, hoa chữ đầu", title(&k), title(&x));
            push(
                &mut o,
                "Đổi thanh, hoa cả từ",
                k.to_uppercase(),
                x.to_uppercase(),
            );
        }
    }
    // 8. trong câu: ba đến sáu từ hay gặp, một từ được đổi thanh
    let common: Vec<&(String, u8)> = syl.iter().take(2500).collect();
    let fix: Vec<&(&str, u8, u8)> = pairs
        .iter()
        .filter(|(b, _, z)| common.iter().take(2500).any(|x| x.0 == *b && x.1 == *z))
        .collect();
    for _ in 0..8000 {
        let n = 3 + r.next(4);
        let at = r.next(n);
        let (mut k, mut x) = (String::new(), String::new());
        for i in 0..n {
            if i == at {
                let &&(b, a, z) = r.pick(&fix);
                k += &format!("{}{}", vni(b, a, How::End), digit(z));
                x += &w(b, z);
            } else {
                let (b, t) = r.pick(&common);
                k += &vni(b, *t, [How::End, How::Inline][r.next(2)]);
                x += &w(b, *t);
            }
            k.push(' ');
            x.push(' ');
        }
        push(&mut o, "Đổi thanh trong câu", k, x);
    }
    // 9. kiểu Mix, mặc định của Vilex, cũng phải đổi được thanh bằng số. Bỏ âm tiết một chữ: ở kiểu
    // này u23, a12 là mã
    for &(b, a, z) in pairs.iter().step_by(2).filter(|x| x.0.chars().count() > 1) {
        o.push(Case {
            group: "Kiểu Mix, đổi thanh bằng số",
            method: Method::Mix,
            system: false,
            keys: format!("{}{} ", vni(b, a, How::End), digit(z)),
            want: w(b, z) + " ",
        });
    }
    // 11. kiểu Mix: chữ rồi số 10 tới 50 là số thật, không phải thanh rồi bỏ thanh: win10, ba10.
    // Chỉ lấy chữ không có mũ
    for (b, ts) in &tones {
        if !b.is_ascii() || b.len() < 2 {
            continue;
        }
        for &a in ts.iter().filter(|t| **t > 0) {
            let k = format!("{}0 ", vni(b, a, How::End));
            o.push(Case {
                group: "Kiểu Mix, chữ rồi số 10 tới 50",
                method: Method::Mix,
                system: false,
                keys: k.clone(),
                want: k,
            });
        }
    }
    // 10. qua lớp bộ gõ hệ thống, như Windows và macOS
    for &(b, a, z) in pairs.iter().step_by(3) {
        o.push(Case {
            group: "Bộ gõ hệ thống, đổi thanh",
            method: Method::Vni,
            system: true,
            keys: format!("{}{} ", vni(b, a, How::End), digit(z)),
            want: w(b, z) + " ",
        });
    }
    o
}

#[test]
fn vni_cases() {
    let all = cases(&engine(Method::Vni));
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<(usize, String)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|k| {
                let all = &all;
                s.spawn(move || {
                    let (mut vni, mut mix) = (engine(Method::Vni), engine(Method::Mix));
                    (k..all.len())
                        .step_by(n)
                        .filter_map(|i| {
                            let c = &all[i];
                            let e = if c.method == Method::Mix {
                                &mut mix
                            } else {
                                &mut vni
                            };
                            let g = if c.system {
                                through_edits(e, &c.keys)
                            } else {
                                typed(e, &c.keys)
                            };
                            (g != c.want).then_some((i, g))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut sum: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for c in &all {
        sum.entry(c.group).or_default().1 += 1;
    }
    let mut bad = bad;
    bad.sort();
    let mut log = String::new();
    let mut shown: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, g) in &bad {
        let c = &all[*i];
        sum.get_mut(c.group).unwrap().0 += 1;
        log += &format!(
            "{}\t{}\t{}\t{}\n",
            c.group,
            c.keys.escape_debug(),
            g.escape_debug(),
            c.want.escape_debug()
        );
        let s = shown.entry(c.group).or_default();
        if *s < 8 {
            *s += 1;
            println!("  {}: {:?} ra {:?}, cần {:?}", c.group, c.keys, g, c.want);
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f, log).unwrap();
    }
    for (g, (b, n)) in &sum {
        println!("{g}: sai {b} trên {n}");
    }
    println!("tổng VNI: sai {} trên {}", bad.len(), all.len());
    assert!(
        all.len() >= 50_000,
        "phải có ít nhất 50.000 ca, đang có {}",
        all.len()
    );
    assert!(
        bad.len() == MOST_BAD,
        "VNI sai {} ca, nhiều hơn mức cho phép {MOST_BAD}",
        bad.len()
    );
}
