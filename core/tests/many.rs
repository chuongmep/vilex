//! Hơn mười nghìn ca kiểm tra sinh tự động. Đáp án lấy từ luật chính tả hoặc từ chính chuỗi đem gõ, không lấy từ Vilex.
//! Xem từng ca sai: VILEX_LOI=loi.txt cargo test --test many. Thêm câu thật, mỗi dòng một câu: VILEX_CAU=cau.txt
use std::collections::{BTreeMap, HashSet};
use vilex_core::{engine::Engine, model::Model, syl::*, typer::*};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");
fn engine() -> Engine { Engine::new(Model::load_static(MODEL).unwrap()) }

const BACK: char = '\u{8}';
const SHIFT: char = '\u{e}';
/// Gõ trong một ô nhập
fn typed(e: &mut Engine, keys: &str) -> String {
    e.reset(); let mut t = Typer::new(Kind::Vilex);
    for c in keys.chars() { match c { BACK => t.backspace(), SHIFT => { t.switch(e, None); } c => t.key(e, c) } }
    t.text.iter().collect()
}
#[derive(Clone)]
struct Case { group: &'static str, keys: String, want: String }

/// Các cách gõ đủ dấu cùng một âm tiết
#[derive(Clone, Copy, PartialEq)]
enum How { TelexEnd, TelexInline, TelexToneFirst, TelexHatLast, VniEnd, VniInline, VniHatLast, HatLetterToneDigit }
const HOWS: [(How, &str); 8] = [(How::TelexEnd, "Telex, thanh cuối từ"), (How::TelexInline, "Telex, thanh ngay sau nguyên âm"), (How::TelexToneFirst, "Telex, thanh trước dấu mũ"), (How::TelexHatLast, "Telex, mũ cuối từ rồi thanh"),
    (How::VniEnd, "VNI, thanh cuối từ"), (How::VniInline, "VNI, thanh ngay sau nguyên âm"), (How::VniHatLast, "VNI, mũ cuối từ rồi thanh"), (How::HatLetterToneDigit, "Mũ bằng chữ, thanh bằng số")];
fn type_word(base: &str, tone: u8, how: How) -> String {
    use How::*;
    let v: Vec<char> = base.chars().collect(); let vni = matches!(how, VniEnd | VniInline | VniHatLast);
    let t = match (tone, vni || how == HatLetterToneDigit) { (0, _) => None, (t, true) => Some((b'0' + t) as char), (t, false) => Some([' ', 's', 'f', 'r', 'x', 'j'][t as usize]) };
    let at = tone_pos(&v, false); let (mut o, mut late) = (String::new(), String::new());
    for (i, &c) in v.iter().enumerate() {
        o.push(plain(c));
        let pair = c == 'ư' && v.get(i + 1) == Some(&'ơ'); // uow, uo7 cho cả hai chữ
        let hat = match c { _ if pair => None, 'â' | 'ê' | 'ô' => Some(if vni { '6' } else { plain(c) }), 'ă' => Some(if vni { '8' } else { 'w' }), 'ơ' | 'ư' => Some(if vni { '7' } else { 'w' }), 'đ' => Some(if vni { '9' } else { 'd' }), _ => None };
        let here = Some(i) == at;
        // oo thật, như xoong: Telex gõ ba chữ o
        if c == 'o' && i > 0 && v[i - 1] == 'o' && !vni { o.push('o'); }
        if how == TelexToneFirst && here { o.extend(t); }
        if let Some(h) = hat { if matches!(how, TelexHatLast | VniHatLast) && c != 'đ' { late.push(h) } else { o.push(h) } }
        if matches!(how, TelexInline | VniInline) && here { o.extend(t); }
    }
    o += &late; if !matches!(how, TelexInline | VniInline | TelexToneFirst) { o.extend(t); } o
}
fn title(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) }

struct Rnd(u64);
impl Rnd { fn next(&mut self, n: usize) -> usize { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 33) as usize) % n } fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.next(v.len())] } }

