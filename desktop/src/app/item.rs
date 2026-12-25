//! Các mục trong trình đơn, dùng chung cho trình đơn của ba hệ máy và cửa sổ cài đặt.

/// Các mục trong trình đơn. Số hiệu bắt đầu từ 1.
/// ui/cai-dat.html gọi các mục này bằng số hiệu, nên mục mới phải thêm vào cuối
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
#[allow(dead_code)] // mỗi hệ máy dùng một phần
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
}

impl Item {
    /// Các mục theo đúng thứ tự trong trình đơn. On không có mặt vì đã có Mix, Telex, VNI và English
    #[allow(dead_code)]
    pub const ALL: [Item; 11] = [
        Item::Settings,
        Item::Mix,
        Item::Telex,
        Item::Vni,
        Item::English,
        Item::Pause,
        Item::Guess,
        Item::NewStyle,
        Item::CtrlSwitch,
        Item::Login,
        Item::Quit,
    ];

    pub fn from_id(id: usize) -> Option<Item> {
        Self::ALL
            .into_iter()
            .chain([Item::On])
            .find(|i| *i as usize == id)
    }

    pub fn label(self, english: bool) -> &'static str {
        let (vietnamese, english_label) = match self {
            Item::On => (
                "Bật gõ tiếng Việt (Ctrl+Shift)",
                "Type Vietnamese (Ctrl+Shift)",
            ),
            Item::Mix => (
                "Mix: Telex, VNI và tiếng Anh",
                "Mix: Telex, VNI and English",
            ),
            Item::Telex => ("Telex", "Telex"),
            Item::Vni => ("VNI", "VNI"),
            Item::English => (
                "English, không thêm dấu (Ctrl+Shift)",
                "English, no marks (Ctrl+Shift)",
            ),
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
        };
        if english {
            english_label
        } else {
            vietnamese
        }
    }

    /// Trước mục này có một vạch ngăn trong trình đơn
    #[allow(dead_code)]
    pub fn starts_group(self) -> bool {
        matches!(self, Item::Mix | Item::Pause | Item::Guess | Item::Quit)
    }
}
