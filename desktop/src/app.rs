//! Phần chung của ba hệ máy: trạng thái, cài đặt, trình đơn, và cách hiểu một phím.
use vilex_core::{engine::{Engine, Method}, model::Model, typer::{is_word, Edit, Typer}};
use std::{cell::RefCell, fs, io::Write, path::PathBuf, time::{Instant, SystemTime}};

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
pub enum Item { On = 1, Guess, NewStyle, CtrlSwitch, Login, Quit, Settings, Pause, Mix, Telex, Vni, English }
impl Item {
    #[allow(dead_code)]
    pub const ALL: [Item; 11] = [Item::Settings, Item::Mix, Item::Telex, Item::Vni, Item::English, Item::Pause, Item::Guess, Item::NewStyle, Item::CtrlSwitch, Item::Login, Item::Quit];
    pub fn from_id(id: usize) -> Option<Item> { Self::ALL.into_iter().chain([Item::On]).find(|i| *i as usize == id) }
    pub fn label(self, english: bool) -> &'static str {
        let (vi, en) = match self {
            Item::On => ("Bật gõ tiếng Việt (Ctrl+Shift)", "Type Vietnamese (Ctrl+Shift)"),
            Item::Mix => ("Mix: Telex, VNI và tiếng Anh", "Mix: Telex, VNI and English"),
            Item::Telex => ("Telex", "Telex"),
            Item::Vni => ("VNI", "VNI"),
            Item::English => ("English, không thêm dấu (Ctrl+Shift)", "English, no marks (Ctrl+Shift)"),
            Item::Guess => ("Đoán dấu còn thiếu", "Guess missing marks"),
            Item::NewStyle => ("Viết hoà, thuý thay cho hòa, thúy", "Write hoà, thuý instead of hòa, thúy"),
            Item::CtrlSwitch => ("Đổi từ bằng Ctrl thay cho Shift", "Switch words with Ctrl instead of Shift"),
            Item::Login => ("Mở cùng máy", "Open at login"),
            Item::Quit => ("Thoát", "Quit"),
            Item::Settings => ("Mở cửa sổ Vilex", "Open Vilex window"),
            Item::Pause => ("Tạm dừng, dùng bộ gõ của máy", "Pause, use the system input"),
        };
        if english { en } else { vi }
    }
}

/// Những gì nằm trên đĩa. Bộ gõ và cửa sổ cài đặt là hai tiến trình, nói chuyện với nhau qua hai tệp này
pub struct Config { /** false: gõ tiếng Anh, không thêm dấu */ pub on: bool, /** kiểu gõ khi đang bật: Mix, Telex hoặc VNI */ pub method: Method, /** đứng hẳn sang một bên cho bộ gõ khác, chỉ tới lần mở sau */ pub paused: bool, /** cửa sổ đang mở rộng */ pub wide: bool, /** giao diện tiếng Anh */ pub english: bool, pub guess: bool, pub new_style: bool, pub ctrl_switch: bool, /** phím thô và chữ đã chọn, cũ trước mới sau */ pub words: Vec<(String, String)>, dir: Option<PathBuf> }

fn config_dir() -> Option<PathBuf> {
    let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) { var("APPDATA") }
        else if cfg!(target_os = "macos") { var("HOME").map(|h| h.join("Library/Application Support")) }
        else { var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config"))) };
    base.map(|b| b.join("vilex"))
}
const SETTINGS: &str = "cai-dat.txt";
const WORDS: &str = "tu-da-doi.txt";
type Stamp = [Option<(SystemTime, u64)>; 2];

