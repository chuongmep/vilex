//! Shorthand: short words the user defined. In key sequences, < is backspace and ^ is a tap on Shift.
use vilex_core::{engine::Engine, model::Model, typer::*};

const LIST: [(&str, &str); 9] = [
    ("vn", "Việt Nam"),
    ("ko", "không"),
    ("k", "không"),
    ("đc", "được"),
    ("as", "anh sẽ"),
    ("q1", "quận 1"),
    ("mail", "chuong@example.com"),
    ("br", "best regards"),
    ("vd", "ví dụ"),
];

fn engine() -> Engine {
    Engine::new(Model::load_static(include_bytes!("../../model/ship.bin")).unwrap())
}

fn with_list(mut typer: Typer) -> Typer {
    let own = |(short, text): (&str, &str)| (short.to_string(), text.to_string());
    typer.shorthand = LIST.map(own).to_vec();
    typer
}

fn text(typer: &Typer) -> String {
    typer.text.iter().collect()
}

/// In an input box, and through the edits a system input method makes
fn type_keys(engine: &mut Engine, keys: &str) -> String {
    engine.reset();
    let mut typer = with_list(Typer::new(Kind::Vilex));
    for c in keys.chars() {
        match c {
            '<' => typer.backspace(),
            '^' => {
                typer.switch(engine, None);
            }
            c => typer.key(engine, c),
        }
    }
    engine.reset();
    let mut tail = with_list(Typer::tail());
    let mut app: Vec<char> = vec![];
    for c in keys.chars() {
        let edit = match c {
            // the app deletes by itself
            '<' => tail.edit_backspace().or(Some(Edit {
                delete: 1,
                insert: String::new(),
            })),
            '^' => tail.edit_switch(engine),
            c => Some(tail.edit_key(engine, c)),
        };
        if let Some(edit) = edit {
            edit.apply(&mut app);
        }
    }
    assert_eq!(app.iter().collect::<String>(), text(&typer), "{keys}");
    text(&typer)
}

#[test]
fn gives_the_longer_text() {
    let mut e = engine();
    for (keys, want) in [
        ("vn ", "Việt Nam "),
        ("tooi ko bieets.", "tôi không biết."),
        ("tooi ddi hocj owr vn, ", "tôi đi học ở Việt Nam, "),
        ("owr q1 ddos ", "ở quận 1 đó "),
        // typed with marks, in Telex and VNI
        ("ddc ", "được "),
        ("d9c ", "được "),
        // the keys count, although they are á too
        ("as ddi ", "anh sẽ đi "),
        ("(vn) ", "(Việt Nam) "),
        ("vd: tooi ", "ví dụ: tôi "),
        ("br, ", "best regards, "),
        ("ko ko ko ", "không không không "),
        // the next word is read as after the longer text
        ("vn ddepj quas ", "Việt Nam đẹp quá "),
    ] {
        assert_eq!(type_keys(&mut e, keys), want, "{keys}");
    }
}

#[test]
fn follows_the_case() {
    let mut e = engine();
    for (keys, want) in [
        ("Ko ", "Không "),
        ("KO ", "KHÔNG "),
        ("K ", "Không "),
        ("Vn ", "Việt Nam "),
        ("VN ", "VIỆT NAM "),
        ("kO ", "kO "),
        ("Br ", "Best regards "),
        // an address keeps its case, so another case is another word
        ("mail ", "chuong@example.com "),
        ("Mail ", "Mail "),
        ("MAIL ", "MAIL "),
    ] {
        assert_eq!(type_keys(&mut e, keys), want, "{keys}");
    }
}

#[test]
fn leaves_code_and_longer_words() {
    let mut e = engine();
    for keys in [
        "vnn ",
        "x.vn ",
        "vn.com ",
        "vn/ ",
        "/vn ",
        "vn@x.com ",
        "user_vn ",
        "vn_user ",
        "f(vn) ",
        "\"vn\" ",
        "--vn ",
        "$vn ",
        "vn-1 ",
        "vn=1 ",
        "vn",
    ] {
        assert_eq!(type_keys(&mut e, keys), keys, "{keys}");
    }
}

