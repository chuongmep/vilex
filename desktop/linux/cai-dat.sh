#!/bin/sh
# Cài Gõ Thuận cho IBus. Gỡ: ./cai-dat.sh --go
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=""
[ "$(id -u)" = 0 ] || root=sudo

if [ "$1" = "--go" ]; then
  $root rm -f /usr/local/bin/go-thuan /usr/share/ibus/component/go-thuan.xml
  ibus restart 2>/dev/null || true
  echo "Đã gỡ Gõ Thuận."
  exit 0
fi

# bản tải về có sẵn tệp chạy cạnh script, bản mã nguồn thì build
src="$here/go-thuan"
if [ ! -x "$src" ]; then
  (cd "$here/.." && cargo build --release)
  src="$here/../target/release/go-thuan"
fi
$root install -m 755 "$src" /usr/local/bin/go-thuan
/usr/local/bin/go-thuan --xml | $root tee /usr/share/ibus/component/go-thuan.xml >/dev/null
ibus restart 2>/dev/null || true
echo "Đã cài. Mở cài đặt bàn phím, thêm Tiếng Việt (Gõ Thuận). Nếu chưa thấy, hãy đăng xuất rồi đăng nhập lại."
