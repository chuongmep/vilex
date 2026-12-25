//! Khoảng 50.000 ca phủ chỗ các bộ khác chưa thử: xoá lùi rồi kết thúc từ, Telex đổi thanh, kiểu
//! hoà thuý, quay con trỏ vào từ cũ, chạm Shift, chữ hoa và dấu câu khi đổi thanh, phím thừa và từ
//! dài.
//! Đáp án lấy từ luật chính tả, danh sách âm tiết, hoặc tính chất bắt buộc, không lấy từ Vilex.
//! Xem từng ca sai: VILEX_LOI=loi.txt cargo test --test phu -- --nocapture
use std::collections::{BTreeMap, HashSet};
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    syl::*,
    typer::*,
};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
fn engine() -> Engine {
    Engine::new(Model::load_static(MODEL).unwrap())
}

/// Phím đặc biệt trong chuỗi phím
const BACK: char = '\u{8}';
const SHIFT: char = '\u{e}';
const UNDO: char = '\u{1a}';
/// Dời con trỏ sang trái một chữ, như bấm phím mũi tên
const LEFT: char = '\u{2}';
/// Đưa con trỏ về cuối văn bản
const END: char = '\u{5}';

/// Ca sai nhiều nhất được phép, không tính ca nhập nhằng. Chỉ được giảm. Lần chạy đầu sai 1.468 ca:
/// nhóm A
/// (xoá lùi rồi kết thúc từ thì phím thô lọt ra, hoặc ươ mất móc của ư) và nhóm H (từ VNI một chữ
/// số cạnh tên viết hoa). Đã sửa hết
const MOST_BAD: usize = 0;
/// Nhóm đếm riêng: đề có hơn một đáp án hợp lý
const VAGUE: &str = "(Nhập nhằng, không tính)";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Run {
    /// gõ trong ô nhập, so chữ ra với đáp án
    Field,
    /// gõ qua lớp bộ gõ hệ thống: chỉ có xoá lùi và chèn
    System,
    /// gõ rồi chạm Shift đủ một vòng: phải về đúng chữ trước khi chạm
    Cycle,
}
#[derive(Clone)]
struct Case {
    group: &'static str,
    run: Run,
    method: Method,
    new_style: bool,
    keys: String,
    want: String,
}