/// Nhóm đếm riêng, đề có nhiều đáp án
const VAGUE: &str = "(Nhập nhằng, không tính)";
struct Data { /** âm tiết trong mô hình, hay gặp trước */ syl: Vec<(String, u8)>, /** từ Anh, hay gặp trước */ en: Vec<&'static str>, /** mọi chuỗi phím Telex đủ dấu */ telex: HashSet<String> }
fn data(e: &Engine) -> Data {
    let mut s: Vec<(f32, String, u8)> = e.m.ids.iter().map(|((b, t), id)| (e.m.uni(*id), b.clone(), *t)).collect();
    s.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| (&a.1, a.2).cmp(&(&b.1, b.2))));
    let syl: Vec<(String, u8)> = s.into_iter().map(|x| (x.1, x.2)).collect();
    let mut en: Vec<(f32, &'static str)> = e.m.en.iter().map(|(w, c)| (*c, *w)).collect(); en.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
    let mut telex = HashSet::new();
    for (b, t) in &syl { for h in [How::TelexEnd, How::TelexInline, How::TelexToneFirst, How::TelexHatLast] { telex.insert(type_word(b, *t, h)); } }
    Data { syl, en: en.into_iter().map(|x| x.1).filter(|w| w.len() > 1 && w.bytes().all(|c| c.is_ascii_lowercase())).collect(), telex }
}

