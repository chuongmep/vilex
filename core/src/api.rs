//! Cổng gọi từ trang web (wasm). Vào ra đều là UTF-8, kết quả phức tạp thì là JSON.
//!
//! Hàm nào trả về độ dài thì chữ nằm ở gt_out. Mọi hàm nhận con trỏ đều cần vùng nhớ do gt_alloc
//! cấp.
//! wasm chạy một luồng, nên trạng thái nằm trong một biến toàn cục.
#![allow(clippy::missing_safety_doc)]
use crate::engine::{to_keys, Context, Engine, Lang, Method, Token};
use crate::model::Model;
use crate::sim;
use crate::syl::Rules;
use crate::typer::{Kind, Typer, Word};

/// Từ Anh hay gặp hơn mức này được báo cho trang là từ quen
const COMMON_ENGLISH: f32 = 13.0;

struct State {
    engine: Option<Engine>,
    /// chữ trả về của lần gọi gần nhất
    out: String,
    /// kết quả của lần gt_decode gần nhất
    decoded: Vec<Token>,
    /// mỗi ô nhập một số hiệu, là chỗ của nó trong danh sách này
    typers: Vec<Typer>,
    /// số hiệu đã trả lại, dùng lại cho ô nhập sau
    free: Vec<usize>,
}

static mut STATE: State = State {
    engine: None,
    out: String::new(),
    decoded: Vec::new(),
    typers: Vec::new(),
    free: Vec::new(),
};

unsafe fn state() -> &'static mut State {
    &mut *std::ptr::addr_of_mut!(STATE)
}

impl State {
    fn reply(&mut self, text: String) -> usize {
        self.out = text;
        self.out.len()
    }

    fn engine_and_typer(&mut self, id: usize) -> Option<(&mut Engine, &mut Typer)> {
        Some((self.engine.as_mut()?, self.typers.get_mut(id)?))
    }
}

unsafe fn read<'a>(p: *const u8, n: usize) -> &'a str {
    std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap_or("")
}

// ---- JSON

