#!/bin/sh
# Cài Vilex cho IBus. Gỡ: ./cai-dat.sh --go
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=""
[ "$(id -u)" = 0 ] || root=sudo

if [ "$1" = "--go" ]; then
  $root rm -f /usr/local/bin/vilex /usr/share/ibus/component/vilex.xml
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
ibus restart 2>/dev/null || true
echo "Đã cài. Mở cài đặt bàn phím, thêm Tiếng Việt (Vilex). Nếu chưa thấy, hãy đăng xuất rồi đăng nhập lại."
