//! 10.000 câu viết hằng ngày: nhắn tin, việc nhà, công việc, hẹn hò, mua bán, có xen chữ Anh như người Việt hay viết.
//! Đáp án là chính câu gốc viết đúng chính tả. Phím gõ được suy ra từ câu gốc bằng bảng chữ ở dưới, không dùng hàm nào của Vilex.
//! Mỗi câu gõ bốn cách: Telex và VNI, dấu thanh ở cuối từ hoặc ngay sau nguyên âm. Chạy cả khi tắt và bật Đoán dấu còn thiếu.
//! Xem từng chữ sai: VILEX_LOI=loi.txt cargo test --test everyday -- --nocapture
use vilex_core::{engine::Engine, model::Model, typer::*};

/// mỗi hàng: nguyên âm không thanh, rồi huyền, sắc, hỏi, ngã, nặng
const TONES: [&str; 12] = [
    "aàáảãạ",
    "ăằắẳẵặ",
    "âầấẩẫậ",
    "eèéẻẽẹ",
    "êềếểễệ",
    "iìíỉĩị",
    "oòóỏõọ",
    "ôồốổỗộ",
    "ơờớởỡợ",
    "uùúủũụ",
    "ưừứửữự",
    "yỳýỷỹỵ",
];

/// Phím Telex hoặc VNI cho một từ: chữ mang dấu mũ, móc, gạch gõ ngay sau chữ đó.
/// Dấu thanh gõ ở cuối từ, hoặc ngay sau nguyên âm mang thanh nếu inline
fn keys(word: &str, vni: bool, inline: bool) -> String {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    // chữ hoa cả từ thì phím dấu cũng hoa: VIỆT gõ là VIEETJ. Chỉ hoa chữ đầu thì phím dấu thường: Đường là Dduwowngf
    let all_up = letters.len() > 1 && letters.iter().all(|c| c.is_uppercase());
    let up = |s: &str| {
        if all_up {
            s.to_uppercase()
        } else {
            s.to_string()
        }
    };
    let tone_key = |t: usize| {
        up(if vni {
            ["", "2", "1", "3", "4", "5"][t]
        } else {
            ["", "f", "s", "r", "x", "j"][t]
        })
    };
    let (mut out, mut tone) = (String::new(), 0usize);
    for ch in word.chars() {
        let low = ch.to_lowercase().next().unwrap();
        let (base, t) = TONES
            .iter()
            .find_map(|row| {
                row.chars()
                    .position(|c| c == low)
                    .map(|i| (row.chars().next().unwrap(), i))
            })
            .unwrap_or((low, 0));
        let (letter, mark) = match base {
            'â' => ('a', if vni { "6" } else { "a" }),
            'ê' => ('e', if vni { "6" } else { "e" }),
            'ô' => ('o', if vni { "6" } else { "o" }),
            'ă' => ('a', if vni { "8" } else { "w" }),
            'ơ' => ('o', if vni { "7" } else { "w" }),
            'ư' => ('u', if vni { "7" } else { "w" }),
            'đ' => ('d', if vni { "9" } else { "d" }),
            c => (c, ""),
        };
        out.push(if ch.is_uppercase() {
            letter.to_ascii_uppercase()
        } else {
            letter
        });
        out += &up(mark);
        if t > 0 {
            if inline {
                out += &tone_key(t);
            } else {
                tone = t;
            }
        }
    }
    if tone > 0 {
        out += &tone_key(tone);
    }
    out
}
/// Cả câu: từ nào có chữ Việt thì đổi sang phím, chữ Anh, số, dấu câu giữ nguyên
fn sentence_keys(s: &str, vni: bool, inline: bool) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in s.chars().chain(std::iter::once('\0')) {
        if c.is_alphabetic() {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            out += &keys(&word, vni, inline);
            word.clear();
        }
        if c != '\0' {
            out.push(c);
        }
    }
    out
}

