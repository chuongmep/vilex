#!/bin/sh
# Cài Vilex cho IBus. Gỡ: ./cai-dat.sh --go
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=""
[ "$(id -u)" = 0 ] || root=sudo

# GNOME: tự thêm hoặc bớt Vilex trong danh sách bàn phím của người dùng này. Máy khác thì bỏ qua
sources() { gsettings get org.gnome.desktop.input-sources sources 2>/dev/null || true; }
gnome() {
  now=$(sources)
  case "$1$now" in
    them*\'vilex\'*) return 0 ;;
    them*\)\]) new="${now%]}, ('ibus', 'vilex')]" ;;
    bot*\'vilex\'*) new=$(echo "$now" | sed "s/, ('ibus', 'vilex')//; s/('ibus', 'vilex'), //") ;;
    *) return 1 ;;
  esac
  gsettings set org.gnome.desktop.input-sources sources "$new" 2>/dev/null
}

if [ "$1" = "--go" ]; then
  $root rm -f /usr/local/bin/vilex /usr/share/ibus/component/vilex.xml /usr/share/applications/vilex.desktop /usr/share/icons/hicolor/scalable/apps/vilex.svg
  gnome bot || true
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
$root install -m 755 "$src" /usr/local/bin/vilex
/usr/local/bin/vilex --xml | $root tee /usr/share/ibus/component/vilex.xml >/dev/null
# mục Vilex trong danh sách ứng dụng, để mở cửa sổ cài đặt
svg="$here/vilex.svg"
[ -f "$svg" ] || svg="$here/../ui/vilex.svg"
$root install -D -m 644 "$svg" /usr/share/icons/hicolor/scalable/apps/vilex.svg
$root install -d /usr/share/applications
$root tee /usr/share/applications/vilex.desktop >/dev/null <<EOF
[Desktop Entry]
Type=Application
Name=Vilex
Comment=Cài đặt bộ gõ tiếng Việt Vilex
Exec=/usr/local/bin/vilex
Icon=vilex
Categories=Settings;Utility;
EOF
ibus restart 2>/dev/null || true
if gnome them; then
  echo "Đã cài. Nhấn Super+Space để chọn Vilex rồi gõ. Nếu chưa thấy, hãy đăng xuất rồi đăng nhập lại."
else
  echo "Đã cài. Mở cài đặt bàn phím, thêm Tiếng Việt (Vilex). Nếu chưa thấy, hãy đăng xuất rồi đăng nhập lại."
fi