impl Config {
    pub fn load() -> Config { Config::at(config_dir()) }
    fn at(dir: Option<PathBuf>) -> Config {
        let mut c = Config { on: true, method: Method::Mix, paused: false, wide: false, english: false, guess: false, new_style: false, ctrl_switch: false, words: vec![], dir };
        // bản cũ ghi khoá tu-them-dau và mặc định bật, nên đổi tên khoá để ai cũng về mặc định mới là tắt
        let read = |f: &str| c.dir.as_ref().and_then(|d| fs::read_to_string(d.join(f)).ok()).unwrap_or_default();
        let (settings, words) = (read(SETTINGS), read(WORDS));
        for (k, v) in settings.lines().filter_map(|l| l.split_once('=')) {
            if k.trim() == "kieu-go" { c.method = match v.trim() { "telex" => Method::Telex, "vni" => Method::Vni, _ => Method::Mix }; }
            let v = v.trim() == "1";
            match k.trim() { "bat" => c.on = v, "tam-dung" => c.paused = v, "mo-rong" => c.wide = v, "tieng-anh" => c.english = v, "doan-dau" => c.guess = v, "kieu-moi" => c.new_style = v, "doi-bang-ctrl" => c.ctrl_switch = v, _ => {} }
        }
        c.words = words.lines().filter_map(|l| l.split_once('\t')).map(|(r, t)| (r.to_string(), t.to_string())).collect();
        c
    }
    fn stamp(&self) -> Stamp {
        [SETTINGS, WORDS].map(|f| { let m = fs::metadata(self.dir.as_ref()?.join(f)).ok()?; Some((m.modified().ok()?, m.len())) })
    }
    pub fn toggle(&mut self, i: Item) {
        match i {
            // đang tạm dừng mà bấm bật thì gõ lại ngay
            Item::On => if std::mem::take(&mut self.paused) { self.on = true } else { self.on ^= true },
            Item::Pause => self.paused ^= true,
            // chọn kiểu nào thì gõ được ngay kiểu đó, kể cả khi đang tạm dừng
            Item::Mix | Item::Telex | Item::Vni => { (self.on, self.paused) = (true, false); self.method = match i { Item::Telex => Method::Telex, Item::Vni => Method::Vni, _ => Method::Mix } }
            Item::English => (self.on, self.paused) = (false, false),
            Item::Guess => self.guess ^= true, Item::NewStyle => self.new_style ^= true, Item::CtrlSwitch => self.ctrl_switch ^= true, _ => {} }
    }
    /// Ghi ra tệp tạm rồi đổi tên, để tiến trình kia không bao giờ đọc phải tệp dở dang. Hỏng đĩa thì vẫn gõ được, chỉ không nhớ
    fn write(&self, file: &str, body: String) {
        let Some(d) = &self.dir else { return };
        let (tmp, mut dir, mut open) = (d.join(format!("{file}.{}", std::process::id())), fs::DirBuilder::new(), fs::OpenOptions::new());
        #[cfg(unix)] { use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt}; dir.mode(0o700); open.mode(0o600); } // chỉ mình người dùng đọc được
        let _ = dir.recursive(true).create(d);
        let done = open.write(true).create(true).truncate(true).open(&tmp).and_then(|mut f| f.write_all(body.as_bytes())).and_then(|_| fs::rename(&tmp, d.join(file)));
        if done.is_err() { let _ = fs::remove_file(tmp); }
    }
    pub fn save(&self) {
        let n = |b| b as u8;
        self.write(SETTINGS, format!("bat={}\ndoan-dau={}\nkieu-moi={}\ndoi-bang-ctrl={}\ntam-dung={}\nmo-rong={}\ntieng-anh={}\nkieu-go={}\n", n(self.on), n(self.guess), n(self.new_style), n(self.ctrl_switch), n(self.paused), n(self.wide), n(self.english), self.method_name()));
    }
    pub fn method_name(&self) -> &'static str { match self.method { Method::Telex => "telex", Method::Vni => "vni", _ => "mix" } }
    /// Cửa sổ mới nhất ghi dấu của mình, cửa sổ cũ thấy khác thì tự đóng
    pub fn claim_window(&self, id: &str) { self.write("cua-so.txt", id.into()); }
    pub fn owns_window(&self, id: &str) -> bool { self.dir.as_ref().and_then(|d| fs::read_to_string(d.join("cua-so.txt")).ok()).is_none_or(|x| x == id) }
    pub fn save_words(&self) { self.write(WORDS, self.words.iter().map(|(r, t)| format!("{r}\t{t}\n")).collect()); }
}