#[test]
fn switch_key_and_backspace() {
    let mut e = engine();
    for (keys, want) in [
        ("vn ^", "vn "),
        ("vn ^^", "Việt Nam "),
        ("vn.^", "vn."),
        ("as ^", "as "),
        ("as ^^", "anh sẽ "),
        // the reading without the list comes before the plain keys
        ("tooi ddc ^", "tôi đc "),
        ("tooi ddc ^^", "tôi ddc "),
        ("tooi ddc ^^^", "tôi được "),
        // giving the short word back is for this once
        ("ko ^ko ", "ko không "),
        ("ko ^bieets ", "ko biết "),
        // chosen before the word ended
        ("tooi ddc^ ", "tôi ddc "),
        // backspace deletes letters of the longer text
        ("vn <", "Việt Nam"),
        ("vn <<<", "Việt N"),
        ("vn <<<awm ", "Việt Năm "),
        ("vnn< ", "Việt Nam "),
        ("vm<n ", "Việt Nam "),
    ] {
        let got = type_keys(&mut e, keys);
        assert_eq!(got, want, "{keys}");
        assert!(e.fixed.iter().all(|f| f.0 != "ko" && f.0 != "as"));
    }
}

/// Enter ends a word too, and the list stays after it
#[test]
fn enter() {
    let mut e = engine();
    let mut typer = with_list(Typer::tail());
    for _ in 0..2 {
        typer.edit_key(&mut e, 'v');
        typer.edit_key(&mut e, 'n');
        let edit = typer.edit_close(&mut e);
        assert_eq!((edit.delete, edit.insert.as_str()), (2, "Việt Nam"));
    }
}

/// Random keys: the box and the edits always agree, and nothing goes out of range
#[test]
fn random_keys() {
    let mut e = engine();
    let pieces = [
        "vn", "ko", "ddc", "as", "q1", "br", "mail", "k", "Vn", "KO", " ", " ", " ", ".", ",", "(",
        ")", "/", "@", "\"", "<", "<<", "<<<<<<", "^", "^^", "tooi", "bieets", "com", "'",
    ];
    let mut seed = 1u32;
    for _ in 0..3000 {
        let mut keys = String::new();
        for _ in 0..12 {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            keys += pieces[(seed >> 16) as usize % pieces.len()];
        }
        type_keys(&mut e, &keys);
    }
}

/// Handing over the first letters of a word early must not lose a shorthand word
#[test]
fn letters_handed_over_early() {
    let mut e = engine();
    for keys in [
        "vn ddepj ",
        "tooi ko bieets vn. ",
        "kddc ddc ko^ ko ",
        "best vn b ko mix ",
        "ko ^banj vn ^^ngon ",
    ] {
        let want = type_keys(&mut e, keys);
        e.reset();
        let mut typer = with_list(Typer::tail());
        let (mut app, mut rest) = (String::new(), String::new());
        for c in keys.chars() {
            if c == '^' {
                typer.edit_switch(&mut e);
            } else {
                typer.edit_key(&mut e, c);
            }
            let (ready, left) = typer.hand_over();
            app += &ready;
            rest = left;
        }
        assert_eq!(app + &rest, want, "{keys}");
    }
    // letters that start no shorthand word still go at once
    let mut typer = with_list(Typer::tail());
    typer.edit_key(&mut e, 'g');
    assert_eq!(typer.hand_over().0, "g");
    typer.edit_key(&mut e, 'g');
    assert_eq!(typer.hand_over().0, "g");
}

#[test]
fn an_empty_list_changes_nothing() {
    let mut e = engine();
    assert_eq!(simulate(&mut e, Kind::Vilex, "vn ko ddc "), "vn ko đc ");
}
