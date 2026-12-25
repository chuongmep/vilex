//! Phần chung của ba hệ máy: trạng thái, cài đặt, trình đơn, và cách hiểu một phím.

#[cfg(any(windows, target_os = "macos", test))]
mod browser;
mod config;
#[cfg(any(windows, target_os = "macos"))]
mod icon;
mod item;
mod taps;
#[cfg(test)]
mod tests;

#[cfg(any(windows, target_os = "macos"))]
pub use browser::{is_browser, CLEAR};
pub use config::{config_dir, Config};
#[cfg(any(windows, target_os = "macos"))]
pub use icon::icon_at;
pub use item::Item;
pub use taps::{Mod, Tap};

use config::Stamp;
use std::{cell::RefCell, path::PathBuf, time::Instant};
use taps::Taps;
use vilex_core::{
    engine::{Engine, Method},
    model::Model,
    typer::{is_word, simulate, Edit, Kind, Typer},
};

static MODEL: &[u8] = include_bytes!("../../../model/ship.bin");

pub enum Key {
    Char(char),
    Backspace,
    /// Enter, Tab
    Close,
    /// phím hoặc chuột làm con trỏ đi chỗ khác
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Viet,
    /// đang gõ tiếng Anh, không thêm dấu
    Off,
    Paused,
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

impl App {
    pub fn load() -> App {
        let mut app = App::at(config_dir());
        // tạm dừng chỉ kéo dài tới lần mở sau
        if app.config.paused {
            app.config.paused = false;
            app.config.save();
            app.seen = app.config.stamp();
        }
        app
    }

    fn at(dir: Option<PathBuf>) -> App {
        let engine = Engine::new(Model::load_static(MODEL).expect("mô hình đi kèm bị hỏng"));
        let mut app = App {
            engine,
            typer: Typer::tail(),
            taps: Taps::default(),
            clock: Instant::now(),
            config: Config::at(dir),
            seen: [None; 2],
            dirty: false,
            yielded: false,
        };
        app.apply();
        app
    }

    /// Đưa cài đặt đang có vào bộ đoán chữ
    fn apply(&mut self) {
        self.engine.guess = self.config.guess;
        self.engine.new_style = self.config.new_style;
        self.engine.method = self.config.method;
        self.engine.fixed.clear();
        for (raw, text) in &self.config.words {
            self.engine.fix(raw, text);
        }
        self.seen = self.config.stamp();
    }

    /// Đọc lại nếu cửa sổ cài đặt vừa sửa tệp. true: có thay đổi
    #[allow(dead_code)]
    pub fn sync(&mut self) -> bool {
        if self.dirty || self.config.stamp() == self.seen {
            return false;
        }
        self.config.reload();
        self.apply();
        self.typer.forget();
        true
    }

    /// Ghi các từ vừa đổi ra đĩa, nếu có
    pub fn save_words(&mut self) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        // cửa sổ cài đặt có thể vừa xoá bớt từ: lấy danh sách mới rồi thêm đúng từ vừa đổi
        let last = self.engine.fixed.last().cloned();
        if self.config.stamp() != self.seen {
            self.config.reload();
            self.apply();
        }
        if let Some((raw, text, _)) = last {
            self.engine.fix(&raw, &text);
        }
        self.config.words = self
            .engine
            .fixed
            .iter()
            .map(|(raw, text, _)| (raw.clone(), text.clone()))
            .collect();
        self.config.save_words();
        self.seen = self.config.stamp();
    }

    /// Giao diện tiếng Anh
    pub fn english(&self) -> bool {
        self.config.english
    }

    pub fn mode(&self) -> Mode {
        if self.config.paused || self.yielded {
            Mode::Paused
        } else if self.config.on {
            Mode::Viet
        } else {
            Mode::Off
        }
    }

    /// Hệ điều hành báo đang có bộ gõ khác nhận phím. true: vừa thay đổi
    #[allow(dead_code)]
    pub fn yield_to_system(&mut self, on: bool) -> bool {
        if self.yielded == on {
            return false;
        }
        self.typer.forget();
        self.taps = Taps::default();
        self.yielded = on;
        true
    }

