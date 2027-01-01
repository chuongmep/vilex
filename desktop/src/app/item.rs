//! Menu items, shared by the menus of the three systems and the settings window.

/// Menu items. The numbers start at 1.
/// ui/settings.js calls these items by number, so new items must go at the end
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
#[allow(dead_code)] // each system uses some of them
pub enum Item {
    On = 1,
    Guess,
    NewStyle,
    CtrlSwitch,
    Login,
    Quit,
    Settings,
    Pause,
    Mix,
    Telex,
    Vni,
    English,
    SkipApp,
    Vim,
    /// Windows only
    Admin,
    /// Windows only
    VsCode,
}

impl Item {
    /// Items in menu order. On is missing because Mix, Telex, VNI and English are there
    #[allow(dead_code)]
    pub const ALL: &[Item] = &[
        Item::Settings,
        Item::Mix,
        Item::Telex,
        Item::Vni,
        Item::English,
        Item::Pause,
        Item::SkipApp,
        Item::Vim,
        Item::Guess,
        Item::NewStyle,
        Item::CtrlSwitch,
        #[cfg(windows)]
        Item::VsCode,
        #[cfg(windows)]
        Item::Admin,
        Item::Login,
        Item::Quit,
    ];

    pub fn from_id(id: usize) -> Option<Item> {
        let mut items = Self::ALL.iter().chain(&[Item::On]);
        items.find(|i| **i as usize == id).copied()
    }

    /// Without the shortcut, see App::label
    pub fn label(self, english: bool) -> &'static str {
        let (vietnamese, english_label) = match self {
            Item::On => ("Bật gõ tiếng Việt", "Type Vietnamese"),
            Item::Mix => (
                "Mix: Telex, VNI và tiếng Anh",
                "Mix: Telex, VNI and English",
            ),
            Item::Telex => ("Telex", "Telex"),
            Item::Vni => ("VNI", "VNI"),
            Item::English => ("English, không thêm dấu", "English, no marks"),
            Item::Guess => ("Đoán dấu còn thiếu", "Guess missing marks"),
            Item::NewStyle => (
                "Viết hoà, thuý thay cho hòa, thúy",
                "Write hoà, thuý instead of hòa, thúy",
            ),
            Item::CtrlSwitch => (
                "Đổi từ bằng Ctrl thay cho Shift",
                "Switch words with Ctrl instead of Shift",
            ),
            Item::Login => ("Mở cùng máy", "Open at login"),
            Item::Quit => ("Thoát", "Quit"),
            Item::Settings => ("Mở cửa sổ Vilex", "Open Vilex window"),
            Item::Pause => (
                "Tạm dừng, dùng bộ gõ của máy",
                "Pause, use the system input",
            ),
            Item::Vim => (
                "Hiểu phím lệnh của Vim và Neovim",
                "Understand Vim and Neovim commands",
            ),
            Item::Admin => (
                "Gõ cả trong ứng dụng quản trị (tới khi thoát)",
                "Type in administrator apps too (until you quit)",
            ),
            Item::VsCode => (
                "Sửa được từ cũ trong VS Code (cần quyền quản trị)",
                "Correct old words in VS Code (needs administrator)",
            ),
            Item::SkipApp => ("Tắt trong ứng dụng này", "Turn off in this app"),
        };
        if english {
            english_label
        } else {
            vietnamese
        }
    }

    /// There is a separator before this item in the menu
    #[allow(dead_code)]
    pub fn starts_group(self) -> bool {
        matches!(self, Item::Mix | Item::Pause | Item::Guess | Item::Quit)
    }
}
