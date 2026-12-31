//! The files of the desktop app, see config.rs there: how the user types, their own words and their shorthand.
//! Whether Vilex is on is not read here, the desktop app tells that.

use std::{fs, path::PathBuf, sync::OnceLock, time::SystemTime};
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::Typer,
};

const SETTINGS: &str = "cai-dat.txt";
const WORDS: &str = "tu-da-doi.txt";
const SHORTHAND: &str = "go-tat.txt";
const HABIT: &str = "thoi-quen.txt";

type Stamp = [Option<(SystemTime, u64)>; 3];

pub struct Settings {
    pub engine: Engine,
    pub typer: Typer,
    dir: Option<PathBuf>,
    /// the files when last read or written
    seen: Stamp,
}

impl Settings {
    pub fn load() -> Settings {
        let mut settings = Settings {
            engine: Engine::new(model()),
            typer: Typer::tail(),
            dir: std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("vilex")),
            seen: [None; 3],
        };
        match settings.read(HABIT).trim() {
            "telex" => settings.engine.expect_digits(false),
            "vni" => settings.engine.expect_digits(true),
            _ => {}
        }
        settings.apply();
        settings
    }

    /// Reads the files again if one of them changed
    pub fn sync(&mut self) {
        if self.stamp() != self.seen {
            self.apply();
        }
    }

    /// Shows the next reading of the last word and remembers it. false: there is no other one
    pub fn switch(&mut self) -> bool {
        if !self.typer.is_at_end() || self.typer.edit_switch(&mut self.engine).is_none() {
            return false;
        }
        // the desktop app may have changed the list: take the new one, then add exactly this word
        let last = self.engine.fixed.last().cloned();
        self.sync();
        if let Some((raw, text, _)) = last {
            self.engine.fix(&raw, &text);
        }
        self.save_words();
        true
    }

    fn apply(&mut self) {
        let engine = &mut self.engine;
        (engine.guess, engine.new_style, engine.method) = (false, false, Method::Mix);
        for (key, value) in self
            .read(SETTINGS)
            .lines()
            .filter_map(|l| l.split_once('='))
        {
            let (engine, value) = (&mut self.engine, value.trim());
            match key.trim() {
                "doan-dau" => engine.guess = value == "1",
                "kieu-moi" => engine.new_style = value == "1",
                "kieu-go" if value == "telex" => engine.method = Method::Telex,
                "kieu-go" if value == "vni" => engine.method = Method::Vni,
                _ => {}
            }
        }
        self.engine.fixed.clear();
        for (raw, text) in self.read_pairs(WORDS) {
            self.engine.fix(&raw, &text);
        }
        self.typer.shorthand = self.read_pairs(SHORTHAND);
        self.seen = self.stamp();
    }

    fn stamp(&self) -> Stamp {
        [SETTINGS, WORDS, SHORTHAND].map(|file| {
            let meta = fs::metadata(self.dir.as_ref()?.join(file)).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        })
    }

    fn read(&self, file: &str) -> String {
        let path = self.dir.as_ref().map(|dir| dir.join(file));
        path.and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_default()
    }

    fn read_pairs(&self, file: &str) -> Vec<(String, String)> {
        let text = self.read(file);
        let pairs = text.lines().filter_map(|line| line.split_once('\t'));
        pairs.map(|(a, b)| (a.into(), b.into())).collect()
    }

    /// Writes another file first, so that the desktop app never reads half a list
    fn save_words(&mut self) {
        let Some(dir) = &self.dir else { return };
        let line = |(raw, text, _): &(String, String, _)| format!("{raw}\t{text}\n");
        let body: String = self.engine.fixed.iter().map(line).collect();
        let temporary = dir.join(format!("{WORDS}.{}", std::process::id()));
        let done =
            fs::write(&temporary, body).and_then(|_| fs::rename(&temporary, dir.join(WORDS)));
        if done.is_err() {
            let _ = fs::remove_file(temporary);
        }
        self.seen = self.stamp();
    }
}

/// The desktop app puts its model next to this DLL, so that neither file carries it twice
fn model() -> Model {
    static BYTES: OnceLock<&[u8]> = OnceLock::new();
    let bytes = BYTES.get_or_init(|| {
        let path = crate::register::own_path().unwrap_or_default();
        let path = PathBuf::from(String::from_utf16_lossy(&path)).with_file_name("model.bin");
        fs::read(path).unwrap_or_default().leak()
    });
    Model::load_static(bytes).expect("model.bin is missing")
}
