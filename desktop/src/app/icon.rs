//! The picture of the icon in the Windows tray and the macOS menu bar.

use super::Mode;

/// A rounded square with the letter V when on, the letter E when off, two bars when paused.
/// The center is 0, the square reaches 15.5 on each side. None: outside the square, Some(true): part of the letter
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
