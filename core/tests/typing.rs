//! Tests the typing layer with the bundled model. In key sequences, < is backspace and ^ is a tap on Shift.
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::*,
};

/// Turns on adding missing marks, to test guessing too. The input method has it off by default, see plain()
fn engine() -> Engine {
    let mut e = plain();
    e.guess = true;
    e
}
fn plain() -> Engine {
    Engine::new(Model::load_static(include_bytes!("../../model/ship.bin")).unwrap())
}

#[test]
fn everyday_typing() {
    let mut e = engine();
    for (keys, want) in [
        ("vietj nam ", "việt nam "),
        ("Tooi yeeu Vieetj Nam. ", "Tôi yêu Việt Nam. "),
        ("hom nay troi mua.", "hôm nay trời mưa."),
        ("thasy <a ", "thấy "),
        ("thaa<<<<dduowcj ", "được "),
        ("chuws<ajk ", "chạk "),
        (
            "tooi dungf github.com/test nhes ",
            "tôi dùng github.com/test nhé ",
        ),
        ("a@test.com ", "a@test.com "),
        ("mix ^", "mĩ "),
        ("mix ^^", "mix "),
        ("sex ^", "sex "),
        ("useEffect(test) ", "useEffect(test) "),
        ("ddi hocj, rooif veef ", "đi học, rồi về "),
        ("thaaysf ", "thầy "),
        ("vieetsj ", "việt "),
        ("server_test ", "server_test "),
        ("nguyeexn ", "nguyễn "),
        ("NGUYEENX ", "NGUYỄN "),
        ("DDi AAm ", "Đi Âm "),
        ("100% ddungs ", "100% đúng "),
        ("dduongf ", "đường "),
        ("truongf hocj ", "trường học "),
        ("test thuwr xem ", "test thử xem "),
        ("mp3 ", "mp3 "),
        ("toi6 di9 hoc5 ", "tôi đi học "),
        ("don't worry ", "don't worry "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{keys}");
    }
}

/// Single quotes at the ends of a word are punctuation, between two letters they belong to the word
#[test]
fn single_quotes() {
    for guess in [false, true] {
        for (keys, want) in [
            ("'vieetj' ", "'việt' "),
            ("'vieetj ", "'việt "),
            ("vieetj' ", "việt' "),
            ("'vieetj', ", "'việt', "),
            ("'xin chaof' ", "'xin chào' "),
            ("'Vieetj Nam' ", "'Việt Nam' "),
            ("'VIEETJ' ", "'VIỆT' "),
            ("'vie65t' ", "'việt' "),
            ("''vieetj'' ", "''việt'' "),
            ("don't ", "don't "),
            ("it's ", "it's "),
            ("I'm ", "I'm "),
            ("rock'n'roll ", "rock'n'roll "),
            ("d'Ivoire ", "d'Ivoire "),
            ("'don't' ", "'don't' "),
            ("the boss' car is ", "the boss' car is "),
            ("' '' '5' ", "' '' '5' "),
            // neighbouring words still help to choose
            ("quets 'max' ", "quét 'mã' "),
            ("this 'ddieemr' ", "thí 'điểm' "),
            // backspace, then keep typing
            ("'vieetj'< ", "'việt "),
            ("'vieetj'<' ", "'việt' "),
            ("'vieetj' <' ", "'việt'' "),
            ("'vieetj'<<c' ", "'việc' "),
            ("don'<t ", "dont "),
            ("don't<<'t ", "don't "),
            // change a word
            ("'vieetj'^ ", "'vieetj' "),
            ("'vieetj' ^", "'vieetj' "),
            ("'ma4' ", "'mã' "),
        ] {
            let mut e = plain();
            e.guess = guess;
            let got = simulate(&mut e, Kind::Vilex, keys);
            assert_eq!(got, want, "keys {keys:?}, guessing {guess}");
        }
    }
}

/// Default: only the typed marks appear, nothing is guessed
#[test]
fn only_typed_marks_by_default() {
    let mut e = plain();
    for (keys, want) in [
        ("hom nay toi di hoc ", "hom nay toi di hoc "),
        ("tooi ddi hocj ", "tôi đi học "),
        ("to6i ye6u tie6ng1 vie6t5 ", "tôi yêu tiếng việt "),
        (
            "tooi vuwaf push code leen server ",
            "tôi vừa push code lên server ",
        ),
        ("truongwf ", "trường "),
        ("nguowif ", "người "),
        ("MA4 CUA3 TO6I ", "MÃ CỦA TÔI "),
        ("d9u7o7ng2 ngu7o7i2 ", "đường người "),
        ("CO2 ", "CO2 "),
        ("ddaay laf max giamr gias ", "đây là mã giảm giá "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "keys {keys:?}");
        e.reset();
    }
}

/// Guessing off: a word typed without any mark stays that way, alone, in a sentence and in capitals
#[test]
fn no_guess_without_a_mark() {
    use Method::*;
    for (keys, want) in [
        (
            "sua loi khi toi go chuong thi tu dong ",
            "sua loi khi toi go chuong thi tu dong ",
        ),
        ("chuong ", "chuong "),
        ("Chuong ", "Chuong "),
        ("CHUONG ", "CHUONG "),
        ("'chuong' ", "'chuong' "),
        ("tooi teen laf Chuong, ", "tôi tên là Chuong, "),
        ("Nguyeenx Vawn Chuong ", "Nguyễn Văn Chuong "),
        ("chuong trinhf ", "chuong trình "),
        ("truong DDaij hocj ", "truong Đại học "),
        (
            "nguoi muon truoc giup thuong ngoc ",
            "nguoi muon truoc giup thuong ngoc ",
        ),
        // the word before still shows that this is Vietnamese
        ("ban chuong max soos ", "ban chuong mã số "),
        // typed marks work as before
        ("chuowng ", "chương "),
        ("chuoong ", "chuông "),
        ("nguoif ", "người "),
    ] {
        for method in [Mix, Telex] {
            let mut e = plain();
            e.method = method;
            assert_eq!(
                simulate(&mut e, Kind::Vilex, keys),
                want,
                "keys {keys:?} in {method:?}"
            );
        }
    }
    let mut e = plain();
    e.method = Vni;
    let got = simulate(&mut e, Kind::Vilex, "chuong chuong7 nguoi ");
    assert_eq!(got, "chuong chương nguoi ");
}

/// Guessing off, every syllable of the model without its marks, alone and next to other words
#[test]
fn no_syllable_gains_a_mark() {
    let mut e = plain();
    let is_plain = |w: &str| {
        let mut seen = String::new();
        w.len() > 1
            && w.char_indices().all(|(i, c)| {
                // these could be a mark typed on purpose: w, s f r x j z after the first letter, aa, ee, oo, dd
                let mark = c == 'w'
                    || i > 0 && "sfrxjz".contains(c)
                    || "aeod".contains(c) && seen.contains(c);
                seen.push(c);
                c.is_ascii_lowercase() && !mark
            })
    };
    let mut words: Vec<String> = e.model.by_plain.keys().map(|w| w.to_string()).collect();
    words.retain(|w| is_plain(w));
    words.sort();
    assert!(words.len() > 700, "only {} syllables", words.len());
    let mut wrong = vec![];
    for word in &words {
        for (before, after, want) in [
            ("", " ", ""),
            ("tooi teen laf ", " ", "tôi tên là "),
            ("toi di ", " ban ", "toi di "),
        ] {
            let got = simulate(&mut e, Kind::Vilex, &format!("{before}{word}{after}"));
            if got != format!("{want}{word}{after}") {
                wrong.push(got);
            }
        }
    }
    assert!(wrong.is_empty(), "{} gained marks: {wrong:?}", wrong.len());
}

/// Guessing off: the switch key still offers the marks, and the choice is remembered
#[test]
fn switch_key_still_adds_marks() {
    for (keys, want) in [
        ("chuong ^", "chương "),
        ("chuong ^chuong ", "chương chương "),
        ("toi ^toi ", "tôi tôi "),
        ("chuong ^vaf toi chuong ", "chương và toi chương "),
        // a full cycle back to the keys forgets the choice
        ("chuong ^^^^^^^^chuong ", "chuong chuong "),
    ] {
        assert_eq!(
            simulate(&mut plain(), Kind::Vilex, keys),
            want,
            "keys {keys:?}"
        );
    }
    for (word, marked) in [("nguoi", "người"), ("duoc", "được"), ("truong", "trường")] {
        let found = (1..8).any(|taps| {
            let keys = format!("{word} {}", "^".repeat(taps));
            simulate(&mut plain(), Kind::Vilex, &keys) == format!("{marked} ")
        });
        assert!(found, "{word} never gives {marked}");
    }
}

/// Mix: when marks are typed as letters, a4, co2, top1 are real digits. When marks are typed as digits, they are
/// still marks. When the style is not known yet, only common codes are real digits
#[test]
fn real_numbers_after_letters() {
    for (keys, want) in [
        ("mua ip15 ", "mua ip15 "),
        ("Ip11 ip13 ", "Ip11 ip13 "),
        ("in giaays a4 ", "in giấy a4 "),
        ("khis co2 ", "khí co2 "),
        ("khis co2 nhieeuf ", "khí co2 nhiều "),
        ("trinhf ddooj a2 ", "trình độ a2 "),
        ("trinhf ddooj a2 cuar tooi ", "trình độ a2 của tôi "),
        ("khoois a1 ", "khối a1 "),
        ("phongf a12 ", "phòng a12 "),
        ("khoois a1, a2 ", "khối a1, a2 "),
        ("ddangs top1 ", "đáng top1 "),
        ("ddwngs top1 theem laanf nuwax ", "đứng top1 thêm lần nữa "),
        // vowel marks as letters, tones as digits
        ("tooi ddi hoc5 ", "tôi đi học "),
        ("tooi yeeu me5 ", "tôi yêu mẹ "),
        ("tooi vi21 ", "tôi ví "),
        ("kyx o73 hamaf ", "kỹ ở hầm "),
        // marks as digits
        ("d9e61n a2 ", "đến à "),
        ("the61 a2 box a2 ", "thế à box à "),
        ("con co2 ", "con cò "),
        ("a2 ", "à "),
        // but a code that is almost never meant as a word stays, unless the word before it usually goes with it
        ("a4 ", "a4 "),
        ("co2 ", "co2 "),
        ("so2 ", "so2 "),
        ("o1 e1 ", "o1 e1 "),
        ("mua i5 ", "mua i5 "),
        ("mua top1 ", "mua top1 "),
        ("giam co2 ", "giam co2 "),
        ("con so2 ", "con sò "),
        ("d9e61n o1 ", "đến ó "),
        ("ngu7o7i2 co2 ", "người cò "),
        ("push le6n server ", "push lên server "),
        ("server giup1 team ", "server giúp team "),
        ("server nay2 team ", "server này team "),
    ] {
        assert_eq!(
            simulate(&mut plain(), Kind::Vilex, keys),
            want,
            "keys {keys:?}"
        );
    }
    // words the user changed follow the user's choice
    let mut e = plain();
    e.fix("a2", "à");
    let before = ["trinhf", "a2"];
    assert_eq!(e.decode(&before, &[], Default::default())[1].text, "à");
}

/// The user picks a single method
#[test]
fn one_method_only() {
    use Method::*;
    for (m, keys, want) in [
        (Mix, "tooi yeeu tie6ng1 vie6t5 ", "tôi yêu tiếng việt "),
        (
            Telex,
            "tooi ddang hocj tie6ng1 vie6t5, phong2 b2 ",
            "tôi đang học tie6ng1 vie6t5, phong2 b2 ",
        ),
        (
            Telex,
            "nhwng huwowngs, meeting luc 9h, hass ",
            "nhưng hướng, meeting luc 9h, has ",
        ),
        (
            Vni,
            "to6i d9ang hoc5 tooi ddang hocj ",
            "tôi đang học tooi ddang hocj ",
        ),
        (
            Vni,
            "D9U7O7NG2 a2 o73 to1 ma4 tw dw max box ",
            "ĐƯỜNG à ở tó mã tw dw max box ",
        ),
        (Vni, "mooc1 so7 mi ", "moóc sơ mi "),
        (Vni, "CO2 A4 H264 win10 ", "CO2 A4 H264 win10 "),
        (Vni, "win10 ", "win10 "),
        (Mix, "win10 ", "win10 "),
        (Mix, "top10 ba10 mua20 ", "top10 ba10 mua20 "),
        (Vni, "ba10 ", "ba "),
        (
            English,
            "tooi vie6t5 box test cos ",
            "tooi vie6t5 box test cos ",
        ),
        // going back into a word with marks, the raw keys must follow the method in use
        (Vni, "vie6t5 <<c ", "việc "),
        (Vni, "ma4 <i ", "mãi "),
        (Telex, "vieetj <<c ", "việc "),
        // the switch key still works
        (Vni, "to6i^ ", "to6i "),
        (English, "box^ ", "box "),
    ] {
        let mut e = plain();
        e.method = m;
        assert_eq!(
            simulate(&mut e, Kind::Vilex, keys),
            want,
            "kiểu {m:?}, gõ {keys:?}"
        );
    }
}

/// All-English sentences must stay as typed, even with guessing on and right after Vietnamese without marks
#[test]
fn whole_english_is_left_alone() {
    const TEXT: [&str; 12] = [
        "These are the best results so far. ",
        "These songs were better than those. ",
        "Did you see the car? It was near the door. ",
        "There is no water in the box, is there? ",
        "We have more cats than dogs. ",
        "The cow and the horse were there first. ",
        "I am sure this is not an error. Can you fix it? ",
        "Her hair is too short for this. ",
        "Our house has six rooms and a new roof. ",
        "Is it ok if we meet on Sat, not Fri? ",
        "Where were you? We waited for an hour. ",
        "Faz and Tuz are names. ",
    ];
    for guess in [false, true] {
        for before in ["", "hom nay toi di hoc ve nha an com cung gia dinh. "] {
            let mut e = plain();
            e.guess = guess;
            for t in TEXT {
                let got = simulate(&mut e, Kind::Vilex, &format!("{before}{t}"));
                assert!(got.ends_with(t), "guessing {guess}, {t:?} gives {got:?}");
                e.reset();
            }
        }
    }
}

/// Inside an English sentence, the unfinished word does not jump to Vietnamese
#[test]
fn english_does_not_flicker() {
    let mut e = plain();
    let (text, mut app, mut typed) = (
        "we would like to know whether there are better answers for this issue ",
        Vec::<char>::new(),
        String::new(),
    );
    let mut t = Typer::tail();
    for c in text.chars() {
        let r = t.edit_key(&mut e, c);
        app.truncate(app.len() - r.delete);
        app.extend(r.insert.chars());
        typed.push(c);
        if typed.len() > 14 {
            assert_eq!(app.iter().collect::<String>(), typed);
        }
    }
}

/// A typed tone that already gives a meaningful word stays exactly as typed. Vowel marks are only added when the previous word
/// makes it clear
#[test]
fn typed_tone_is_kept_as_typed() {
    let mut e = engine();
    for (keys, want) in [
        ("tes ", "té "),
        ("te1 ", "té "),
        ("bos ", "bó "),
        ("bi tes ", "bị té "),
        ("em tes ", "em té "),
        ("bij tes ", "bị té "),
        ("tees ", "tế "),
        ("kinh tes ", "kinh tế "),
        ("quoocs tes ", "quốc tế "),
        ("thuwcj tes ", "thực tế "),
        ("dax ", "đã "),
        ("nuocs ", "nước "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{keys}");
        e.reset();
    }
}

#[test]
fn old_telex_and_vni() {
    let mut e = engine();
    for (kind, keys, want) in [
        (Kind::Telex, "test ", "tét "),
        (Kind::Telex, "server ", "server "),
        (Kind::Telex, "tieengs vieejt ", "tiếng việt "),
        (Kind::Vni, "tie61ng ", "tiếng "),
    ] {
        assert_eq!(simulate(&mut e, kind, keys), want, "{keys}");
    }
}

/// The cursor goes back into the text
#[test]
fn cursor_inside_text() {
    let mut e = engine();
    let mut t = Typer::new(Kind::Vilex);
    let set = |t: &mut Typer, s: &str, p| t.set(s.chars().collect(), p);
    let text = |t: &Typer| t.text.iter().collect::<String>();
    set(&mut t, "tôi thích bàn này", 13);
    t.switch(&mut e, None);
    assert_ne!(text(&t), "tôi thích bàn này");
    t.undo();
    assert_eq!(text(&t), "tôi thích bàn này");
    set(&mut t, "duoc roi", 2);
    t.key(&mut e, 'd');
    assert_eq!((text(&t).as_str(), t.pos), ("được roi", 2));
    // letters after the cursor that look like Telex keys but stay as typed
    for (before, pos, keys, want, end) in [
        ("abcdef", 3, "mo", "abcmodef", 5),
        ("tests", 2, "x", "texsts", 3),
        ("tas", 1, "h", "thá", 2),
    ] {
        set(&mut t, before, pos);
        for (i, key) in keys.chars().enumerate() {
            t.key(&mut e, key);
            assert!(i + 1 < keys.len() || text(&t) == want, "{}", text(&t));
        }
        assert_eq!(t.pos, end, "{before}");
    }
}

/// System input method: the deletes and inserts must add up to the right text, and the part handed to the app must not be
/// changed
#[test]
fn edits_rebuild_the_same_text() {
    let mut e = engine();
    for keys in [
        "'xin chaof' don't 'Vieetj'< Nam'",
        "'vieetj'^ rock'n'roll 'ddos'<<<' anh ",
        "hom nay troi mua. ddi hocj, rooif veef  nhes",
        "a@test.com https://x.vn/tesst xong",
        "chaof^ banj ^^ nha ",
        "tooi.com ddi<<<<<<<<<<<<",
        "thaays <<aayf ",
        "TP.Hoof ddi hocj.rooif veef, Q.Bifnh^ xong",
        "nguyeenx.vawn@gmail.com hocj.rooif<<<vn nhes ",
    ] {
        let want = simulate(&mut e, Kind::Vilex, keys);
        e.reset();
        let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
        for c in keys.chars() {
            let r = match c {
                '<' => t.edit_backspace(),
                '^' => t.edit_switch(&mut e),
                c => Some(t.edit_key(&mut e, c)),
            };
            match r {
                Some(r) => {
                    app.truncate(app.len() - r.delete);
                    app.extend(r.insert.chars());
                }
                None if c == '<' => {
                    app.pop();
                }
                None => {}
            }
        }
        assert_eq!(
            app.iter().collect::<String>(),
            want,
            "delete then insert: {keys}"
        );
        e.reset();
        let (mut t, mut sent, mut pre) = (Typer::tail(), String::new(), String::new());
        for c in keys.chars() {
            match c {
                '<' => {
                    if t.edit_backspace().is_none() {
                        sent.pop();
                    }
                }
                '^' => {
                    t.edit_switch(&mut e);
                }
                c => {
                    t.edit_key(&mut e, c);
                }
            }
            let (ready, rest) = t.split();
            sent += &ready;
            pre = rest;
        }
        assert_eq!(sent + &pre, want, "temporary text: {keys}");
    }
}

#[test]
fn long_text_is_trimmed() {
    let mut e = engine();
    let mut t = Typer::tail();
    for _ in 0..200 {
        for c in "vieetj nam ".chars() {
            t.edit_key(&mut e, c);
        }
    }
    assert!(
        t.text.len() < 600
            && t.text
                .iter()
                .collect::<String>()
                .ends_with("việt nam việt nam ")
    );
}

#[test]
fn unknown_text_is_left_alone() {
    let mut e = engine();
    let mut t = Typer::tail();
    assert_eq!(t.edit_backspace(), None);
    assert_eq!(t.edit_switch(&mut e), None);
}

/// Cases made hard on purpose. The five that still fail are named here, not hidden. When one is fixed, remove it from
/// the list.
#[test]
fn hard_cases() {
    const KNOWN: [&str; 4] = ["nghe nhacj too quas", "own", "nhaf cos car", "okie nha"];
    let mut e = engine();
    let (mut ok, mut all, mut wrong) = (0, 0, vec![]);
    for (group, cases) in CASES {
        let (mut a, mut b) = (0, 0);
        for line in cases.lines() {
            let (keys, want) = line.rsplit_once('|').unwrap();
            e.reset();
            let mut t = Typer::new(Kind::Vilex);
            for c in keys.chars().chain([' ']) {
                t.key(&mut e, c);
            }
            let got: String = t.text.iter().collect();
            a += 1;
            if got.trim() == want {
                b += 1
            } else {
                println!("{group}: {keys} gives {} (expected {want})", got.trim());
                wrong.push(keys);
            }
        }
        println!("{group} {b}/{a}");
        ok += b;
        all += a;
    }
    println!("total {ok}/{all}");
    assert_eq!(wrong, KNOWN);
}
const CASES: [(&str, &str); 6] = [
    (
        "Names and places",
        r#"DDawks Lawks|Đắk Lắk
Krông Buks|Krông Búk
Bawcs Kanj|Bắc Kạn
Pleiku|Pleiku
Nguyeexn Vawn Huyf|Nguyễn Văn Hùy
Erling Haaland|Erling Haaland
Messi vaf Ronaldo|Messi và Ronaldo
Suarez|Suarez
Lionel Messi|Lionel Messi
Hoaf Lacj|Hòa Lạc
Taylor Swift|Taylor Swift
anh Tuaans|anh Tuấn"#,
    ),
    (
        "Code, paths, numbers",
        r#"useEffect|useEffect
git push origin main|git push origin main
npm run dev|npm run dev
https://vnexpress.net/the-thao|https://vnexpress.net/the-thao
file_name_test.txt|file_name_test.txt
user@test.com|user@test.com
C:\Users\test|C:\Users\test
for (let i = 0; i < 10; i++)|for (let i = 0; i < 10; i++)
SELECT * FROM users|SELECT * FROM users
max-width: 100px|max-width: 100px
sha256|sha256
arm64|arm64
A4|A4
phongf 101|phòng 101
100W|100W
11h30|11h30
return res.json(err)|return res.json(err)
class Foo extends Bar|class Foo extends Bar"#,
    ),
    (
        "English that matches Vietnamese",
        r#"mix ddoof|mix đồ
box nayf|box này
sex vaf cos|sẽ và có
haf nooij|hà nội
is this ok|is this ok
six of us|six of us
tooi ddi gym|tôi đi gym
now or never|now or never
nghe nhacj too quas|nghe nhạc too quá
queue ddaayf|queue đầy
form ddawng kys|form đăng ký
car naf nhaf|cả nà nhà
own|own
nhaf cos car|nhà có car
her booster|her booster
as you wish|as you wish"#,
    ),
    (
        "Slang, abbreviations",
        r#"ko dc|ko dc
vkl|vkl
zaayj har|zậy hả
khphas|khphá
ntn r|ntn r
j z tr|j z tr
gheej|ghệ
luoon ddi mas|luôn đi má
hihi haha|hihi haha
okie nha|okie nha"#,
    ),
    (
        "Rare rhymes",
        r#"loongf ngwcj|lồng ngực
xooong nooif|xoong nồi
huow tay|huơ tay
uyjch|uỵch
khuyur tay|khuỷu tay
ngoawnf ngoeof|ngoằn ngoèo
quows|quớ
thuowr aays|thuở ấy
gif|gì
giuwowngf|giường
quoocs|quốc
gioongs|giống"#,
    ),
    (
        "Overlapping keys, late marks",
        r#"vieejt|việt
vietje|việt
vietej|việt
ddduowcj|được
duowcdj|được
dduocwj|được
nguwowif|người
nguoiwf|người
nguoiwf ta|người ta
ngwowif|người
thasng|tháng
hojc|học
tuyeen|tuyên"#,
    ),
];

/// Bugs found with tests/many.rs
#[test]
fn found_by_many_cases() {
    let mut e = engine();
    for (keys, want) in [
        ("khoongr lof ", "khổng lồ "),
        ("roofng ", "rồng "),
        ("ddoongf troojng ", "đồng trộng "),
        ("KIMF ", "KÌM "),
        ("KHEENS ", "KHẾN "),
        ("TIE6NG1 VIE65T ", "TIẾNG VIỆT "),
        ("d9u7a1 ", "đứa "),
        ("ddi d9u7a1 ", "đi đứa "),
        ("da6y ", "dây "),
        ("huxw ", "hữ "),
        ("cars ", "cars "),
        ("been marketing ", "bên marketing "),
        ("the car is here ", "the car is here "),
        ("she has been there ", "she has been there "),
        ("car team maxi mowis xong ", "cả team mãi mới xong "),
        ("loawts choawts ", "loắt choắt "),
        ("daoj nayf ", "dạo này "),
        ("goes ", "goes "),
        ("usually kinh ", "usually kinh "),
        ("officess ", "offices "),
        ("maix<i ", "mãi "),
        ("ua6y2 ", "uầy "),
        ("www.abc.vn/xanh-seems ", "www.abc.vn/xanh-seems "),
        ("A4 ", "A4 "),
        ("MP3 ", "MP3 "),
        ("U23 ", "U23 "),
        ("NASA ", "NASA "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "keys {keys:?}");
    }
}

/// After a period there can still be Vietnamese: names after abbreviations, numbered items, sentences missing a space
#[test]
fn vietnamese_after_a_dot() {
    for guess in [false, true] {
        for (keys, want) in [
            ("TP.Hoof Chis Minh ", "TP.Hồ Chí Minh "),
            ("Tp.DDaf Nawngx ", "Tp.Đà Nẵng "),
            ("TP.HOOF ", "TP.HỒ "),
            ("(TP.Hoof) ", "(TP.Hồ) "),
            ("Q.Bifnh Thanhj ", "Q.Bình Thạnh "),
            ("TS.Nguyeenx ", "TS.Nguyễn "),
            ("ThS.Traanf ", "ThS.Trần "),
            ("PGS.TS.Phamj ", "PGS.TS.Phạm "),
            ("1.Mucj ", "1.Mục "),
            ("2.1.Phamj ", "2.1.Phạm "),
            ("a.Nooij dung ", "a.Nội dung "),
            ("xong.rooif ddi ", "xong.rồi đi "),
            ("ddi hocj.rooif veef ", "đi học.rồi về "),
            ("TP.Ho62 ", "TP.Hồ "),
            ("TS.Nguye64n ", "TS.Nguyễn "),
            // backspace, change a word, then keep typing
            ("TP.Hoof<oof ", "TP.Hồ "),
            ("TP.Hoof <n ", "TP.Hồn "),
            ("TP.Hoofn< ", "TP.Hồ "),
            ("TP.Hoof^ ", "TP.Hoof "),
            ("TP.Hoof ^ ", "TP.Hoof  "),
            ("TP.Hoof^n ", "TP.Hoofn "),
        ] {
            let mut e = plain();
            e.guess = guess;
            let got = simulate(&mut e, Kind::Vilex, keys);
            assert_eq!(got, want, "keys {keys:?}, guessing {guess}");
        }
    }
}

/// A new sentence with the space after the period forgotten, as often in articles copied from the web
#[test]
fn a_sentence_right_after_a_period() {
    check_words(&[
        ("ra tieenf.Mor hofn", "ra tiền.Mỏ hòn"),
        ("chaats beso.Trong bis", "chất béo.Trong bí"),
        ("cha61t beo1.Trong bi1", "chất béo.Trong bí"),
        ("tieefn.Bans cho", "tiền.Bán cho"),
        ("nhes.Mai gawpj", "nhé.Mai gặp"),
        ("Q.Sown Traf", "Q.Sơn Trà"),
        // addresses, code and lists
        ("tooi.com hocj.vn", "tooi.com hocj.vn"),
        ("www.tooi.Net a@tooi.Net", "www.tooi.Net a@tooi.Net"),
        ("os.Path foo.Bar JS.Max", "os.Path foo.Bar JS.Max"),
        ("1.Max 2.Box", "1.Max 2.Box"),
    ]);
}

/// Addresses, file names and code keep their raw keys, even when they match a Vietnamese word
#[test]
fn code_after_a_dot() {
    for guess in [false, true] {
        for keys in [
            "gmail.com www.google.com vnexpress.net www.hoocj.vn ",
            "hinh2.png anh1.jpg 1.gif 2.tif 1.exe anh1.gif ",
            "test@gmail.com nguyeenx.vawn@gmail.com tooi.vn ",
            "http://abc.com/test x.vn/bai-viet http://a.vn/x.mooi ",
            "node.js main.rs foo.bar obj.test this.props a.b.c 5.000 ",
            "C:\\Users\\test.max file.max a.box 1.max v1.box TP.HCM ",
            "arr.sort Math.max(a) request.params self.lexer dirs.dirs ",
            "os.chown os.lseek colorama.win32 0.2.pre1 1.3.a4 J.Cox AAAA.py ",
        ] {
            let mut e = plain();
            e.guess = guess;
            let got = simulate(&mut e, Kind::Vilex, keys);
            assert_eq!(got, keys, "guessing {guess}");
        }
    }
}

/// jira is not jỉa: names of developer tools stay as typed, alone and in a Vietnamese sentence, in any capitals
#[test]
fn tool_names_stay_as_typed() {
    let tools = [
        "dask", "dayjs", "druid", "hasura", "jax", "jest", "jira", "jre", "json", "neo4j", "odoo",
        "tox", "xray",
    ];
    for guess in [false, true] {
        let mut e = plain();
        e.guess = guess;
        for tool in tools {
            let capital = tool[..1].to_uppercase() + &tool[1..];
            for name in [tool.to_string(), capital, tool.to_uppercase()] {
                for (keys, want) in [
                    ("{} ", "{} "),
                    ("dungf {}. ", "dùng {}. "),
                    ("vaof {}, rooif ", "vào {}, rồi "),
                    ("tajo ticket treen {} nhes ", "tạo ticket trên {} nhé "),
                    ("{} ddang bij looix ", "{} đang bị lỗi "),
                    ("open the {} board now ", "open the {} board now "),
                ] {
                    let keys = keys.replace("{}", &name);
                    let got = simulate(&mut e, Kind::Vilex, &keys);
                    assert_eq!(got, want.replace("{}", &name), "{keys}, guessing {guess}");
                }
            }
        }
    }
    // words with nearly the same keys, and lôm côm
    check_words(&[
        ("giar vowf", "giả vờ"),
        ("loom coom", "lôm côm"),
        ("quay video loom", "quay video loom"),
        ("rust tieenf", "rút tiền"),
        ("nest chuwx", "nét chữ"),
        ("xayr ra", "xảy ra"),
    ]);
}

/// Names in code keep their letters although char, var, buf are also the keys of chả, vả, bù
#[test]
fn names_in_code_stay_as_typed() {
    for keys in [
        "var x = 5;\n",
        "var name = foo(bar);\n",
        "char *p = buf;\n",
        "char* buf[10];\n",
        "const char x;\n",
        "buf = read(fd, buf, len);\n",
        "cur = cur->next;\n",
        "return res;\n",
        "for (char c : chars) {\n",
        "def run(self, params, dest=None):\n",
        "import os, sys\n",
        "let res = await fetch(uri);\n",
        "print(res, file=sys.stderr)\n",
        "#include <sys/types.h>\n",
        "#!/usr/bin/env python3\n",
        "PATH=/usr/local/bin:/usr/bin\n",
        "cd /var/log && ls /usr/share\n",
        "cp \"$dir\" $dest --out-dir build\n",
        "sudo chown user file\n",
        "a xor b\n",
    ] {
        let mut e = plain();
        let mut typer = Typer::new(Kind::Vilex);
        keys.chars().for_each(|c| typer.key(&mut e, c));
        assert_eq!(typer.text.iter().collect::<String>(), keys);
        // the system input layer deletes and inserts the same text
        let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
        for c in keys.trim_end().chars() {
            t.edit_key(&mut e, c).apply(&mut app);
        }
        t.edit_close(&mut e).apply(&mut app);
        assert_eq!(app.iter().collect::<String>(), keys.trim_end());
    }
}

/// The same keys are still Vietnamese in a sentence, in a comment and in a string
#[test]
fn vietnamese_beside_code() {
    check_words(&[
        ("tooi dungf var x", "tôi dùng var x"),
        ("hamf main cos params", "hàm main có params"),
        ("suwar file conf", "sửa file conf"),
        ("vaats var quas", "vất vả quá"),
        ("var laij tooi khoong bieets", "vả lại tôi không biết"),
        ("char bieets nuwax", "chả biết nữa"),
        ("char hieeur gif", "chả hiểu gì"),
        ("mons char ngon", "món chả ngon"),
        ("buf laij cho anh", "bù lại cho anh"),
        ("cur khoai", "củ khoai"),
        ("conf anh thif sao", "còn anh thì sao"),
        ("sawns; car nhaf cos ai", "sắn; cả nhà có ai"),
        ("khoong (cos ai)", "không (có ai)"),
        ("xor giayf vaof", "xỏ giày vào"),
        ("coor hongj", "cổ họng"),
        ("x = 5; // conf cos car buf", "x = 5; // còn có cả bù"),
        ("# cos loix", "# có lõi"),
        ("print(\"cos ai conf thuwcs\")", "print(\"có ai còn thức\")"),
        ("gias = car nhaf", "giá = cả nhà"),
    ]);
    // the switch key wins
    let mut e = plain();
    e.fix("char", "chả");
    let mut t = Typer::new(Kind::Vilex);
    for c in "char *p".chars() {
        t.key(&mut e, c);
    }
    assert_eq!(t.text.iter().collect::<String>(), "chả *p");
}

/// max and mã share the same Telex keys, only the neighbouring words can tell them apart
#[test]
fn max_or_ma() {
    let mut e = engine();
    for (keys, want) in [
        ("max ", "max "),
        ("gias max ", "giá max "),
        ("chowi max ", "chơi max "),
        ("tooi chir cos max 3 ngayf ", "tôi chỉ có max 3 ngày "),
        ("max ddieemr ", "max điểm "),
        ("max soos ", "mã số "),
        ("max giamr gias ", "mã giảm giá "),
        ("quets max ", "quét mã "),
        ("nhaapj max xacs nhaanj ", "nhập mã xác nhận "),
        ("guwir max cho em ", "gửi mã cho em "),
        ("max-width ", "max-width "),
        ("max(a, b) ", "max(a, b) "),
        ("Math.max(a) ", "Math.max(a) "),
        ("ma4 ", "mã "),
        ("tooi xem hamf(x) ", "tôi xem hàm(x) "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "keys {keys:?}");
    }
}

/// English words that share keys with a Vietnamese word used only with a few familiar words (docs and dóc, best and bét): next to an
/// unfamiliar word keep the English, next to a familiar one it must be Vietnamese. The first word is revised after
/// the next word is typed
#[test]
fn english_words_inside_vietnamese() {
    const ENGLISH: [&str; 13] = [
        "air", "best", "bots", "docs", "last", "low", "ops", "own", "row", "see", "trust", "cars",
        "parts",
    ];
    let mut e = plain();
    let mut wrong = vec![];
    let mut check = |keys: &str, want: &str| {
        let got = simulate(&mut e, Kind::Vilex, keys);
        if got != want {
            wrong.push(format!("{keys:?} gives {got:?}, expected {want:?}"));
        }
    };
    for w in ENGLISH {
        for (keys, want) in [
            ("mowr {} nhes ", "mở {} nhé "),
            ("guiwr minhf {} nhes ", "gửi mình {} nhé "),
            ("minhf ddang dungf {} nhes ", "mình đang dùng {} nhé "),
            ("em chuwa hieeru {} ", "em chưa hiểu {} "),
            ("{} nayf hay ddaays ", "{} này hay đấy "),
        ] {
            // ải này, lơ này at the start can still be Vietnamese
            if keys.starts_with('{') && matches!(w, "air" | "low" | "last") {
                continue;
            }
            check(&keys.replace("{}", w), &want.replace("{}", w));
        }
    }
    for (keys, want) in [
        ("cams own banj ", "cám ơn bạn "),
        ("camr own ", "cảm ơn "),
        ("bieets own thaayf ", "biết ơn thầy "),
        ("own cha nghiax mej ", "ơn cha nghĩa mẹ "),
        ("laamf own ", "lầm own "),
        ("lamf own ddi ", "làm ơn đi "),
        ("last nuwax ", "lát nữa "),
        ("chowf em mootj last ", "chờ em một lát "),
        ("maays last banhs ", "mấy lát bánh "),
        ("last sau ", "lát sau "),
        ("nos nois docs ddaays ", "nó nói dóc đấy "),
        ("say best nhef ", "say bét nhè "),
        ("nats best ", "nát bét "),
        ("ddoonf bots ", "đồn bót "),
        ("bacs six ", "bác sĩ "),
        ("ca six trer ", "ca sĩ trẻ "),
        ("six soos lowps ", "sĩ số lớp "),
        ("nuwowcs mix ", "nước mĩ "),
        ("trust giaanj ", "trút giận "),
        ("muwa nhuw trust nuwowcs ", "mưa như trút nước "),
        ("ddi low ngow ", "đi lơ ngơ "),
        ("cuwar air ", "cửa ải "),
        ("xe row mooocs ", "xe rơ moóc "),
        ("sum see ", "sum sê "),
        // Vietnamese words that can stand alone do not change: type as before
        ("ddoor cats ", "đổ cát "),
        ("mootj too phowr ", "một tô phở "),
        ("car nhaf ", "cả nhà "),
        ("mua cas ", "mua cá "),
        ("baams nuts nayf ", "bấm nút này "),
        ("anh hair ", "anh hải "),
        ("teen em ", "tên em "),
    ] {
        check(keys, want);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// p alone starts almost no Vietnamese syllable: with a missing h it still gives ph. English, loanwords and codes stay as typed
#[test]
fn missing_h_after_p() {
    for guess in [false, true] {
        for (keys, want) in [
            ("mootj booj paanj ", "một bộ phận "),
            ("mootj booj phaanj ", "một bộ phận "),
            ("Paanj ", "Phận "),
            ("PAANJ ", "PHẬN "),
            ("mo6t5 bo65 pa6n5 ", "một bộ phận "),
            ("paanf nayf ", "phần này "),
            ("pair ", "pair "),
            ("pais ", "phái "),
            ("pin ", "pin "),
            ("pan ", "pan "),
            ("pass ", "pass "),
            ("push code ", "push code "),
            ("pizza ", "pizza "),
            ("app ", "app "),
            ("phaanj ", "phận "),
            ("ppaanj ", "ppaanj "),
            ("tooi thaays poor rooif ", "tôi thấy poor rồi "),
            ("the poor man ", "the poor man "),
        ] {
            let mut e = plain();
            e.guess = guess;
            assert_eq!(
                simulate(&mut e, Kind::Vilex, keys),
                want,
                "keys {keys:?}, guessing {guess}"
            );
        }
    }
}

/// Words of poems that share their keys with a name: mây is maya when the circumflex comes last
#[test]
fn names_in_small_letters() {
    check_words(&[
        ("gios cuoons maya ddi", "gió cuốn mây đi"),
        ("hofn maya", "hòn mây"),
        ("em queen anh roofi", "em quên anh rồi"),
        ("queen nhosw", "quên nhớ"),
        ("queen anh nhes", "quên anh nhé"),
        ("mari mee, muoon nero", "mải mê, muôn nẻo"),
        ("nguwowif dana", "người dân"),
        // names, and English
        ("nguwowif Maya", "người Maya"),
        ("the maya calendar", "the maya calendar"),
        ("she is a queen", "she is a queen"),
        ("drag queen Vieejt", "drag queen Việt"),
        ("giuwowngf queen size", "giường queen size"),
    ]);
}

/// this is both English and the Telex keys of thí: only the next word can tell
#[test]
fn this_or_thi() {
    for guess in [false, true] {
        for (keys, want) in [
            ("this ddieemr ", "thí điểm "),
            ("This ddieemr ", "Thí điểm "),
            ("this sinh ", "thí sinh "),
            ("this nghieemj ", "thí nghiệm "),
            ("lamf this ddieemr ", "làm thí điểm "),
            ("this is ", "this is "),
            ("this file ", "this file "),
            ("I like this ", "I like this "),
            ("this ", "this "),
            ("check this ddieemr ", "check this điểm "),
            ("I love this ddieemr ", "I love this điểm "),
            ("tooi this ddieemr ", "tôi thí điểm "),
        ] {
            let mut e = plain();
            e.guess = guess;
            assert_eq!(
                simulate(&mut e, Kind::Vilex, keys),
                want,
                "keys {keys:?}, guessing {guess}"
            );
        }
    }
}

/// Runs each (keys, expected text) in the default settings, a space finishes the word
fn check_words(cases: &[(&str, &str)]) {
    let mut e = plain();
    for (keys, want) in cases {
        let got = simulate(&mut e, Kind::Vilex, &format!("{keys} "));
        assert_eq!(got, format!("{want} "), "keys {keys:?}");
    }
}

/// The last letter held down for emphasis keeps the marks, and words that only look like that stay as typed
#[test]
fn held_letters() {
    check_words(&[
        ("khoonggg", "khônggg"),
        ("VAOFOOO", "VÀOOOO"),
        ("ddiii thooiii", "điii thôiii"),
        ("roofiii nhes", "rồiii nhé"),
        ("vaofooo<<<", "vào"),
        ("quasan", "quấn"),
        ("siri zara cheese verse casa", "siri zara cheese verse casa"),
        ("detest wii", "detest wii"),
        ("nhaaa hihiii", "nhaaa hihiii"),
    ]);
}

/// Initials with đ from newspaper articles
#[test]
fn initials_with_bar_in_the_news() {
    check(&[
        (Method::Mix, "giups DDT Vieejt Nam ", "giúp ĐT Việt Nam "),
        (Method::Mix, "DDT: 0912 ", "ĐT: 0912 "),
        (Method::Mix, "Booj GD&DDT ", "Bộ GD&ĐT "),
        (Method::Mix, "Booj GDDDT cho ", "Bộ GDĐT cho "),
        (Method::Mix, "CLB GDDTLA ddas ", "CLB GĐTLA đá "),
        (Method::Mix, "ca1c CLB GD9TLA d9a1 ", "các CLB GĐTLA đá "),
        (Method::Mix, "to6i d9i HCD9 ", "tôi đi HCĐ "),
        (Method::Mix, "to6i o73 HD9 na2y ", "tôi ở HĐ này "),
        // the insecticide, and codes before the typist is known to use VNI
        (Method::Mix, "thuoocs truwf saau DDT ", "thuốc trừ sâu DDT "),
        (Method::Mix, "the DDT ban ", "the DDT ban "),
        (Method::Mix, "GD9 HD9 ", "GD9 HD9 "),
        (Method::Mix, "tooi mua HD9 ", "tôi mua HD9 "),
        (
            Method::Mix,
            "SADDAM MADDOX ADDRESS ",
            "SADDAM MADDOX ADDRESS ",
        ),
    ]);
}

/// def, the Python keyword, stays inside a Vietnamese sentence. dè only goes with a few words
#[test]
fn def_or_de() {
    check_words(&[
        ("hamf def", "hàm def"),
        ("python def", "python def"),
        ("vieets def nayf", "viết def này"),
        ("chuwx def laf tuwf khoas", "chữ def là từ khóa"),
        ("the def", "the def"),
        ("def main", "def main"),
        ("e def nhes", "e dè nhé"),
        ("chij aays def chuwngf", "chị ấy dè chừng"),
        ("def dawtj", "dè dặt"),
        ("khoong def", "không dè"),
        ("def biur", "dè bỉu"),
        ("kieeng def", "kiêng dè"),
    ]);
}

/// Initials and names followed by initials keep their marks. English initials, dates and code stay as typed
#[test]
fn vietnamese_initials() {
    check_words(&[
        ("SDDT cuar em", "SĐT của em"),
        ("HDDND xax", "HĐND xã"),
        ("DDHQGHN BDDS GDD", "ĐHQGHN BĐS GĐ"),
        ("UWBND xax", "ƯBND xã"),
        ("Tooi laf PhuwowngTH", "Tôi là PhươngTH"),
        ("Kie6nTV", "KiênTV"),
        ("CHUWX NHUWNGX", "CHỮ NHỮNG"),
        ("HDD DDR UWB ADD DDoS", "HDD DDR UWB ADD DDoS"),
        ("the DDL statement", "the DDL statement"),
        ("DD/MM/YYYY YYYY-MM-DD DD-MM", "DD/MM/YYYY YYYY-MM-DD DD-MM"),
        (
            "MacOS NextJS DocsVN GasTV SaaS",
            "MacOS NextJS DocsVN GasTV SaaS",
        ),
        ("DDL^", "DDL"),
        // the database term stays next to database words, also inside a Vietnamese sentence
        ("vieets caau leenhj DDL", "viết câu lệnh DDL"),
        ("guiwr file DDL nhes", "gửi file DDL nhé"),
        ("SQL DDL", "SQL DDL"),
        ("run DDL", "run DDL"),
        ("tooi hocj DDL vaf DML", "tôi học ĐL và DML"),
        ("DDL script nayf", "DDL script này"),
        ("tooi leen DDL chowi", "tôi lên ĐL chơi"),
    ]);
}

/// Short forms people use in chat: đc, đt, sđt, and the đ of an amount of money
#[test]
fn short_forms_with_bar() {
    check_words(&[
        ("em ddc nghir", "em đc nghỉ"),
        ("mai ddt cho anh nhes", "mai đt cho anh nhé"),
        ("cho em xin sddt", "cho em xin sđt"),
        ("em d9c nghi3", "em đc nghỉ"),
        ("SD9T cua3 em", "SĐT của em"),
        ("HDDLDD hddldd", "HĐLĐ hđlđ"),
        ("Ddc roofi", "Đc rồi"),
        ("gias 50d9 thooi", "giá 50đ thôi"),
        ("gias 1.500.000dd thooi", "giá 1.500.000đ thôi"),
        // English words, dates and commands stay
        ("the ddc file", "the ddc file"),
        ("install ddt for debugging", "install ddt for debugging"),
        ("use dd to copy", "use dd to copy"),
        ("dd if=a", "dd if=a"),
        ("ddr hdd tdd DDT D9 HD9", "ddr hdd tdd DDT D9 HD9"),
        (
            "dd/mm/yyyy yyyy-mm-dd ddmmyyyy",
            "dd/mm/yyyy yyyy-mm-dd ddmmyyyy",
        ),
        ("192.168.100.200", "192.168.100.200"),
    ]);
}

/// Single cases from bug reports of other input methods, with the neighbours a fix could break
#[test]
fn odd_reports() {
    check_words(&[
        ("looongf xooong", "loòng xoong"),
        ("hijc hisc", "hịc híc"),
        ("khphas qcaos Qcaos", "khphá qcáo Qcáo"),
        ("sql khws", "sql khứ"),
        ("heej thoongs POS OS IMS", "hệ thống POS OS IMS"),
        ("GIF CUXNG UPS", "GÌ CŨNG ÚP"),
        ("horoo horooo nheree", "hỏoo hỏooo nhẻee"),
        ("e3e e2e a2a", "e3e e2e a2a"),
        ("a0", "a0"),
    ]);
}

/// quá is often written qá in chat. qas in English, QAs and the code qa1 keep their letters
#[test]
fn qua_without_u() {
    check_words(&[
        (
            "gox tieengs vieetj thaatj laf roois rawms qas chuwngf",
            "gõ tiếng việt thật là rối rắm qá chừng",
        ),
        ("vui qas", "vui qá"),
        ("Qas ddepj", "Qá đẹp"),
        ("cho qaf nef", "cho qà nè"),
        ("the qas said", "the qas said"),
        ("our qas signed off", "our qas signed off"),
        ("hoir QAs nhes", "hỏi QAs nhé"),
        ("qa1 qatar qantas qos", "qa1 qatar qantas qos"),
    ]);
}

/// Loanwords written as one word in newspapers, with the marks typed right away or late
#[test]
fn loanwords_written_as_one_word() {
    check_words(&[
        ("tieem vawcxin", "tiêm văcxin"),
        ("tieem vacxinw", "tiêm văcxin"),
        ("troonj beetoong", "trộn bêtông"),
        ("chieecs otooo", "chiếc ôtô"),
        ("780 nanomest", "780 nanomét"),
        ("500 kilomets", "500 kilomét"),
        ("Matxcowva Libawng", "Matxcơva Libăng"),
        ("Mast-xcow-va", "Mát-xcơ-va"),
        ("HEEROOIN", "HÊRÔIN"),
        ("oo6xy", "oo6xy"),
        ("va8cxin nito7 oto66", "văcxin nitơ ôtô"),
        // the usual spelling without marks, and look-alikes
        (
            "canada radar logic nitro cota",
            "canada radar logic nitro cota",
        ),
        ("beta6 robot6", "beta6 robot6"),
    ]);
}

/// Pressing the last vowel once more cancels the mark it put on an earlier vowel
#[test]
fn cancelled_far_mark() {
    check_words(&[
        ("TOTOO sataa mamaa", "TOTO sata mama"),
        ("dadaa", "dada"),
        ("coffee employee melee", "coffee employee melee"),
        ("quasaaa vaofoo", "quáaaa vàooo"),
        ("khoongoo", "khoongoo"),
        // doubled tone keys stay: Voss, Kerr
        ("torr Voss Kerr", "torr Voss Kerr"),
    ]);
}

/// off keeps both letters, while a doubled key still cancels a mark
#[test]
fn off_is_not_of() {
    check_words(&[
        (
            "Hop On Hop Off laf loaij hinhf",
            "Hop On Hop Off là loại hình",
        ),
        ("hoom nay off laf ddungs", "hôm nay off là đúng"),
        ("casi off ddos", "cái off đó"),
        ("boss class pass laf", "boss class pass là"),
        ("tesst hass", "test has"),
    ]);
}

/// A second vowel mark replaces the first one, ww cancels, and one stray letter does not undo a whole word
#[test]
fn changed_vowel_marks() {
    check_words(&[
        ("caamsw", "cắm"),
        ("coomw", "cơm"),
        ("cawmas", "cấm"),
        ("luoongwf luowngof", "lường luồng"),
        ("neww thuoww", "new thuow"),
        ("thuowwng", "thương"),
        ("dduowcjd", "đượcd"),
        (
            "darwan anwar Palawan Sarawak",
            "darwan anwar Palawan Sarawak",
        ),
        ("aww www", "aww www"),
    ]);
}

/// Place names, slang and loanwords outside the standard syllables
#[test]
fn unusual_names() {
    check_words(&[
        ("Kpawng DDrawk DDawk", "Kpăng Đrăk Đăk"),
        ("DDawks Lawks", "Đắk Lắk"),
        ("dzungx dzooj", "dzũng dzộ"),
        ("ddi mootoo OOTOO", "đi môtô ÔTÔ"),
        ("5 kiloogam rooboots", "5 kilôgam rôbốt"),
        ("o6to6", "ôtô"),
        ("look hawk photo auto", "look hawk photo auto"),
    ]);
}

/// Names from newspaper articles whose letters look like marks typed in odd places
#[test]
fn foreign_names_in_the_news() {
    check_words(&[
        ("ongo Hofer", "ông Hofer"),
        ("teen Srun", "tên Srun"),
        ("coong ty Ting Hsin", "công ty Ting Hsin"),
        ("trang Al-Masry", "trang Al-Masry"),
        ("Shaul Mofaz", "Shaul Mofaz"),
        ("thur moon Dida", "thủ môn Dida"),
        // tr is one consonant
        ("cawng truongws", "căng trướng"),
        ("Truongws bungj", "Trướng bụng"),
        // the marks of a real name may still come late
        ("Sauja Gira Dduwcs Tranaf", "Sậu Giả Đức Trần"),
        ("Krongo Phokos", "Krông Phốk"),
    ]);
}

/// A number right after a word, and terms with a digit in the middle
#[test]
fn numbers_after_words() {
    check_words(&[
        ("to6i2024 pho6i87", "tôi2024 phôi87"),
        ("mo62 mo621", "mồ mố"),
        ("mo6 hinhf o2o b2b", "mô hình o2o b2b"),
        ("h264 mp3 win98 n8n e5p20 a4", "h264 mp3 win98 n8n e5p20 a4"),
        ("chuyeenr qua momo nhes", "chuyển qua momo nhé"),
        ("queues fomo", "queues fomo"),
    ]);
}

/// A sentence reported with và left as vaf after the English word dev
const REPORTED_KEYS: &str =
    "nhows ddoosi chieeus laji vowsi report cux , kieerm tra laji toafn booj \
    laafn nuwxa trong dev vaf cho bieets vaasn ddeef cofn toofn ddojng ";
const REPORTED_TEXT: &str = "nhớ đối chiếu lại với report cũ , kiểm tra lại toàn bộ lần nữa trong \
    dev và cho biết vấn đề còn tồn đọng ";

#[test]
fn va_after_dev_in_the_reported_sentence() {
    let mut e = plain();
    for method in [Method::Mix, Method::Telex] {
        for guess in [false, true] {
            (e.method, e.guess) = (method, guess);
            assert_eq!(
                simulate(&mut e, Kind::Vilex, REPORTED_KEYS),
                REPORTED_TEXT,
                "{method:?}, guessing {guess}"
            );
        }
    }
}

/// A wrong letter typed and deleted anywhere in the sentence changes nothing
#[test]
fn reported_sentence_with_a_fixed_slip() {
    let mut e = plain();
    for at in 0..=REPORTED_KEYS.len() {
        let (before, after) = REPORTED_KEYS.split_at(at);
        for slip in ["k<", "bn<<", " <"] {
            let keys = format!("{before}{slip}{after}");
            assert_eq!(
                simulate(&mut e, Kind::Vilex, &keys),
                REPORTED_TEXT,
                "{keys}"
            );
        }
    }
}

/// và after every kind of English word people mix in, not only dev
#[test]
fn va_after_english_words() {
    let mut e = plain();
    for word in "dev app code server test main report build deploy docs file backend staging prod"
        .split(' ')
    {
        for (keys, want) in [
            ("vaf", "và"),
            ("va2", "và"),
            ("vaof", "vào"),
            ("vafo", "vào"),
        ] {
            assert_eq!(
                simulate(&mut e, Kind::Vilex, &format!("trong {word} {keys} cho ")),
                format!("trong {word} {want} cho "),
                "{word} {keys}"
            );
        }
    }
}

/// ạ at the end of a sentence, right after an English word
#[test]
fn polite_word_after_english() {
    check(&[
        (Method::Mix, "em lafm IT aj ", "em làm IT ạ "),
        (Method::Mix, "em owr FPT aj ", "em ở FPT ạ "),
        (
            Method::Mix,
            "ok aj, em ddang deploy aj ",
            "ok ạ, em đang deploy ạ ",
        ),
        (
            Method::Telex,
            "hopj xong meeting aj ",
            "họp xong meeting ạ ",
        ),
        (
            Method::Mix,
            "Da5, chau1 lam2 IT a5. ",
            "Dạ, cháu làm IT ạ. ",
        ),
        // a5 from someone who types marks as letters is the paper size
        (Method::Mix, "giaays a5 ", "giấy a5 "),
        (Method::Mix, "as a user, as if ", "as a user, as if "),
    ]);
}

/// Reported on macOS: phân came out as phaan in this sentence. The link before it changes nothing
#[test]
fn phan_after_a_link_in_the_reported_sentence() {
    let keys = "thuwr nghieemj https://github.com/n8n-io/werk dwowsi masy cuar tooi rooif vieets mootj baif \
        chi tieets xem, tooi cho phesp ddieeuf khieenr masy ddeer lamf, baif vieets cos ddinhs kemf arnh \
        chirnh chu vaf phaan tichs chuyeen saau ";
    let want = "thử nghiệm https://github.com/n8n-io/werk dưới máy của tôi rồi viết một bài \
        chi tiết xem, tôi cho phép điều khiển máy để làm, bài viết có đính kèm ảnh \
        chỉnh chu và phân tích chuyên sâu ";
    let mut e = plain();
    for method in [Method::Mix, Method::Telex] {
        e.method = method;
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{method:?}");
        for at in 0..=keys.len() {
            let (before, after) = keys.split_at(at);
            let slip = format!("{before}k<{after}");
            assert_eq!(simulate(&mut e, Kind::Vilex, &slip), want, "{slip}");
        }
    }
}

/// Reported on macOS: sửa came out as ửa in this sentence. The core has it right in every key order people use
#[test]
fn sua_loi_in_the_reported_sentence() {
    let mut e = plain();
    for sua in ["suwar", "suwra", "swar", "suawr"] {
        for loi in ["looxi", "looix", "loxoi"] {
            let keys = format!("markup laf {sua} {loi} hay laf report aj ");
            for method in [Method::Mix, Method::Telex] {
                e.method = method;
                assert_eq!(
                    simulate(&mut e, Kind::Vilex, &keys),
                    "markup là sửa lỗi hay là report ạ ",
                    "{method:?} {keys}"
                );
            }
        }
    }
}

/// Reported on macOS as a sentence that could not be typed. The core has it right in every key order people use
#[test]
fn tai_sao_in_the_reported_sentence() {
    let mut e = plain();
    let want = "xem thử cho tôi tại sao các bản cài đặt ";
    for thu in ["thuwr", "thurw", "thwr"] {
        for toi in ["tooi", "toio"] {
            for tai in ["taij", "taji"] {
                for dat in ["ddawtj", "ddawjt", "ddatwj", "dawtdj", "datwjd"] {
                    let keys = format!("xem {thu} cho {toi} {tai} sao cacs banr caif {dat} ");
                    for method in [Method::Mix, Method::Telex] {
                        e.method = method;
                        assert_eq!(
                            simulate(&mut e, Kind::Vilex, &keys),
                            want,
                            "{method:?} {keys}"
                        );
                    }
                }
            }
        }
    }
    let keys = "xem thu73 cho to6i ta5i sao ca1c ba3n ca2i d9a85t ";
    for method in [Method::Mix, Method::Vni] {
        e.method = method;
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{method:?}");
    }
}

/// Each row: method, keys (< is Backspace), text
fn check(rows: &[(Method, &str, &str)]) {
    let mut e = plain();
    for (method, keys, want) in rows {
        e.method = *method;
        assert_eq!(
            simulate(&mut e, Kind::Vilex, keys),
            *want,
            "{keys:?} in {method:?}"
        );
    }
}

#[test]
fn one_letter_too_many_then_deleted() {
    check(&[
        (Method::Mix, "khoasm< cuwar ", "khóa cửa "),
        (Method::Mix, "Kho1am<, ", "Khóa, "),
        (Method::Mix, "khoasmn<<c ", "khoác "),
        (
            Method::Telex,
            "cuoojc chieens tranhh< vowis ",
            "cuộc chiến tranh với ",
        ),
        (
            Method::Mix,
            "ther contactlessv< nayf ",
            "thẻ contactless này ",
        ),
        (Method::Mix, "bij stressk< quas ", "bị stress quá "),
        // the text on screen is kept when the keys left are no word yet
        (Method::Mix, "ddaafu< ", "đầ "),
        (Method::Mix, "truwowsc< ", "trướ "),
        (Method::Mix, "nowi< ", "nơ "),
        (Method::Mix, "treen<<<", "t"),
    ]);
}

#[test]
fn a_period_before_a_closing_quote() {
    check(&[
        (Method::Mix, "minhf nois 'dduwowcj.' ", "mình nói 'được.' "),
        (
            Method::Vni,
            "mi2nh no1i 'la5i d9a6y.' ",
            "mình nói 'lại đây.' ",
        ),
        (
            Method::Telex,
            "'Laij gaanf hown.', nos baor ",
            "'Lại gần hơn.', nó bảo ",
        ),
        (Method::Mix, "'dduwowcj.'<<' ", "'được' "),
        (Method::Mix, "import 'os.path' ", "import 'os.path' "),
    ]);
}

/// The VNI method dropped the number of an aircraft or a football team
#[test]
fn numbers_after_one_capital_in_vni() {
    use Method::Vni;
    check(&[
        (Vni, "ma1y bay A320 va2 A321 ", "máy bay A320 và A321 "),
        (Vni, "VCK U20 cha6u ", "VCK U20 châu "),
        (Vni, "d9o65i U23 ", "đội U23 "),
        (Vni, "gia61y A4 va2 A50 ", "giấy A4 và A50 "),
        // marks, and a tone changed in small letters
        (Vni, "O73 d9a6y U72 ", "Ở đây Ừ "),
        (Vni, "ma23 a12 ", "mả à "),
    ]);
}

/// Loanwords written as one word, and places whose spelling is not a usual syllable
#[test]
fn loanwords_and_places() {
    check(&[
        (Method::Mix, "Masc, Leenin ", "Mác, Lênin "),
        (Method::Mix, "phaan uree ", "phân urê "),
        (Method::Mix, "hoa tigoon ", "hoa tigôn "),
        (Method::Mix, "ddooji minddow ", "đội minđơ "),
        (Method::Mix, "Arraapj Xeeuts ", "Ảrập Xêút "),
        (Method::Mix, "A3ra6p5 Xe6u1t ", "Ảrập Xêút "),
        (Method::Mix, "DDawks Lawk ", "Đắk Lăk "),
        (Method::Vni, "D9a8k La8k ", "Đăk Lăk "),
        (Method::Mix, "hang Sown DDoofng ", "hang Sơn Đoòng "),
        (Method::Mix, "Sown D9oong2 ", "Sơn Đoòng "),
        (Method::Mix, "hai ba zoo ", "hai ba zô "),
        // the usual words stay
        (Method::Mix, "ueer oair ", "uể oải "),
        (Method::Mix, "Sown D9o6ng2 ", "Sơn Đồng "),
        (Method::Mix, "hoong2 ", "hồng "),
        (Method::Mix, "go to the zoo ", "go to the zoo "),
        (Method::Mix, "DDawsk Lawsk ", "Đắk Lắk "),
    ]);
}

#[test]
fn one_vowel_that_starts_a_sentence_in_vni() {
    let vni = Method::Vni;
    check(&[
        (Method::Mix, "U72, ho75p ly1. ", "Ừ, hợp lý. "),
        (Method::Mix, "U27, ho75p ly1. ", "Ừ, hợp lý. "),
        (
            Method::Mix,
            "Vay65 a2? O62, minh2 bie61t. ",
            "Vậy à? Ồ, mình biết. ",
        ),
        (
            Method::Mix,
            "Minh2 bie61t. A2! Ro62i. ",
            "Mình biết. À! Rồi. ",
        ),
        (
            vni,
            "A2, minh2 bie61t. E6, ban5 o7i! ",
            "À, mình biết. Ê, bạn ơi! ",
        ),
        // codes keep their digits
        (vni, "A3, A2 ", "A3, A2 "),
        (vni, "U23 Vie65t Nam. A4 nhe1 ", "U23 Việt Nam. A4 nhé "),
        (
            Method::Mix,
            "U17 Vieetj Nam. A2 laf phongf nafo ",
            "U17 Việt Nam. A2 là phòng nào ",
        ),
        (Method::Telex, "A2 U72 O62 ", "A2 U72 O62 "),
    ]);
}

#[test]
fn no_marks_that_were_not_typed() {
    check(&[
        (Method::Mix, "nhows nghen em ", "nhớ nghen em "),
        (Method::Mix, "bij nghenx mangj ", "bị nghẽn mạng "),
        (Method::Mix, "minhf gawpj Nora rooif ", "mình gặp Nora rồi "),
        (Method::Telex, "Gira suwr ", "Giả sử "),
        (Method::Telex, "Cura tooi ", "Của tôi "),
        (Method::Mix, "Khoong cos drama nafo ", "Không có drama nào "),
        (Method::Mix, "cais xoong naaus canh ", "cái xoong nấu canh "),
        (Method::Mix, "treen boong tauf ", "trên boong tàu "),
        (
            Method::Mix,
            "boong hoa vaf xoong hoiw ",
            "bông hoa và xông hơi ",
        ),
    ]);
}

#[test]
fn chat_spelling_with_the_bar_typed_late() {
    check(&[
        (
            Method::Mix,
            "k sao ddaau, minhf dcd nghir ",
            "k sao đâu, mình đc nghỉ ",
        ),
        (Method::Mix, "mai la2m cu4ng dc9 ", "mai làm cũng đc "),
        (Method::Vni, "dg9 la2m gi2 ", "đg làm gì "),
        (Method::Mix, "ddag lafm gif ", "đag làm gì "),
        (Method::Telex, "dagd lamf gif ", "đag làm gì "),
        (Method::Mix, "dag9 la2m gi2 ", "đag làm gì "),
        (Method::Mix, "qtqdd rooif ", "qtqđ rồi "),
        (Method::Mix, "qtqd9 ro62i ", "qtqđ rồi "),
        // English and codes keep their letters
        (
            Method::Mix,
            "the dcd and the dmd file ",
            "the dcd and the dmd file ",
        ),
        (Method::Mix, "DC9 HD9 D9 d9 ", "DC9 HD9 D9 d9 "),
        (Method::Mix, "filef dtd nayf ", "filef dtd này "),
    ]);
}

/// Names and words from the news that gained marks nobody typed
#[test]
fn foreign_names_that_gained_marks() {
    check(&[
        (Method::Mix, "teen Pari ", "tên Pari "),
        (Method::Mix, "Musk nois ", "Musk nói "),
        (Method::Mix, "taapj ddoanf Masan ", "tập đoàn Masan "),
        (Method::Mix, "luwcj luwowngj Hamas ", "lực lượng Hamas "),
        (
            Method::Mix,
            "thaanf Hermes vaf Cronos ",
            "thần Hermes và Cronos ",
        ),
        (Method::Mix, "chir soos Dow Jones ", "chỉ số Dow Jones "),
        (Method::Mix, "bajn Hans ddi hocj ", "bạn Hans đi học "),
        (
            Method::Mix,
            "virus herpes, hatj boson Higgs ",
            "virus herpes, hạt boson Higgs ",
        ),
        (Method::Mix, "mini bar ngoaif ", "mini bar ngoài "),
        // Vietnamese words with the same keys stay
        (Method::Mix, "chuwx Hans, nhaf Hans ", "chữ Hán, nhà Hán "),
        (Method::Mix, "Hans Noom ", "Hán Nôm "),
        (Method::Mix, "boson nguwowif ", "bốn người "),
        (Method::Mix, "ddanhs bar chuootj ", "đánh bả chuột "),
        (Method::Mix, "Dow quas ", "Dơ quá "),
        (Method::Mix, "Sauja ", "Sậu "),
    ]);
}

/// Thisk shows Thík. Deleting the k gives This again, as if it was never typed, not Thí
#[test]
fn english_comes_back() {
    check(&[
        (Method::Mix, "Thisk< page ", "This page "),
        (Method::Mix, "Title isk<: Hopj ", "Title is: Họp "),
        (Method::Telex, "Ifm< ", "If "),
        (Method::Mix, "Thisk<k< ", "This "),
        // each Backspace still removes exactly one letter on screen
        (Method::Mix, "Thisk<<<<", ""),
        // a common Vietnamese word with its last letter deleted stays as shown
        (Method::Mix, "nowi< ", "nơ "),
        (Method::Mix, "ddaafu< ", "đầ "),
    ]);
}

#[test]
fn these_and_theme_beside_vietnamese() {
    check(&[
        (Method::Mix, "These thif sao ", "Thế thì sao "),
        (Method::Mix, "nhuw there nafo ", "như thể nào "),
        (Method::Mix, "laays theme muoois ", "lấy thêm muối "),
        (Method::Mix, "ddooir theme toosi ", "đổi theme tối "),
        (Method::Mix, "dark theme ddepj ", "dark theme đẹp "),
        (Method::Mix, "these are good ", "these are good "),
        (Method::Mix, "there is a car ", "there is a car "),
    ]);
}

/// Acronyms that gained marks, and Vietnamese initials that lost theirs
#[test]
fn acronyms_that_give_a_syllable() {
    check(&[
        (Method::Mix, "tuyeenr sinh HUST ", "tuyển sinh HUST "),
        (Method::Mix, "SSI, VIX, VCI ", "SSI, VIX, VCI "),
        (Method::Mix, "trongj taif xem VAR ", "trọng tài xem VAR "),
        (Method::Mix, "guiwr ASAP nhes ", "gửi ASAP nhé "),
        (
            Method::Mix,
            "truwowngf (UFM), phim MI5 ",
            "trường (UFM), phim MI5 ",
        ),
        (Method::Mix, "nhaf VDD chaau Aau ", "nhà VĐ châu Âu "),
        (Method::Mix, "DDVDD chaau Aau ", "ĐVĐ châu Âu "),
        (Method::Mix, "bongs ddas DDNAS ", "bóng đá ĐNÁ "),
        (Method::Mix, "bo1ng d9a1 D9NA1 ", "bóng đá ĐNÁ "),
        // words in capitals stay words
        (Method::Mix, "CAAMS HUTS THUOOCS ", "CẤM HÚT THUỐC "),
        (Method::Mix, "CAAMS HUST THUOOCS ", "CẤM HÚT THUỐC "),
        (Method::Mix, "VAATS VAR QUAS ", "VẤT VẢ QUÁ "),
        (Method::Mix, "GIF THEES ", "GÌ THẾ "),
        // the supply voltage of a chip
        (Method::Mix, "chaan VDD cuar chip ", "chân VDD của chip "),
        (Method::Mix, "the VDD pin ", "the VDD pin "),
    ]);
}

#[test]
fn acronyms_and_double_letters() {
    check(&[
        (Method::Mix, "anhr GIF ddepj ", "ảnh GIF đẹp "),
        (Method::Mix, "file GIF cho em ", "file GIF cho em "),
        (Method::Mix, "GIF ", "GÌ "),
        (Method::Mix, "GIF THEES ", "GÌ THẾ "),
        (Method::Mix, "sysstat passthrough ", "sysstat passthrough "),
        (Method::Mix, "tesst hass ", "test has "),
        (Method::Mix, "dungf file tar nhes ", "dùng file tar nhé "),
        (Method::Mix, "mays fax cux ", "máy fax cũ "),
    ]);
}

/// Acronyms in the news that share keys with a syllable people hardly ever write
#[test]
fn acronyms_in_the_news() {
    check(&[
        (Method::Mix, "cuar ISP vaf ", "của ISP và "),
        (Method::Mix, "dichj SARS ddang lan ", "dịch SARS đang lan "),
        (Method::Mix, "coor phieeus REE tawng ", "cổ phiếu REE tăng "),
        (Method::Mix, "cuar BOJ veef ", "của BOJ về "),
        (
            Method::Mix,
            "phaanf meemf PIMS mowis ",
            "phần mềm PIMS mới ",
        ),
        (Method::Mix, "hangx MAS chuaanr bij ", "hãng MAS chuẩn bị "),
        // Vietnamese words in capitals for emphasis
        (Method::Mix, "tooi ghets ANHR lawsm ", "tôi ghét ẢNH lắm "),
        (Method::Mix, "ddi HAF NOOIJ nhes ", "đi HÀ NỘI nhé "),
        (Method::Mix, "UWF thif ddi ", "Ừ thì đi "),
        (
            Method::Mix,
            "truwowngf DDH SDDT cuar tooi ",
            "trường ĐH SĐT của tôi ",
        ),
        (Method::Mix, "BOJ CANHS CAM ", "BỌ CÁNH CAM "),
    ]);
}

/// Types keys into an app, as the system layer does. < is a backspace, ← and → are arrow keys. Returns the text of the app
fn in_an_app(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let (mut t, mut app, mut at) = (Typer::tail(), Vec::<char>::new(), 0);
    for c in keys.chars() {
        let edit = match c {
            '←' | '→' => {
                assert!(t.step(c == '→'), "{keys}");
                at = if c == '→' { at + 1 } else { at - 1 };
                continue;
            }
            '<' => t.edit_backspace().unwrap(),
            c => t.edit_key(e, c),
        };
        app.splice(at - edit.delete..at, edit.insert.chars());
        at = at - edit.delete + edit.insert.chars().count();
        assert_eq!(app, t.text, "{keys}");
    }
    app.into_iter().collect()
}

/// The space after a period was forgotten: đi.t gives ddi.t, as in an address, but deleting the t must give đi. again
#[test]
fn deleting_back_to_a_period_gives_the_word_back() {
    let mut e = engine();
    for (keys, want) in [
        ("an comw ddi.t< tooi ", "an cơm đi. tôi "),
        ("camr own.q< ", "cảm ơn. "),
        ("vaayj.Tows<< Tows ", "vậy. Tớ "),
        ("hocj.rooif<<< ", "học. "),
        // what follows can still be an address
        ("hocj.rooif<<<vn nhes ", "hocj.vn nhé "),
        ("tooi.q<com ", "tooi.com "),
        ("tooi@q<gmail.com ", "tooi@gmail.com "),
        ("tooi.v<<< ddi ", "tô đi "),
        ("hocj.hanhf.q< ", "học.hành. "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{keys}");
        assert_eq!(in_an_app(&mut e, keys), want, "{keys}, system");
    }
}

/// A consonant typed by mistake and deleted leaves the keys as they were: khoot shows khốt, and the tone stayed in không
#[test]
fn a_wrong_consonant_leaves_no_tone_behind() {
    let mut e = engine();
    for (keys, want) in [
        ("khoot<ng ", "không "),
        ("car tieet<ngs ", "cả tiếng "),
        ("nawm muwowp<i ", "năm mươi "),
        ("dduwon<wcj ", "được "),
        ("nguwoi<wif ", "người "),
        ("D9u7on<7c5 ", "Được "),
        // a word that ends there keeps the letters on screen
        ("truwowcs< ", "trướ "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{keys}");
        assert_eq!(in_an_app(&mut e, keys), want, "{keys}, system");
    }
}

/// An arrow key left the word, so what comes next does not belong to it: the period went before the space
#[test]
fn an_arrow_key_past_the_word_leaves_it() {
    let mut e = engine();
    for (keys, want) in [
        ("ca ←s→.", "cá ."),
        ("ddi vaf ←n→. ", "đi vàn . "),
        ("ddi ←→f ", "đi f "),
        ("va←→f ", "và "),
    ] {
        assert_eq!(in_an_app(&mut e, keys), want, "{keys}");
    }
}

/// The app gets first consonants early and cannot give them back. A tone typed before its vowel is no such consonant:
/// bfa is bà, and the app got bf without the à
#[test]
fn a_tone_before_its_vowel_is_not_handed_over() {
    let mut e = engine();
    for keys in [
        "bfa ", "mja ", "pja ", "kso ", "trafi ", "thfi ", "str ", "Bfa.cso ",
    ] {
        e.reset();
        let want = simulate(&mut e, Kind::Vilex, keys);
        e.reset();
        let (mut t, mut sent, mut rest) = (Typer::tail(), String::new(), String::new());
        for c in keys.chars() {
            t.edit_key(&mut e, c);
            let (ready, later) = t.hand_over();
            sent += &ready;
            rest = later;
        }
        assert_eq!(sent + &rest, want, "{keys}");
    }
}

/// **Cos** in Markdown is Có, but char **var and *buf are pointers
#[test]
fn bold_text_is_no_pointer() {
    let mut e = engine();
    for (keys, want) in [
        ("**Cos, ", "**Có, "),
        ("- **Cos** ", "- **Có** "),
        ("*Cos* ", "*Có* "),
        ("tooi **cos** nhas ", "tôi **có** nhá "),
        ("Minhf conf **Cos** kees ", "Mình còn **Có** kế "),
        ("char **var; ", "char **var; "),
        ("char *buf, *res; ", "char *buf, *res; "),
        ("dungf char* nhes ", "dùng char* nhé "),
    ] {
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "{keys}");
    }
}
