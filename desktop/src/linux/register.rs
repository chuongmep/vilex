//! Khai báo Vilex với IBus và với danh sách bàn phím của GNOME.

use super::IBUS_NAME;
use crate::app::config_dir;
use std::process::Command;

/// Khoá của GNOME chứa danh sách bàn phím và bộ gõ đang dùng
const SOURCES: [&str; 2] = ["org.gnome.desktop.input-sources", "sources"];

/// Cài bằng gói .deb thì không có setup.sh chạy dưới tên người dùng. Lần đầu mở Vilex, hoặc lần đăng
/// nhập đầu sau khi cài (tệp tự chạy trong /etc/xdg/autostart), Vilex tự thêm mình vào danh sách bàn
/// phím GNOME. Chỉ làm một lần cho mỗi người dùng: ai đã tự bỏ Vilex khỏi danh sách thì không bị thêm lại
pub fn register() {
    let Some(dir) = config_dir() else {
        return;
    };
    let mark = dir.join("da-them-bo-go");
    if mark.exists() || !add_to_gnome() {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(mark, "");
}

/// true: Vilex đã có trong danh sách
fn add_to_gnome() -> bool {
    // không phải GNOME thì người dùng tự thêm trong cài đặt bàn phím
    let Some(sources) = read_sources() else {
        return false;
    };
    if sources.contains("'vilex'") {
        return true;
    }
    let Some(new) = with_vilex(&sources) else {
        return false;
    };
    let _ = Command::new("gsettings")
        .arg("set")
        .args(SOURCES)
        .arg(new)
        .status();
    // gsettings báo thành công cả khi không lưu được (chưa có D-Bus), nên đọc lại mới tin
    if !read_sources().is_some_and(|saved| saved.contains("'vilex'")) {
        return false;
    }
    // IBus đang chạy chưa biết tệp khai báo mới của gói vừa cài
    let _ = Command::new("ibus").arg("restart").status();
    true
}

fn read_sources() -> Option<String> {
    let output = Command::new("gsettings").arg("get").args(SOURCES).output();
    let output = output.ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Thêm Vilex vào cuối danh sách. None: danh sách có dạng lạ
fn with_vilex(sources: &str) -> Option<String> {
    if sources.ends_with(")]") {
        let items = &sources[..sources.len() - 1];
        Some(format!("{items}, ('ibus', 'vilex')]"))
    } else if sources.ends_with("[]") {
        Some("[('xkb', 'us'), ('ibus', 'vilex')]".to_string())
    } else {
        None
    }
}

/// Khai báo để IBus biết bộ gõ này nằm ở đâu
pub fn component() -> String {
    let exe = std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or("vilex".into());
    let exe = exe.replace('&', "&amp;").replace('<', "&lt;");
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<component>
  <name>{}</name>
  <description>Vilex</description>
  <exec>{exe} --ibus</exec>
  <version>{}</version>
  <author>chuongmep</author>
  <license>MIT</license>
  <homepage>https://github.com/chuongmep/vilex</homepage>
  <textdomain>vilex</textdomain>
  <engines>
    <engine>
      <name>vilex</name>
      <longname>Vilex</longname>
      <description>Gõ Telex, VNI và tiếng Anh cùng lúc</description>
      <language>vi</language>
      <license>MIT</license>
      <author>chuongmep</author>
      <icon></icon>
      <layout>default</layout>
      <symbol>V</symbol>
      <rank>50</rank>
    </engine>
  </engines>
</component>
"#,
        IBUS_NAME.to_str().unwrap(),
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_vilex_to_the_sources() {
        for (before, after) in [
            (
                "[('xkb', 'us')]",
                Some("[('xkb', 'us'), ('ibus', 'vilex')]"),
            ),
            ("@a(ss) []", Some("[('xkb', 'us'), ('ibus', 'vilex')]")),
            ("lạ", None),
        ] {
            assert_eq!(with_vilex(before).as_deref(), after, "{before}");
        }
    }
}