/// control: cách viết ký tự điều khiển
fn quote_with(text: &str, control: impl Fn(char) -> String) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => out.push_str(&control(c)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Một từ thì không có xuống dòng, ký tự điều khiển thành dấu cách
fn quote(text: &str) -> String {
    quote_with(text, |_| " ".into())
}

/// Giữ xuống dòng và tab
fn quote_all(text: &str) -> String {
    quote_with(text, |c| format!("\\u{:04x}", c as u32))
}

fn join(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(",")
}

fn lang_code(lang: Lang) -> u8 {
    match lang {
        Lang::Neutral => 0,
        Lang::Vi => 1,
        Lang::En => 2,
    }
}

fn token_json(engine: &Engine, token: &Token) -> String {
    // 0: không có trong từ điển Anh, 1: có, 2: hay gặp
    let known = match engine.model.en.get(token.raw.to_lowercase().as_str()) {
        Some(cost) if *cost < COMMON_ENGLISH => 2,
        Some(_) => 1,
        None => 0,
    };
    let alts = token.alts.iter().map(|(text, lang, margin)| {
        let text = quote(text);
        format!("[{text},{},{margin:.1}]", lang_code(*lang))
    });
    format!(
        "{{\"t\":{},\"l\":{},\"m\":{:.1},\"k\":{known},\"e\":{},\"a\":[{}]}}",
        quote(&token.text),
        lang_code(token.lang),
        token.margin,
        (token.marks.mark_keys() > 0) as u8,
        join(alts)
    )
}

/// Trình duyệt đếm vị trí theo UTF-16
fn utf16_len(chars: &[char]) -> usize {
    chars.iter().map(|c| c.len_utf16()).sum()
}

fn word_json(typer: &Typer, word: &Word) -> String {
    let start = word.start.min(typer.text.len());
    format!(
        "{{\"a\":{},\"out\":{},\"raw\":{},\"r\":{},\"se\":{},\"noi\":{}}}",
        utf16_len(&typer.text[..start]),
        quote(&word.text()),
        quote(&word.raw),
        quote(&word.rest),
        quote(&word.guess),
        word.joined
    )
}

fn typer_json(typer: &Typer) -> String {
    let word = |w: &Option<Word>| match w {
        Some(w) => word_json(typer, w),
        None => "null".into(),
    };
    format!(
        "{{\"pos\":{},\"cur\":{},\"last\":{},\"text\":{}}}",
        utf16_len(&typer.text[..typer.pos]),
        word(&typer.cur),
        word(&typer.last),
        quote_all(&typer.text.iter().collect::<String>())
    )
}

// ---- bộ nhớ

#[no_mangle]
pub extern "C" fn gt_alloc(n: usize) -> *mut u8 {
    let mut buffer = std::mem::ManuallyDrop::new(Vec::<u8>::with_capacity(n.max(1)));
    buffer.as_mut_ptr()
}

/// p phải do gt_alloc(n) trả về
#[no_mangle]
pub unsafe extern "C" fn gt_free(p: *mut u8, n: usize) {
    drop(Vec::from_raw_parts(p, 0, n.max(1)));
}

#[no_mangle]
pub unsafe extern "C" fn gt_out() -> *const u8 {
    state().out.as_ptr()
}

// ---- bộ đoán chữ

/// Nạp mô hình. 1: được, 0: tệp hỏng
#[no_mangle]
pub unsafe extern "C" fn gt_load(p: *const u8, n: usize) -> i32 {
    let Some(model) = Model::load(std::slice::from_raw_parts(p, n)) else {
        return 0;
    };
    state().engine = Some(Engine::new(model));
    1
}

/// Vào: dòng đầu là ngữ cảnh "từ\ttiếng\ttừ\ttiếng", mỗi dòng sau là "phím\tchữ đã khoá". Ra: JSON
#[no_mangle]
pub unsafe extern "C" fn gt_decode(p: *const u8, n: usize) -> usize {
    let state = state();
    let Some(engine) = &state.engine else {
        return 0;
    };
    let mut lines = read(p, n).split('\n');

    let mut context = Context::default();
    let before: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    for pair in before
        .chunks(2)
        .filter(|pair| pair.len() == 2 && !pair[0].is_empty())
    {
        let lang = match pair[1] {
            "1" => Lang::Vi,
            "2" => Lang::En,
            _ => Lang::Neutral,
        };
        context = engine.push(context, &Token::settled(pair[0].to_string(), lang));
    }

    let (words, locked): (Vec<&str>, Vec<&str>) = lines
        .map(|line| line.split_once('\t').unwrap_or((line, "")))
        .filter(|(word, _)| !word.is_empty())
        .unzip();
    let decoded = engine.decode(&words, &locked, context);
    let json = join(decoded.iter().map(|t| token_json(engine, t)));
    state.decoded = decoded;
    state.reply(format!("[{json}]"))
}

/// Học thói quen từ từ thứ i của lần giải mã gần nhất
#[no_mangle]
pub unsafe extern "C" fn gt_learn(i: usize) {
    let state = state();
    if let (Some(engine), Some(token)) = (&mut state.engine, state.decoded.get(i)) {
        engine.learn(token);
    }
}

/// Nhớ một từ người dùng đã đổi: "phím\tchữ"
#[no_mangle]
pub unsafe extern "C" fn gt_fix(p: *const u8, n: usize) {
    if let (Some(engine), Some((raw, text))) = (&mut state().engine, read(p, n).split_once('\t')) {
        engine.fix(raw, text);
    }
}

#[no_mangle]
pub unsafe extern "C" fn gt_reset() {
    if let Some(engine) = &mut state().engine {
        engine.reset();
    }
}

/// 1: đặt dấu kiểu mới (hoà), 2: tự thêm dấu còn thiếu, 4: chỉ Telex, 8: chỉ VNI, 12: chỉ tiếng Anh
#[no_mangle]
pub unsafe extern "C" fn gt_opts(flags: u32) {
    if let Some(engine) = &mut state().engine {
        engine.new_style = flags & 1 != 0;
        engine.guess = flags & 2 != 0;
        engine.method = match flags >> 2 & 3 {
            0 => Method::Mix,
            1 => Method::Telex,
            2 => Method::Vni,
            _ => Method::English,
        };
    }
}

/// Chữ về phím: "việ" thành "vieej"
#[no_mangle]
pub unsafe extern "C" fn gt_keys(p: *const u8, n: usize) -> usize {
    state().reply(to_keys(read(p, n), false))
}

/// Telex hoặc VNI theo luật cũ, để so. flags: 1 VNI, 2 có kiểm tra âm tiết
#[no_mangle]
pub unsafe extern "C" fn gt_classic(p: *const u8, n: usize, flags: u32) -> usize {
    let (vni, check) = (flags & 1 != 0, flags & 2 != 0);
    state().reply(sim::classic(read(p, n), vni, check, &Rules::new()))
}

// ---- lớp gõ. Vị trí tính theo UTF-16 như trình duyệt

/// Mở một ô nhập, trả về số hiệu của nó. kind: 0 Vilex, 1 Telex cũ, 2 VNI cũ
#[no_mangle]
pub unsafe extern "C" fn gt_typer(kind: u32) -> usize {
    let state = state();
    let typer = Typer::new(match kind {
        1 => Kind::Telex,
        2 => Kind::Vni,
        _ => Kind::Vilex,
    });
    if let Some(id) = state.free.pop() {
        state.typers[id] = typer;
        return id;
    }
    state.typers.push(typer);
    state.typers.len() - 1
}

/// Ô nhập không dùng nữa: trả lại bộ nhớ, kể cả các bản hoàn tác
#[no_mangle]
pub unsafe extern "C" fn gt_drop(id: usize) {
    let state = state();
    if id < state.typers.len() && !state.free.contains(&id) {
        state.typers[id] = Typer::default();
        state.free.push(id);
    }
}

/// op: 0 gõ ký tự arg, 1 xoá lùi, 2 hoàn tác, 3 nhớ để hoàn tác, 4 quên từ đang gõ,
/// 5 chốt từ bằng ký tự arg. Ra: trạng thái JSON
#[no_mangle]
pub unsafe extern "C" fn gt_type(id: usize, op: u32, arg: u32) -> usize {
    let Some((engine, typer)) = state().engine_and_typer(id) else {
        return 0;
    };
    let c = char::from_u32(arg).unwrap_or(' ');
    match op {
        0 => typer.key(engine, c),
        1 => typer.backspace(),
        2 => typer.undo(),
        3 => typer.save(),
        4 => typer.forget_words(),
        5 => typer.finish(engine, c),
        _ => {}
    }
    let json = typer_json(typer);
    state().reply(json)
}

/// Ô nhập đổi chữ hoặc con trỏ mà không qua bộ gõ
#[no_mangle]
pub unsafe extern "C" fn gt_set(id: usize, p: *const u8, n: usize, pos: usize) -> usize {
    let state = state();
    let Some(typer) = state.typers.get_mut(id) else {
        return 0;
    };
    let text: Vec<char> = read(p, n).chars().collect();
    let mut units = 0;
    let before_cursor = text.iter().take_while(|c| {
        units += c.len_utf16();
        units <= pos
    });
    let at = before_cursor.count();
    typer.set(text, at);
    let json = typer_json(typer);
    state.reply(json)
}

/// Phím thô của từ cần hỏi từ điển Nhật
#[no_mangle]
pub unsafe extern "C" fn gt_target(id: usize) -> usize {
    let state = state();
    let typer = state.typers.get_mut(id);
    let keys = typer.and_then(|t| t.target_keys()).unwrap_or_default();
    state.reply(keys)
}

/// Đưa vào các cách viết tiếng Nhật, cách nhau bằng tab, cho lần gọi kế tiếp
#[no_mangle]
pub unsafe extern "C" fn gt_ja(id: usize, p: *const u8, n: usize) {
    if let Some(typer) = state().typers.get_mut(id) {
        let words = read(p, n).split('\t').filter(|x| !x.is_empty());
        typer.ja = words.map(str::to_string).collect();
    }
}

/// Các cách hiểu khác: {"o": 0 đang gõ, 1 vừa gõ, 2 từ cũ, "w": từ, "ds": [...]}
#[no_mangle]
pub unsafe extern "C" fn gt_choices(id: usize) -> usize {
    let Some((engine, typer)) = state().engine_and_typer(id) else {
        return 0;
    };
    let Some((place, word)) = typer.choices(engine) else {
        return 0;
    };
    let json = format!(
        "{{\"o\":{},\"w\":{},\"ds\":[{}]}}",
        place as u8,
        word_json(typer, &word),
        join(word.choices.iter().map(|x| quote(x)))
    );
    state().reply(json)
}

/// Đổi từ. pick âm: cách kế tiếp. Ra: {"w": từ đã đổi, "s": trạng thái}
#[no_mangle]
pub unsafe extern "C" fn gt_switch(id: usize, pick: i32) -> usize {
    let Some((engine, typer)) = state().engine_and_typer(id) else {
        return 0;
    };
    let Some(word) = typer.switch(engine, usize::try_from(pick).ok()) else {
        return 0;
    };
    let json = format!(
        "{{\"w\":{},\"s\":{}}}",
        word_json(typer, &word),
        typer_json(typer)
    );
    state().reply(json)
}