fn cases(e: &Engine) -> Vec<Case> {
    let d = data(e); let mut o: Vec<Case> = vec![]; let mut r = Rnd(7);
    let word = |b: &str, t: u8| compose(b, t, false);
    let is_en = |k: &str| e.m.en.contains_key(k);
    // Đề không có một đáp án duy nhất: chữ không gõ dấu nào, hoặc gõ đúng thanh mà có một từ khác hay gặp hơn chỉ thêm mũ hay gạch của đ.
    // Vilex cố ý đoán ở đây, nên đếm riêng, không tính là đúng hay sai
    let mut by: BTreeMap<(String, u8), Vec<(String, f32)>> = BTreeMap::new();
    for ((b, t), id) in &e.m.ids { by.entry((b.chars().map(plain).collect(), *t)).or_default().push((b.clone(), e.m.uni(*id))); }
    let vague = |b: &str, t: u8| {
        if t == 0 && b.is_ascii() { return true; }
        let mine = e.m.uni(e.m.ids[&(b.to_string(), t)]); let bar = |s: &str| s.starts_with('đ'); let hats = |s: &str| s.chars().skip(1).filter(|c| plain(*c) != *c).count();
        by[&(b.chars().map(plain).collect(), t)].iter().any(|(x, c)| x != b && *c < mine && bar(x) >= bar(b) && b.chars().zip(x.chars()).all(|(p, q)| p == q || plain(p) == p) && (hats(b) == 0 || hats(x) > hats(b)))
    };
    // 1. mọi âm tiết, đủ dấu, đứng một mình. Trùng từ Anh thì để riêng vì cả hai cách hiểu đều đúng
    for (h, name) in HOWS { for (b, t) in &d.syl {
        let k = type_word(b, *t, h); let want = word(b, *t); if k != want && is_en(&k) { continue; }
        o.push(Case { group: if vague(b, *t) || b.contains("oo") && name.starts_with("VNI") { VAGUE } else { name }, keys: k + " ", want: want + " " });
    } }
    // 2. chữ hoa
    for (b, t) in &d.syl {
        let (k, w) = (type_word(b, *t, How::TelexEnd), word(b, *t)); if is_en(&k) { continue; }
        if vague(b, *t) { continue; }
        o.push(Case { group: "Viết hoa chữ đầu", keys: title(&k) + " ", want: title(&w) + " " });
        if b.chars().count() > 1 { o.push(Case { group: "Viết hoa cả từ", keys: k.to_uppercase() + " ", want: w.to_uppercase() + " " }); }
    }
    let common = &d.syl[..1500.min(d.syl.len())];
    let safe: Vec<&(String, u8)> = common.iter().filter(|(b, t)| !is_en(&type_word(b, *t, How::TelexEnd)) && !vague(b, *t)).collect();
    let both = |x: &(String, u8), h: How| (type_word(&x.0, x.1, h), word(&x.0, x.1));
    // 3. sửa giữa chừng: gõ dư một chữ rồi xoá, xoá hết gõ lại, quay lại sau dấu cách
    for x in &safe {
        let (k, w) = both(x, How::TelexEnd); let n = w.chars().count();
        o.push(Case { group: "Gõ dư một chữ rồi xoá", keys: format!("{k}q\u{8} "), want: format!("{w} ") });
        o.push(Case { group: "Xoá hết rồi gõ lại", keys: format!("{k}{}{k} ", "\u{8}".repeat(n)), want: format!("{w} ") });
        o.push(Case { group: "Xoá dấu cách rồi cách lại", keys: format!("{k} \u{8} "), want: format!("{w} ") });
        // xoá một chữ rồi gõ lại đúng chữ đó, dấu đã có vẫn phải còn
        let last = w.chars().last().unwrap(); if last.is_ascii() { o.push(Case { group: "Xoá chữ cuối rồi gõ lại", keys: format!("{k}\u{8}{last} "), want: format!("{w} ") }); }
    }
    // 4. dấu câu dính liền
    for x in &safe { let (k, w) = both(x, [How::TelexEnd, How::VniEnd][r.next(2)]);
        for (a, z) in [("", ","), ("", "."), ("", "?"), ("", "!"), ("", ":"), ("", ";"), ("\"", "\""), ("(", ")"), ("“", "”"), ("", "\n"), ("", "..."), ("- ", ""), ("*", "*"), ("[", "]")] {
            if r.next(4) == 0 { o.push(Case { group: "Dấu câu dính liền", keys: format!("{a}{k}{z} "), want: format!("{a}{w}{z} ") }); } } }
    // 5. hai từ ghép bằng gạch nối, gạch chéo
    for _ in 0..1200 { let (x, y) = (*r.pick(&safe), *r.pick(&safe)); let ((a, b), (c, f)) = (both(x, How::TelexEnd), both(y, How::TelexEnd)); let s = *r.pick(&["-", "/", ", ", ". ", " - ", " + ", " & "]);
        o.push(Case { group: "Hai từ, có dấu ở giữa", keys: format!("{a}{s}{c} "), want: format!("{b}{s}{f} ") }); }
    // 6. tiếng Anh hay gặp
    let plain_en: Vec<&str> = d.en.iter().take(6000).copied().filter(|w| !d.telex.contains(*w)).collect();
    for w in &plain_en {
        // hat, rap, gap: cũng là chữ Việt chưa gõ dấu
        if by.keys().any(|k| k.0 == **w) { continue; }
        o.push(Case { group: "Từ Anh một mình", keys: format!("{w} "), want: format!("{w} ") });
        o.push(Case { group: "Từ Anh viết hoa", keys: format!("{} ", title(w)), want: format!("{} ", title(w)) });
    }
    let few: Vec<&str> = plain_en.iter().take(2500).copied().filter(|w| w.len() > 3).collect();
    for w in &few { let (a, b) = *r.pick(&[("tooi ddang ", "tôi đang "), ("cais ", "cái "), ("nhuwngx ", "những "), ("cho mình ", "cho mình "), ("rất ", "rất ")]);
        if a.is_ascii() { o.push(Case { group: "Từ Anh sau chữ Việt", keys: format!("{a}{w} "), want: format!("{b}{w} ") }); }
        let x = *r.pick(&safe); let (k, v) = both(x, How::TelexEnd); o.push(Case { group: "Chữ Việt sau từ Anh", keys: format!("{w} {k} "), want: format!("{w} {v} ") }); }
    // 7. mã, địa chỉ, tên tệp, số
    let en = |r: &mut Rnd| few[r.next(few.len().min(1200))]; let vn = |r: &mut Rnd| r.pick(&safe).0.chars().map(plain).collect::<String>();
    for _ in 0..350 {
        let (a, b, c, n) = (en(&mut r), en(&mut r), en(&mut r), r.next(9999)); let v = vn(&mut r);
        for (g, s) in [("Địa chỉ thư", format!("{a}.{b}{n}@{c}.com")), ("Địa chỉ thư", format!("{v}{n}@gmail.com")), ("Địa chỉ web", format!("https://{a}.com/{b}/{c}?id={n}")), ("Địa chỉ web", format!("www.{a}{b}.vn/{v}-{c}")), ("Địa chỉ web", format!("{a}.com.vn")),
            ("Tên tệp, đường dẫn", format!("/home/{a}/{b}.txt")), ("Tên tệp, đường dẫn", format!("C:\\{a}\\{b}\\{c}.docx")), ("Tên tệp, đường dẫn", format!("{a}_{b}.json")), ("Tên tệp, đường dẫn", format!("./{a}/{b}.rs")),
            ("Tên biến, lệnh", format!("{a}{}{}", title(b), title(c))), ("Tên biến, lệnh", format!("{a}_{b}_{c}")), ("Tên biến, lệnh", format!("{a}.{b}({c})")), ("Tên biến, lệnh", format!("--{a}-{b}")), ("Tên biến, lệnh", format!("{}_{}", a.to_uppercase(), b.to_uppercase())), ("Tên biến, lệnh", format!("{a}[{}]", n % 10)), ("Tên biến, lệnh", format!("<{a}>{b}</{a}>")), ("Tên biến, lệnh", format!("${a}={b};")),
            ("Thẻ và nhắc tên", format!("#{a}{b}")), ("Thẻ và nhắc tên", format!("@{a}{n}"))] { o.push(Case { group: g, keys: s.clone() + " ", want: s + " " }); }
    }
    for i in 0..1000 {
        let (a, b, c) = (r.next(31) + 1, r.next(12) + 1, r.next(9999));
        let s = match i % 14 { 0 => format!("{a}/{b}/20{:02}", c % 100), 1 => format!("{a}-{b}-2026"), 2 => format!("{:02}:{:02}", a % 24, c % 60), 3 => format!("{a}h{:02}", c % 60), 4 => format!("{c}k"), 5 => format!("{a}tr{b}"), 6 => format!("{a}.{:03}.000đ", c % 1000), 7 => format!("{a}%"), 8 => format!("{a}kg"), 9 => format!("{a}x{b}"), 10 => format!("0{}", 900000000 + c * 9973), 11 => format!("{a},{b}"), 12 => format!("{c}m2"), _ => format!("+84{}", 900000000 + c) };
        o.push(Case { group: "Số, ngày giờ, đơn vị", keys: s.clone() + " ", want: s + " " });
    }
    for a in ["A", "B", "C", "F", "G", "H", "I", "K", "M", "N", "Q", "S", "T", "V", "X"] { for n in 0..60 { let s = format!("{a}{n}"); o.push(Case { group: "Mã chữ và số (A4, B12)", keys: s.clone() + " ", want: s + " " }); } }
    for s in "iphone15 iPhone15 mp3 mp4 h264 covid19 COVID-19 sha256 md5 utf8 UTF-8 base64 win11 ps5 PS5 rtx4090 s24 S24 a55 f1 F12 wifi6 usb3 vitamin3 b2b B2B 4g 5G i7 i5 ipv4 IPv6 x64 x86 ES6 h1 h2 web3 k8s i18n 3d 2D 4K o2 co2 CO2 H2O pm2 gpt4 GPT-4 m1 M2 g7 G20 u23 U23 ko dc vs vcl ntn tks thks ok oke okk hihi haha hehe kkk zzz hmm brb asap lol wtf omg btw idk fyi CEO CTO HR IT PR KPI GDP API SDK CSS HTML SQL AWS CPU GPU RAM SSD USB HDMI PDF TPHCM HN SG VN THPT UBND".split(' ') { o.push(Case { group: "Viết tắt, tên máy móc", keys: format!("{s} "), want: format!("{s} ") }); }
    // 8. cụm hai âm tiết hay đi với nhau, đủ dấu, nhiều kiểu gõ
    for _ in 0..4000 { let mut k = String::new(); let mut w = String::new(); for _ in 0..3 { let x = *r.pick(&safe); let h = HOWS[r.next(6)].0; let (a, b) = both(x, h); k += &a; k.push(' '); w += &b; w.push(' '); }
        if k.split(' ').any(is_en) { continue; } o.push(Case { group: "Ba từ, mỗi từ một kiểu gõ", keys: k, want: w }); }
    // các kiểu gõ lạ hơn
    for x in &safe {
        let (b, t) = (&x.0, x.1); let w = word(b, t); let (k, _) = both(x, How::TelexEnd); let v = type_word(b, t, How::VniEnd);
        if v.bytes().filter(|c| c.is_ascii_digit()).count() > 0 && b.chars().count() > 2 { o.push(Case { group: "VNI viết hoa cả từ", keys: v.to_uppercase() + " ", want: w.to_uppercase() + " " }); }
        if t > 0 { let bad = ["", "f", "s", "x", "r", "s"][t as usize]; let good = [" ", "s", "f", "r", "x", "j"][t as usize]; let k0 = type_word(b, 0, How::TelexEnd);
            let z = format!("{k0}{bad}{good}"); if !b.ends_with(['c', 'p', 't', 'h']) && !is_en(&z) { o.push(Case { group: "Gõ nhầm thanh rồi gõ đè thanh đúng", keys: z + " ", want: format!("{w} ") }); } }
        if b.contains("ươ") { let z = k.replacen("uow", "uwow", 1); o.push(Case { group: "Gõ w hai lần cho ươ", keys: format!("{z} "), want: format!("{w} ") }); }
        if let Some(i) = b.find('ư') { if !b.contains("ươ") && i > 0 { let z = k.replacen("uw", "w", 1); if !is_en(&z) { o.push(Case { group: "w một mình là ư (tw, nhw)", keys: format!("{z} "), want: format!("{w} ") }); } } }
        for q in ["ddi", "tooi", "ban"] { let a = match q { "ddi" => "đi", "tooi" => "tôi", _ => "bạn" }; if q != "ban" { o.push(Case { group: "Sau một từ đủ dấu", keys: format!("{q} {k} "), want: format!("{a} {w} ") }); } }
    }
    // gõ đôi phím dấu để huỷ, theo quy ước Telex
    for w in &plain_en { let b = w.as_bytes(); if w.len() > 3 && matches!(b[b.len() - 1], b's' | b'f' | b'r' | b'x') && b[b.len() - 2] != b[b.len() - 1] { o.push(Case { group: "Gõ đôi phím cuối để huỷ dấu", keys: format!("{w}{} ", b[b.len() - 1] as char), want: format!("{w} ") }); } }
    // 9. câu thật do người chạy đưa vào
    if let Ok(t) = std::env::var("VILEX_CAU").map(|f| std::fs::read_to_string(f).unwrap()) { for (i, l) in t.lines().enumerate() {
        let h = HOWS[[0, 1, 4][i % 3]].0;
        let k: String = l.split(' ').map(|w| { let up: Vec<bool> = w.chars().map(|c| c.is_uppercase()).collect(); match parse(&w.to_lowercase()) { Some((b, t)) if Rules::new().level(&b, t) > 0 => { let k = type_word(&b, t, h); if up.len() > 1 && up.iter().all(|x| *x) { k.to_uppercase() } else if up[0] { title(&k) } else { k } } _ => w.to_string() } }).collect::<Vec<_>>().join(" ");
        if k.is_ascii() { o.push(Case { group: "Câu thật, đủ dấu", keys: k + " ", want: l.to_string() + " " }); } } }
    o
}