pub struct App {
    engine: Engine,
    pub typer: Typer,
    taps: Taps,
    clock: Instant,
    config: Config,
    /// dấu thời gian của hai tệp lúc đọc hoặc ghi lần cuối
    seen: Stamp,
    /// có lần đổi từ mới, chưa ghi ra đĩa
    dirty: bool,
    /// máy đang dùng bộ gõ riêng của nó, như Pinyin
    yielded: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode { Viet, Off, Paused }

impl App {
    pub fn load() -> App {
        let mut a = App::at(config_dir());
        if a.config.paused { a.config.paused = false; a.config.save(); a.seen = a.config.stamp(); }
        a
    }
    fn at(dir: Option<PathBuf>) -> App {
        let engine = Engine::new(Model::load_static(MODEL).expect("mô hình đi kèm bị hỏng"));
        let mut a = App { engine, typer: Typer::tail(), taps: Taps::default(), clock: Instant::now(), config: Config::at(dir), seen: [None; 2], dirty: false, yielded: false };
        a.apply(); a
    }
    /// Đưa cài đặt đang có vào bộ đoán chữ
    fn apply(&mut self) {
        (self.engine.guess, self.engine.new_style, self.engine.method) = (self.config.guess, self.config.new_style, self.config.method);
        self.engine.fixed.clear();
        for (r, t) in &self.config.words { self.engine.fix(r, t); }
        self.seen = self.config.stamp();
    }
    /// Đọc lại nếu cửa sổ cài đặt vừa sửa tệp. true: có thay đổi
    #[allow(dead_code)]
    pub fn sync(&mut self) -> bool {
        if self.dirty || self.config.stamp() == self.seen { return false; }
        self.config = Config::at(self.config.dir.take());
        self.apply(); self.typer.forget(); true
    }
    pub fn save_words(&mut self) {
        if !std::mem::take(&mut self.dirty) { return; }
        // cửa sổ cài đặt có thể vừa xoá bớt từ: lấy danh sách mới rồi thêm đúng từ vừa đổi
        let last = self.engine.fixed.last().cloned();
        if self.config.stamp() != self.seen { self.config = Config::at(self.config.dir.take()); self.apply(); }
        if let Some((r, t, _)) = last { self.engine.fix(&r, &t); }
        self.config.words = self.engine.fixed.iter().map(|f| (f.0.clone(), f.1.clone())).collect();
        self.config.save_words(); self.seen = self.config.stamp();
    }

    pub fn english(&self) -> bool { self.config.english }
    pub fn mode(&self) -> Mode { if self.config.paused || self.yielded { Mode::Paused } else if self.config.on { Mode::Viet } else { Mode::Off } }
    /// Hệ điều hành báo đang có bộ gõ khác nhận phím. true: vừa thay đổi
    #[allow(dead_code)]
    pub fn yield_to_system(&mut self, on: bool) -> bool {
        if self.yielded == on { return false; }
        self.typer.forget(); self.taps = Taps::default(); self.yielded = on; true
    }
    pub fn checked(&self, i: Item) -> bool {
        let c = &self.config; let is = |m| c.on && !c.paused && c.method == m;
        match i { Item::Mix => is(Method::Mix), Item::Telex => is(Method::Telex), Item::Vni => is(Method::Vni), Item::English => !c.on && !c.paused, Item::On => c.on && !c.paused, Item::Pause => c.paused, Item::Guess => c.guess, Item::NewStyle => c.new_style, Item::CtrlSwitch => c.ctrl_switch, _ => false }
    }
    /// Đổi một cài đặt bật tắt và ghi lại
    pub fn toggle(&mut self, i: Item) {
        self.sync(); self.save_words(); self.typer.forget();
        self.config.toggle(i); self.config.save(); self.apply();
    }

    pub fn mod_key(&mut self, m: Mod, down: bool) -> Option<Tap> {
        // Shift và Ctrl+Shift là phím riêng của nhiều bộ gõ khác
        if self.mode() == Mode::Paused { self.taps = Taps::default(); return None; }
        let ms = self.clock.elapsed().as_millis();
        if down { self.taps.down(m, ms); return None; }
        self.taps.up(m, ms, if self.config.ctrl_switch { Mod::Ctrl } else { Mod::Shift })
    }
    /// Có phím khác hoặc chuột chen vào giữa lúc giữ Shift, Ctrl
    pub fn not_a_tap(&mut self) { self.taps.clean = false; }

