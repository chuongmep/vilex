#!/bin/sh
# Cài Vilex cho IBus. Gỡ: ./setup.sh --go
set -e
here=$(cd "$(dirname "$0")" && pwd)

# phần cần quyền quản trị, gom vào một lần gọi để chỉ hỏi mật khẩu một lần
if [ "$1" = "--quyen-cai" ]; then
  install -m 755 "$2" /usr/local/bin/vilex
  /usr/local/bin/vilex --xml > /usr/share/ibus/component/vilex.xml
  chmod 644 /usr/share/ibus/component/vilex.xml
  # mục Vilex trong danh sách ứng dụng, để mở cửa sổ cài đặt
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
# có terminal thì dùng sudo. Bấm nút Cập nhật thì không có, nên hỏi mật khẩu bằng cửa sổ của hệ thống
as_root() {
  if [ "$(id -u)" = 0 ]; then sh "$here/setup.sh" "$@"
  elif (: </dev/tty) 2>/dev/null || ! command -v pkexec >/dev/null; then sudo sh "$here/setup.sh" "$@"
  else pkexec sh "$here/setup.sh" "$@"; fi
}

# GNOME: tự thêm hoặc bớt Vilex trong danh sách bàn phím của người dùng này. Máy khác thì bỏ qua
sources() { gsettings get org.gnome.desktop.input-sources sources 2>/dev/null || true; }
gnome() {
  now=$(sources)
  case "$1$now" in
    them*\'vilex\'*) return 0 ;;
    them*\)\]) new="${now%]}, ('ibus', 'vilex')]" ;;
    them*\[\]) new="[('xkb', 'us'), ('ibus', 'vilex')]" ;;
    # chỉ còn mình Vilex thì để lại bàn phím us, như with_vilex trong register.rs
    bot"[('ibus', 'vilex')]") new="[('xkb', 'us')]" ;;
    bot*\'vilex\'*) new=$(echo "$now" | sed "s/, ('ibus', 'vilex')//; s/('ibus', 'vilex'), //") ;;
    *) return 1 ;;
  esac
  gsettings set org.gnome.desktop.input-sources sources "$new" 2>/dev/null
}

if [ "$1" = "--go" ]; then
  as_root --quyen-go
  gnome bot || true
  # xoá dấu đã thêm bộ gõ (register.rs), để cài lại thì Vilex được thêm lại. Đường dẫn giống config_dir trong config.rs
  config=${XDG_CONFIG_HOME:-${HOME:+$HOME/.config}}
  [ -z "$config" ] || rm -f "$config/vilex/da-them-bo-go" || true
  ibus restart 2>/dev/null || true
  echo "Đã gỡ Vilex."
  exit 0
fi

# bản tải về có sẵn tệp chạy cạnh script, bản mã nguồn thì build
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
