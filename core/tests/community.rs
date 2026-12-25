//! Bugs reported against other Vietnamese input methods, replayed on Vilex. The cases are in community.txt.
//! Every case runs twice: in an input box, and through the system layer, where text only changes by deletes and
//! inserts.
//! Cases that Vilex gets wrong today are marked fails in community.txt. The test breaks when another case goes wrong,
//! and also when a marked case starts working, so the marks stay true.
//! To see the whole table: cargo test --test community -- --nocapture
use std::collections::BTreeMap;
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::*,
};

struct Case<'a> {
    group: &'a str,
    methods: Vec<Method>,
    keys: &'a str,
    want: &'a str,
    report: &'a str,
    /// The report was still open in its own project when the cases were collected
    open: bool,
    fails: bool,
}

/// Group with two sensible answers: printed, never counted
const TWO_READINGS: &str = "two readings";

fn cases() -> Vec<Case<'static>> {
    let lines = include_str!("community.txt").lines();
    lines
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|line| {
            let c: Vec<&str> = line.split('|').map(str::trim).collect();
            assert!(
                c.len() == 6 || c.len() == 7,
                "wrong number of columns: {line}"
            );
            Case {
                group: c[0],
                methods: match c[1] {
                    "T" => vec![Method::Mix, Method::Telex],
                    "V" => vec![Method::Mix, Method::Vni],
                    other => panic!("unknown method {other}: {line}"),
                },
                keys: c[2],
                want: c[3],
                report: c[4],
                open: c[5] == "open",
                fails: c.get(6) == Some(&"fails"),
            }
        })
        .collect()
}

/// Types through the system layer. The app only sees deletes and inserts
fn through_edits(e: &mut Engine, keys: &str) -> String {
    e.reset();
    let (mut t, mut app) = (Typer::tail(), Vec::<char>::new());
    for c in keys.chars() {
        let edit = match c {
            '<' => t.edit_backspace(),
            c => Some(t.edit_key(e, c)),
        };
        match edit {
            Some(edit) => {
                app.truncate(app.len().saturating_sub(edit.delete));
                app.extend(edit.insert.chars());
            }
            // the typing layer has nothing to change, so the app deletes one letter itself
            None => {
                app.pop();
            }
        }
    }
    app.iter().collect()
}

#[test]
fn reports_from_other_input_methods() {
    let model = include_bytes!("../../model/ship.bin");
    let mut e = Engine::new(Model::load_static(model).unwrap());
    // group: (right, all, still open elsewhere and right, still open elsewhere)
    let mut groups = BTreeMap::<&str, [usize; 4]>::new();
    let (mut broken, mut fixed) = (Vec::new(), Vec::new());
    for c in cases() {
        // a space at the end finishes the last word
        let (keys, want) = (format!("{} ", c.keys), format!("{} ", c.want));
        let mut wrong = Vec::new();
        for &m in &c.methods {
            e.method = m;
            for (layer, got) in [
                ("input box", simulate(&mut e, Kind::Vilex, &keys)),
                ("system", through_edits(&mut e, &keys)),
            ] {
                if got != want {
                    wrong.push(format!("{m:?}, {layer}: {:?}", got.trim_end()));
                }
            }
        }
        let right = wrong.is_empty();
        let line = format!(
            "{} | {} | want {:?} | {}",
            c.report,
            c.keys,
            c.want,
            wrong.join("; ")
        );
        if c.group == TWO_READINGS {
            println!("two readings: {line}");
            continue;
        }
        let g = groups.entry(c.group).or_default();
        g[0] += right as usize;
        g[1] += 1;
        g[2] += (right && c.open) as usize;
        g[3] += c.open as usize;
        if !right {
            println!("wrong: {line}");
        }
        match (right, c.fails) {
            (false, false) => broken.push(line),
            (true, true) => fixed.push(line),
            _ => {}
        }
    }
    println!(
        "{:<24}{:>12}{:>28}",
        "group", "right", "still open elsewhere"
    );
    let mut total = [0; 4];
    for (name, g) in &groups {
        println!("{name:<24}{:>6} / {:<4}{:>21} / {}", g[0], g[1], g[2], g[3]);
        total.iter_mut().zip(g).for_each(|(t, n)| *t += n);
    }
    let [right, all, open_right, open] = total;
    println!(
        "{:<24}{right:>6} / {all:<4}{open_right:>21} / {open}",
        "total"
    );
    assert!(broken.is_empty(), "newly wrong:\n{}", broken.join("\n"));
    assert!(
        fixed.is_empty(),
        "these work now, remove the fails mark in community.txt:\n{}",
        fixed.join("\n")
    );
}
