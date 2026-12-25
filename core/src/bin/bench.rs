//! Measures on held-out text. The results are simulated, not from real people.
//! Run: bench <model> <mode> <files...>
//! Mode: all, classic, or Style names separated by commas.
//! Environment: WIN words that may be revised, SHOW wrong sentences to print, MAX sentences per file
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use vilex_core::{engine::*, model::Model, sim::*, syl::*};

const THREADS: usize = 4;

type Text = Vec<Vec<String>>;

/// Puts the tone mark back in the old position, keeping a leading capital
fn normalize_keep_case(word: &str) -> String {
    let Some((base, tone)) = parse(&word.to_lowercase()).filter(|(_, tone)| *tone > 0) else {
        return word.to_string();
    };
    let text = compose(&base, tone, false);
    if word.starts_with(char::is_uppercase) {
        let mut rest = text.chars();
        let first = rest.next().unwrap().to_uppercase();
        first.collect::<String>() + rest.as_str()
    } else {
        text
    }
}

fn same(a: &str, b: &str) -> bool {
    normalize_keep_case(a) == normalize_keep_case(b)
}

fn percent(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        f64::NAN
    } else {
        100.0 * part as f64 / whole as f64
    }
}

/// Counts correct ones out of a total
#[derive(Default, Clone, Copy)]
struct Tally {
    total: usize,
    right: usize,
}

impl Tally {
    fn add(&mut self, right: bool) {
        self.total += 1;
        self.right += right as usize;
    }

    fn percent(&self) -> f64 {
        percent(self.right, self.total)
    }
}

#[derive(Default)]
struct Report {
    words: Tally,
    vietnamese: Tally,
    others: Tally,
    sentences: Tally,
    /// words that were revised, and whether the revision was right
    revised: Tally,
    /// number of keys of the Vietnamese words
    keys: usize,
    /// wrong words saved by one tap, two taps, more taps, or not at all
    one_tap: usize,
    two_taps: usize,
    more_taps: usize,
    lost: usize,
}

impl Report {
    fn add_word(&mut self, word: &str, token: &Token, first_guess: &str, rules: &Rules) -> bool {
        let right = same(&token.text, word);
        self.words.add(right);
        if is_vi(word, rules).is_some() {
            self.vietnamese.add(right);
            self.keys += token.raw.chars().count();
        } else {
            self.others.add(right);
        }
        if first_guess != token.text {
            self.revised.add(right);
        }
        if !right {
            let mut others = token.alts.iter().filter(|a| a.0 != token.text);
            match others.position(|a| same(&a.0, word)) {
                Some(0) => self.one_tap += 1,
                Some(1) => self.two_taps += 1,
                Some(_) => self.more_taps += 1,
                None => self.lost += 1,
            }
        }
        right
    }
}

fn print_mistakes(line: &[String], typed: &[String], done: &[(Token, String)]) {
    let shown: Vec<String> = done
        .iter()
        .zip(line)
        .map(|((token, _), word)| {
            if same(&token.text, word) {
                token.text.clone()
            } else {
                format!("[{}|{:.1}]", token.text, token.margin)
            }
        })
        .collect();
    println!("  keys : {}", typed.join(" "));
    println!("  right: {}", line.join(" "));
    println!("  got  : {}", shown.join(" "));
}

fn measure(engine: &mut Engine, text: &Text, style: Style, window: usize, show: usize) -> Report {
    let rules = Rules::new();
    let mut seed = 7;
    let mut shown = 0;
    let mut report = Report::default();
    engine.habits = [0.0; STYLES];
    for line in text {
        let typed: Vec<String> = line
            .iter()
            .map(|word| keys(word, style, &rules, &mut seed))
            .collect();
        let done = type_sentence(engine, &typed, window, true);
        let mut all_right = true;
        for (word, (token, first_guess)) in line.iter().zip(&done) {
            all_right &= report.add_word(word, token, first_guess, &rules);
        }
        report.sentences.add(all_right);
        if !all_right && shown < show {
            shown += 1;
            print_mistakes(line, &typed, &done);
        }
    }
    report
}

