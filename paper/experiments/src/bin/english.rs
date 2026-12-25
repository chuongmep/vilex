//! Types plain English text through the real editing layer, exactly as an application would see it.
//! usage: english <model.bin> <text file, one sentence per line>
//! Measures the finished text, the word shown when its space is pressed, and what flickers while typing.
use vilex_core::{engine::Engine, model::Model, sim::classic, syl::Rules, typer::*};
use vilex_experiments::bootstrap;

const THREADS: usize = 4;
const UNMARKED_VIETNAMESE: &str =
    "hom nay toi di hoc tieng viet voi ban be o truong roi ve nha an com cung gia dinh\n";

/// Counts for one sentence
#[derive(Default, Clone, Copy)]
struct Row {
    words: usize,
    wrong_at_end: usize,
    wrong_at_separator: usize,
    keys: usize,
    /// keys after which the word on screen differs from the keys typed
    other_word_shown: usize,
}

impl Row {
    fn sum(rows: &[Row]) -> Row {
        rows.iter().fold(Row::default(), |a, b| Row {
            words: a.words + b.words,
            wrong_at_end: a.wrong_at_end + b.wrong_at_end,
            wrong_at_separator: a.wrong_at_separator + b.wrong_at_separator,
            keys: a.keys + b.keys,
            other_word_shown: a.other_word_shown + b.other_word_shown,
        })
    }
}

fn type_line(engine: &mut Engine, kind: Kind, before: &str, line: &str) -> Row {
    engine.reset();
    let mut typer = Typer::tail();
    typer.kind = kind;
    for c in before.chars() {
        typer.edit_key(engine, c);
    }
    let mut screen: Vec<char> = vec![];
    let mut typed = String::new();
    let mut row = Row::default();
    for c in line.chars().chain(['\n']) {
        typer.edit_key(engine, c).apply(&mut screen);
        typed.push(c);
        row.keys += 1;
        let shown: String = screen.iter().collect();
        row.other_word_shown += (shown.rsplit(' ').next() != typed.rsplit(' ').next()) as usize;
        if c == ' ' || c == '\n' {
            let same = shown.split_whitespace().last() == typed.split_whitespace().last();
            row.wrong_at_separator += !same as usize;
        }
    }
    let result: String = screen.iter().collect();
    for (got, want) in result.split_whitespace().zip(line.split_whitespace()) {
        row.words += 1;
        row.wrong_at_end += (got != want) as usize;
    }
    row
}

fn percent(part: usize, whole: usize) -> f64 {
    100.0 * part as f64 / whole as f64
}

fn print_rows(name: &str, rows: &[Row]) {
    let total = Row::sum(rows);
    let accuracy = bootstrap(12345, 2000, rows.len(), |draw| {
        let (mut words, mut wrong) = (0, 0);
        for _ in 0..rows.len() {
            let row = rows[draw()];
            words += row.words;
            wrong += row.wrong_at_end;
        }
        100.0 - percent(wrong, words)
    });
    println!(
        "{name} | words {} | final {:.2} [{:.2},{:.2}] | at separator {:.2} | keys showing another word {:.2}",
        total.words,
        100.0 - percent(total.wrong_at_end, total.words),
        accuracy[50],
        accuracy[1949],
        100.0 - percent(total.wrong_at_separator, total.words),
        percent(total.other_word_shown, total.keys)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = std::fs::read(&args[1]).unwrap();
    let text = std::fs::read_to_string(&args[2]).unwrap();
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    println!("{} sentences", lines.len());

    let rules = Rules::new();
    let words: Vec<&str> = text.split_whitespace().collect();
    let changed = |word: &&&str| classic(word, false, false, &rules) != **word;
    let wrong = words.iter().filter(changed).count();
    println!(
        "telex, plain | words {} | final {:.2}",
        words.len(),
        100.0 - percent(wrong, words.len())
    );

    for (name, kind, guess, before) in [
        ("telex, syllable check", Kind::Telex, false, ""),
        ("vni", Kind::Vni, false, ""),
        ("vilex, guess off", Kind::Vilex, false, ""),
        ("vilex, guess on", Kind::Vilex, true, ""),
        (
            "vilex, guess on, after unmarked Vietnamese",
            Kind::Vilex,
            true,
            UNMARKED_VIETNAMESE,
        ),
    ] {
        let type_lines = |lines: &[&str]| -> Vec<Row> {
            let mut engine = Engine::new(Model::load(&model).unwrap());
            engine.guess = guess;
            lines
                .iter()
                .map(|line| type_line(&mut engine, kind, before, line))
                .collect()
        };
        let rows: Vec<Row> = std::thread::scope(|scope| {
            let type_lines = &type_lines;
            let threads: Vec<_> = lines
                .chunks(lines.len().div_ceil(THREADS))
                .map(|chunk| scope.spawn(move || type_lines(chunk)))
                .collect();
            threads
                .into_iter()
                .flat_map(|t| t.join().unwrap())
                .collect()
        });
        print_rows(name, &rows);
    }
}