    /// Mục này có dấu chọn không
    pub fn checked(&self, item: Item) -> bool {
        let c = &self.config;
        let is = |method| c.on && !c.paused && c.method == method;
        match item {
            Item::Mix => is(Method::Mix),
            Item::Telex => is(Method::Telex),
            Item::Vni => is(Method::Vni),
            Item::English => !c.on && !c.paused,
            Item::On => c.on && !c.paused,
            Item::Pause => c.paused,
            Item::Guess => c.guess,
            Item::NewStyle => c.new_style,
            Item::CtrlSwitch => c.ctrl_switch,
            _ => false,
        }
    }

    /// Đổi một cài đặt bật tắt và ghi lại
    pub fn toggle(&mut self, item: Item) {
        self.sync();
        self.save_words();
        self.typer.forget();
        self.config.toggle(item);
        self.config.save();
        self.apply();
    }

    /// Shift hoặc Ctrl vừa nhấn xuống hay nhả ra
    pub fn mod_key(&mut self, modifier: Mod, down: bool) -> Option<Tap> {
        // Shift và Ctrl+Shift là phím riêng của nhiều bộ gõ khác
        if self.mode() == Mode::Paused {
            self.taps = Taps::default();
            return None;
        }
        let ms = self.clock.elapsed().as_millis();
        if down {
            self.taps.down(modifier, ms);
            return None;
        }
        let switch = if self.config.ctrl_switch {
            Mod::Ctrl
        } else {
            Mod::Shift
        };
        self.taps.up(modifier, ms, switch)
    }

    /// Shift hoặc Ctrl nhấn hay nhả trong lúc giữ Alt, Cmd hay Super: là phím tắt, không phải chạm
    pub fn mod_key_in_shortcut(&mut self, modifier: Mod, down: bool) {
        self.mod_key(modifier, down);
        self.not_a_tap();
    }

    /// Có phím khác hoặc chuột chen vào giữa lúc giữ Shift, Ctrl
    pub fn not_a_tap(&mut self) {
        self.taps.interrupt();
    }

    /// Một phím vừa bấm. None: để ứng dụng tự nhận phím đó.
    /// Some: chặn phím và sửa chữ như chỉ dẫn (Enter, Tab thì gửi lại sau khi sửa)
    pub fn press(&mut self, key: Key) -> Option<Edit> {
        self.not_a_tap();
        if self.mode() != Mode::Viet {
            return None;
        }
        match key {
            Key::Char(c) => {
                if !is_word(c) {
                    self.save_words();
                }
                let edit = self.typer.edit_key(&mut self.engine, c);
                let as_typed = edit.delete == 0 && edit.insert.chars().eq([c]);
                (!as_typed).then_some(edit)
            }
            Key::Backspace => {
                let edit = self.typer.edit_backspace();
                edit.filter(|e| e.delete != 1 || !e.insert.is_empty())
            }
            Key::Close => {
                self.save_words();
                let edit = self.typer.edit_close(&mut self.engine);
                (!edit.is_empty()).then_some(edit)
            }
            Key::Other => {
                self.typer.forget();
                None
            }
        }
    }

    /// Đổi từ vừa gõ sang cách hiểu kế tiếp
    pub fn switch(&mut self) -> Option<Edit> {
        if self.mode() != Mode::Viet {
            return None;
        }
        let edit = self.typer.edit_switch(&mut self.engine);
        self.dirty |= edit.is_some();
        edit
    }
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Mọi hàm gọi lại của hệ điều hành đều chạy trên luồng chính.
/// Đừng gọi hệ điều hành bên trong f, vì nó có thể gọi ngược vào đây
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> R {
    APP.with_borrow_mut(|app| f(app.get_or_insert_with(App::load)))
}

/// Gõ thử với mô hình đi kèm: < là xoá lùi, ^ là chạm Shift
pub fn try_keys(keys: &str) -> String {
    with(|app| simulate(&mut app.engine, Kind::Vilex, keys))
}