fn typed(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        press(&mut t, e, c);
    }
    t.text.iter().collect()
}
fn press(t: &mut Typer, e: &mut Engine, c: char) {
    match c {
        BACK => t.backspace(),
        SHIFT => {
            t.switch(e, None);
        }
        UNDO => t.undo(),
        LEFT => {
            let (x, p) = (t.text.clone(), t.pos.saturating_sub(1));
            t.set(x, p);
        }
        END => {
            let x = t.text.clone();
            let n = x.len();
            t.set(x, n);
        }
        c => t.key(e, c),
    }
}
fn through_edits(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
    for c in keys.chars() {
        let r = match c {
            BACK => t.edit_backspace(),
            SHIFT => t.edit_switch(e),
            c => Some(t.edit_key(e, c)),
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
/// Gõ keys, rồi chạm Shift đủ số cách hiểu. Trả về (chữ sau một vòng, chữ trước khi chạm)
fn cycle(e: &mut Engine, keys: &str) -> (String, String) {
    e.reset();
    let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() {
        press(&mut t, e, c);
    }
    let before: String = t.text.iter().collect();
    let n = t.choices(e).map_or(0, |(_, w)| w.choices.len());
    if n >= 2 {
        for _ in 0..n {
            t.switch(e, None);
        }
    }
    (t.text.iter().collect(), before)
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    TelexEnd,
    TelexInline,
    VniEnd,
    VniInline,
}
const TONE_LETTER: [char; 6] = [' ', 's', 'f', 'r', 'x', 'j'];
fn tone_key(t: u8, vni: bool) -> char {
    if vni {
        (b'0' + t) as char
    } else {
        TONE_LETTER[t as usize]
    }
}
/// Phím để gõ một âm tiết đủ dấu
fn keys(base: &str, tone: u8, how: How, new_style: bool) -> String {
    let v: Vec<char> = base.chars().collect();
    let vni = matches!(how, How::VniEnd | How::VniInline);
    let inline = matches!(how, How::TelexInline | How::VniInline);
    let at = tone_pos(&v, new_style);
    let t = (tone > 0).then(|| tone_key(tone, vni));
    let mut o = String::new();
    for (i, &c) in v.iter().enumerate() {
        o.push(plain(c));
        let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ');
        if c == 'o' && i > 0 && v[i - 1] == 'o' && !vni {
            o.push('o');
        }
        let hat = match c {
            _ if pair => None,
            'â' | 'ê' | 'ô' => Some(if vni { '6' } else { plain(c) }),
            'ă' => Some(if vni { '8' } else { 'w' }),
            'ơ' | 'ư' => Some(if vni { '7' } else { 'w' }),
            'đ' => Some(if vni { '9' } else { 'd' }),
            _ => None,
        };
        o.extend(hat);
        if inline && Some(i) == at {
            o.extend(t);
        }
    }
    if !inline {
        o.extend(t);
    }
    o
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

fn cases(e: &Engine) -> Vec<Case> {
    let mut o: Vec<Case> = vec![];
    let mut r = Rnd(31337);
    let add = |o: &mut Vec<Case>,
               group: &'static str,
               run: Run,
               method: Method,
               keys: String,
               want: String| {
        o.push(Case {
            group,
            run,
            method,
            new_style: false,
            keys,
            want,
        })
    };
    let w = |b: &str, t: u8| compose(b, t, false);
    // âm tiết trong mô hình, hay gặp trước. Bỏ oo (xoong): VNI không phân biệt được với ô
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
    let is_en = |k: &str| e.model.en.contains_key(k.to_lowercase().as_str());
    // chữ Telex trùng một từ Anh thì cả hai cách hiểu đều đúng
    let vague = |k: &str| is_en(k);
    // như tests/many.rs: chữ không dấu, hoặc gõ đúng thanh mà một từ hay gặp hơn chỉ thêm mũ hay
    // gạch của đ
    let mut by: BTreeMap<(String, u8), Vec<(String, f32)>> = BTreeMap::new();
    for ((b, t), id) in &e.model.ids {
        by.entry((b.chars().map(plain).collect(), *t))
            .or_default()
            .push((b.clone(), e.model.uni(*id)));
    }
    let odd = |b: &str, t: u8| {
        if t == 0 && b.is_ascii() {
            return true;
        }
        let Some(id) = e.model.ids.get(&(b.to_string(), t)) else {
            return false;
        };
        let mine = e.model.uni(*id);
        let bar = |s: &str| s.starts_with('đ');
        let hats = |s: &str| s.chars().skip(1).filter(|c| plain(*c) != *c).count();
        by[&(b.chars().map(plain).collect(), t)]
            .iter()
            .any(|(x, c)| {
                x != b
                    && *c < mine
                    && bar(x) >= bar(b)
                    && b.chars()
                        .zip(x.chars())
                        .all(|(p, q)| p == q || plain(p) == p)
                    && (hats(b) == 0 || hats(x) > hats(b))
            })
    };
    // chữ còn lại sau khi xoá mà viết không chuẩn, như loà thay cho lòa: lõi được phép chuẩn hoá
    let unusual = |s: &str| {
        parse(&s.to_lowercase()).is_some_and(|(b, t)| compose(&b, t, false) != s.to_lowercase())
    };
    let mut tones: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    for (b, t) in &syl {
        tones.entry(b.as_str()).or_default().push(*t);
    }
    for v in tones.values_mut() {
        v.sort();
    }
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
    let common: Vec<&(String, u8)> = syl
        .iter()
        .take(2000)
        .filter(|(b, t)| !vague(&keys(b, *t, How::TelexEnd, false)) && !(*t == 0 && b.is_ascii()))
        .collect();

    // A. xoá lùi rồi kết thúc từ: chữ đang thấy trên màn hình phải giữ nguyên
    let ends = [" ", ", ", ". ", "? ", "\n"];
    let mut n = 0;
    for (i, (b, t)) in syl.iter().chain(syl.iter()).enumerate() {
        let full = w(b, *t);
        let len = full.chars().count();
        if len < 2 {
            continue;
        }
        let pass = i / syl.len();
        let how = [How::TelexEnd, How::VniEnd, How::TelexInline, How::VniInline][(i + pass) % 4];
        let k = keys(b, *t, how, false);
        let cut = 1 + (i + pass) % 3;
        if cut >= len {
            continue;
        }
        let left: String = full.chars().take(len - cut).collect();
        let end = ends[i % ends.len()];
        let run = if i % 4 == 3 { Run::System } else { Run::Field };
        let g = if vague(&k) || odd(b, *t) || unusual(&left) {
            VAGUE
        } else if run == Run::System {
            "A. Xoá lùi rồi kết thúc từ, bộ gõ hệ thống"
        } else {
            "A. Xoá lùi rồi kết thúc từ"
        };
        add(
            &mut o,
            g,
            run,
            if matches!(how, How::VniEnd | How::VniInline) {
                Method::Vni
            } else {
                Method::Mix
            },
            format!("{k}{}{end}", BACK.to_string().repeat(cut)),
            format!("{left}{end}"),
        );
        n += 1;
        if n >= 12000 {
            break;
        }
    }

    // B. Telex đổi thanh: vif rồi s ra ví, bỏ dấu bằng z
    let mut n = 0;
    for (i, &(b, a, z)) in pairs.iter().enumerate() {
        let k0 = keys(b, a, How::TelexEnd, false);
        let k = format!("{k0}{}", tone_key(z, false));
        let g = if vague(&k) || vague(&k0) || odd(b, z) {
            VAGUE
        } else {
            "B. Telex đổi thanh ngay sau thanh"
        };
        add(
            &mut o,
            g,
            Run::Field,
            if i % 3 == 0 {
                Method::Telex
            } else {
                Method::Mix
            },
            k + " ",
            w(b, z) + " ",
        );
        n += 1;
        if n >= 10000 {
            break;
        }
    }
    for (b, ts) in &tones {
        if !ts.contains(&0) {
            continue;
        }
        for &a in ts.iter().filter(|t| **t > 0) {
            let k0 = keys(b, a, How::TelexEnd, false);
            let k = format!("{k0}z");
            let g = if vague(&k) || vague(&k0) || odd(b, 0) {
                VAGUE
            } else {
                "B. Telex bỏ thanh bằng z"
            };
            if r.next(3) == 0 {
                add(&mut o, g, Run::Field, Method::Mix, k + " ", w(b, 0) + " ");
            }
        }
    }
    for _ in 0..1500 {
        let &(b, a, z) = r.pick(&pairs);
        let y = *r.pick(&tones[b]);
        if y == 0 || y == z {
            continue;
        }
        let k = format!(
            "{}{}{}",
            keys(b, a, How::TelexEnd, false),
            tone_key(z, false),
            tone_key(y, false)
        );
        add(
            &mut o,
            if vague(&k) || odd(b, y) {
                VAGUE
            } else {
                "B. Telex đổi thanh hai lần"
            },
            Run::Field,
            Method::Mix,
            k + " ",
            w(b, y) + " ",
        );
    }

    // C. kiểu hoà, thuý: dấu đặt theo kiểu mới. Kiểu cũ đã được các bộ khác thử
    let mut n = 0;
    for (i, (b, t)) in syl.iter().enumerate() {
        let diff = compose(b, *t, true) != compose(b, *t, false);
        for how in [How::TelexEnd, How::TelexInline, How::VniEnd, How::VniInline] {
            if !diff && how != [How::TelexEnd, How::VniEnd][i % 4 / 2] {
                continue;
            }
            let k = keys(b, *t, how, true);
            let want = compose(b, *t, true);
            let g = if vague(&k) || odd(b, *t) {
                VAGUE
            } else if diff {
                "C. Kiểu hoà thuý, chữ đổi chỗ dấu"
            } else {
                "C. Kiểu hoà thuý, chữ không đổi"
            };
            for up in [false, true] {
                if up && !diff {
                    continue;
                }
                let (k, x) = if up {
                    (title(&k), title(&want))
                } else {
                    (k.clone(), want.clone())
                };
                o.push(Case {
                    group: g,
                    run: Run::Field,
                    method: Method::Mix,
                    new_style: true,
                    keys: k + " ",
                    want: x + " ",
                });
                n += 1;
            }
        }
        if n >= 5000 {
            break;
        }
    }

    // D. quay con trỏ về cuối một từ cũ rồi đổi thanh hoặc thêm thanh. Các từ khác giữ nguyên
    let fix: Vec<&(&str, u8, u8)> = pairs
        .iter()
        .filter(|(b, a, _)| common.iter().any(|x| x.0 == *b && x.1 == *a))
        .collect();
    let bare: Vec<(&str, u8)> = tones
        .iter()
        .filter(|(b, ts)| {
            ts.contains(&0) && b.chars().count() > 1 && !is_en(&keys(b, 0, How::TelexEnd, false))
        })
        .flat_map(|(b, ts)| ts.iter().filter(|t| **t > 0).map(move |t| (*b, *t)))
        .collect();
    for i in 0..6000 {
        let n = 2 + r.next(3);
        let at = r.next(n - 1);
        let vni = i % 2 == 1;
        let how = if vni { How::VniEnd } else { How::TelexEnd };
        let (mut k, mut want, mut tail) = (String::new(), String::new(), 0usize);
        let add_tone = i % 3 == 2;
        for j in 0..n {
            let (piece, out, done) = if j == at {
                if add_tone {
                    let &(b, z) = r.pick(&bare);
                    (keys(b, 0, how, false), w(b, 0), w(b, z))
                } else {
                    let &&(b, a, z) = r.pick(&fix);
                    (keys(b, a, how, false), w(b, a), w(b, z))
                }
            } else {
                let (b, t) = r.pick(&common);
                let x = w(b, *t);
                (keys(b, *t, how, false), x.clone(), x)
            };
            k += &piece;
            k.push(' ');
            want += &done;
            want.push(' ');
            if j > at {
                tail += out.chars().count() + 1;
            }
        }
        // con trỏ đứng sau dấu cách của từ đó, lùi thêm một chữ để đứng ngay cuối từ
        let z = tone_key(parse(want.split(' ').nth(at).unwrap()).unwrap().1, vni);
        let keys_all = format!("{k}{}{z}{END}", LEFT.to_string().repeat(tail + 1));
        add(
            &mut o,
            if add_tone {
                "D. Quay về từ cũ rồi thêm thanh"
            } else {
                "D. Quay về từ cũ rồi đổi thanh"
            },
            Run::Field,
            if vni { Method::Vni } else { Method::Mix },
            keys_all,
            want,
        );
    }

    // E. chạm Shift: đủ một vòng về chữ cũ, đổi xong gõ tiếp vẫn giữ, hoàn tác trả lại chữ cũ
    let en_words: Vec<&str> = {
        let mut v: Vec<(f32, &str)> = e.model.en.iter().map(|(w, c)| (*c, *w)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        v.into_iter()
            .map(|x| x.1)
            .filter(|w| w.len() > 2 && w.bytes().all(|c| c.is_ascii_lowercase()))
            .take(3000)
            .collect()
    };
    for i in 0..3000 {
        let k = if i % 3 == 0 {
            en_words[r.next(en_words.len())].to_string()
        } else {
            let (b, t) = r.pick(&common);
            keys(b, *t, [How::TelexEnd, How::VniEnd][i % 2], false)
        };
        let pre = [
            "",
            "hoom nay ",
            "ddi ",
            "minhf ",
            "the ",
            "cho tooi ",
            "I think ",
        ][i % 7];
        o.push(Case {
            group: "E. Chạm Shift đủ một vòng",
            run: Run::Cycle,
            method: Method::Mix,
            new_style: false,
            keys: format!("{pre}{k} "),
            want: String::new(),
        });
    }
    for i in 0..3000 {
        let (b, t) = r.pick(&common);
        let k = keys(b, *t, [How::TelexEnd, How::VniEnd][i % 2], false);
        let x = w(b, *t);
        // hoàn tác ngay sau khi chạm phải về đúng chữ đã gõ
        o.push(Case {
            group: "E. Chạm Shift rồi hoàn tác",
            run: Run::Field,
            method: Method::Mix,
            new_style: false,
            keys: format!("{k} {SHIFT}{UNDO}"),
            want: format!("{x} "),
        });
    }

    // H. chữ hoa và dấu câu khi đổi thanh, tên riêng viết hoa giữa từ
    let marks = [",", ".", "?", "!", ":", ";", ")", "\"", "...", "-"];
    let mut n = 0;
    for (i, &(b, a, z)) in pairs.iter().enumerate().step_by(2) {
        let vni = i % 4 == 0;
        let k = format!(
            "{}{}",
            keys(b, a, if vni { How::VniEnd } else { How::TelexEnd }, false),
            tone_key(z, vni)
        );
        if !vni && (vague(&k) || vague(&keys(b, a, How::TelexEnd, false))) {
            continue;
        }
        let m = marks[i / 2 % marks.len()];
        let (k, x) = if m == ")" {
            (format!("({k})"), format!("({})", w(b, z)))
        } else {
            (format!("{k}{m}"), format!("{}{m}", w(b, z)))
        };
        add(
            &mut o,
            "H. Đổi thanh rồi dấu câu dính liền",
            Run::Field,
            if vni { Method::Vni } else { Method::Mix },
            k + " ",
            x + " ",
        );
        n += 1;
        if n >= 2500 {
            break;
        }
    }
    let mut n = 0;
    for &(b, a, z) in pairs.iter().filter(|x| x.0.chars().count() > 1).step_by(3) {
        let k0 = keys(b, a, How::TelexEnd, false);
        let k = format!("{k0}{}", tone_key(z, false));
        if vague(&k) || vague(&k0) {
            continue;
        }
        let x = w(b, z);
        add(
            &mut o,
            "H. Telex đổi thanh, hoa chữ đầu",
            Run::Field,
            Method::Mix,
            title(&k) + " ",
            title(&x) + " ",
        );
        add(
            &mut o,
            "H. Telex đổi thanh, hoa cả từ",
            Run::Field,
            Method::Mix,
            k.to_uppercase() + " ",
            x.to_uppercase() + " ",
        );
        n += 2;
        if n >= 1500 {
            break;
        }
    }
    let brands = [
        "iPhone",
        "iPad",
        "macOS",
        "iOS",
        "McDonald",
        "YouTube",
        "GitHub",
        "LinkedIn",
        "TikTok",
        "PowerPoint",
        "JavaScript",
        "TypeScript",
        "PlayStation",
        "OpenAI",
        "ChatGPT",
        "WhatsApp",
        "PayPal",
        "eBay",
        "AirPods",
        "MacBook",
        "FedEx",
        "DeepMind",
        "SpaceX",
        "NodeJS",
        "PostgreSQL",
        "MySQL",
        "WordPress",
        "VnExpress",
        "ZaloPay",
        "MoMo",
        "ViettelPost",
        "GrabFood",
        "ShopeeFood",
        "VinFast",
        "BigC",
        "CoopMart",
        "FPTShop",
        "TheGioiDiDong",
        "DienMayXanh",
        "HoaSen",
    ];
    for _ in 0..1000 {
        let x = *r.pick(&brands);
        let (b1, t1) = r.pick(&common);
        let (b2, t2) = r.pick(&common);
        let how = *r.pick(&[How::TelexEnd, How::VniEnd]);
        add(
            &mut o,
            "H. Tên viết hoa giữa từ trong câu",
            Run::Field,
            Method::Mix,
            format!(
                "{} {x} {} ",
                keys(b1, *t1, how, false),
                keys(b2, *t2, how, false)
            ),
            format!("{} {x} {} ", w(b1, *t1), w(b2, *t2)),
        );
    }

    // I. từ dài và gõ dư một chữ giữa từ rồi xoá ngay
    for (b, t) in &syl {
        for how in [How::TelexEnd, How::TelexInline, How::VniEnd, How::VniInline] {
            let k = keys(b, *t, how, false);
            if k.chars().count() < 8 {
                continue;
            }
            add(
                &mut o,
                if vague(&k) || odd(b, *t) {
                    VAGUE
                } else {
                    "I. Từ dài, tám phím trở lên"
                },
                Run::Field,
                Method::Mix,
                k + " ",
                w(b, *t) + " ",
            );
        }
    }
    let mut n = 0;
    while n < 3700 {
        let (b, t) = r.pick(&common);
        let how = *r.pick(&[How::TelexEnd, How::TelexInline, How::VniEnd, How::VniInline]);
        let k = keys(b, *t, how, false);
        let cs: Vec<char> = k.chars().collect();
        if cs.len() < 3 {
            continue;
        }
        let at = 1 + r.next(cs.len() - 1);
        let junk = *r.pick(&['k', 'q', 'v', 'b', 'h']);
        let mut kk: String = cs[..at].iter().collect();
        kk.push(junk);
        kk.push(BACK);
        kk.extend(&cs[at..]);
        add(
            &mut o,
            if vague(&k) {
                VAGUE
            } else {
                "I. Gõ dư một chữ giữa từ rồi xoá ngay"
            },
            Run::Field,
            if matches!(how, How::VniEnd | How::VniInline) {
                Method::Vni
            } else {
                Method::Mix
            },
            kk + " ",
            w(b, *t) + " ",
        );
        n += 1;
    }
    let mut seen = HashSet::new();
    o.retain(|c| seen.insert((c.keys.clone(), c.method as u8, c.new_style, c.run as u8)));
    o
}

#[test]
fn more_cases() {
    let all = cases(&engine());
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<(usize, String)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..n)
            .map(|k| {
                let all = &all;
                s.spawn(move || {
                    let mut e = engine();
                    (k..all.len())
                        .step_by(n)
                        .filter_map(|i| {
                            let c = &all[i];
                            e.method = c.method;
                            e.new_style = c.new_style;
                            let (g, want) = match c.run {
                                Run::Field => (typed(&mut e, &c.keys), c.want.clone()),
                                Run::System => (through_edits(&mut e, &c.keys), c.want.clone()),
                                Run::Cycle => cycle(&mut e, &c.keys),
                            };
                            (g != want).then(|| (i, format!("{g:?}, cần {want:?}")))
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
        log += &format!("{}\t{:?}\t{}\n", c.group, c.keys, g);
        let s = shown.entry(c.group).or_default();
        if *s < 6 && c.group != VAGUE {
            *s += 1;
            println!("  {}: {:?} ({:?}) ra {g}", c.group, c.keys, c.method);
        }
    }
    if let Ok(f) = std::env::var("VILEX_LOI") {
        std::fs::write(f, log).unwrap();
    }
    for (g, (b, n)) in &sum {
        println!("{g}: sai {b} trên {n}");
    }
    let (v, vn) = sum.get(VAGUE).copied().unwrap_or_default();
    println!(
        "tổng: {} ca, sai {} trên {} ca có đáp án chắc chắn",
        all.len(),
        bad.len() - v,
        all.len() - vn
    );
    assert!(
        all.len() >= 41_000,
        "phải có ít nhất 41.000 ca, đang có {}",
        all.len()
    );
    assert!(
        bad.len() - v == MOST_BAD,
        "sai {} ca, nhiều hơn mức cho phép {MOST_BAD}",
        bad.len() - v
    );
}
