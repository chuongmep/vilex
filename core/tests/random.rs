//! Random typing with Backspace, arrow keys and Shift taps. Whatever the keys are, the text that Vilex remembers must be
//! the text in the app, and nothing may panic.

use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::{Edit, Typer},
};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");

const ROUNDS: u64 = 400;
const STEPS: usize = 60;
const METHODS: [Method; 4] = [Method::Mix, Method::Telex, Method::Vni, Method::English];
const PIECES: &[&str] = &[
    "tooi ",
    "ddang ",
    "hocj",
    "tieengs ",
    "vieetj",
    "to6i ",
    "nguowif",
    "dduwowcj ",
    "server ",
    "max",
    "www.",
    "http://",
    "a@b",
    "quas",
    "khoong ",
    "ww",
    "TP.",
    "1.",
    "10.000d9",
    "('",
    "vn ",
    "Thisk",
    "NGUOWFI ",
    "đường",
    "日本",
    "e\u{301}",
    "İ",
    "😀",
];
const KEYS: &str = "aaeeoouiywwddsfrxjz012567bcghklmnptqvADS'.,/-_(@* \n ";

/// A small random number generator, so that a failing round can be repeated
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 33) as usize % limit
    }
}

struct App {
    text: Vec<char>,
    cursor: usize,
}

impl App {
    fn apply(&mut self, edit: &Edit) {
        let from = self
            .cursor
            .checked_sub(edit.delete)
            .expect("deletes too much");
        self.text.splice(from..self.cursor, edit.insert.chars());
        self.cursor = from + edit.insert.chars().count();
    }

    fn check(&self, typer: &Typer) {
        let (before, after) = self.text.split_at(self.cursor);
        assert!(
            before.ends_with(&typer.text[..typer.pos]),
            "before the cursor"
        );
        assert_eq!(after, &typer.text[typer.pos..], "after the cursor");
        if let Some(word) = &typer.cur {
            assert_eq!(typer.text[word.start..word.end()], word.out, "the word");
        }
    }
}

/// One round. log: the keys so far
fn round(seed: u64, log: &mut String) {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut engine = Engine::new(Model::load_static(MODEL).unwrap());
    engine.method = METHODS[random.below(METHODS.len())];
    engine.guess = random.below(2) == 0;
    let mut typer = Typer::tail();
    typer.shorthand = vec![("vn".into(), "Việt Nam".into())];
    let mut app = App {
        text: vec![],
        cursor: 0,
    };
    for _ in 0..STEPS {
        match random.below(20) {
            0..9 => {
                for key in PIECES[random.below(PIECES.len())].chars() {
                    log.push(key);
                    app.apply(&typer.edit_key(&mut engine, key));
                    app.check(&typer);
                }
            }
            9..14 => {
                let key = KEYS.chars().nth(random.below(KEYS.len())).unwrap();
                log.push(key);
                app.apply(&typer.edit_key(&mut engine, key));
            }
            14..17 => {
                log.push('<');
                match typer.edit_backspace() {
                    Some(edit) => app.apply(&edit),
                    // what Vilex knew is over
                    None => (app.text, app.cursor) = (vec![], 0),
                }
            }
            17 if typer.is_at_end() => {
                log.push('^');
                if let Some(edit) = typer.edit_switch(&mut engine) {
                    app.apply(&edit);
                }
            }
            _ => {
                let right = random.below(3) == 0;
                log.push(if right { '→' } else { '←' });
                if !typer.step(right) {
                    // the cursor left the text that Vilex knows
                    typer.forget();
                    (app.text, app.cursor) = (vec![], 0);
                } else if right {
                    app.cursor += 1;
                } else {
                    app.cursor -= 1;
                }
            }
        }
        app.check(&typer);
    }
}

#[test]
fn random_typing_keeps_the_text_right() {
    /// Tells the keys of a round that fails
    struct Log(u64, String);
    impl Drop for Log {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("round {}: {:?}", self.0, self.1);
            }
        }
    }
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            scope.spawn(move || {
                for seed in (first..ROUNDS).step_by(THREADS as usize) {
                    let mut log = Log(seed, String::new());
                    round(seed, &mut log.1);
                }
            });
        }
    });
}