// Các mảnh câu. Câu ghép từ một mảnh mỗi nhóm, nên mỗi mảnh phải tự đúng ngữ pháp
const WHO: [&str; 24] = [
    "Tôi",
    "Mình",
    "Em",
    "Anh",
    "Chị",
    "Bạn",
    "Chúng tôi",
    "Bọn mình",
    "Mẹ",
    "Bố",
    "Ông",
    "Bà",
    "Con",
    "Cháu",
    "Cả nhà",
    "Sếp",
    "Đồng nghiệp của em",
    "Thằng bạn mình",
    "Cô giáo",
    "Hàng xóm",
    "Vợ anh",
    "Chồng chị",
    "Bác sĩ",
    "Khách hàng",
];
const WHEN: [&str; 24] = [
    "hôm nay",
    "ngày mai",
    "tối qua",
    "sáng nay",
    "chiều nay",
    "tuần sau",
    "cuối tuần này",
    "lúc nãy",
    "vừa xong",
    "tháng trước",
    "năm ngoái",
    "đêm qua",
    "trưa nay",
    "sáng mai",
    "hôm kia",
    "mấy hôm nữa",
    "từ sáng tới giờ",
    "đầu tháng",
    "cuối năm",
    "dạo này",
    "bây giờ",
    "tối mai",
    "sau giờ làm",
    "trước Tết",
];
const DO: [&str; 48] = [
    "đi làm muộn",
    "ăn cơm với gia đình",
    "uống cà phê ở quán quen",
    "gọi điện cho mẹ",
    "nhắn tin cho bạn",
    "đi chợ mua rau",
    "nấu canh chua",
    "dọn dẹp nhà cửa",
    "học tiếng Anh",
    "đọc sách trước khi ngủ",
    "xem phim trên điện thoại",
    "đi khám bệnh",
    "đón con ở trường",
    "đổ xăng xe máy",
    "chuyển tiền tiền nhà",
    "đặt vé máy bay",
    "gửi email cho khách",
    "họp với cả nhóm",
    "sửa lỗi trên máy chủ",
    "viết báo cáo tuần",
    "nộp hồ sơ xin việc",
    "phỏng vấn ứng viên mới",
    "đi siêu thị",
    "giặt quần áo",
    "tưới cây ngoài ban công",
    "chạy bộ quanh hồ",
    "tập thể dục buổi sáng",
    "đi ngủ sớm",
    "thức khuya làm bài",
    "đi du lịch Đà Lạt",
    "về quê thăm ông bà",
    "đi đám cưới bạn",
    "mua quà sinh nhật",
    "đặt đồ ăn trên mạng",
    "trả lời tin nhắn",
    "đi cắt tóc",
    "sửa xe đạp",
    "rửa bát sau bữa tối",
    "đưa bà đi bệnh viện",
    "học bơi",
    "chơi bóng đá với bạn",
    "nghe nhạc trên đường về",
    "đi bộ ra công viên",
    "đọc tin tức buổi sáng",
    "làm bánh cho bọn trẻ",
    "dắt chó đi dạo",
    "trông em giúp mẹ",
    "gặp khách ở quán",
];
const HOW: [&str; 20] = [
    "",
    " rồi",
    " xong rồi",
    " một chút",
    " cả buổi",
    " cùng nhau",
    " ở gần nhà",
    " thật nhanh",
    " như mọi ngày",
    " lần đầu tiên",
    " một mình",
    " với đồng nghiệp",
    " khá vất vả",
    " vui lắm",
    " mất hai tiếng",
    " cho kịp giờ",
    " suốt cả ngày",
    " trong lúc chờ",
    " ngay bây giờ",
    " khi trời mưa",
];
const END: [&str; 16] = [
    ".",
    " nhé.",
    " nha.",
    " không?",
    " chưa?",
    " đấy.",
    " đó.",
    " à?",
    " hả?",
    " luôn.",
    " thôi.",
    " được không?",
    " đi.",
    " mà.",
    " nhỉ?",
    "!",
];
/// chữ Anh người Việt hay chen vào câu, không có từ nào trùng phím với chữ Việt
const EN: [&str; 16] = [
    "meeting", "deadline", "email", "online", "laptop", "update", "feedback", "project", "report",
    "weekend", "coffee", "team", "file", "slide", "check", "booking",
];
const TAIL: [&str; 12] = [
    "Gửi file {} cho anh nhé.",
    "Sáng mai có {} với khách.",
    "Em vừa xem {} rồi.",
    "Chị đã nhận {} chưa?",
    "Mình gửi {} trước năm giờ.",
    "Anh đọc {} giúp em với.",
    "Tuần này nhiều {} quá.",
    "Đợi em làm xong {} đã.",
    "Cả nhóm đang chờ {} của sếp.",
    "Bạn nhớ {} trước khi về.",
    "Đừng quên {} nhé.",
    "Tối nay em làm nốt {}.",
];

