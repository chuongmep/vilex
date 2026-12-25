//! Ablation study, bootstrap intervals and latency for the paper. All typing is simulated.
//! usage: vilex-experiments <model.bin> <text file, one segment per line>
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use vilex_core::{engine::*, model::Model, sim::*, syl::*};
use vilex_experiments::bootstrap;

const THREADS: usize = 4;
/// Sections of the model file that hold the pruned n-gram tables
const BIGRAM_SECTION: usize = 4;
const TRIGRAM_SECTION: usize = 6;

type Segment = Vec<String>;

const STYLES_TESTED: [Style; 6] = [
    Style::Telex,
    Style::Vni,
    Style::Tone,
    Style::ToneVni,
    Style::Bare,
    Style::Mixed,
];

/// One part of the system is removed at a time. Full must stay first: the others are compared to it.
#[derive(Clone, Copy, PartialEq)]
enum Variant {
    Full,
    NoTrigram,
    Unigram,
    NoAdapt,
    NoRevise,
    NoLiteral,
    NoLoan,
    NoSwitchCost,
    GuessOff,
}

const VARIANTS: [(Variant, &str); 9] = [
    (Variant::Full, "full"),
    (Variant::NoTrigram, "no-trigram"),
    (Variant::Unigram, "unigram"),
    (Variant::NoAdapt, "no-adapt"),
    (Variant::NoRevise, "no-revise"),
    (Variant::NoLiteral, "no-literal"),
    (Variant::NoLoan, "no-loan"),
    (Variant::NoSwitchCost, "no-switchcost"),
    (Variant::GuessOff, "guess-off"),
];

impl Variant {
    fn engine(self, model: &[u8]) -> Engine {
        let model = match self {
            Variant::NoTrigram => without_tables(model, &[TRIGRAM_SECTION]),
            Variant::Unigram => without_tables(model, &[BIGRAM_SECTION, TRIGRAM_SECTION]),
            _ => model.to_vec(),
        };
        let mut engine = Engine::new(Model::load(&model).unwrap());
        // omitted marks can only be restored with the option on; it is off by default since 0.1.0-alpha.3
        engine.guess = self != Variant::GuessOff;
        let params = &mut engine.params;
        match self {
            Variant::NoLiteral => {
                params.add_hat = 0.0;
                params.add_hat_first = 0.0;
            }
            Variant::NoLoan => params.loan_word = 100.0,
            Variant::NoSwitchCost => {
                params.stay_language = 0.0;
                params.switch_to_english = 0.0;
                params.switch_to_vietnamese = 0.0;
                params.start_english = 0.0;
            }
            _ => {}
        }
        engine
    }
}

/// Copy of the model with the fingerprints of the given hash tables cleared, so no key is found.
/// Each table section follows a 4 byte section that holds its number of slots.
fn without_tables(model: &[u8], sections: &[usize]) -> Vec<u8> {
    let number = |at: usize| u32::from_le_bytes(model[at..at + 4].try_into().unwrap()) as usize;
    let mut out = model.to_vec();
    let (mut at, mut section, mut slots) = (0, 0, 0);
    while at + 4 <= model.len() {
        let (len, start) = (number(at), at + 4);
        if sections.contains(&section) {
            out[start..start + 2 * slots].fill(0);
        }
        if len == 4 {
            slots = number(start);
        }
        at = start + len;
        section += 1;
    }
    out
}

/// Counts for one segment
#[derive(Default, Clone, Copy)]
struct Row {
    words: usize,
    right: usize,
    vietnamese: usize,
    vietnamese_right: usize,
    others: usize,
    others_right: usize,
    /// keys typed for the Vietnamese words
    keys: usize,
    /// wrong words fixed by the first alternative
    one_tap: usize,
}

impl Row {
    fn add_word(&mut self, right: bool, vietnamese: bool, keys: usize) {
        self.words += 1;
        self.right += right as usize;
        if vietnamese {
            self.vietnamese += 1;
            self.vietnamese_right += right as usize;
            self.keys += keys;
        } else {
            self.others += 1;
            self.others_right += right as usize;
        }
    }

    fn sum(rows: &[Row]) -> Row {
        rows.iter().fold(Row::default(), |a, b| Row {
            words: a.words + b.words,
            right: a.right + b.right,
            vietnamese: a.vietnamese + b.vietnamese,
            vietnamese_right: a.vietnamese_right + b.vietnamese_right,
            others: a.others + b.others,
            others_right: a.others_right + b.others_right,
            keys: a.keys + b.keys,
            one_tap: a.one_tap + b.one_tap,
        })
    }
}

fn vilex_rows(engine: &mut Engine, text: &[Segment], style: Style, variant: Variant) -> Vec<Row> {
    let rules = Rules::new();
    let mut seed = 7;
    let window = (variant != Variant::NoRevise) as usize;
    let learn = variant != Variant::NoAdapt;
    engine.habits = [0.0; STYLES];
    text.iter()
        .map(|segment| {
            let typed: Vec<String> = segment
                .iter()
                .map(|word| keys(word, style, &rules, &mut seed))
                .collect();
            let mut row = Row::default();
            let done = type_sentence(engine, &typed, window, learn);
            for (word, (token, _)) in segment.iter().zip(&done) {
                let want = normalize(word);
                let right = normalize(&token.text) == want;
                let vietnamese = is_vi(word, &rules).is_some();
                row.add_word(right, vietnamese, token.raw.chars().count());
                let next = token.alts.iter().find(|a| a.0 != token.text);
                if !right && next.is_some_and(|a| normalize(&a.0) == want) {
                    row.one_tap += 1;
                }
            }
            row
        })
        .collect()
}