fn print_classic(files: &[(String, Text)]) {
    let rules = Rules::new();
    println!("file | method | right % | English changed % | keys/syllable");
    for (file, text) in files {
        for (name, vni, check) in [
            ("telex", false, false),
            ("telex+check", false, true),
            ("vni", true, false),
            ("vni+check", true, true),
        ] {
            let style = if vni { Style::Vni } else { Style::Telex };
            let (mut words, mut others) = (Tally::default(), Tally::default());
            let (mut syllables, mut key_count, mut seed) = (0, 0, 1);
            for word in text.iter().flatten() {
                let typed = keys(word, style, &rules, &mut seed);
                let right = same(&classic(&typed, vni, check, &rules), word);
                words.add(right);
                if is_vi(word, &rules).is_some() {
                    syllables += 1;
                    key_count += typed.chars().count();
                } else {
                    others.add(right);
                }
            }
            println!(
                "{file} | {name} | {:.2} | {:.2} | {:.3}",
                words.percent(),
                percent(others.total - others.right, others.total),
                key_count as f64 / syllables as f64
            );
        }
    }
}

fn print_report(file: &str, style: Style, r: &Report) {
    let wrong = r.words.total - r.words.right;
    let columns = [
        file.to_string(),
        format!("{style:?}"),
        format!("{:.2}", r.words.percent()),
        format!("{:.2}", r.vietnamese.percent()),
        format!("{:.2}", r.others.percent()),
        format!("{:.1}", r.sentences.percent()),
        format!("{:.3}", r.keys as f64 / r.vietnamese.total.max(1) as f64),
        format!("{:.0}", percent(r.one_tap, wrong)),
        format!("{:.0}", percent(r.two_taps, wrong)),
        format!("{:.0}", percent(r.more_taps, wrong)),
        format!("{:.0}", percent(r.lost, wrong)),
        format!(
            "{:.2} ({:.0})",
            percent(r.revised.total, r.words.total),
            r.revised.percent()
        ),
    ];
    println!("{}", columns.join(" | "));
}

fn number_from_env(name: &str, default: usize) -> usize {
    let value = std::env::var(name).ok();
    value.and_then(|x| x.parse().ok()).unwrap_or(default)
}

fn read_text(path: &str, max_lines: usize) -> (String, Text) {
    let name = path.rsplit('/').next().unwrap().to_string();
    let text = std::fs::read_to_string(path).unwrap();
    let lines = text
        .lines()
        .take(max_lines)
        .map(|line| line.split(' ').map(str::to_string).collect())
        .collect();
    (name, lines)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = std::fs::read(&args[1]).unwrap();
    let mode = args[2].as_str();
    let window = number_from_env("WIN", 1);
    let show = number_from_env("SHOW", 0);
    let max_lines = number_from_env("MAX", 600);
    let files: Vec<(String, Text)> = args[3..].iter().map(|p| read_text(p, max_lines)).collect();
    if mode == "classic" {
        return print_classic(&files);
    }

    let chosen = |style: &Style| {
        let name = format!("{style:?}");
        mode == "all" || mode.split(',').any(|m| m.eq_ignore_ascii_case(&name))
    };
    let styles: Vec<Style> = ALL.into_iter().filter(chosen).collect();
    let jobs: Vec<(&(String, Text), Style)> = files
        .iter()
        .flat_map(|file| styles.iter().map(move |s| (file, *s)))
        .collect();
    let header = [
        "file",
        "method",
        "words right %",
        "Vietnamese %",
        "other %",
        "sentences right %",
        "keys/syllable",
        "1 tap %",
        "2 taps %",
        "more taps %",
        "not saved %",
        "revised % (right)",
    ];
    println!("{}", header.join(" | "));
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![]);
    // when printing wrong sentences use one thread, so they do not get mixed up
    let threads = if show > 0 { 1 } else { THREADS };
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut engine = Engine::new(Model::load(&model).unwrap());
                loop {
                    let job = next.fetch_add(1, Ordering::SeqCst);
                    let Some(((_, text), style)) = jobs.get(job) else {
                        break;
                    };
                    let report = measure(&mut engine, text, *style, window, show);
                    results.lock().unwrap().push((job, report));
                }
            });
        }
    });
    let mut results = results.into_inner().unwrap();
    results.sort_by_key(|(job, _)| *job);
    for (job, report) in results {
        let ((file, _), style) = jobs[job];
        print_report(file, style, &report);
    }
}
