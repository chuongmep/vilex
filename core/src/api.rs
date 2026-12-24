//! C ABI: trình duyệt (wasm), và sau này Windows, macOS, Linux dùng chung. Vào ra đều là UTF-8.
use crate::{engine::*, model::Model, sim, syl::Rules};
static mut E: Option<Engine> = None;
static mut OUT: String = String::new();
static mut LAST: Vec<Tok> = Vec::new();
#[no_mangle] pub extern "C" fn gt_alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n.max(1)); let p = v.as_mut_ptr(); std::mem::forget(v); p }
/// # Safety
/// p phải do gt_alloc(n) trả về
#[no_mangle] pub unsafe extern "C" fn gt_free(p: *mut u8, n: usize) { drop(Vec::from_raw_parts(p, 0, n.max(1))); }
unsafe fn st<'a>(p: *const u8, n: usize) -> &'a str { std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap_or("") }
#[allow(static_mut_refs)] unsafe fn put(s: String) -> usize { OUT = s; OUT.len() }
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_out() -> *const u8 { OUT.as_ptr() }
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_load(p: *const u8, n: usize) -> i32 { match Model::load(std::slice::from_raw_parts(p, n)) { Some(m) => { E = Some(Engine::new(m)); 1 } None => 0 } }
fn esc(s: &str) -> String { let mut o = String::from("\""); for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), c if (c as u32) < 32 => o.push(' '), c => o.push(c) } } o.push('"'); o }
fn lg(l: Lang) -> u8 { match l { Lang::Neutral => 0, Lang::Vi => 1, Lang::En => 2 } }
/// Vào: dòng đầu là ngữ cảnh "từ\ttiếng\ttừ\ttiếng", mỗi dòng sau là "phím\tchữ đã khoá". Ra: JSON
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_decode(p: *const u8, n: usize) -> usize {
    let Some(e) = E.as_ref() else { return 0 }; let s = st(p, n); let mut ls = s.split('\n'); let h: Vec<&str> = ls.next().unwrap_or("").split('\t').collect();
    let mut cx = Ctx::default(); for c in h.chunks(2) { if c.len() == 2 && !c[0].is_empty() { let l = match c[1] { "1" => Lang::Vi, "2" => Lang::En, _ => Lang::Neutral }; cx = e.push(cx, &Tok { raw: String::new(), text: c[0].to_string(), lang: l, margin: 0.0, alts: vec![], ev: Ev::default() }); } }
    let v: Vec<(&str, &str)> = ls.map(|l| l.split_once('\t').unwrap_or((l, ""))).filter(|x| !x.0.is_empty()).collect();
    let r = e.decode(&v.iter().map(|x| x.0).collect::<Vec<_>>(), &v.iter().map(|x| x.1).collect::<Vec<_>>(), cx);
    let o = r.iter().map(|t| format!("{{\"t\":{},\"l\":{},\"m\":{:.1},\"k\":{},\"e\":{},\"a\":[{}]}}", esc(&t.text), lg(t.lang), t.margin, e.m.en.get(&t.raw.to_lowercase()).map_or(0, |c| if *c < 13.0 { 2 } else { 1 }), (t.ev.letters + t.ev.digits > 0) as u8, t.alts.iter().map(|a| format!("[{},{},{:.1}]", esc(&a.0), lg(a.1), a.2)).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
    LAST = r; put(format!("[{o}]"))
}
/// học thói quen từ từ thứ i của lần giải mã gần nhất
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_learn(i: usize) { if let (Some(e), Some(t)) = (E.as_mut(), LAST.get(i)) { let t = t.clone(); e.learn(&t); } }
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_fix(p: *const u8, n: usize) { if let (Some(e), Some((r, t))) = (E.as_mut(), st(p, n).split_once('\t')) { e.fix(r, t); } }
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_reset() { if let Some(e) = E.as_mut() { e.hist = [0.0; STYLES]; e.fixed.clear(); } }
/// 1: đặt dấu kiểu mới (hoà), 2: tự thêm dấu còn thiếu
#[no_mangle] #[allow(static_mut_refs)] pub unsafe extern "C" fn gt_opts(f: u32) { if let Some(e) = E.as_mut() { e.new_style = f & 1 != 0; e.guess = f & 2 != 0; } }
/// Chữ về phím: "việ" thành "vieej"
#[no_mangle] pub unsafe extern "C" fn gt_keys(p: *const u8, n: usize) -> usize { put(to_keys(st(p, n))) }
/// Telex hoặc VNI theo luật cũ, để so. flags: 1 VNI, 2 có kiểm tra âm tiết
#[no_mangle] pub unsafe extern "C" fn gt_classic(p: *const u8, n: usize, flags: u32) -> usize { put(sim::classic(st(p, n), flags & 1 != 0, flags & 2 != 0, &Rules::new())) }
