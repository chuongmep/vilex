//! 10,000 everyday sentences: messages, housework, work, dates, shopping, mixed with English the way Vietnamese people write.
//! The answer is the original correctly spelled sentence. The keys come from it through the letter table below, without any Vilex function.
//! Each sentence is typed four ways: Telex and VNI, tone at the end of the word or right after the vowel. Runs with Guess missing marks off and on.
//! To see every wrong word: VILEX_LOI=loi.txt cargo test --test everyday -- --nocapture
use vilex_core::{engine::Engine, model::Model, typer::*};

/// each row: the vowel without a tone, then huyền, sắc, hỏi, ngã, nặng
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

/// Telex or VNI keys of a word: a letter with a circumflex, horn or bar gets its key right after it.
/// The tone goes at the end of the word, or right after the vowel that carries it if inline
fn keys(word: &str, vni: bool, inline: bool) -> String {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
    // when the whole word is in capitals the mark keys are too: VIỆT is VIEETJ. With only a leading capital they are lowercase: Đường is Dduwowngf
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
/// The whole sentence: Vietnamese words become keys, English, numbers and punctuation stay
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

// Sentence pieces. A sentence takes one piece from each group, so each piece must be grammatical on its own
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
/// English that Vietnamese people often mix in, none of it shares keys with a Vietnamese word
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

/// 10,000 different sentences, the same on every run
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
            // one in ten gets an extra sentence with English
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
            // sometimes put the time at the start of the sentence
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
/// Tôi, Mình... are lowercase inside a sentence. Names such as Đà Lạt are in other pieces, so they are not affected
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
        (false, false, "Telex, tone at the end of the word"),
        (false, true, "Telex, tone right after the vowel"),
        (true, false, "VNI, tone at the end of the word"),
        (true, true, "VNI, tone right after the vowel"),
    ];
    // with all marks typed, Guess missing marks on or off must both give exactly that sentence. Each has its own engine,
    // so the two run side by side
    let run = |guess: bool| {
        let (mut bad, mut n, mut log) = (0usize, 0usize, vec![]);
        let mut words = std::collections::BTreeMap::<String, usize>::new();
        let mut e =
            Engine::new(Model::load_static(include_bytes!("../../model/ship.bin")).unwrap());
        e.guess = guess;
        for (vni, inline, way) in ways {
            let way = format!("{way}{}", if guess { ", guessing" } else { "" });
            for s in &all {
                let k = sentence_keys(s, vni, inline);
                // each sentence is a new input box. Learned habits carry over between sentences, as in real use
                let got = simulate(&mut e, Kind::Vilex, &k);
                n += 1;
                if got == *s {
                    continue;
                }
                bad += 1;
                for (a, b) in got.split(' ').zip(s.split(' ')) {
                    if a != b {
                        *words.entry(format!("{b} gives {a} ({way})")).or_default() += 1;
                    }
                }
                if log.len() < 30 {
                    log.push(format!("{way}: {k:?}\n  expected {s}\n  got      {got}"));
                }
            }
        }
        (bad, n, log, words)
    };
    let (off, on) = std::thread::scope(|scope| {
        let on = scope.spawn(|| run(true));
        (run(false), on.join().unwrap())
    });
    let (bad, guessed, n) = (off.0, on.0, off.1 + on.1);
    let log: Vec<String> = off.2.into_iter().chain(on.2).take(30).collect();
    let words = off.3.into_iter().chain(on.3);
    let mut worst: Vec<_> = words.collect();
    worst.sort_by(|a, b| b.1.cmp(&a.1));
    println!("everyday sentences: {bad} wrong with guessing off, {guessed} with it on, out of {n} typed\nmost often wrong: {:?}\n{}", &worst[..worst.len().min(20)], log.join("\n"));
    if let Ok(p) = std::env::var("VILEX_LOI") {
        let _ = std::fs::write(p, format!("{worst:#?}"));
    }
    assert_eq!((all.len(), n), (10_000, 80_000));
    // all marks typed with the default settings must give every word exactly
    assert!(
        bad == 0,
        "{bad} wrong with guessing off, see the output above"
    );
    // with guessing on a few truly ambiguous cases remain: xóm đạo and xóm dạo, quán quen and quên mất. This may only go down
    assert!(
        guessed <= 26,
        "{guessed} wrong with guessing on, more than before"
    );
}

/// The letter table of this test must follow the Telex and VNI rules, otherwise the test above measures nothing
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
