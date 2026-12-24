//! Phần chung của ba hệ máy: trạng thái, cài đặt, trình đơn, và cách hiểu một phím.
use go_thuan_core::{engine::Engine, model::Model, typer::{is_word, Edit, Typer}};
use std::{cell::RefCell, fs, path::PathBuf, time::Instant};

static MODEL: &[u8] = include_bytes!("../../model/ship.bin");

pub enum Key { Char(char), Backspace, /** Enter, Tab */ Close, /** phím hoặc chuột làm con trỏ đi chỗ khác */ Other }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mod { Shift, Ctrl }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tap { Switch, Toggle }

/// Nhận ra chạm Shift (đổi từ) và Ctrl+Shift (bật tắt), không lẫn với lúc giữ phím để gõ hoa hay bấm phím tắt
#[derive(Default)]
pub struct Taps { shift: bool, ctrl: bool, both: bool, clean: bool, since: u128 }
impl Taps {
    fn down(&mut self, m: Mod, ms: u128) {
        let held = match m { Mod::Shift => &mut self.shift, Mod::Ctrl => &mut self.ctrl };
        if std::mem::replace(held, true) { return; }
        if self.shift && self.ctrl { self.both = true; } else { (self.both, self.clean, self.since) = (false, true, ms); }
    }
    fn up(&mut self, m: Mod, ms: u128, switch: Mod) -> Option<Tap> {
        match m { Mod::Shift => self.shift = false, Mod::Ctrl => self.ctrl = false }
        if !std::mem::take(&mut self.clean) { return None; }
        if self.both { return Some(Tap::Toggle); }
        (m == switch && ms - self.since < 400).then_some(Tap::Switch)
    }
}

/// Các mục trong trình đơn. Số hiệu bắt đầu từ 1
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
#[allow(dead_code)] // mỗi hệ máy dùng một phần
pub enum Item { On = 1, Guess, NewStyle, CtrlSwitch, Login, Quit }
impl Item {
    #[allow(dead_code)]
    pub const ALL: [Item; 6] = [Item::On, Item::Guess, Item::NewStyle, Item::CtrlSwitch, Item::Login, Item::Quit];
    pub fn from_id(id: usize) -> Option<Item> { Self::ALL.into_iter().find(|i| *i as usize == id) }
    pub fn label(self) -> &'static str {
        match self {
            Item::On => "Bật gõ tiếng Việt (Ctrl+Shift)",
            Item::Guess => "Tự thêm dấu còn thiếu",
            Item::NewStyle => "Viết hoà, thuý thay cho hòa, thúy",
            Item::CtrlSwitch => "Đổi từ bằng Ctrl thay cho Shift",
            Item::Login => "Mở cùng máy",
            Item::Quit => "Thoát",
        }
    }
}

pub struct App {
    engine: Engine,
    pub typer: Typer,
    taps: Taps,
    clock: Instant,
    on: bool,
    ctrl_switch: bool,
    /// có lần đổi từ mới, chưa ghi ra đĩa
    dirty: bool,
    dir: Option<PathBuf>,
}

fn config_dir() -> Option<PathBuf> {
    let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) { var("APPDATA") }
        else if cfg!(target_os = "macos") { var("HOME").map(|h| h.join("Library/Application Support")) }
        else { var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config"))) };
    base.map(|b| b.join("go-thuan"))
}

