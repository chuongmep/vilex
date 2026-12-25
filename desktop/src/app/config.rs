//! Cài đặt và các từ đã đổi, lưu trong hai tệp chữ.
//! Bộ gõ và cửa sổ cài đặt là hai tiến trình, nói chuyện với nhau qua hai tệp này.

use super::Item;
use std::{fs, io::Write, path::PathBuf, time::SystemTime};
use vilex_core::engine::Method;

const SETTINGS: &str = "cai-dat.txt";
const WORDS: &str = "tu-da-doi.txt";
/// Dấu của cửa sổ cài đặt đang mở
const WINDOW: &str = "cua-so.txt";

/// Thời gian sửa, cỡ tệp và số hiệu tệp của SETTINGS và WORDS
pub(super) type Stamp = [Option<(SystemTime, u64, u64)>; 2];

/// Những gì nằm trên đĩa
pub struct Config {
    /// false: gõ tiếng Anh, không thêm dấu
    pub on: bool,
    /// kiểu gõ khi đang bật: Mix, Telex hoặc VNI
    pub method: Method,
    /// đứng hẳn sang một bên cho bộ gõ khác, chỉ tới lần mở sau
    pub paused: bool,
    /// cửa sổ đang mở rộng
    pub wide: bool,
    /// giao diện tiếng Anh
    pub english: bool,
    pub guess: bool,
    pub new_style: bool,
    pub ctrl_switch: bool,
    /// phím thô và chữ đã chọn, cũ trước mới sau
    pub words: Vec<(String, String)>,
    dir: Option<PathBuf>,
}

impl Config {
    pub fn load() -> Config {
        Config::at(config_dir())
    }

