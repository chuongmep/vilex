//! Registers Vilex with IBus and with the GNOME keyboard list.

use super::IBUS_NAME;
use crate::app::config_dir;
use std::process::Command;

/// The GNOME key that holds the list of keyboards and input methods in use
const SOURCES: [&str; 2] = ["org.gnome.desktop.input-sources", "sources"];

/// A .deb install has no setup.sh running as the user. On the first launch of Vilex, or the first
/// login after installing (autostart file in /etc/xdg/autostart), Vilex adds itself to the GNOME
/// keyboard list. Only once per user: whoever removed Vilex from the list does not get it back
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

/// true: Vilex is already in the list
fn add_to_gnome() -> bool {
    // outside GNOME the user adds it in the keyboard settings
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
    // gsettings reports success even when it could not save (no D-Bus yet), so read again to be sure
    if !read_sources().is_some_and(|saved| saved.contains("'vilex'")) {
        return false;
    }
    // the running IBus does not know the component file of the package just installed
    let _ = Command::new("ibus").arg("restart").status();
    true
}

fn read_sources() -> Option<String> {
    let output = Command::new("gsettings").arg("get").args(SOURCES).output();
    let output = output.ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Adds Vilex to the end of the list. None: the list has an unknown form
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

/// Tells IBus where this input method is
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