impl App {
    pub fn load() -> App { App::at(config_dir()) }
    fn at(dir: Option<PathBuf>) -> App {
        let engine = Engine::new(Model::load_static(MODEL).expect("mô hình đi kèm bị hỏng"));
        let mut a = App { engine, typer: Typer::tail(), taps: Taps::default(), clock: Instant::now(), on: true, ctrl_switch: false, dirty: false, dir };
        let read = |f: &str| a.dir.as_ref().and_then(|d| fs::read_to_string(d.join(f)).ok()).unwrap_or_default();
        let (settings, words) = (read("cai-dat.txt"), read("tu-da-doi.txt"));
        for (k, v) in settings.lines().filter_map(|l| l.split_once('=')) {
            let v = v.trim() == "1";
            match k.trim() { "bat" => a.on = v, "tu-them-dau" => a.engine.guess = v, "kieu-moi" => a.engine.new_style = v, "doi-bang-ctrl" => a.ctrl_switch = v, _ => {} }
        }
        for (r, t) in words.lines().filter_map(|l| l.split_once('\t')) { a.engine.fix(r, t); }
        a
    }
    /// Ghi vào thư mục cài đặt. Hỏng đĩa thì vẫn gõ được, chỉ không nhớ
    fn write(&self, file: &str, body: String) {
        let Some(d) = &self.dir else { return };
        #[cfg(unix)] {
            use std::{io::Write, os::unix::fs::{DirBuilderExt, OpenOptionsExt}};
            let _ = fs::DirBuilder::new().recursive(true).mode(0o700).create(d);
            if let Ok(mut f) = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(d.join(file)) { let _ = f.write_all(body.as_bytes()); }
        }
        #[cfg(not(unix))] { let _ = fs::create_dir_all(d); let _ = fs::write(d.join(file), body); }
    }
    pub fn save_words(&mut self) {
        if !std::mem::take(&mut self.dirty) { return; }
        self.write("tu-da-doi.txt", self.engine.fixed.iter().map(|f| format!("{}\t{}\n", f.0, f.1)).collect());
    }

    pub fn is_on(&self) -> bool { self.on }
    pub fn checked(&self, i: Item) -> bool {
        match i { Item::On => self.on, Item::Guess => self.engine.guess, Item::NewStyle => self.engine.new_style, Item::CtrlSwitch => self.ctrl_switch, _ => false }
    }
    /// Đổi một cài đặt bật tắt và ghi lại
    pub fn toggle(&mut self, i: Item) {
        match i {
            Item::On => self.on ^= true, Item::Guess => self.engine.guess ^= true, Item::NewStyle => self.engine.new_style ^= true,
            Item::CtrlSwitch => self.ctrl_switch ^= true, Item::Login | Item::Quit => return,
        }
        self.typer.forget();
        let n = |b| b as u8;
        self.write("cai-dat.txt", format!("bat={}\ntu-them-dau={}\nkieu-moi={}\ndoi-bang-ctrl={}\n", n(self.on), n(self.engine.guess), n(self.engine.new_style), n(self.ctrl_switch)));
    }

    pub fn mod_key(&mut self, m: Mod, down: bool) -> Option<Tap> {
        let ms = self.clock.elapsed().as_millis();
        if down { self.taps.down(m, ms); return None; }
        self.taps.up(m, ms, if self.ctrl_switch { Mod::Ctrl } else { Mod::Shift })
    }
    /// Có phím khác hoặc chuột chen vào giữa lúc giữ Shift, Ctrl
    pub fn not_a_tap(&mut self) { self.taps.clean = false; }

    /// Một phím vừa bấm. None: để ứng dụng tự nhận phím đó. Some: chặn phím và sửa chữ như chỉ dẫn (Enter, Tab thì gửi lại sau khi sửa)
    pub fn press(&mut self, k: Key) -> Option<Edit> {
        self.not_a_tap();
        if !self.on { return None; }
        match k {
            Key::Char(c) => {
                if !is_word(c) { self.save_words(); }
                let e = self.typer.edit_key(&mut self.engine, c);
                (e.delete > 0 || !e.insert.chars().eq([c])).then_some(e)
            }
            Key::Backspace => self.typer.edit_backspace().filter(|e| e.delete != 1 || !e.insert.is_empty()),
            Key::Close => { self.save_words(); Some(self.typer.edit_close(&mut self.engine)).filter(|e| e.delete > 0 || !e.insert.is_empty()) }
            Key::Other => { self.typer.forget(); None }
        }
    }
    /// Đổi từ vừa gõ sang cách hiểu kế tiếp
    pub fn switch(&mut self) -> Option<Edit> {
        if !self.on { return None; }
        let e = self.typer.edit_switch(&mut self.engine); self.dirty |= e.is_some(); e
    }
}

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
/// Mọi hàm gọi lại của hệ điều hành đều chạy trên luồng chính. Đừng gọi hệ điều hành bên trong f, vì nó có thể gọi ngược vào đây
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R { APP.with_borrow_mut(|a| f(a.get_or_insert_with(App::load))) }

/// Gõ thử với mô hình đi kèm: < là xoá lùi, ^ là chạm Shift
pub fn try_keys(keys: &str) -> String { with(|a| go_thuan_core::typer::simulate(&mut a.engine, Default::default(), keys)) }

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(a: &mut App, keys: &str) -> String {
        let mut out: Vec<char> = vec![];
        for c in keys.chars() {
            match a.press(Key::Char(c)) { None => out.push(c), Some(e) => { out.truncate(out.len() - e.delete); out.extend(e.insert.chars()); } }
        }
        out.iter().collect()
    }
    #[test]
    fn types_only_when_on() {
        let mut a = App::at(None);
        assert_eq!(feed(&mut a, "vieetj nam "), "việt nam ");
        a.toggle(Item::On);
        assert_eq!(feed(&mut a, "vieetj nam "), "vieetj nam ");
    }
    #[test]
    fn close_corrects_the_last_word() {
        let mut a = App::at(None);
        assert_eq!(feed(&mut a, "tooi ddi hoc"), "tôi đi hoc");
        assert_eq!(a.press(Key::Close), Some(Edit { delete: 2, insert: "ọc".into() }));
        assert_eq!(a.press(Key::Close), None);
        assert_eq!(a.press(Key::Backspace), None);
    }
    #[test]
    fn remembers_settings_and_words() {
        let d = std::env::temp_dir().join(format!("go-thuan-{}", std::process::id()));
        let mut a = App::at(Some(d.clone()));
        a.toggle(Item::CtrlSwitch);
        assert_eq!(feed(&mut a, "mix "), "mix "); assert!(a.switch().is_some()); a.press(Key::Close);
        let b = App::at(Some(d.clone())); let _ = fs::remove_dir_all(d);
        assert!(b.ctrl_switch && b.on);
        assert_eq!(b.engine.fixed[0].1, "mĩ");
    }
    #[test]
    fn taps() {
        let mut t = Taps::default();
        t.down(Mod::Shift, 0); assert_eq!(t.up(Mod::Shift, 100, Mod::Shift), Some(Tap::Switch));
        t.down(Mod::Shift, 0); t.clean = false; assert_eq!(t.up(Mod::Shift, 100, Mod::Shift), None);
        t.down(Mod::Shift, 0); assert_eq!(t.up(Mod::Shift, 900, Mod::Shift), None);
        t.down(Mod::Ctrl, 0); t.down(Mod::Shift, 50); assert_eq!(t.up(Mod::Ctrl, 900, Mod::Shift), Some(Tap::Toggle));
        assert_eq!(t.up(Mod::Shift, 950, Mod::Shift), None);
        t.down(Mod::Ctrl, 0); assert_eq!(t.up(Mod::Ctrl, 90, Mod::Shift), None);
    }
}
