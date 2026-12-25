//! Bộ giải mã: mỗi từ là một chuỗi phím thô. Phím nào không phải chữ cái gốc thì phải là một dấu của âm tiết.
use crate::model::*;
use crate::syl::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Vi,
    En,
    Neutral,
}

#[derive(Clone, Debug)]
pub struct P {
    pub lam: f32,
    pub a2: f32,
    pub a3: f32,
    pub stay: f32,
    pub hop_ve: f32,
    pub hop_ev: f32,
    pub start_en: f32,
    pub oov: f32,
    pub en_bias: f32,
    pub skip: f32,
    pub mid: f32,
    pub cap: f32,
    pub over: f32,
    pub half: f32,
    pub loan: f32,
    pub slang: f32,
    pub tone_skip_hat: f32,
    pub bare_given: f32,
    pub chan: f32,
    pub free: f32,
    pub pre: f32,
    pub cancel: f32,
    pub decay: f32,
    pub prior: [f32; 5],
    pub fix: f32,
    /** phạt khi tự bù dấu mũ cho một từ đã gõ thanh và đã đủ nghĩa */
    pub lit: f32,
    /** như trên, khi chưa có từ nào phía trước */
    pub lit_first: f32,
    pub beam: usize,
}
impl Default for P {
    fn default() -> Self {
        P {
            lam: 0.85,
            a2: 0.96,
            a3: 0.576,
            stay: 0.045,
            hop_ve: 4.5,
            hop_ev: 2.1,
            start_en: 1.9,
            oov: 6.0,
            en_bias: 0.0,
            skip: 0.003,
            mid: 3.75,
            cap: 11.0,
            over: 3.0,
            half: 3.1,
            loan: 6.5,
            slang: 13.0,
            tone_skip_hat: 0.56,
            bare_given: 0.058,
            chan: 3.2,
            free: 2.0,
            pre: 7.8,
            cancel: 4.4,
            decay: 0.92,
            prior: [0.7, 2.75, 1.9, 3.0, 2.0],
            fix: 5.0,
            lit: 1.0,
            lit_first: 2.0,
            beam: 40,
        }
    }
}

/// Chữ vừa là từ mượn vừa là cách gõ Telex đúng của một từ Việt rất hay gặp, nên phải nhìn từ bên cạnh mới biết.
/// Mô hình đếm từ Wikipedia nên không biết "giá max" hay "chơi max". Danh sách tự soạn.
struct Hint {
    raw: &'static str,
    /** đứng trước từ mượn */
    before: &'static str,
    /** đứng sau từ mượn */
    after: &'static str,
    /** đứng trước từ Việt */
    vi_before: &'static str,
    /** đứng sau từ Việt */
    vi_after: &'static str,
    /** chữ Việt này hầu như chỉ đi với vài từ quen, như ơn trong cảm ơn: đứng cạnh từ lạ thì hiểu là từ mượn */
    bound: bool,
}
const fn bound(raw: &'static str, vi_before: &'static str, vi_after: &'static str) -> Hint {
    Hint {
        raw,
        before: "",
        after: "",
        vi_before,
        vi_after,
        bound: true,
    }
}
const HINTS: [Hint; 14] = [Hint {
    raw: "max", // max hay mã
    before: " giá độ mức chơi lên bật lượng loa hình ngon đẹp rẻ vui gắng điểm trị nâng đạt ưu lương giảm đến tới min pro full size cày đánh hay nhanh mạnh to cao sáng nóng lạnh chậm khỏe khoẻ tầm khoảng phê xinh đỉnh đắt chất đông volume ",
    after: " điểm giá tốc level ping size speed cấp lương min pro lực công damage dame hp ",
    vi_before: "",
    vi_after: " số vạch nguồn hóa hoá giảm xác này đó kia đây của là lỗi code otp qr pin zip khách nhân hàng sản đơn bưu độc gì nào mới cũ đúng sai bảo truy đăng khuyến ưu vùng tỉnh máy lớp học lệnh chứng cổ thẻ tài giao và có không bị ",
    bound: false,
},
    bound("air", " cửa vượt qua ", " nam "), // ải
    bound("best", " đứng hạng nát chót say bẹp ", " nhè bảng lớp "), // bét
    bound("bots", " đồn lô ", " giặc gác "), // bót
    bound("docs", " nói chuyện ", " tổ "), // dóc
    bound("last", " một chờ đợi chốc mấy vài từng thành gạch đá lúc xếp lót ốp thể hai ba bốn năm cắt thái ", " nữa sau nền sàn gạch đá đường sân mỏng bánh thịt cá chanh cam giò chả phô khoai dứa xoài chuối vỉa "), // lát
    bound("low", " làm giả phớt xanh ngó bơ tỉnh ngây đừng ", " đi là đãng lửng mơ ngơ lớ xe mình tôi tao em anh nó luôn tịt láo lắc thơ "), // lơ
    bound("mix", " nước người châu bắc nam âu hoa mậu tinh thẩm sang ở đi hàng đồng lính quân thuần đô mỹ ", " thuật miều phẩm nhân mãn lệ tho "), // mĩ
    bound("ops", " cua ọp ", " ép "), // óp
    bound("own", " cảm cám biết vô làm trả đền nhớ đội mang chịu tạ hàm ban gia công thâm vong đáp quên lòng nặng ", " trời cha mẹ nghĩa huệ chúa phước phúc đảng bác phật tổ thầy cô sâu nặng cứu sinh dưỡng đức thánh "), // ơn
    bound("row", " ăn độ bị ", " moóc le ma "), // rơ
    bound("see", " sum son ", " ri nô "), // sê
    bound("six", " bác ca nghệ tiến chiến thạc họa hoạ nhạc liệt nha binh dũng văn thi võ y tu giáo đạo kẻ hạ thượng trung đại tướng viện nữ nho hàn ẩn danh chí học thân trí tráng tử vệ cư du ", " quan tử số diện khí phu nhân nông hiền lâm hoạn thế lắm quá hão "), // sĩ
    bound("trust", " như mưa lột ào ", " giận bỏ xuống hết hơi nước vào ra lên được gánh bầu cơn sạch cả linh nỗi "), // trút
];
/// Công thức, mã hay viết hoa mà trùng cách gõ VNI của một chữ
const CODES: &str = " co2 so2 no2 ";
const OO: f32 = 3.0;
const NO_BAR: f32 = 3.0;
const NO_BAR_TONE: f32 = 2.0;
const RARE: f32 = 3.0;
/// Phạt chữ để nguyên khi phím cũng ra trọn một từ Việt rất hay gặp: từ Anh (car, cả), tên nước ngoài (maxi, mãi)
/// Âm tiết không có trong mô hình nhưng gõ đủ cả mũ lẫn thanh: loắt choắt
const FULL_RARE: f32 = 9.0;
const TWIN: f32 = 4.0;
/// Đã viết từ hai từ Anh liền nhau thì mỗi từ thêm chừng này khó quay về tiếng Việt
const LONG_EN: f32 = 1.0;
const LONG_MAX: u8 = 3;
const ENGLISH_MAX: u8 = 6;
const BASIC: f32 = 6.3;
/// Từ không dấu mà cả hai thứ tiếng đều hay dùng (an, in, me, than, do): đứng giữa câu tiếng Anh thì không ngắt câu tiếng Anh
const BOTH: f32 = 8.0;
/// Từ Anh như these, there, where: chỉ ra chữ Việt nếu gõ thanh trước rồi mới gõ mũ, ít ai gõ vậy
const LATE: f32 = 4.0;
const TWIN_NAME: f32 = 5.0;
/// Âm tiết hiếm hơn mức này thì không dùng cặp với từ lạ: são hay đi với từ lạ chỉ vì São Paulo, làm sao review thành são review
const ODD: f32 = 10.0;
/// Từ Anh hay gặp. Từ điển còn lẫn nhiều chuỗi lạ ở phần hiếm hơn
const COMMON: f32 = 12.0;
const HINT: f32 = 6.0;
/// Phạt âm tiết Việt đứng cạnh một từ không quen, khi phím cũng là từ Anh hay gặp. Tính cho nhóm bound và cho âm tiết hiếm như pút (puts)
const ALONE: f32 = 10.0;
const SCARCE: f32 = 12.4;
/// Từ Anh ít gặp hơn COMMON vẫn được tính, miễn là hay gặp hơn âm tiết kia: ops, bots, json
const KNOWN: f32 = 13.0;
/// Gõ đè thanh mà cả dãy phím là từ Anh hay gặp: cars, parts, charts. Gõ sai thanh rồi sửa hiếm hơn viết từ Anh
const RETYPED: f32 = 6.0;
/// Chưa có từ nào bên cạnh thì nghiêng về đúng những phím đã gõ, từ kế tiếp vẫn đổi lại được
const HINT_ALONE: f32 = 2.0;
fn digits(w: &str) -> bool {
    w.bytes().all(|c| c.is_ascii_digit())
}
fn find_hint(raw: &str) -> Option<&'static Hint> {
    HINTS.iter().find(|h| h.raw.eq_ignore_ascii_case(raw))
}
fn listed(list: &str, w: &str) -> bool {
    list.contains(&format!(" {} ", w.to_lowercase()))
}

