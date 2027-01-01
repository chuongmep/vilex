//! Code around a word: a line such as char *buf = foo(res); keeps the names of programmers as typed.
use super::{string, Typer, Word};
use crate::engine::{is_code_name, Engine};

/// Right before a name, with no space: *buf, &buf, $dir, <sys
const OPENS_NAME: &str = "*&$<[{!=`%|~";
/// Right after a name, with no space: buf[, char*, conf=
const CLOSES_NAME: &str = "([]{}<>*&=`|";
/// After a name and a space: buf = 1, char *p
const FOLLOWS_NAME: &str = "=*&{|";

/// The text of this line before the cursor is code, and the cursor is in no comment or string
fn is_code_line(line: &[char]) -> bool {
    let mut quote = None;
    let mut code = false;
    let first = line.iter().position(|c| *c != ' ').unwrap_or(0);
    for (i, &c) in line.iter().enumerate() {
        let before = i.checked_sub(1).map(|k| line[k]);
        let after = line.get(i + 1).copied();
        if let Some(open) = quote {
            if c == open && before != Some('\\') {
                quote = None;
            }
            continue;
        }
        let attached = before.is_some_and(|b| b.is_ascii_alphanumeric() || b == '_');
        match (c, after) {
            // not the apostrophe of don't
            ('"', _) => quote = Some(c),
            ('\'', _) if !attached => quote = Some(c),
            // comments: // but not https://, /*, #, and * at the start of a line
            ('/', Some('/')) if before != Some(':') => return false,
            ('/', Some('*')) | ('#', Some(' ')) => return false,
            ('*', Some(' ')) if i == first => return false,
            ('=' | '{' | '}' | '$' | '_', _) => code = true,
            ('-', Some('>')) | (':', Some(':')) | ('&', Some('&')) => code = true,
            ('(' | '[', _) if attached => code = true,
            _ => {}
        }
    }
    code && quote.is_none()
}

/// The run of characters right before a name shows code: --out-dir, the first / of /var
fn opens_name(run: &[char]) -> bool {
    match run {
        [.., before, '/'] => !before.is_alphanumeric() && *before != ')',
        ['/'] => true,
        ['-', '-', ..] => run.ends_with(&['-']) && run.iter().all(char::is_ascii),
        [.., last] => OPENS_NAME.contains(*last),
        [] => false,
    }
}

/// Inside *bold* or **bold** text in Markdown or a chat. A pointer such as char **var has no capital and no Vietnamese in
/// its line
fn is_bold(line: &[char], keys: &str) -> bool {
    let runs = line.split(|c| *c != '*').filter(|run| !run.is_empty());
    let has_marks = !line.iter().all(char::is_ascii);
    let (mut open, mut double) = (false, false);
    for run in runs {
        (open, double) = (!open, run.len() > 1);
    }
    open && (keys.starts_with(char::is_uppercase) || double && has_marks)
}

impl Typer {
    /// char, buf and other names in code are also the keys of chả, bù. The characters around this word decide.
    /// sep: what was just typed after it
    pub(super) fn is_name_in_code(&self, engine: &Engine, word: &Word, sep: char) -> bool {
        let keys = word.keys();
        let keys = keys.trim_matches('\'');
        let listed = is_code_name(keys);
        if word.locked || engine.is_changed(keys) || !(listed || engine.is_plain_english(keys)) {
            return false;
        }
        let before = &self.text[..word.start];
        let line = before.rsplit(|c| *c == '\n').next().unwrap_or(before);
        let run = line.rsplit(|c| *c == ' ').next().unwrap_or(line);
        // học(khoá: a Vietnamese word attached in front, so not code
        if !run.iter().all(char::is_ascii) {
            return false;
        }
        let by_star = sep == '*' || !run.is_empty() && run.iter().all(|c| *c == '*');
        let attached = CLOSES_NAME.contains(sep) || opens_name(run);
        if listed && attached && !(by_star && is_bold(line, keys)) {
            return true;
        }
        // a line with Vietnamese in it is a sentence, even with a semicolon or a formula
        let ascii = line.iter().all(char::is_ascii);
        let statement = listed && sep == ';' && line.iter().any(|c| c.is_ascii_alphabetic());
        ascii && (statement || is_code_line(line))
    }

    /// buf = and char *: the word before the space turns out to be a name
    pub(super) fn revise_name(&mut self, engine: &Engine, sep: char) {
        if !FOLLOWS_NAME.contains(sep) {
            return;
        }
        let pos = self.pos;
        let fits = |w: &mut Word| w.joined && !w.locked && !w.code && w.end() + 1 == pos;
        let Some(mut last) = self.last.take_if(fits) else {
            return;
        };
        let name = last.raw.clone();
        // **bold** in a sentence starts with a star too
        let before = &self.text[..last.start];
        let line = before.rsplit(|c| *c == '\n').next().unwrap_or(before);
        let in_sentence = sep == '*' && !line.iter().all(char::is_ascii);
        if !in_sentence
            && is_code_name(&name)
            && !engine.is_changed(&name)
            && string(&last.out) != name
        {
            let old = last.out.len();
            self.put(&mut last, &name);
            self.pos = pos - old + last.out.len();
        }
        self.last = Some(last);
    }
}
