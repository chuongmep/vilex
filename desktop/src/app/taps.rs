//! Nhận ra cú chạm phím Shift và Ctrl.

/// Giữ lâu hơn mức này thì không phải là chạm
const MAX_TAP_MS: u128 = 400;
/// Giữ Ctrl+Shift lâu hơn mức này là đang làm việc khác, như kéo chuột. Đủ rộng cho người bấm thong thả
const MAX_TOGGLE_MS: u128 = 2000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mod {
    Shift,
    Ctrl,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tap {
    /// đổi từ vừa gõ sang cách hiểu kế tiếp
    Switch,
    /// bật tắt gõ tiếng Việt
    Toggle,
}

/// Nhận ra chạm Shift (đổi từ) và Ctrl+Shift (bật tắt),
/// không lẫn với lúc giữ phím để gõ hoa hay bấm phím tắt
#[derive(Default)]
pub struct Taps {
    shift: bool,
    ctrl: bool,
    /// đã có lúc giữ cả hai phím
    both: bool,
    /// chưa có phím nào khác hay chuột chen vào
    clean: bool,
    /// lúc bắt đầu giữ, hoặc lúc giữ đủ cả hai phím, tính bằng mili giây
    since: u128,
}

impl Taps {
    pub(super) fn down(&mut self, modifier: Mod, ms: u128) {
        let held = match modifier {
            Mod::Shift => &mut self.shift,
            Mod::Ctrl => &mut self.ctrl,
        };
        if std::mem::replace(held, true) {
            return;
        }
        if self.shift && self.ctrl {
            (self.both, self.since) = (true, ms);
        } else {
            (self.both, self.clean, self.since) = (false, true, ms);
        }
    }

    /// switch: phím dùng để đổi từ
    pub(super) fn up(&mut self, modifier: Mod, ms: u128, switch: Mod) -> Option<Tap> {
        match modifier {
            Mod::Shift => self.shift = false,
            Mod::Ctrl => self.ctrl = false,
        }
        if !std::mem::take(&mut self.clean) {
            return None;
        }
        if self.both {
            return (ms - self.since < MAX_TOGGLE_MS).then_some(Tap::Toggle);
        }
        (modifier == switch && ms - self.since < MAX_TAP_MS).then_some(Tap::Switch)
    }

    /// Có phím khác hoặc chuột chen vào giữa lúc giữ Shift, Ctrl
    pub(super) fn interrupt(&mut self) {
        self.clean = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taps() {
        let mut t = Taps::default();
        t.down(Mod::Shift, 0);
        assert_eq!(t.up(Mod::Shift, 100, Mod::Shift), Some(Tap::Switch));
        t.down(Mod::Shift, 0);
        t.interrupt();
        assert_eq!(t.up(Mod::Shift, 100, Mod::Shift), None);
        t.down(Mod::Shift, 0);
        assert_eq!(t.up(Mod::Shift, 900, Mod::Shift), None);
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 50);
        assert_eq!(t.up(Mod::Ctrl, 900, Mod::Shift), Some(Tap::Toggle));
        assert_eq!(t.up(Mod::Shift, 950, Mod::Shift), None);
        t.down(Mod::Ctrl, 0);
        assert_eq!(t.up(Mod::Ctrl, 90, Mod::Shift), None);
        // giữ Ctrl trước bao lâu cũng được, chỉ tính lúc giữ cả hai
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 5000);
        assert_eq!(t.up(Mod::Shift, 6500, Mod::Shift), Some(Tap::Toggle));
        assert_eq!(t.up(Mod::Ctrl, 6600, Mod::Shift), None);
        t.down(Mod::Ctrl, 0);
        t.down(Mod::Shift, 50);
        assert_eq!(t.up(Mod::Shift, 3000, Mod::Shift), None);
    }
}