/// Từ mượn tiếng Anh hay chen vào câu tiếng Việt và trùng phím với một âm tiết. Danh sách tự soạn.
const LOAN: &str = " app asap bar bias boom boost boot boots bot box bug burn bus case cast charm chat check cheers chef chip chips class clip code combo cool cost course cron cup cups deal demo design dev disk door dress drums error ex farm file fit fix flex food form free game gas gif gift gifts gym host hosts how hub inbox jeans jet job laser last lazy lens less like link list live look loop loops loot mail mask max meet meme menu mess message mix mobile mood most nerf next norm now offer order out owner page paper park part party pass past pasta paste per pet pets plus pose post poster power pro push queen quest queue report reset resort rest review roast robot room root rose router sale scan server set setup sex sexy ship shop show sir six size slow smart snack sofa software sort source spa staff star start status step stock store story stress style super support surf task tasks tax taxi team test text theme themes there these tips toast tool top topic tour toxic trap trend trip type update user vest video view virus visa vs wax web week wow zoom ";

/// Dấu đã gõ, dấu còn thiếu, và kênh phím dùng để gõ dấu
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Ev {
    pub gh: u8,
    pub sh: u8,
    pub gt: u8,
    pub st: u8,
    pub letters: u8,
    pub digits: u8,
}
#[derive(Clone, Debug)]
pub struct Cand {
    pub lang: Lang,
    pub id: u16,
    pub text: String,
    pub cost: f32,
    pub ev: Ev,
}
#[derive(Clone, Debug)]
pub struct Tok {
    pub raw: String,
    pub text: String,
    pub lang: Lang,
    pub margin: f32,
    pub alts: Vec<(String, Lang, f32)>,
    pub ev: Ev,
}
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub u: u16,
    pub v: u16,
    pub lang: Lang,
    /** số từ Anh liền ngay trước */
    pub run: u8,
}
impl Default for Ctx {
    fn default() -> Self {
        Ctx {
            u: NO,
            v: S,
            lang: Lang::Neutral,
            run: 0,
        }
    }
}

/// Năm thói quen gõ: đủ dấu bằng chữ, chỉ thanh bằng chữ, đủ dấu bằng số, chỉ thanh bằng số, không dấu
pub const STYLES: usize = 5;
pub struct Engine {
    pub m: Model,
    pub p: P,
    pub rules: Rules,
    pub new_style: bool,
    pub guess: bool,
    pub method: Method,
    pub hist: [f32; STYLES],
    pub fixed: Vec<(String, String, f32)>,
}

/// undo: thanh vừa bị số 0 bỏ ở kiểu VNI. Chỉ là sửa dấu khi chữ có thanh đó là một âm tiết có thật, nếu không thì là số: win10
struct Rem {
    keep: Vec<char>,
    tone: Option<u8>,
    circ: [u8; 3],
    any: u8,
    w: u8,
    horn: u8,
    breve: u8,
    d: u8,
    let_: u8,
    dig: u8,
    undo: u8,
    cost: f32,
}
/// Số từ Anh liền nhau sau khi thêm một từ. Dấu câu và số không tính
/// basic: từ như the, my, is thì gần như chắc là câu tiếng Anh, tính bằng ba từ
fn run(n: u8, now: Lang, word: Lang, basic: bool) -> u8 {
    if word == Lang::Neutral {
        n
    } else if now == Lang::En {
        n.saturating_add(1 + 2 * basic as u8)
    } else {
        0
    }
}
#[derive(Clone, Copy)]
struct Hyp {
    c: f32,
    /** phạt vì chữ trước đứng lẻ, trả lại nếu từ sau hay đi với nó; số âm là chưa tính */
    alone: f32,
    u: u16,
    v: u16,
    lang: Lang,
    run: u8,
    from: usize,
    cand: usize,
}

/// Kiểu gõ người dùng chọn. Mix nhận cả Telex lẫn VNI, English thì không thêm dấu
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Method {
    #[default]
    Mix,
    Telex,
    Vni,
    English,
}

/// Đưa chữ đã có dấu về phím thô, để quay lại sửa một từ cũ vẫn gõ tiếp được: "việ" thành "vieej", kiểu VNI thì thành "vie65"
pub fn to_keys(s: &str, vni: bool) -> String {
    let mut o = String::new();
    let mut tone = 0;
    for c0 in s.chars() {
        let up = c0.is_uppercase();
        let c = c0.to_lowercase().next().unwrap_or(c0);
        let mut b = c;
        for (row, x) in TONED.iter() {
            if let Some(t) = row.chars().position(|y| y == c) {
                b = *x;
                if t > 0 {
                    tone = t;
                }
                break;
            }
        }
        let p = plain(b);
        let k = if vni {
            match b {
                'ă' => Some('8'),
                'ơ' | 'ư' => Some('7'),
                'â' | 'ê' | 'ô' => Some('6'),
                'đ' => Some('9'),
                _ => None,
            }
        } else {
            match b {
                'ă' | 'ơ' | 'ư' => Some('w'),
                'â' | 'ê' | 'ô' | 'đ' => Some(p),
                _ => None,
            }
        };
        for x in [Some(p), k].into_iter().flatten() {
            if up {
                o.extend(x.to_uppercase());
            } else {
                o.push(x);
            }
        }
    }
    if tone > 0 {
        o.push(
            if vni {
                [' ', '1', '2', '3', '4', '5']
            } else {
                [' ', 's', 'f', 'r', 'x', 'j']
            }[tone],
        );
    }
    o
}