fn classic_rows(text: &[Segment], vni: bool, check: bool) -> Vec<Row> {
    let rules = Rules::new();
    let mut seed = 1;
    let style = if vni { Style::Vni } else { Style::Telex };
    text.iter()
        .map(|segment| {
            let mut row = Row::default();
            for word in segment {
                let typed = keys(word, style, &rules, &mut seed);
                let right = normalize(&classic(&typed, vni, check, &rules)) == normalize(word);
                let vietnamese = is_vi(word, &rules).is_some();
                row.add_word(right, vietnamese, typed.chars().count());
            }
            row
        })
        .collect()
}

fn print_rows(name: &str, rows: &[Row]) {
    let total = Row::sum(rows);
    let accuracy = bootstrap(12345, 2000, rows.len(), |draw| {
        let (mut words, mut right) = (0, 0);
        for _ in 0..rows.len() {
            let row = rows[draw()];
            words += row.words;
            right += row.right;
        }
        100.0 * right as f64 / words as f64
    });
    let percent = |part: usize, whole: usize| 100.0 * part as f64 / whole.max(1) as f64;
    let perfect = rows.iter().filter(|r| r.words == r.right).count();
    let columns = [
        name.to_string(),
        format!("n {}", total.words),
        format!(
            "acc {:.2} [{:.2},{:.2}]",
            percent(total.right, total.words),
            accuracy[50],
            accuracy[1949]
        ),
        format!(
            "vi {:.2}",
            percent(total.vietnamese_right, total.vietnamese)
        ),
        format!(
            "nonvi {:.2} (n {})",
            percent(total.others_right, total.others),
            total.others
        ),
        format!("keys {:.3}", total.keys as f64 / total.vietnamese as f64),
        format!("sent {:.1}", percent(perfect, rows.len())),
        format!(
            "tap1 {:.0}",
            percent(total.one_tap, total.words - total.right)
        ),
    ];
    println!("{}", columns.join(" | "));
}

/// Difference in accuracy to the full system on the same segments
fn print_difference(name: &str, rows: &[Row], full: &[Row]) {
    let (total, total_full) = (Row::sum(rows), Row::sum(full));
    let difference = 100.0 * (total.right as f64 - total_full.right as f64) / total.words as f64;
    let interval = bootstrap(99, 4000, rows.len(), |draw| {
        let (mut words, mut gained) = (0, 0);
        for _ in 0..rows.len() {
            let i = draw();
            words += rows[i].words as i64;
            gained += rows[i].right as i64 - full[i].right as i64;
        }
        100.0 * gained as f64 / words as f64
    });
    println!(
        "D {name} {difference:+.2} [{:+.2},{:+.2}]",
        interval[100], interval[3899]
    );
}

/// Every variant with every typing style, in the order of VARIANTS then STYLES_TESTED
fn ablation(model: &[u8], text: &[Segment]) -> Vec<(String, Vec<Row>)> {
    let jobs: Vec<(Variant, &str, Style)> = VARIANTS
        .iter()
        .flat_map(|(variant, name)| STYLES_TESTED.map(|style| (*variant, *name, style)))
        .collect();
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![]);
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| loop {
                let job = next.fetch_add(1, Ordering::SeqCst);
                let Some((variant, name, style)) = jobs.get(job) else {
                    break;
                };
                let rows = vilex_rows(&mut variant.engine(model), text, *style, *variant);
                let name = format!("{name} {style:?}");
                results.lock().unwrap().push((job, (name, rows)));
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(job, _)| *job);
    results.into_iter().map(|(_, result)| result).collect()
}

/// Each keystroke decodes the previous word and the current one
fn print_latency(model: &[u8], text: &[Segment]) {
    let start = Instant::now();
    let mut engine = Engine::new(Model::load(model).unwrap());
    engine.guess = true;
    println!("load ms {:.1}", start.elapsed().as_secs_f64() * 1e3);
    let rules = Rules::new();
    let mut seed = 7;
    let mut times: Vec<f64> = vec![];
    for segment in text.iter().take(300) {
        let mut before: Option<String> = None;
        for word in segment {
            let typed = keys(word, Style::Telex, &rules, &mut seed);
            for (at, c) in typed.char_indices() {
                let current = &typed[..at + c.len_utf8()];
                let words: Vec<&str> = before.as_deref().into_iter().chain([current]).collect();
                let start = Instant::now();
                black_box(engine.decode(&words, &[], Context::default()));
                times.push(start.elapsed().as_secs_f64() * 1e6);
            }
            before = Some(typed);
        }
    }
    times.sort_by(f64::total_cmp);
    let quantile = |p: f64| times[((times.len() - 1) as f64 * p) as usize];
    println!(
        "latency us n {} median {:.0} p95 {:.0} p99 {:.0} max {:.0}",
        times.len(),
        quantile(0.5),
        quantile(0.95),
        quantile(0.99),
        quantile(1.0)
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = std::fs::read(&args[1]).unwrap();
    let text: Vec<Segment> = std::fs::read_to_string(&args[2])
        .unwrap()
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split_whitespace().map(str::to_string).collect())
        .collect();
    println!("{} segments", text.len());
    for (name, vni, check) in [
        ("telex-plain", false, false),
        ("telex-check", false, true),
        ("vni-plain", true, false),
        ("vni-check", true, true),
    ] {
        print_rows(name, &classic_rows(&text, vni, check));
    }

    let results = ablation(&model, &text);
    for (name, rows) in &results {
        print_rows(name, rows);
    }
    println!("paired diff vs full");
    let (full, others) = results.split_at(STYLES_TESTED.len());
    for (i, (name, rows)) in others.iter().enumerate() {
        print_difference(name, rows, &full[i % full.len()].1);
    }
    print_latency(&model, &text);
}
