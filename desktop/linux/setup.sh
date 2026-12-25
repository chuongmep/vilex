#!/bin/sh
# Installs Vilex for IBus. Uninstall: ./setup.sh --go
set -e
here=$(cd "$(dirname "$0")" && pwd)

# the part that needs admin rights, in a single call so the password is asked only once
if [ "$1" = "--quyen-cai" ]; then
  install -m 755 "$2" /usr/local/bin/vilex
  /usr/local/bin/vilex --xml > /usr/share/ibus/component/vilex.xml
  chmod 644 /usr/share/ibus/component/vilex.xml
  # the Vilex entry in the app list, which opens the settings window
  install -D -m 644 "$3" /usr/share/icons/hicolor/scalable/apps/vilex.svg
  install -d /usr/share/applications
  cat > /usr/share/applications/vilex.desktop <<EOF
[Desktop Entry]
Type=Application
Name=Vilex
Comment=Cài đặt bộ gõ tiếng Việt Vilex
Exec=/usr/local/bin/vilex
Icon=vilex
Categories=Settings;Utility;
EOF
  chmod 644 /usr/share/applications/vilex.desktop
  exit 0
fi
if [ "$1" = "--quyen-go" ]; then
  rm -f /usr/local/bin/vilex /usr/share/ibus/component/vilex.xml /usr/share/applications/vilex.desktop /usr/share/icons/hicolor/scalable/apps/vilex.svg
  exit 0
fi
# with a terminal use sudo. The Update button has none, so ask for the password in a system dialog
as_root() {
  if [ "$(id -u)" = 0 ]; then sh "$here/setup.sh" "$@"
  elif (: </dev/tty) 2>/dev/null || ! command -v pkexec >/dev/null; then sudo sh "$here/setup.sh" "$@"
  else pkexec sh "$here/setup.sh" "$@"; fi
}

# GNOME: adds or removes Vilex in this user's keyboard list. Skipped on other desktops
sources() { gsettings get org.gnome.desktop.input-sources sources 2>/dev/null || true; }
gnome() {
  now=$(sources)
  case "$1$now" in
    them*\'vilex\'*) return 0 ;;
    them*\)\]) new="${now%]}, ('ibus', 'vilex')]" ;;
    them*\[\]) new="[('xkb', 'us'), ('ibus', 'vilex')]" ;;
    # if only Vilex is left, keep the us keyboard, like with_vilex in register.rs
    bot"[('ibus', 'vilex')]") new="[('xkb', 'us')]" ;;
    bot*\'vilex\'*) new=$(echo "$now" | sed "s/, ('ibus', 'vilex')//; s/('ibus', 'vilex'), //") ;;
    *) return 1 ;;
  esac
  gsettings set org.gnome.desktop.input-sources sources "$new" 2>/dev/null
}

if [ "$1" = "--go" ]; then
  as_root --quyen-go
  gnome bot || true
  # removes the note that the input method was added (register.rs), so reinstalling adds Vilex again. Same path as config_dir in config.rs
  config=${XDG_CONFIG_HOME:-${HOME:+$HOME/.config}}
  [ -z "$config" ] || rm -f "$config/vilex/da-them-bo-go" || true
  ibus restart 2>/dev/null || true
  echo "Đã gỡ Vilex."
  exit 0
fi

# the download has the executable next to this script, a source checkout builds it
src="$here/vilex"
if [ ! -x "$src" ]; then
  (cd "$here/.." && cargo build --release)
  src="$here/../target/release/vilex"
fi
svg="$here/vilex.svg"
[ -f "$svg" ] || svg="$here/../ui/vilex.svg"
as_root --quyen-cai "$src" "$svg"
ibus restart 2>/dev/null || true
if gnome them; then
  echo "Đã cài. Nhấn Super+Space để chọn Vilex rồi gõ. Nếu chưa thấy, hãy đăng xuất rồi đăng nhập lại."
else
  echo "Đã cài. Mở cài đặt bàn phím, thêm Tiếng Việt (Vilex). Nếu chưa thấy, hãy đăng xuất rồi đăng nhập lại."
fi
