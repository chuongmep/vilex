//! Hình của biểu tượng ở khay Windows và thanh trình đơn macOS.

use super::Mode;

/// Ô vuông bo góc, bên trong là chữ V khi bật, chữ E khi tắt, hai vạch khi tạm dừng.
/// Tâm ở 0, ô vuông tới 15,5 mỗi phía. None: ngoài ô vuông, Some(true): thuộc chữ
pub fn icon_at(mode: Mode, x: f32, y: f32) -> Option<bool> {
    let letter = y.abs() < 9.5
        && match mode {
            Mode::Viet => (x.abs() - (9.5 - y) * 0.42).abs() < 2.4,
            Mode::Off => x.abs() < 6.5 && (x < -2.5 || y.abs() > 6.0 || y.abs() < 1.8),
            Mode::Paused => (2.0..6.5).contains(&x.abs()) && y.abs() < 8.5,
        };
    let (cx, cy) = ((x.abs() - 9.5).max(0.0), (y.abs() - 9.5).max(0.0));
    (letter || cx * cx + cy * cy < 36.0).then_some(letter)
}
