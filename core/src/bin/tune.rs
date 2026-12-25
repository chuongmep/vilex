//! Tunes the parameters on the dev set. Never touches the test set.
//! Run: tune <model> <sentences per file> <seconds> <dev files...>
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use vilex_core::{engine::*, model::Model, sim::*, syl::*};

const THREADS: usize = 4;
/// The score must drop by at least this much for new parameters to be accepted
const MIN_GAIN: f64 = 0.005;
/// A typing style and its weight in the overall score
const STYLE_WEIGHTS: [(Style, f64); 6] = [
    (Style::Telex, 4.0),
    (Style::Vni, 2.0),
    (Style::Tone, 3.0),
    (Style::Bare, 0.5),
    (Style::Mixed, 0.5),
    (Style::ToneVni, 0.7),
];

/// Each sentence is a list of words
type Text = Vec<Vec<String>>;
type Field = fn(&mut Params) -> &mut f32;

const FIELDS: [(&str, Field); 23] = [
    ("lm_weight", |p| &mut p.lm_weight),
    ("backoff_bigram", |p| &mut p.backoff_bigram),
    ("backoff_trigram", |p| &mut p.backoff_trigram),
    ("stay_language", |p| &mut p.stay_language),
    ("switch_to_english", |p| &mut p.switch_to_english),
    ("switch_to_vietnamese", |p| &mut p.switch_to_vietnamese),
    ("start_english", |p| &mut p.start_english),
    ("unknown_english", |p| &mut p.unknown_english),
    ("skip_tone", |p| &mut p.skip_tone),
    ("tone_mid_word", |p| &mut p.tone_mid_word),
    ("hat_without_tone", |p| &mut p.hat_without_tone),
    ("loan_word", |p| &mut p.loan_word),
    ("cancelled_mark", |p| &mut p.cancelled_mark),
    ("tone_before_vowel", |p| &mut p.tone_before_vowel),
    ("rare_syllable", |p| &mut p.rare_syllable),
    ("skip_hat", |p| &mut p.skip_hat),
    ("bare_with_mark", |p| &mut p.bare_with_mark),
    ("other_channel", |p| &mut p.other_channel),
    ("distant_mark", |p| &mut p.distant_mark),
    ("habit_decay", |p| &mut p.habit_decay),
    ("style_prior[1]", |p| &mut p.style_prior[1]),
    ("style_prior[2]", |p| &mut p.style_prior[2]),
    ("style_prior[4]", |p| &mut p.style_prior[4]),
];

/// These parameters are probabilities or decay factors and must be below 1
fn out_of_range(name: &str, value: f32) -> bool {
    matches!(name, "habit_decay" | "skip_hat") && value >= 0.99
}

fn read_text(path: &str, max_lines: usize) -> Text {
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .take(max_lines)
        .map(|line| line.split(' ').map(str::to_string).collect())
        .collect()
}

/// Percentage of wrong words when text is typed in one style
fn error_rate(engine: &mut Engine, text: &Text, style: Style) -> f64 {
    let rules = Rules::new();
    let mut seed = 7;
    let (mut total, mut wrong) = (0, 0);
    engine.habits = [0.0; STYLES];
    for line in text {
        let typed: Vec<String> = line
            .iter()
            .map(|word| keys(word, style, &rules, &mut seed))
            .collect();
        for (word, (token, _)) in line.iter().zip(type_sentence(engine, &typed, 1, true)) {
            total += 1;
            wrong += (normalize(&token.text) != normalize(word)) as usize;
        }
    }
    100.0 * wrong as f64 / total as f64
}

/// Weighted total of the error rates over all files and styles. Lower is better
fn score(engines: &mut [Engine], texts: &[Text], params: &Params) -> f64 {
    let jobs: Vec<(&Text, (Style, f64))> = texts
        .iter()
        .flat_map(|text| STYLE_WEIGHTS.iter().map(move |s| (text, *s)))
        .collect();
    let next = AtomicUsize::new(0);
    let total = Mutex::new(0.0);
    std::thread::scope(|scope| {
        for engine in engines {
            engine.params = params.clone();
            scope.spawn(|| {
                while let Some((text, (style, weight))) =
                    jobs.get(next.fetch_add(1, Ordering::SeqCst))
                {
                    let rate = error_rate(engine, text, *style);
                    *total.lock().unwrap() += weight * rate;
                }
            });
        }
    });
    total.into_inner().unwrap()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = std::fs::read(&args[1]).unwrap();
    let max_lines: usize = args[2].parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(args[3].parse().unwrap());
    let texts: Vec<Text> = args[4..].iter().map(|p| read_text(p, max_lines)).collect();
    let mut engines: Vec<Engine> = (0..THREADS)
        .map(|_| Engine::new(Model::load(&model).unwrap()))
        .collect();

    let mut params = Params::default();
    let mut best = score(&mut engines, &texts, &params);
    println!("start {best:.3}");
    // multiply or divide each parameter by step and keep improvements. When stuck, shrink step
    let mut step = 1.25f32;
    'search: while step >= 1.05 {
        let mut improved = false;
        for (name, field) in FIELDS {
            for factor in [step, 1.0 / step] {
                if Instant::now() > deadline {
                    break 'search;
                }
                let mut tried = params.clone();
                *field(&mut tried) *= factor;
                if out_of_range(name, *field(&mut tried)) {
                    continue;
                }
                let now = score(&mut engines, &texts, &tried);
                if now < best - MIN_GAIN {
                    best = now;
                    params = tried;
                    improved = true;
                    println!("{name} x{factor:.2} -> {best:.3}");
                    break;
                }
            }
        }
        if !improved {
            step = 1.0 + (step - 1.0) / 2.0;
        }
    }
    println!("{best:.3} {params:?}");
}