    /// Một phím vừa bấm. None: để ứng dụng tự nhận phím đó. Some: chặn phím và sửa chữ như chỉ dẫn (Enter, Tab thì gửi lại sau khi sửa)
    pub fn press(&mut self, k: Key) -> Option<Edit> {
        self.not_a_tap();
        if self.mode() != Mode::Viet { return None; }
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
        if self.mode() != Mode::Viet { return None; }
        let e = self.typer.edit_switch(&mut self.engine); self.dirty |= e.is_some(); e
    }
}

/// Thanh địa chỉ của trình duyệt tự điền tiếp phần gợi ý và bôi đen nó: gõ co thành co[ccoc.com]. Phím xoá đầu tiên khi đó
/// chỉ xoá phần bôi đen, nên cos ra coó. Gõ trước một dấu cách hẹp để xoá gợi ý, rồi xoá luôn dấu cách đó
#[allow(dead_code)]
pub const CLEAR: char = '\u{202f}';
/// name: tên tệp chạy trên Windows, mã ứng dụng trên macOS
#[allow(dead_code)]
pub fn is_browser(name: &str) -> bool {
    let n = name.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_lowercase();
    if cfg!(target_os = "macos") {
        ["com.apple.safari", "com.google.chrome", "org.chromium.", "com.microsoft.edgemac", "org.mozilla.", "com.brave.browser", "com.operasoftware.", "com.vivaldi.", "company.thebrowser.", "com.coccoc.", "app.zen-browser.", "com.openai.atlas", "ai.perplexity.comet", "com.duckduckgo.", "com.kagi."].iter().any(|b| n.starts_with(b))
    } else {
        ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "browser", "chromium", "arc", "zen", "librewolf", "atlas", "comet", "duckduckgo", "waterfox", "thorium"].iter().any(|b| n.strip_suffix(".exe") == Some(b))
    }
}

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
/// Mọi hàm gọi lại của hệ điều hành đều chạy trên luồng chính. Đừng gọi hệ điều hành bên trong f, vì nó có thể gọi ngược vào đây
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R { APP.with_borrow_mut(|a| f(a.get_or_insert_with(App::load))) }