    pub(super) fn at(dir: Option<PathBuf>) -> Config {
        let mut config = Config {
            on: true,
            method: Method::Mix,
            paused: false,
            wide: false,
            english: false,
            guess: false,
            new_style: false,
            ctrl_switch: false,
            words: vec![],
            dir,
        };
        config.read_settings(&config.read(SETTINGS));
        config.words = config
            .read(WORDS)
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(raw, text)| (raw.to_string(), text.to_string()))
            .collect();
        config
    }

    /// Đọc lại từ đĩa
    pub(super) fn reload(&mut self) {
        *self = Config::at(self.dir.take());
    }

    /// Rỗng nếu chưa có tệp
    fn read(&self, file: &str) -> String {
        let path = self.dir.as_ref().map(|dir| dir.join(file));
        path.and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_default()
    }

    /// Mỗi dòng là khoá=giá trị. Khoá lạ thì bỏ qua
    fn read_settings(&mut self, text: &str) {
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let value = value.trim();
            let on = value == "1";
            match key.trim() {
                "kieu-go" => {
                    self.method = match value {
                        "telex" => Method::Telex,
                        "vni" => Method::Vni,
                        _ => Method::Mix,
                    }
                }
                "bat" => self.on = on,
                "tam-dung" => self.paused = on,
                "mo-rong" => self.wide = on,
                "tieng-anh" => self.english = on,
                // bản cũ ghi khoá tu-them-dau và mặc định bật,
                // nên đổi tên khoá để ai cũng về mặc định mới là tắt
                "doan-dau" => self.guess = on,
                "kieu-moi" => self.new_style = on,
                "doi-bang-ctrl" => self.ctrl_switch = on,
                _ => {}
            }
        }
    }

    /// Dấu của hai tệp trên đĩa, để biết tiến trình kia có vừa sửa không.
    /// Hai lần ghi trong cùng một tích tắc đồng hồ, cùng cỡ tệp, thì thời gian sửa không đổi
    /// (Linux làm tròn tới vài ms). Mỗi lần ghi là một tệp mới đổi tên đè lên, nên trên Linux
    /// và macOS số inode luôn đổi
    pub(super) fn stamp(&self) -> Stamp {
        [SETTINGS, WORDS].map(|file| {
            let meta = fs::metadata(self.dir.as_ref()?.join(file)).ok()?;
            Some((meta.modified().ok()?, meta.len(), file_id(&meta)))
        })
    }

    /// Bấm vào một mục trong trình đơn
    pub fn toggle(&mut self, item: Item) {
        match item {
            // đang tạm dừng mà bấm bật thì gõ lại ngay
            Item::On => {
                if std::mem::take(&mut self.paused) {
                    self.on = true
                } else {
                    self.on ^= true
                }
            }
            Item::Pause => self.paused ^= true,
            // chọn kiểu nào thì gõ được ngay kiểu đó, kể cả khi đang tạm dừng
            Item::Mix | Item::Telex | Item::Vni => {
                (self.on, self.paused) = (true, false);
                self.method = match item {
                    Item::Telex => Method::Telex,
                    Item::Vni => Method::Vni,
                    _ => Method::Mix,
                }
            }
            Item::English => (self.on, self.paused) = (false, false),
            Item::Guess => self.guess ^= true,
            Item::NewStyle => self.new_style ^= true,
            Item::CtrlSwitch => self.ctrl_switch ^= true,
            _ => {}
        }
    }

    pub fn save(&self) {
        let flags = [
            ("bat", self.on),
            ("doan-dau", self.guess),
            ("kieu-moi", self.new_style),
            ("doi-bang-ctrl", self.ctrl_switch),
            ("tam-dung", self.paused),
            ("mo-rong", self.wide),
            ("tieng-anh", self.english),
        ];
        let mut body: String = flags
            .iter()
            .map(|(key, on)| format!("{key}={}\n", *on as u8))
            .collect();
        body += &format!("kieu-go={}\n", self.method_name());
        self.write(SETTINGS, body);
    }

    pub fn save_words(&self) {
        let line = |(raw, text): &(String, String)| format!("{raw}\t{text}\n");
        self.write(WORDS, self.words.iter().map(line).collect());
    }

    pub fn method_name(&self) -> &'static str {
        match self.method {
            Method::Telex => "telex",
            Method::Vni => "vni",
            _ => "mix",
        }
    }

    /// Cửa sổ mới nhất ghi dấu của mình, cửa sổ cũ thấy khác thì tự đóng
    pub fn claim_window(&self, id: &str) {
        self.write(WINDOW, id.into());
    }

    pub fn owns_window(&self, id: &str) -> bool {
        let path = self.dir.as_ref().map(|dir| dir.join(WINDOW));
        path.and_then(|path| fs::read_to_string(path).ok())
            .is_none_or(|owner| owner == id)
    }

    /// Ghi ra tệp tạm rồi đổi tên, để tiến trình kia không bao giờ đọc phải tệp dở dang.
    /// Hỏng đĩa thì vẫn gõ được, chỉ không nhớ
    fn write(&self, file: &str, body: String) {
        let Some(dir) = &self.dir else { return };
        let temporary = dir.join(format!("{file}.{}", std::process::id()));
        let mut create_dir = fs::DirBuilder::new();
        let mut open = fs::OpenOptions::new();
        // chỉ mình người dùng đọc được
        #[cfg(unix)]
        {
            use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
            create_dir.mode(0o700);
            open.mode(0o600);
        }
        let _ = create_dir.recursive(true).create(dir);
        let done = open
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temporary)
            .and_then(|mut f| f.write_all(body.as_bytes()))
            .and_then(|_| fs::rename(&temporary, dir.join(file)));
        if done.is_err() {
            let _ = fs::remove_file(temporary);
        }
    }
}

/// Thư mục chứa mọi tệp Vilex ghi ra. Mỗi hệ máy một chỗ
pub fn config_dir() -> Option<PathBuf> {
    let var = |name| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|home| home.join(".config")))
    };
    base.map(|dir| dir.join("vilex"))
}

#[cfg(unix)]
fn file_id(meta: &fs::Metadata) -> u64 {
    std::os::unix::fs::MetadataExt::ino(meta)
}

#[cfg(not(unix))]
fn file_id(_: &fs::Metadata) -> u64 {
    // NTFS ghi thời gian sửa tới 100 ns
    0
}
