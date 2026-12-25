//! C ABI: trình duyệt (wasm), và sau này Windows, macOS, Linux dùng chung. Vào ra đều là UTF-8.
use crate::{engine::*, model::Model, sim, syl::Rules, typer::*};
static mut E: Option<Engine> = None;
static mut OUT: String = String::new();
static mut LAST: Vec<Tok> = Vec::new();
#[no_mangle]
pub extern "C" fn gt_alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}
/// # Safety
/// p phải do gt_alloc(n) trả về
#[no_mangle]
pub unsafe extern "C" fn gt_free(p: *mut u8, n: usize) {
    drop(Vec::from_raw_parts(p, 0, n.max(1)));
}
unsafe fn st<'a>(p: *const u8, n: usize) -> &'a str {
    std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap_or("")
}
#[allow(static_mut_refs)]
unsafe fn put(s: String) -> usize {
    OUT = s;
    OUT.len()
}
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_out() -> *const u8 {
    OUT.as_ptr()
}
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_load(p: *const u8, n: usize) -> i32 {
    match Model::load(std::slice::from_raw_parts(p, n)) {
        Some(m) => {
            E = Some(Engine::new(m));
            1
        }
        None => 0,
    }
}
fn esc(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 32 => o.push(' '),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
fn lg(l: Lang) -> u8 {
    match l {
        Lang::Neutral => 0,
        Lang::Vi => 1,
        Lang::En => 2,
    }
}
/// Vào: dòng đầu là ngữ cảnh "từ\ttiếng\ttừ\ttiếng", mỗi dòng sau là "phím\tchữ đã khoá". Ra: JSON
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_decode(p: *const u8, n: usize) -> usize {
    let Some(e) = E.as_ref() else { return 0 };
    let s = st(p, n);
    let mut ls = s.split('\n');
    let h: Vec<&str> = ls.next().unwrap_or("").split('\t').collect();
    let mut cx = Ctx::default();
    for c in h.chunks(2) {
        if c.len() == 2 && !c[0].is_empty() {
            let l = match c[1] {
                "1" => Lang::Vi,
                "2" => Lang::En,
                _ => Lang::Neutral,
            };
            cx = e.push(
                cx,
                &Tok {
                    raw: String::new(),
                    text: c[0].to_string(),
                    lang: l,
                    margin: 0.0,
                    alts: vec![],
                    ev: Ev::default(),
                },
            );
        }
    }
    let v: Vec<(&str, &str)> = ls
        .map(|l| l.split_once('\t').unwrap_or((l, "")))
        .filter(|x| !x.0.is_empty())
        .collect();
    let r = e.decode(
        &v.iter().map(|x| x.0).collect::<Vec<_>>(),
        &v.iter().map(|x| x.1).collect::<Vec<_>>(),
        cx,
    );
    let o = r
        .iter()
        .map(|t| {
            format!(
                "{{\"t\":{},\"l\":{},\"m\":{:.1},\"k\":{},\"e\":{},\"a\":[{}]}}",
                esc(&t.text),
                lg(t.lang),
                t.margin,
                e.m.en
                    .get(t.raw.to_lowercase().as_str())
                    .map_or(0, |c| if *c < 13.0 { 2 } else { 1 }),
                (t.ev.letters + t.ev.digits > 0) as u8,
                t.alts
                    .iter()
                    .map(|a| format!("[{},{},{:.1}]", esc(&a.0), lg(a.1), a.2))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    LAST = r;
    put(format!("[{o}]"))
}
/// học thói quen từ từ thứ i của lần giải mã gần nhất
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_learn(i: usize) {
    if let (Some(e), Some(t)) = (E.as_mut(), LAST.get(i)) {
        let t = t.clone();
        e.learn(&t);
    }
}
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_fix(p: *const u8, n: usize) {
    if let (Some(e), Some((r, t))) = (E.as_mut(), st(p, n).split_once('\t')) {
        e.fix(r, t);
    }
}
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_reset() {
    if let Some(e) = E.as_mut() {
        e.reset();
    }
}
/// 1: đặt dấu kiểu mới (hoà), 2: tự thêm dấu còn thiếu, 4: chỉ Telex, 8: chỉ VNI, 12: chỉ tiếng Anh
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_opts(f: u32) {
    if let Some(e) = E.as_mut() {
        e.new_style = f & 1 != 0;
        e.guess = f & 2 != 0;
        e.method =
            [Method::Mix, Method::Telex, Method::Vni, Method::English][(f >> 2 & 3) as usize];
    }
}
/// Chữ về phím: "việ" thành "vieej"
#[no_mangle]
pub unsafe extern "C" fn gt_keys(p: *const u8, n: usize) -> usize {
    put(to_keys(st(p, n), false))
}
/// Telex hoặc VNI theo luật cũ, để so. flags: 1 VNI, 2 có kiểm tra âm tiết
#[no_mangle]
pub unsafe extern "C" fn gt_classic(p: *const u8, n: usize, flags: u32) -> usize {
    put(sim::classic(
        st(p, n),
        flags & 1 != 0,
        flags & 2 != 0,
        &Rules::new(),
    ))
}

// ---- lớp gõ cho trang web. Mỗi ô nhập một số hiệu, vị trí tính theo UTF-16 như trình duyệt
static mut TYPERS: Vec<Typer> = Vec::new();
/// số hiệu đã trả lại, dùng lại cho ô nhập sau
static mut FREE: Vec<usize> = Vec::new();
/// kind: 0 Vilex, 1 Telex cũ, 2 VNI cũ
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_typer(kind: u32) -> usize {
    let t = Typer::new(match kind {
        1 => Kind::Telex,
        2 => Kind::Vni,
        _ => Kind::Vilex,
    });
    if let Some(i) = FREE.pop() {
        TYPERS[i] = t;
        return i;
    }
    TYPERS.push(t);
    TYPERS.len() - 1
}
/// Ô nhập không dùng nữa: trả lại bộ nhớ, kể cả các bản hoàn tác
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_drop(id: usize) {
    if id < TYPERS.len() && !FREE.contains(&id) {
        TYPERS[id] = Typer::default();
        FREE.push(id);
    }
}
fn u16s(v: &[char]) -> usize {
    v.iter().map(|c| c.len_utf16()).sum()
}
fn word(t: &Typer, w: &Word) -> String {
    format!(
        "{{\"a\":{},\"out\":{},\"raw\":{},\"r\":{},\"se\":{},\"noi\":{}}}",
        u16s(&t.text[..w.start.min(t.text.len())]),
        esc(&w.text()),
        esc(&w.raw),
        esc(&w.rest),
        esc(&w.guess),
        w.joined
    )
}
fn state(t: &Typer) -> String {
    let w = |w: &Option<Word>| w.as_ref().map_or("null".to_string(), |w| word(t, w));
    format!(
        "{{\"pos\":{},\"cur\":{},\"last\":{},\"text\":{}}}",
        u16s(&t.text[..t.pos]),
        w(&t.cur),
        w(&t.last),
        esc_all(&t.text.iter().collect::<String>())
    )
}
/// như esc nhưng giữ xuống dòng và tab
fn esc_all(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
/// op: 0 gõ ký tự arg, 1 xoá lùi, 2 hoàn tác, 3 nhớ để hoàn tác, 4 quên từ đang gõ, 5 chốt từ bằng ký tự arg. Ra: trạng thái JSON
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_type(id: usize, op: u32, arg: u32) -> usize {
    let (Some(e), Some(t)) = (E.as_mut(), TYPERS.get_mut(id)) else {
        return 0;
    };
    let c = char::from_u32(arg).unwrap_or(' ');
    match op {
        0 => t.key(e, c),
        1 => t.backspace(),
        2 => t.undo(),
        3 => t.save(),
        4 => t.forget_words(),
        5 => t.finish(e, c),
        _ => {}
    }
    put(state(t))
}
/// Ô nhập đổi chữ hoặc con trỏ mà không qua bộ gõ
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_set(id: usize, p: *const u8, n: usize, pos: usize) -> usize {
    let Some(t) = TYPERS.get_mut(id) else {
        return 0;
    };
    let text: Vec<char> = st(p, n).chars().collect();
    let mut u = 0;
    let at = text
        .iter()
        .take_while(|c| {
            u += c.len_utf16();
            u <= pos
        })
        .count();
    t.set(text, at);
    put(state(t))
}
/// Phím thô của từ cần hỏi từ điển Nhật
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_target(id: usize) -> usize {
    put(TYPERS
        .get_mut(id)
        .and_then(|t| t.target_keys())
        .unwrap_or_default())
}
/// Đưa vào các cách viết tiếng Nhật, cách nhau bằng tab, cho lần gọi kế tiếp
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_ja(id: usize, p: *const u8, n: usize) {
    if let Some(t) = TYPERS.get_mut(id) {
        t.ja = st(p, n)
            .split('\t')
            .filter(|x| !x.is_empty())
            .map(str::to_string)
            .collect();
    }
}
/// Các cách hiểu khác: {"o": 0 đang gõ, 1 vừa gõ, 2 từ cũ, "w": từ, "ds": [...]}
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_choices(id: usize) -> usize {
    let (Some(e), Some(t)) = (E.as_ref(), TYPERS.get_mut(id)) else {
        return 0;
    };
    let Some((p, w)) = t.choices(e) else { return 0 };
    put(format!(
        "{{\"o\":{},\"w\":{},\"ds\":[{}]}}",
        p as u8,
        word(t, &w),
        w.choices
            .iter()
            .map(|x| esc(x))
            .collect::<Vec<_>>()
            .join(",")
    ))
}
/// Đổi từ. pick âm: cách kế tiếp. Ra: {"w": từ đã đổi, "s": trạng thái}
#[no_mangle]
#[allow(static_mut_refs)]
pub unsafe extern "C" fn gt_switch(id: usize, pick: i32) -> usize {
    let (Some(e), Some(t)) = (E.as_mut(), TYPERS.get_mut(id)) else {
        return 0;
    };
    let Some(w) = t.switch(e, usize::try_from(pick).ok()) else {
        return 0;
    };
    put(format!("{{\"w\":{},\"s\":{}}}", word(t, &w), state(t)))
}