/// Gõ qua lớp bộ gõ hệ thống: chỉ có xoá lùi và chèn
fn through_edits(e: &mut Engine, keys: &str) -> String {
    e.reset(); let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
    for c in keys.chars() {
        let r = match c { BACK => t.edit_backspace(), SHIFT => t.edit_switch(e), c => Some(t.edit_key(e, c)) };
        match r { Some(r) => { assert!(r.delete <= app.len(), "xoá quá đầu: {keys:?}"); app.truncate(app.len() - r.delete); app.extend(r.insert.chars()); } None if c == BACK => { app.pop(); } None => {} }
    }
    app.iter().collect()
}

#[test]
fn many_cases() {
    let all = cases(&engine()); let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<(usize, String)> = std::thread::scope(|s| { let hs: Vec<_> = (0..n).map(|k| { let all = &all; s.spawn(move || { let mut e = engine(); (k..all.len()).step_by(n).filter_map(|i| { let g = typed(&mut e, &all[i].keys); (g != all[i].want).then_some((i, g)) }).collect::<Vec<_>>() }) }).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    let mut sum: BTreeMap<&str, (usize, usize)> = BTreeMap::new(); for c in &all { sum.entry(c.group).or_default().1 += 1; }
    let mut log = String::new(); let mut bad = bad; bad.sort();
    for (i, g) in &bad { let c = &all[*i]; sum.get_mut(c.group).unwrap().0 += 1; log += &format!("{}\t{}\t{}\t{}\n", c.group, c.keys.escape_debug(), g.escape_debug(), c.want.escape_debug()); }
    if let Ok(f) = std::env::var("VILEX_LOI") { std::fs::write(f, log).unwrap(); }
    for (g, (b, n)) in &sum { println!("{g}: sai {b} trên {n}"); }
    let (v, vn) = sum.remove(VAGUE).unwrap(); println!("tổng: sai {} trên {}", bad.len() - v, all.len() - vn);
    // chỉ được giảm. Các ca còn lại là chữ có hai cách hiểu, như ddeen (đên hay đến), dad, co2
    let real = sum.get("Câu thật, đủ dấu").map_or(0, |x| x.0); assert!(bad.len() - v - real <= 92, "nhiều ca sai hơn trước");
}

#[test]
fn random_keys_never_break() {
    let e = engine(); let d = data(&e); let mut r = Rnd(99); let mut lines = vec![];
    let other: Vec<char> = "\u{8}\u{8}\u{8}\u{8}\u{e}\u{e}  <^.,-/@:_#()\"'\n0123456789swfrxjzaeodAĐđế😀".chars().collect();
    for _ in 0..12000 { let mut k = String::new(); for _ in 0..r.next(14) + 2 { match r.next(5) { 0 => { let x = r.pick(&d.syl); k += &type_word(&x.0, x.1, HOWS[r.next(8)].0); } 1 => k += d.en[r.next(5000)], 2 => k.push(' '), _ => k.push(*r.pick(&other)) } } lines.push(k); }
    let n = std::thread::available_parallelism().map_or(4, |n| n.get());
    let bad: Vec<String> = std::thread::scope(|s| { let hs: Vec<_> = (0..n).map(|q| { let l = &lines; s.spawn(move || { let mut e = engine(); l.iter().skip(q).step_by(n).filter_map(|k| { let a = typed(&mut e, k); let b = through_edits(&mut e, k); (a != b).then(|| format!("{k:?} ô nhập {a:?} hệ thống {b:?}")) }).collect::<Vec<_>>() }) }).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    println!("ngẫu nhiên: lệch {} trên {}", bad.len(), lines.len()); for b in bad.iter().take(12) { println!("  {b}"); }
    assert!(bad.is_empty());
}
