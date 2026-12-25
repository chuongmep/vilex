//! Kiểm tra lớp gõ bằng đúng mô hình đi kèm. Trong chuỗi phím, < là xoá lùi và ^ là chạm Shift.
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::*,
};

/// Bật tự thêm dấu, để thử được cả phần đoán. Mặc định của bộ gõ là tắt, xem plain()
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

/// Dấu nháy đơn ở hai đầu từ là dấu câu, giữa hai chữ cái thì thuộc về từ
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
            // từ bên cạnh vẫn giúp chọn chữ
            ("quets 'max' ", "quét 'mã' "),
            ("this 'ddieemr' ", "thí 'điểm' "),
            // xoá lùi rồi gõ tiếp
            ("'vieetj'< ", "'việt "),
            ("'vieetj'<' ", "'việt' "),
            ("'vieetj' <' ", "'việt'' "),
            ("'vieetj'<<c' ", "'việc' "),
            ("don'<t ", "dont "),
            ("don't<<'t ", "don't "),
            // đổi từ
            ("'vieetj'^ ", "'vieetj' "),
            ("'vieetj' ^", "'vieetj' "),
            ("'ma4' ", "'mã' "),
        ] {
            let mut e = plain();
            e.guess = guess;
            let got = simulate(&mut e, Kind::Vilex, keys);
            assert_eq!(got, want, "gõ {keys:?}, đoán dấu {guess}");
        }
    }
}

/// Mặc định: chỉ ra những dấu đã gõ, không đoán thêm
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
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "gõ {keys:?}");
        e.reset();
    }
}

/// Kiểu Mix: đang gõ dấu bằng chữ thì a4, co2, top1 là số thật. Gõ dấu bằng số, hoặc chưa biết gõ
/// kiểu nào, thì số vẫn là dấu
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
        // gõ mũ bằng chữ, gõ thanh bằng số
        ("tooi ddi hoc5 ", "tôi đi học "),
        ("tooi yeeu me5 ", "tôi yêu mẹ "),
        ("tooi vi21 ", "tôi ví "),
        ("kyx o73 hamaf ", "kỹ ở hầm "),
        // gõ dấu bằng số
        ("d9e61n a2 ", "đến à "),
        ("the61 a2 box a2 ", "thế à box à "),
        ("con co2 ", "con cò "),
        ("a2 ", "à "),
        ("co2 ", "cò "),
        ("push le6n server ", "push lên server "),
        ("server giup1 team ", "server giúp team "),
        ("server nay2 team ", "server này team "),
    ] {
        assert_eq!(
            simulate(&mut plain(), Kind::Vilex, keys),
            want,
            "gõ {keys:?}"
        );
    }
    // người dùng đã tự đổi thì theo ý họ
    let mut e = plain();
    e.fix("a2", "à");
    let before = ["trinhf", "a2"];
    assert_eq!(e.decode(&before, &[], Default::default())[1].text, "à");
}

/// Người dùng chọn hẳn một kiểu gõ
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
        // lùi vào sửa một từ đã có dấu thì phím thô phải theo đúng kiểu đang dùng
        (Vni, "vie6t5 <<c ", "việc "),
        (Vni, "ma4 <i ", "mãi "),
        (Telex, "vieetj <<c ", "việc "),
        // phím đổi từ vẫn chạy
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

/// Câu toàn tiếng Anh phải giữ nguyên, kể cả khi bật đoán dấu và vừa gõ tiếng Việt không dấu xong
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
                assert!(got.ends_with(t), "đoán {guess}, {t:?} ra {got:?}");
                e.reset();
            }
        }
    }
}

/// Giữa câu tiếng Anh, chữ đang gõ dở không nhảy thành chữ Việt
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

/// Đã gõ thanh và ra một từ có nghĩa thì giữ đúng như phím. Chỉ thêm dấu mũ khi từ phía trước cho
/// biết rõ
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

/// Con trỏ quay lại giữa văn bản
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
}

/// Bộ gõ hệ thống: ghép các lần xoá và chèn phải ra đúng chữ, và phần đã giao cho ứng dụng không bị
/// sửa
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
        assert_eq!(app.iter().collect::<String>(), want, "xoá rồi chèn: {keys}");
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
        assert_eq!(sent + &pre, want, "chữ tạm: {keys}");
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

/// Các ca cố ý làm khó. Năm ca còn sai được ghi tên ở đây, không che. Sửa được ca nào thì bỏ khỏi
/// danh sách.
#[test]
fn hard_cases() {
    const KNOWN: [&str; 5] = [
        "nghe nhacj too quas",
        "own",
        "nhaf cos car",
        "khphas",
        "okie nha",
    ];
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
                println!("{group}: {keys} ra {} (muốn {want})", got.trim());
                wrong.push(keys);
            }
        }
        println!("{group} {b}/{a}");
        ok += b;
        all += a;
    }
    println!("tổng {ok}/{all}");
    assert_eq!(wrong, KNOWN);
}
const CASES: [(&str, &str); 6] = [
    (
        "Tên riêng, địa danh",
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
        "Mã, đường dẫn, số",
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
        "Anh trùng âm tiết Việt",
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
        "Tiếng lóng, viết tắt",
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
        "Vần hiếm",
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
        "Gõ chồng phím, bỏ dấu muộn",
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

/// Lỗi tìm ra nhờ tests/many.rs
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
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "gõ {keys:?}");
    }
}

/// Sau dấu chấm vẫn có thể là chữ Việt: tên sau chữ viết tắt, mục đánh số, câu quên dấu cách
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
            // xoá lùi, đổi từ rồi gõ tiếp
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
            assert_eq!(got, want, "gõ {keys:?}, đoán dấu {guess}");
        }
    }
}

/// Địa chỉ, tên tệp và mã thì vẫn để nguyên phím, kể cả khi trùng phím với một chữ Việt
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
            assert_eq!(got, keys, "đoán dấu {guess}");
        }
    }
}

/// max và mã gõ cùng một dãy phím trong Telex, chỉ từ bên cạnh mới phân biệt được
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
        assert_eq!(simulate(&mut e, Kind::Vilex, keys), want, "gõ {keys:?}");
    }
}

/// Từ Anh trùng phím với một chữ Việt chỉ đi với vài từ quen (docs và dóc, best và bét): đứng cạnh
/// từ lạ thì giữ từ Anh, đứng cạnh từ quen thì phải ra chữ Việt. Từ đầu câu được sửa lại khi gõ
/// xong từ sau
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
            wrong.push(format!("gõ {keys:?} ra {got:?}, cần {want:?}"));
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
            // ải này, lơ này đầu câu vẫn có thể là chữ Việt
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
        // chữ Việt đứng một mình được thì không đổi: gõ như cũ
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

/// p đứng một mình gần như không mở đầu âm tiết Việt nào: gõ sót h thì vẫn ra ph. Chữ Anh, từ mượn và mã giữ nguyên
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
                "gõ {keys:?}, đoán dấu {guess}"
            );
        }
    }
}

/// this vừa là chữ Anh vừa là cách gõ Telex của thí: nhìn chữ ngay sau mới biết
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
                "gõ {keys:?}, đoán dấu {guess}"
            );
        }
    }
}