/// Gõ thử với mô hình đi kèm: < là xoá lùi, ^ là chạm Shift
pub fn try_keys(keys: &str) -> String { with(|a| vilex_core::typer::simulate(&mut a.engine, Default::default(), keys)) }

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
        a.engine.guess = true; assert_eq!(feed(&mut a, "tooi ddi hoc"), "tôi đi hoc");
        assert_eq!(a.press(Key::Close), Some(Edit { delete: 2, insert: "ọc".into() }));
        assert_eq!(a.press(Key::Close), None);
        assert_eq!(a.press(Key::Backspace), None);
    }
    #[test]
    fn remembers_settings_and_words() {
        let d = std::env::temp_dir().join(format!("vilex-{}", std::process::id()));
        let mut a = App::at(Some(d.clone()));
        a.toggle(Item::CtrlSwitch);
        assert_eq!(feed(&mut a, "mix "), "mix "); assert!(a.switch().is_some()); a.press(Key::Close);
        let b = App::at(Some(d.clone())); let _ = fs::remove_dir_all(d);
        assert!(b.config.ctrl_switch && b.config.on);
        assert_eq!(b.engine.fixed[0].1, "mĩ");
    }
    /// Hai tiến trình cùng sửa: cửa sổ cài đặt xoá một từ và tắt tự thêm dấu, bộ gõ thấy ngay và không ghi đè
    #[test]
    fn settings_window_and_keyboard_share_files() {
        let d = std::env::temp_dir().join(format!("vilex-hai-{}", std::process::id()));
        let mut a = App::at(Some(d.clone()));
        for w in ["mix ", "sex "] { a.typer.forget(); feed(&mut a, w); assert!(a.switch().is_some()); a.press(Key::Close); }
        assert!(!a.sync(), "tệp do chính mình ghi thì không đọc lại");
        let mut c = Config::at(Some(d.clone())); assert_eq!(c.words.len(), 2);
        feed(&mut a, "test "); assert!(a.switch().is_some()); // chưa kịp ghi
        c.words.retain(|w| w.0 != "mix"); c.save_words(); c.toggle(Item::Guess); c.save();
        a.press(Key::Close);
        let raws = |c: &Config| c.words.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
        assert_eq!(raws(&Config::at(Some(d.clone()))), ["sex", "test"]);
        assert!(a.checked(Item::Guess)); // mặc định tắt, vừa được bật ở trên
        c.toggle(Item::On); c.toggle(Item::NewStyle); c.save(); assert!(a.sync());
        assert!(a.mode() == Mode::Off && a.checked(Item::NewStyle));
        let _ = fs::remove_dir_all(d);
    }
    /// Tạm dừng: mọi phím đi thẳng, cả Shift lẫn Ctrl+Shift. Bấm bật là gõ lại ngay
    #[test]
    fn choosing_a_method() {
        let d = std::env::temp_dir().join(format!("vilex-kieu-{}", std::process::id())); let mut a = App::at(Some(d.clone()));
        let marked = |a: &App| Item::ALL.into_iter().filter(|i| a.checked(*i)).collect::<Vec<_>>();
        assert_eq!(marked(&a), [Item::Mix]); assert_eq!(feed(&mut a, "tooi to6i "), "tôi tôi ");
        for (i, want) in [(Item::Telex, "tôi to6i "), (Item::Vni, "tooi tôi "), (Item::English, "tooi to6i ")] {
            a.toggle(i); assert_eq!(marked(&a), [i]); assert_eq!(feed(&mut a, "tooi to6i "), want);
            assert_eq!(marked(&App::at(Some(d.clone()))), [i], "mở lại vẫn nhớ");
        }
        // Ctrl+Shift đổi qua lại giữa English và kiểu vừa dùng trước đó
        a.toggle(Item::On); assert_eq!(marked(&a), [Item::Vni]); a.toggle(Item::On); assert_eq!(marked(&a), [Item::English]);
        a.toggle(Item::Pause); assert_eq!(marked(&a), [Item::Pause]); a.toggle(Item::Mix); assert_eq!(marked(&a), [Item::Mix]);
        let _ = fs::remove_dir_all(d);
    }
    /// VNI sửa dấu: gõ số thanh khác ngay sau số thanh cũ thì đổi dấu, cả khi chữ hiếm hay viết hoa
    #[test]
    fn vni_changes_the_tone() {
        for vni in [false, true] { let mut a = App::at(None); if vni { a.toggle(Item::Vni); }
            for (k, want) in [("vi21 ", "ví "), ("ma23 ", "mả "), ("la23 ", "lả "), ("VI21 ", "VÍ "), ("Vi21 ", "Ví "), ("ba2 ba21 ba23 ba24 ba25 ", "bà bá bả bã bạ ")] { a.typer.forget(); assert_eq!(feed(&mut a, k), want, "{k} khi vni={vni}"); }
        }
    }
    #[test]
    fn pause_steps_aside() {
        let mut a = App::at(None);
        for by_system in [false, true] {
            if by_system { assert!(a.yield_to_system(true)); assert!(!a.yield_to_system(true)); } else { a.toggle(Item::Pause); }
            assert_eq!((a.mode(), feed(&mut a, "nihao vieetj ")), (Mode::Paused, "nihao vieetj ".into()));
            a.mod_key(Mod::Ctrl, true); a.mod_key(Mod::Shift, true);
            assert_eq!((a.mod_key(Mod::Shift, false), a.mod_key(Mod::Ctrl, false)), (None, None));
            if by_system { a.yield_to_system(false); } else { a.toggle(Item::On); }
            assert_eq!((a.mode(), feed(&mut a, "vieetj ")), (Mode::Viet, "việt ".into()));
        }
    }
    #[test]
    #[cfg(not(target_os = "macos"))]
    fn browsers() {
        for n in [r"C:\Program Files\Google\Chrome\Application\chrome.exe", r"C:\x\MSEDGE.EXE", r"C:\Users\a\CocCoc\browser.exe"] { assert!(is_browser(n), "{n}"); }
        for n in [r"C:\Windows\notepad.exe", r"C:\chrome.exe\word.exe", "", "chrome"] { assert!(!is_browser(n), "{n}"); }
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