/// 10.000 câu khác nhau, cố định từ lần chạy này sang lần chạy khác
fn sentences() -> Vec<String> {
    let mut r: u64 = 2026;
    let mut next = |n: usize| {
        r = r
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((r >> 33) as usize) % n
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = vec![];
    while out.len() < 10_000 {
        let s = match next(10) {
            // một phần mười có thêm câu xen chữ Anh
            0 => {
                let t = TAIL[next(TAIL.len())].replace("{}", EN[next(EN.len())]);
                format!(
                    "{} {} {}{}{} {}",
                    WHO[next(WHO.len())],
                    WHEN[next(WHEN.len())],
                    DO[next(DO.len())],
                    HOW[next(HOW.len())],
                    END[next(END.len())],
                    t
                )
            }
            // đôi khi đặt thời gian lên đầu câu
            1 | 2 => {
                let w = WHEN[next(WHEN.len())];
                let mut c = w.chars();
                let w = c.next().unwrap().to_uppercase().collect::<String>() + c.as_str();
                let who = WHO[next(WHO.len())];
                let who = if who == "Tôi" || !who.starts_with(char::is_uppercase) {
                    who.to_string()
                } else {
                    who.to_string()
                };
                format!(
                    "{w} {} {}{}{}",
                    lower_first(&who),
                    DO[next(DO.len())],
                    HOW[next(HOW.len())],
                    END[next(END.len())]
                )
            }
            _ => format!(
                "{} {} {}{}{}",
                WHO[next(WHO.len())],
                WHEN[next(WHEN.len())],
                DO[next(DO.len())],
                HOW[next(HOW.len())],
                END[next(END.len())]
            ),
        };
        if seen.insert(s.clone()) {
            out.push(s);
        }
    }
    out
}
/// Tôi, Mình... giữa câu viết thường. Tên riêng như Đà Lạt nằm trong mảnh khác nên không bị đụng
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_lowercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

#[test]
fn ten_thousand_everyday_sentences() {
    let all = sentences();
    let ways = [
        (false, false, "Telex, thanh cuối từ"),
        (false, true, "Telex, thanh sau nguyên âm"),
        (true, false, "VNI, thanh cuối từ"),
        (true, true, "VNI, thanh sau nguyên âm"),
    ];
    let (mut bad, mut guessed, mut n, mut log, mut words) = (
        0usize,
        0usize,
        0usize,
        vec![],
        std::collections::BTreeMap::<String, usize>::new(),
    );
    // gõ đủ dấu thì bật hay tắt Đoán dấu còn thiếu cũng phải ra đúng câu đó
    for guess in [false, true] {
        let mut e =
            Engine::new(Model::load_static(include_bytes!("../../model/ship.bin")).unwrap());
        e.guess = guess;
        for (vni, inline, way) in ways {
            let way = format!("{way}{}", if guess { ", đoán dấu" } else { "" });
            for s in &all {
                let k = sentence_keys(s, vni, inline);
                // mỗi câu là một ô nhập mới. Thói quen học được thì giữ qua các câu, như khi dùng thật
                let got = simulate(&mut e, Kind::Vilex, &k);
                n += 1;
                if got == *s {
                    continue;
                }
                if guess {
                    guessed += 1
                } else {
                    bad += 1
                }
                for (a, b) in got.split(' ').zip(s.split(' ')) {
                    if a != b {
                        *words.entry(format!("{b} ra {a} ({way})")).or_default() += 1;
                    }
                }
                if log.len() < 30 {
                    log.push(format!("{way}: {k:?}\n  cần {s}\n  ra  {got}"));
                }
            }
        }
    }
    let mut worst: Vec<_> = words.into_iter().collect();
    worst.sort_by(|a, b| b.1.cmp(&a.1));
    println!("câu thường ngày: sai {bad} lần khi tắt đoán dấu, {guessed} lần khi bật, trên {n} lần gõ\nhay sai nhất: {:?}\n{}", &worst[..worst.len().min(20)], log.join("\n"));
    if let Ok(p) = std::env::var("VILEX_LOI") {
        let _ = std::fs::write(p, format!("{worst:#?}"));
    }
    assert_eq!((all.len(), n), (10_000, 80_000));
    // gõ đủ dấu với cài đặt mặc định thì phải ra đúng từng chữ
    assert!(
        bad == 0,
        "tắt đoán dấu mà sai {bad} lần, xem phần in ra ở trên"
    );
    // bật đoán dấu thì còn vài ca nhập nhằng thật: xóm đạo với xóm dạo, quán quen với quên mất. Chỉ được giảm
    assert!(
        guessed <= 26,
        "bật đoán dấu sai {guessed} lần, nhiều hơn trước"
    );
}

/// Bảng chữ của bài này phải đúng luật Telex và VNI, không thì bài trên chẳng đo được gì
#[test]
fn keys_follow_the_spelling_rules() {
    for (w, telex, vni) in [
        ("việt", "vieetj", "vie6t5"),
        ("Đường", "Dduwowngf", "D9u7o7ng2"),
        ("VIỆT", "VIEETJ", "VIE6T5"),
        ("ăn", "awn", "a8n"),
        ("Đi", "Ddi", "D9i"),
        ("người", "nguwowif", "ngu7o7i2"),
        ("meeting", "meeting", "meeting"),
    ] {
        assert_eq!(
            (
                keys(w, false, false).as_str(),
                keys(w, true, false).as_str()
            ),
            (telex, vni),
            "{w}"
        );
    }
    assert_eq!(
        sentence_keys("Gửi file cho anh nhé.", false, false),
        "Guwir file cho anh nhes."
    );
    assert_eq!(sentence_keys("Tiếng Việt", false, true), "Tieesng Vieejt");
    assert_eq!(sentence_keys("Tiếng Việt", true, true), "Tie61ng Vie65t");
    let all = sentences();
    assert_eq!(
        all.iter().collect::<std::collections::HashSet<_>>().len(),
        10_000,
        "câu không trùng nhau"
    );
}