impl Engine {
    pub fn new(m: Model) -> Engine {
        Engine {
            m,
            p: P::default(),
            rules: Rules::new(),
            new_style: false,
            guess: false,
            method: Method::Mix,
            hist: [0.0; STYLES],
            fixed: vec![],
        }
    }

    fn removals(&self, l: &[char]) -> Vec<Rem> {
        fn go(
            p: &P,
            m: Method,
            l: &[char],
            i: usize,
            r: &mut Rem,
            last: Option<char>,
            out: &mut Vec<Rem>,
        ) {
            if i == l.len() {
                out.push(Rem {
                    keep: r.keep.clone(),
                    ..*r
                });
                return;
            }
            let c = l[i];
            let vow = r.keep.iter().any(|c| is_vowel(*c));
            if c.is_ascii_alphabetic() {
                r.keep.push(c);
                go(p, m, l, i + 1, r, None, out);
                r.keep.pop();
            }
            let save = (
                r.tone, r.circ, r.any, r.w, r.horn, r.breve, r.d, r.let_, r.dig, r.undo, r.cost,
            );
            let adj = |r: &Rem, x: char| last.is_some() || r.keep.last() == Some(&x);
            let mut hit = false;
            // Telex thì số chỉ là số, VNI thì chữ chỉ là chữ
            if match m {
                Method::Telex => !c.is_ascii_digit(),
                Method::Vni => c.is_ascii_digit(),
                _ => true,
            } {
                match c {
                    's' | 'f' | 'r' | 'x' | 'j' | 'z'
                        if r.tone.is_none() || (vow && last.map_or(true, |l| l != c)) =>
                    {
                        let t = match c {
                            's' => 1,
                            'f' => 2,
                            'r' => 3,
                            'x' => 4,
                            'j' => 5,
                            _ => 0,
                        };
                        let nextv = l.get(i + 1).map_or(false, |c| is_vowel(*c));
                        // z chỉ để bỏ dấu đã gõ. Chưa có dấu thì nó là chữ z: Faz, Tuzla
                        if c == 'z' && r.tone.is_none() {
                        } else if vow {
                            hit = r.tone != Some(t);
                            if r.tone.is_some() {
                                r.cost += p.over;
                            }
                            if nextv && l.get(i + 1) != r.keep.last() {
                                r.cost += p.mid;
                            }
                        } else if nextv && i > 0 {
                            hit = true;
                            r.cost += p.pre;
                        }
                        if hit {
                            if r.tone.is_none() {
                                r.let_ += 1;
                            }
                            r.tone = Some(t);
                        }
                    }
                    'a' | 'e' | 'o' => {
                        let k = match c {
                            'a' => 0,
                            'e' => 1,
                            _ => 2,
                        };
                        if r.circ[k] == 0 && r.keep.contains(&c) {
                            hit = true;
                            r.circ[k] = 1;
                            r.let_ += 1;
                            if !adj(r, c) {
                                r.cost += p.free;
                            }
                        }
                    }
                    'w' => {
                        if r.w < 2 && r.keep.iter().any(|c| matches!(c, 'a' | 'o' | 'u')) {
                            hit = true;
                            r.w += 1;
                            if r.w == 1 {
                                r.let_ += 1;
                            }
                        }
                    }
                    'd' => {
                        if r.keep.first() == Some(&'d') && (r.d == 0 || i == 2) {
                            hit = true;
                            if r.d == 0 {
                                r.let_ += 1;
                                if i > 1 {
                                    r.cost += 0.4;
                                }
                            } else {
                                r.cost += p.over;
                            }
                            r.d = 1;
                        }
                    }
                    // gõ số thanh ngay sau một số thanh khác là cách đổi dấu của VNI: vi2 rồi 1 ra ví, ma2 rồi 3 ra mả, ma2 rồi 0 ra ma.
                    // Ở kiểu Mix, số 0 sau số thanh là số thật (win10, ba10), còn chữ chỉ có một nguyên âm thì vẫn bị phạt vì hay là mã: u23
                    '0'..='5' => {
                        if vow
                            && r.tone != Some(c as u8 - b'0')
                            && !(c == '0' && m != Method::Vni && r.tone.is_some_and(|t| t > 0))
                        {
                            hit = true;
                            let fix = matches!(last, Some('1'..='5'))
                                && (m == Method::Vni || c != '0' && r.keep.len() > 1);
                            if r.tone.is_some() && !fix {
                                r.cost += p.over;
                            }
                            if fix && c == '0' {
                                r.undo = r.tone.unwrap_or(0);
                            }
                            r.tone = Some(c as u8 - b'0');
                            r.dig += 1;
                        }
                    }
                    '6' => {
                        if r.any == 0 && vow {
                            hit = true;
                            r.any = 1;
                            r.dig += 1;
                        }
                    }
                    '7' => {
                        if r.horn < 2 && vow {
                            hit = true;
                            r.horn += 1;
                            r.dig += 1;
                        }
                    }
                    '8' => {
                        if r.breve == 0 && vow {
                            hit = true;
                            r.breve = 1;
                            r.dig += 1;
                        }
                    }
                    '9' => {
                        if r.d == 0 && r.keep.first() == Some(&'d') {
                            hit = true;
                            r.d = 1;
                            r.dig += 1;
                        }
                    }
                    _ => {}
                }
            }
            if hit {
                go(p, m, l, i + 1, r, Some(c), out);
                (
                    r.tone, r.circ, r.any, r.w, r.horn, r.breve, r.d, r.let_, r.dig, r.undo, r.cost,
                ) = save;
            }
        }
        let mut out = vec![];
        if l.len() > 14 || l.is_empty() {
            return out;
        }
        let z = || Rem {
            keep: vec![],
            tone: None,
            circ: [0; 3],
            any: 0,
            w: 0,
            horn: 0,
            breve: 0,
            d: 0,
            let_: 0,
            dig: 0,
            undo: 0,
            cost: 0.0,
        };
        go(&self.p, self.method, l, 0, &mut z(), None, &mut out);
        // w đứng một mình là ư: dw, tw, nhwng
        if let Some(i) = l
            .iter()
            .position(|c| *c == 'w')
            .filter(|_| self.method != Method::Vni)
        {
            // bỏ qua phím thanh ở giữa: huxw là hữ, w ở đây là móc của u
            let before = l[..i]
                .iter()
                .rev()
                .find(|c| !matches!(c, 's' | 'f' | 'r' | 'x' | 'j' | 'z' | '0'..='5'));
            if !matches!(before, Some('a' | 'o' | 'u')) {
                let mut v = l.to_vec();
                v.insert(i, 'u');
                let n = out.len();
                go(&self.p, self.method, &v, 0, &mut z(), None, &mut out);
                for r in &mut out[n..] {
                    r.cost += 0.7;
                }
            }
        }
        out
    }
    /// các dấu đã gõ có hợp với âm tiết này không. Trả về (dấu mũ đã gõ, dấu mũ còn thiếu)
    fn fit(r: &Rem, b: &[char]) -> Option<(u8, u8)> {
        let has = |c: char| b.contains(&c) as u8;
        let (a, e, o, br, dd) = (has('â'), has('ê'), has('ô'), has('ă'), has('đ'));
        let horn = (has('ơ') | has('ư')) as u8;
        let total = a + e + o + br + dd + horn;
        let oo = b.windows(2).any(|w| w == ['o', 'o']);
        if r.circ[0] > a
            || r.circ[1] > e
            || (r.circ[2] > o && !oo)
            || r.d > dd
            || r.horn.min(1) > horn
            || r.breve > br
        {
            return None;
        }
        if r.any > a + e + o || (r.w > 0 && br + horn == 0) {
            return None;
        }
        if r.w.max(r.horn) > 1 && !(has('ơ') == 1 && has('ư') == 1) {
            return None;
        }
        let g = r.circ[0]
            + r.circ[1]
            + if oo { 0 } else { r.circ[2] }
            + r.d
            + r.any
            + (r.w > 0 || r.horn > 0 || r.breve > 0) as u8;
        Some((g.min(total), total - g.min(total)))
    }
    /// DDi, AAm, OWr: giữ Shift qua cả phím dấu của chữ đầu
    fn dcap(l: &[char], up: &[bool]) -> bool {
        up.len() >= 2
            && l.len() == up.len()
            && up[0]
            && up[1]
            && !up[2..].iter().any(|x| *x)
            && ((l[0] == l[1] && matches!(l[0], 'd' | 'a' | 'e' | 'o'))
                || (l[1] == 'w' && matches!(l[0], 'a' | 'o' | 'u')))
    }
    fn case(raw: &str, t: String) -> String {
        let l: Vec<char> = raw.chars().filter(|c| c.is_alphabetic()).collect();
        if l.len() > 1 && l.iter().all(|c| c.is_uppercase()) && t.chars().count() > 1 {
            return t.to_uppercase();
        }
        if l.first().map_or(false, |c| c.is_uppercase()) {
            let mut c = t.chars();
            return c.next().map_or(String::new(), |f| {
                f.to_uppercase().collect::<String>() + c.as_str()
            });
        }
        t
    }
    pub fn is_loan(&self, raw: &str) -> bool {
        listed(LOAN, raw)
    }
    pub fn analyze(&self, raw0: &str) -> Vec<Cand> {
        let raw: String = if raw0.is_ascii() {
            raw0.to_string()
        } else {
            to_keys(raw0, self.method == Method::Vni)
        };
        let mut o: Vec<Cand> = vec![];
        let low = raw.to_ascii_lowercase();
        let l: Vec<char> = low.chars().collect();
        let lit = |lang, id, cost| Cand {
            lang,
            id,
            text: raw0.to_string(),
            cost,
            ev: Ev::default(),
        };
        let digit = l.iter().any(|c| c.is_ascii_digit());
        let alpha = l.iter().any(|c| c.is_ascii_alphabetic());
        if !alpha {
            return vec![lit(Lang::Neutral, NO, 0.0)];
        }
        if !l.iter().all(|c| c.is_ascii_alphanumeric()) {
            return vec![lit(Lang::En, F, if low.contains('\'') { 6.0 } else { 0.0 })];
        }
        let up: Vec<bool> = raw
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .map(|c| c.is_ascii_uppercase())
            .collect();
        let allup = up.iter().all(|x| *x);
        let body = up.iter().skip(1).any(|x| *x) && !Self::dcap(&l, &up);
        // tiếng Anh, tên riêng, mã
        let ec = if digit {
            if l[0].is_ascii_digit() || body || allup {
                2.0
            } else {
                13.0
            }
        } else if l.len() == 1 {
            if matches!(l[0], 'a' | 'i') {
                self.m.en_cost(&low).0
            } else {
                7.0
            }
        } else {
            let (c, known) = self.m.en_cost(&low);
            if known {
                c + self.p.en_bias
            } else {
                let c = c + self.p.oov;
                if allup && l.len() <= 3 {
                    c.min(10.0)
                } else if body && !allup {
                    c.min(9.0)
                } else if up[0] {
                    (c - 2.0).max(8.0)
                } else {
                    c
                }
            }
        };
        o.push(lit(
            Lang::En,
            self.m.foreign.get(low.as_str()).copied().unwrap_or(F),
            ec,
        ));
        if let Some(&f) = self.m.foreign.get(low.as_str()) {
            o.push(lit(Lang::Vi, f, 0.3));
        }
        if LOAN.contains(&format!(" {low} ")) || find_hint(&low).is_some_and(|h| h.bound) {
            o.push(lit(Lang::Vi, F, self.p.loan));
        }
        // gõ đôi phím dấu để huỷ dấu: hass ra has
        if !digit && self.method != Method::Vni {
            for i in 2..l.len() {
                if l[i] == l[i - 1]
                    && (matches!(l[i], 's' | 'f' | 'r' | 'x' | 'j' | 'w')
                        || (matches!(l[i], 'a' | 'e' | 'o' | 'd') && l[i - 2] == l[i]))
                    && (l[i] == 'd' || l[..i].iter().any(|c| is_vowel(*c) && *c != 'w'))
                    && (matches!(l[i], 'a' | 'e' | 'o' | 'd')
                        || l[..i - 1].iter().any(|c| is_vowel(*c)))
                {
                    let mut t: Vec<char> = raw.chars().collect();
                    t.remove(i);
                    let t: String = t.into_iter().collect();
                    let (c, k) = self.m.en_cost(&t.to_ascii_lowercase());
                    o.push(Cand {
                        lang: Lang::En,
                        id: F,
                        text: t,
                        cost: c + if k { 0.0 } else { self.p.oov } + self.p.cancel,
                        ev: Ev::default(),
                    });
                }
            }
        }
        // tên viết hoa giữa từ như MacBook, iPhone, ChatGPT đứng được trong câu của cả hai thứ tiếng: không đổi thứ tiếng của câu,
        // để bang2 MacBook vẫn là bàng MacBook
        if body && !allup {
            for c in o.iter_mut().filter(|c| c.lang == Lang::En) {
                c.lang = Lang::Neutral;
            }
            return o;
        }
        let mut seen: Vec<(u16, f32, usize)> = vec![];
        let rs = self.removals(&l);
        for r in &rs {
            let k: String = r.keep.iter().collect();
            for &id in self.m.by_plain.get(&k).map(|v| v.as_slice()).unwrap_or(&[]) {
                let s = &self.m.words[id as usize];
                if let Some(t) = r.tone {
                    if t != s.tone {
                        continue;
                    }
                }
                let Some((gh, sh)) = Self::fit(r, &s.base) else {
                    continue;
                };
                let gt = (r.tone.unwrap_or(0) > 0) as u8;
                let ev = Ev {
                    gh,
                    sh,
                    gt,
                    st: (s.tone > 0) as u8 - gt,
                    letters: r.let_,
                    digits: r.dig,
                };
                if let Some(x) = seen.iter_mut().find(|x| x.0 == id) {
                    if r.cost < x.1 {
                        x.1 = r.cost;
                        o[x.2].cost = r.cost;
                        o[x.2].ev = ev;
                    }
                    continue;
                }
                let b: String = s.base.iter().collect();
                let mut cost = r.cost;
                if r.undo > 0 && !self.m.ids.contains_key(&(b.clone(), r.undo)) {
                    continue;
                }
                // hai chữ o là ô. Muốn oo như xoong, soóc thì vẫn được, nhưng phải là từ hợp hơn hẳn, hoặc gõ ba chữ o
                if b.contains("oo") && r.circ[2] == 0 && r.any == 0 && self.method != Method::Vni {
                    cost += OO;
                }
                // đã gõ dấu mũ mà không gõ gạch của đ: gần như chắc là d
                if s.base[0] == 'đ'
                    && r.d == 0
                    && (r.circ != [0; 3] || r.any + r.w + r.horn + r.breve > 0)
                {
                    cost += NO_BAR;
                }
                // gõ thanh cho d mà từ có d không hiếm hơn nhiều (dạo, đạo) thì bớt đoán là đ. dax vẫn là đã
                else if !self.lazy() && s.base[0] == 'đ' && r.d == 0 && r.tone.is_some() {
                    let d: String = std::iter::once('d')
                        .chain(s.base[1..].iter().copied())
                        .collect();
                    if self
                        .m
                        .ids
                        .get(&(d, s.tone))
                        .is_some_and(|i| self.m.uni(*i) < self.m.uni(id) + 3.5)
                    {
                        cost += NO_BAR_TONE;
                    }
                }
                seen.push((id, cost, o.len()));
                o.push(Cand {
                    lang: Lang::Vi,
                    id,
                    text: Self::case(&raw, compose(&b, s.tone, self.new_style)),
                    cost,
                    ev,
                });
            }
        }
        // âm tiết hiếm, địa danh, tiếng lóng: chỉ nhận khi người gõ đã ghi đủ dấu
        for r in &rs {
            // số 0 chỉ bỏ thanh của âm tiết có thật trong mô hình: win10 ở kiểu VNI vẫn là win10
            if r.let_ + r.dig == 0 || r.tone == Some(0) {
                continue;
            }
            let mut b: Vec<char> = r.keep.clone();
            let Some(vi) = (0..b.len()).find(|&i| is_vowel(b[i]) && !(i == 1 && b[0] == 'q'))
            else {
                continue;
            };
            if r.d > 0 {
                b[0] = 'đ';
            }
            let mut ok = true;
            for (k, c, m) in [(0, 'a', 'â'), (1, 'e', 'ê'), (2, 'o', 'ô')] {
                if r.circ[k] > 0 {
                    match (vi..b.len()).find(|&i| b[i] == c) {
                        Some(i) => b[i] = m,
                        None => ok = false,
                    }
                }
            }
            if r.w > 0 || r.horn > 0 {
                let v: Vec<usize> = (vi..b.len())
                    .filter(|&i| matches!(b[i], 'o' | 'u'))
                    .collect();
                if v.len() >= 2 && b[v[0]] == 'u' && b[v[1]] == 'o' {
                    if v[1] + 1 < b.len() {
                        b[v[0]] = 'ư';
                    }
                    b[v[1]] = 'ơ';
                } else if let Some(i) = v
                    .first()
                    .filter(|i| b[**i] == 'o' && b.get(**i + 1) == Some(&'a'))
                {
                    b[*i + 1] = 'ă';
                } else if let Some(i) = v.first() {
                    b[*i] = if b[*i] == 'o' { 'ơ' } else { 'ư' };
                } else if let Some(i) = b.iter().position(|c| *c == 'a') {
                    b[i] = 'ă';
                } else {
                    ok = false;
                }
            }
            if r.any > 0 {
                if let Some(i) = (vi..b.len()).find(|&i| matches!(b[i], 'a' | 'e' | 'o')) {
                    b[i] = match b[i] {
                        'a' => 'â',
                        'e' => 'ê',
                        _ => 'ô',
                    };
                } else {
                    ok = false;
                }
            }
            if r.breve > 0 {
                if let Some(i) = b.iter().position(|c| *c == 'a') {
                    b[i] = 'ă';
                } else {
                    ok = false;
                }
            }
            if !ok {
                continue;
            }
            let bs: String = b.iter().collect();
            let t = r.tone.unwrap_or(0);
            if self.m.ids.contains_key(&(bs.clone(), t)) {
                continue;
            }
            let lv = self.rules.level(&bs, t);
            if lv == 0 {
                continue;
            }
            let text = Self::case(&raw, compose(&bs, t, self.new_style));
            if o.iter().any(|c| c.text == text) {
                continue;
            }
            o.push(Cand {
                lang: Lang::Vi,
                id: F,
                text,
                cost: r.cost
                    + if bs.contains("oo") && r.circ[2] == 0 && self.method != Method::Vni {
                        2.0 * OO
                    } else {
                        0.0
                    }
                    + if lv == 2 {
                        9.0
                    } else if r.tone.is_some() && r.let_ + r.dig > 1 {
                        FULL_RARE
                    } else {
                        self.p.slang
                    },
                ev: Ev {
                    gh: (r.let_ + r.dig).saturating_sub((t > 0) as u8),
                    sh: 0,
                    gt: (t > 0) as u8,
                    st: 0,
                    letters: r.let_,
                    digits: r.dig,
                },
            });
        }
        // từ hai chữ số trở lên mà khớp trọn một âm tiết thì là VNI: d9u7a1, VIE65T. Mã như A4, H264, U23 không khớp hoặc chỉ có một số
        let letters = l.iter().filter(|c| c.is_ascii_alphabetic()).count();
        let whole = |o: &[Cand], n: u8| {
            o.iter().any(|c| {
                c.lang == Lang::Vi
                    && c.id != F
                    && c.ev.digits >= n
                    && c.ev.sh + c.ev.st == 0
                    && c.cost < 1.0
            })
        };
        if digit && letters > 1 && whole(&o, 2) {
            o[0].cost = 24.0;
        } else if digit
            && allup
            && (letters > 2 || letters == 2 && !listed(CODES, &low))
            && whole(&o, 1)
            || digit && allup && letters == 1 && l.len() == 3 && listed(" o73 u73 ", &low)
        {
            o[0].cost = 13.0;
        }
        // một chữ số mà ra đúng một từ Việt hay gặp thì cũng là VNI, kể cả khi đứng giữa hai từ Anh: le6n, giup1, nay2
        else if digit
            && !allup
            && (letters > 1 || self.method == Method::Vni)
            && o.iter().any(|c| {
                c.lang == Lang::Vi
                    && c.id != F
                    && c.ev.digits > 0
                    && c.ev.sh + c.ev.st == 0
                    && c.cost < 1.0
                    && (self.method == Method::Vni || self.m.uni(c.id) < 10.0)
            })
        {
            o[0].cost = o[0].cost.max(18.0);
        }
        // phím ra trọn một từ Việt hay gặp mà cũng là tên nước ngoài: maxi là mãi
        let tone = o.iter().any(|c| {
            c.lang == Lang::Vi
                && c.id != F
                && c.text != raw
                && c.ev.gt > 0
                && c.ev.gh + c.ev.sh + c.ev.st == 0
                && self.m.uni(c.id) < 9.0
        });
        if l.len() > 3 && tone {
            for c in o.iter_mut().filter(|c| {
                c.lang == Lang::Vi && c.text == raw && c.id != F && self.m.uni(c.id) > 11.0
            }) {
                c.cost += TWIN_NAME;
            }
        }
        let k = l.len();
        if k > 3
            && is_vowel(l[k - 1])
            && l[k - 1] == l[k - 3]
            && matches!(l[k - 2], 's' | 'f' | 'r' | 'x' | 'j')
            && self.m.en.get(low.as_str()).is_some_and(|c| *c < COMMON)
        {
            for c in o.iter_mut().filter(|c| c.lang == Lang::Vi && c.text != raw) {
                c.cost += LATE;
            }
        }
        if !self.guess {
            for c in o.iter_mut() {
                c.cost += 12.0 * (c.ev.sh + c.ev.st) as f32;
            }
        }
        for c in o.iter_mut() {
            for f in &self.fixed {
                if f.0 == low {
                    if f.1 == c.text.to_lowercase() {
                        c.cost -= f.2;
                    }
                }
            }
        }
        o
    }
    fn emit(&self, s: usize, e: &Ev) -> f32 {
        let p = &self.p;
        let ln = |x: f32| -x.ln();
        let g = |n: u8, q: f32| n as f32 * ln(q);
        let (qh, qt) = match s {
            0 | 2 => (0.0003, 0.0001),
            1 | 3 => (p.tone_skip_hat, p.skip),
            _ => (1.0 - p.bare_given, 1.0 - p.bare_given),
        };
        let ch = match s {
            0 | 1 => e.digits,
            2 | 3 => e.letters,
            _ => 0,
        } as f32
            * p.chan;
        (if s == 4 && e.gh > 0 && e.st > 0 {
            p.half
        } else {
            0.0
        }) + g(e.sh, qh)
            + g(e.gh, 1.0 - qh)
            + g(e.st, qt)
            + g(e.gt, 1.0 - qt)
            + ch
    }
    /// Người này quen gõ thanh mà bỏ mũ
    fn lazy(&self) -> bool {
        let h = &self.hist;
        h[1].min(h[3]) + 2.0 < h[0].min(h[2])
    }
    /// Giải mã một cụm. lock: chữ đã chốt cho từng từ (rỗng là chưa)
    pub fn decode(&self, toks: &[&str], lock: &[&str], cx: Ctx) -> Vec<Tok> {
        let p = &self.p;
        let n = toks.len();
        if n == 0 {
            return vec![];
        }
        let lazy = self.lazy();
        let cs: Vec<Vec<Cand>> = toks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let k = lock.get(i).copied().unwrap_or("");
                let mut c = self.analyze(t);
                if !k.is_empty() {
                    let hit: Vec<Cand> = c.iter().filter(|c| c.text == k).cloned().collect();
                    c = if hit.is_empty() {
                        let id = self.m.word_id(k);
                        vec![Cand {
                            lang: if id == F { Lang::En } else { Lang::Vi },
                            id,
                            text: k.to_string(),
                            cost: 0.0,
                            ev: Ev::default(),
                        }]
                    } else {
                        hit
                    };
                }
                // chữ đúng y như phím đã là một từ thì đừng vội thêm dấu mũ: tes ra té, chỉ kinh tes mới ra tế.
                // Trừ người quen gõ thanh mà bỏ mũ, và trừ gạch của đ: dax vẫn là đã
                if !lazy && c.iter().any(|c| c.id != F && c.ev.gt > 0 && c.ev.sh == 0) {
                    let q = if i == 0 && cx.u == NO {
                        p.lit_first
                    } else {
                        p.lit
                    };
                    for c in c.iter_mut().filter(|c| c.ev.gt > 0) {
                        if c.ev.sh > (c.text.to_lowercase().starts_with('đ') && c.ev.gh == 0) as u8
                        {
                            c.cost += q;
                        }
                    }
                }
                c
            })
            .collect();
        // Dãy phím là một từ Anh hay gặp, còn âm tiết đọc ra thì hiếm hơn hẳn hoặc phải ghép dấu gượng ép: maps, guns, cars.
        // Chỉ tính khi từ trước không phải tiếng Việt, vì giữa câu tiếng Việt thì âm tiết vẫn dễ xảy ra hơn
        let rare: Vec<Vec<f32>> = toks
            .iter()
            .zip(&cs)
            .map(|(t, c)| {
                let en = self
                    .m
                    .en
                    .get(t.to_ascii_lowercase().as_str())
                    .copied()
                    .filter(|c| *c < COMMON);
                c.iter()
                    .map(|x| {
                        if en.is_some_and(|e| {
                            x.lang == Lang::Vi
                                && x.text != *t
                                && (x.cost > 0.0 || self.m.uni(x.id) > e + 1.0)
                        }) {
                            RARE
                        } else {
                            0.0
                        }
                    })
                    .collect()
            })
            .collect();
        // từ Anh hay gặp mà cũng có trong kho tên nước ngoài (the, been, there): sau nó vẫn là câu tiếng Anh
        let name: Vec<Vec<bool>> = toks
            .iter()
            .zip(&cs)
            .map(|(t, c)| {
                let low = t.to_ascii_lowercase();
                let id = self.name(&low);
                c.iter()
                    .map(|c| c.lang == Lang::Vi && c.text == *t && id == Some(c.id))
                    .collect()
            })
            .collect();
        let both: Vec<Vec<bool>> = toks
            .iter()
            .zip(&cs)
            .map(|(t, c)| {
                let b = self.both(t);
                c.iter()
                    .map(|c| b && c.lang == Lang::Vi && c.text == *t)
                    .collect()
            })
            .collect();
        let basic: Vec<bool> = toks.iter().map(|t| self.basic(t)).collect();
        // Phím ra trọn một từ Việt rất hay gặp mà cũng là từ Anh: car là cả, been là bên. Trừ khi đang ở giữa câu tiếng Anh
        // và trừ khi từ ngay sau là một từ Anh rất hay gặp: cow and, car or
        let next: Vec<bool> = (0..n)
            .map(|i| {
                i + 1 < n
                    && basic[i + 1]
                    && !cs[i + 1]
                        .iter()
                        .any(|c| c.lang == Lang::Vi && c.id != F && c.text == *toks[i + 1])
            })
            .collect();
        let twin: Vec<f32> = toks
            .iter()
            .zip(&cs)
            .zip(&next)
            .map(|((t, c), next)| {
                if !next
                    && !self.is_loan(&t.to_ascii_lowercase())
                    && c.iter().any(|c| {
                        c.lang == Lang::Vi
                            && c.id != F
                            && c.cost < 1.0
                            && c.text != *t
                            && c.ev.gh + c.ev.gt > 0
                            && c.ev.sh + c.ev.st == 0
                            && self.m.uni(c.id) < 7.5
                    })
                {
                    TWIN
                } else {
                    0.0
                }
            })
            .collect();
        // điểm cộng cho từng cặp (từ trước, từ này), chỉ tính khi có một chữ trong HINTS
        let hints: Vec<Vec<f32>> = (0..n)
            .map(|i| {
                let find = |k: usize| find_hint(toks[k]);
                let (this, last) = (find(i), i.checked_sub(1).and_then(find));
                if this.is_none() && last.is_none() {
                    return vec![];
                }
                let outside = [self.m.words.get(cx.v as usize).map_or(String::new(), |w| {
                    compose(&w.base.iter().collect::<String>(), w.tone, false)
                })];
                let before: Vec<&str> = if i == 0 {
                    vec![&outside[0]]
                } else {
                    cs[i - 1].iter().map(|c| c.text.as_str()).collect()
                };
                before
                    .iter()
                    .flat_map(|b| {
                        cs[i].iter().map(move |x| {
                            let mut s = 0.0;
                            if let Some(h) = this {
                                if x.text.eq_ignore_ascii_case(h.raw) {
                                    if i == 0 && matches!(cx.v, NO | S) {
                                        if !h.bound {
                                            s += HINT_ALONE
                                        }
                                    } else if listed(h.before, b) {
                                        s += HINT + 2.0
                                    }
                                } else if listed(h.vi_before, b) {
                                    s += HINT
                                }
                            }
                            if let Some(h) = last {
                                if b.eq_ignore_ascii_case(h.raw) {
                                    if listed(h.after, &x.text) {
                                        s += HINT
                                    } else if digits(&x.text) && x.text.len() < 4 {
                                        s += HINT / 2.0
                                    }
                                } else if listed(h.vi_after, &x.text)
                                    || digits(&x.text) && x.text.len() > 3
                                {
                                    s += HINT
                                }
                            }
                            s
                        })
                    })
                    .collect()
            })
            .collect();
        // Mức phạt của từng cách đọc ra chữ Việt khi phím cũng là một từ Anh hay gặp: (đứng cạnh từ lạ, gõ đè thanh)
        let doubt: Vec<Vec<(f32, f32)>> = toks
            .iter()
            .zip(&cs)
            .map(|(t, c)| {
                let bound = find_hint(t).is_some_and(|h| h.bound);
                let en = self
                    .m
                    .en
                    .get(t.to_ascii_lowercase().as_str())
                    .copied()
                    .unwrap_or(f32::MAX);
                c.iter()
                    .map(|x| {
                        if !(bound || en < COMMON || en < KNOWN && en < self.m.uni(x.id))
                            || x.lang != Lang::Vi
                            || x.id == F
                            || x.text == *t
                            || x.ev.letters == 0
                        {
                            (0.0, 0.0)
                        } else {
                            let over = t.len()
                                > self.m.words[x.id as usize].base.len() + x.ev.letters as usize;
                            (
                                if bound || self.m.uni(x.id) > SCARCE {
                                    ALONE
                                } else {
                                    0.0
                                },
                                if over { RETYPED } else { 0.0 },
                            )
                        }
                    })
                    .collect()
            })
            .collect();
        // chi phí tốt nhất đi qua từng ứng viên, gộp mọi thói quen gõ
        let mut via: Vec<Vec<f32>> = cs.iter().map(|c| vec![f32::MAX; c.len()]).collect();
        let (mut best, mut path) = (f32::MAX, vec![0usize; n]);
        for s in 0..STYLES {
            let mut beams: Vec<Vec<Hyp>> = Vec::with_capacity(n + 1);
            beams.push(vec![Hyp {
                alone: 0.0,
                c: self.hist[s] + p.prior[s],
                u: cx.u,
                v: cx.v,
                lang: cx.lang,
                run: cx.run,
                from: 0,
                cand: 0,
            }]);
            for (step, c) in cs.iter().enumerate() {
                let prev = beams.last().unwrap();
                let mut nx: Vec<Hyp> = Vec::with_capacity(prev.len() * c.len());
                let em: Vec<f32> = c.iter().map(|x| x.cost + self.emit(s, &x.ev)).collect();
                let bonus = &hints[step];
                for (hi, h) in prev.iter().enumerate() {
                    for (ci, x) in c.iter().enumerate() {
                        let (t, u, v, lang) = match x.lang {
                            Lang::Neutral => (0.0, NO, NO, h.lang),
                            Lang::Vi => (
                                {
                                    let l = p.lam
                                        * if x.id == F
                                            && h.v > S
                                            && h.v != NO
                                            && self.m.uni(h.v) > ODD
                                        {
                                            self.m.uni(F) + p.a2
                                        } else {
                                            self.m.lm(h.u, h.v, x.id, (p.a2, p.a3))
                                        };
                                    if x.ev.letters + x.ev.digits > 0 && x.ev.sh + x.ev.st == 0 {
                                        l.min(p.cap)
                                    } else {
                                        l
                                    }
                                } + match h.lang {
                                    Lang::Vi => p.stay,
                                    Lang::En => {
                                        p.hop_ev
                                            + LONG_EN * h.run.saturating_sub(1).min(LONG_MAX) as f32
                                    }
                                    _ => 0.35,
                                } + if name[step][ci] && h.run < 2 {
                                    twin[step]
                                } else {
                                    0.0
                                },
                                h.v,
                                x.id,
                                if name[step][ci] || h.lang == Lang::En && both[step][ci] {
                                    Lang::En
                                } else {
                                    Lang::Vi
                                },
                            ),
                            Lang::En => (
                                match h.lang {
                                    Lang::En => p.stay + if h.run < 2 { twin[step] } else { 0.0 },
                                    Lang::Vi => p.hop_ve + twin[step],
                                    _ => p.start_en + twin[step],
                                },
                                h.v,
                                x.id,
                                Lang::En,
                            ),
                        };
                        // từ này đứng cạnh từ lạ thì phạt, từ sau hay đi với nó thì trả lại. Đầu câu thì chờ từ sau mới tính
                        let hint = if bonus.is_empty() {
                            0.0
                        } else {
                            bonus[h.cand * c.len() + ci]
                        };
                        let (lone, over) = doubt[step][ci];
                        let (mut alone, mut fine) = (0.0, over);
                        if x.lang != Lang::Neutral && (h.alone != 0.0 || lone > 0.0) {
                            let link = hint > 0.0 || x.id != F && self.m.linked(h.v, x.id);
                            if link == (h.alone > 0.0) {
                                fine -= h.alone;
                            }
                            if lone > 0.0 {
                                if matches!(h.v, S | NO) {
                                    alone = -lone;
                                } else if !link {
                                    alone = lone;
                                    fine += lone;
                                }
                            }
                        }
                        let c = h.c
                            + fine
                            + em[ci]
                            + t
                            + if h.lang == Lang::Vi && x.cost < p.free {
                                0.0
                            } else {
                                rare[step][ci]
                            }
                            - hint;
                        if let Some(y) = if n <= 4 {
                            None
                        } else {
                            nx.iter_mut()
                                .find(|y| y.u == u && y.v == v && y.lang == lang && y.cand == ci)
                        } {
                            if c < y.c {
                                y.c = c;
                                y.alone = alone;
                                y.from = hi;
                            }
                        } else {
                            nx.push(Hyp {
                                c,
                                alone,
                                u,
                                v,
                                lang,
                                run: run(h.run, lang, x.lang, basic[step]),
                                from: hi,
                                cand: ci,
                            });
                        }
                    }
                }
                nx.sort_by(|a, b| a.c.total_cmp(&b.c));
                nx.truncate(if n <= 4 { p.beam * 3 } else { p.beam });
                beams.push(nx);
            }
            for (k, h) in beams[n].iter().enumerate() {
                let (mut i, mut j) = (n, k);
                let b = h.c < best;
                if b {
                    best = h.c;
                }
                while i > 0 {
                    let y = beams[i][j];
                    if h.c < via[i - 1][y.cand] {
                        via[i - 1][y.cand] = h.c;
                    }
                    if b {
                        path[i - 1] = y.cand;
                    }
                    j = y.from;
                    i -= 1;
                }
            }
        }
        (0..n)
            .map(|i| {
                let c = &cs[i];
                let b = path[i];
                let mut a: Vec<(String, Lang, f32)> = vec![];
                for (k, x) in c.iter().enumerate() {
                    let q = if via[i][k] < f32::MAX {
                        via[i][k] - best
                    } else {
                        25.0 + x.cost
                            + self.emit(0, &x.ev)
                            + if x.lang == Lang::Vi {
                                self.m.uni(x.id)
                            } else {
                                0.0
                            }
                    };
                    if let Some(y) = a.iter_mut().find(|y| y.0 == x.text) {
                        if q < y.2 {
                            y.2 = q;
                            y.1 = x.lang;
                        }
                    } else {
                        a.push((x.text.clone(), x.lang, q));
                    }
                }
                a.sort_by(|x, y| x.2.total_cmp(&y.2));
                let m = a.iter().find(|x| x.0 != c[b].text).map_or(30.0, |x| x.2);
                a.truncate(8);
                Tok {
                    raw: toks[i].to_string(),
                    text: c[b].text.clone(),
                    lang: c[b].lang,
                    margin: m,
                    alts: a,
                    ev: c[b].ev,
                }
            })
            .collect()
    }
    pub fn push(&self, cx: Ctx, t: &Tok) -> Ctx {
        if t.lang == Lang::Neutral {
            return Ctx {
                u: NO,
                v: NO,
                lang: cx.lang,
                run: cx.run,
            };
        }
        let id = self.m.word_id(&t.text);
        let lang =
            if id != F && self.name(&t.text.to_lowercase()) == Some(id) && t.ev.gh + t.ev.gt == 0
                || cx.lang == Lang::En && self.both(&t.text)
            {
                Lang::En
            } else {
                t.lang
            };
        Ctx {
            u: cx.v,
            v: if t.lang == Lang::En {
                self.m
                    .foreign
                    .get(t.text.to_lowercase().as_str())
                    .copied()
                    .unwrap_or(F)
            } else {
                id
            },
            lang,
            run: run(cx.run, lang, t.lang, self.basic(&t.text)),
        }
    }
    /// Sau từ này còn đang viết tiếng Anh không: 0 là không, càng lớn càng chắc. Dùng để nhớ qua dấu câu
    pub fn english(&self, n: u8, text: &str, lang: Lang) -> u8 {
        let low = text.to_lowercase();
        let known = self.m.en.get(low.as_str()).is_some_and(|c| *c < COMMON);
        if lang == Lang::Neutral {
            n
        } else if lang == Lang::En || known && self.name(&low).is_some() {
            (n + 1 + 2 * self.basic(&low) as u8).min(ENGLISH_MAX)
        } else if known && low.is_ascii() {
            n
        } else {
            0
        } // an, in, me: chữ của cả hai thứ tiếng
    }
    fn both(&self, w: &str) -> bool {
        self.m
            .en
            .get(w.to_ascii_lowercase().as_str())
            .is_some_and(|c| *c < BOTH)
    }
    fn basic(&self, w: &str) -> bool {
        self.m
            .en
            .get(w.to_ascii_lowercase().as_str())
            .is_some_and(|c| *c < BASIC)
    }
    /// Từ Anh hay gặp mà mô hình cũng biết: tên nước ngoài (been, there), và the, vốn là một thứ vải hiếm ai nhắc tới
    fn name(&self, low: &str) -> Option<u16> {
        if low == "the" {
            return Some(self.m.word_id(low));
        }
        self.m
            .foreign
            .get(low)
            .copied()
            .filter(|_| self.m.en.get(low).is_some_and(|c| *c < COMMON))
    }
    /// Ghi nhận thói quen gõ từ một từ đã khoá
    pub fn learn(&mut self, t: &Tok) {
        if t.lang != Lang::Vi || (t.ev.gh + t.ev.sh + t.ev.gt + t.ev.st) == 0 {
            return;
        }
        let e: Vec<f32> = (0..STYLES).map(|s| self.emit(s, &t.ev)).collect();
        let m = e.iter().copied().fold(f32::MAX, f32::min);
        for s in 0..STYLES {
            self.hist[s] = self.hist[s] * self.p.decay + (e[s] - m).min(8.0);
        }
        let m = self.hist.iter().copied().fold(f32::MAX, f32::min);
        for h in &mut self.hist {
            *h -= m;
        }
    }
    /// Quên mọi thói quen và từ đã đổi
    pub fn reset(&mut self) {
        self.hist = [0.0; STYLES];
        self.fixed.clear();
    }
    /// Người dùng vừa đổi một từ: nhớ ngay, đổi lại thì quên
    pub fn fix(&mut self, raw: &str, text: &str) {
        let (r, t) = (raw.to_lowercase(), text.to_lowercase());
        let add = self.p.fix;
        self.fixed.retain(|f| f.0 != r);
        self.fixed.push((r, t, add));
        if self.fixed.len() > 500 {
            self.fixed.remove(0);
        }
    }
}
