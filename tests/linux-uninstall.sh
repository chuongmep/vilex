#!/bin/sh
# Gỡ bằng setup.sh --go phải xoá dấu đã thêm bộ gõ, để cài lại thì Vilex được thêm lại.
# Chạy: sh tests/linux-uninstall.sh. Không cần quyền quản trị, không đụng tới máy thật
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/run"

# gsettings, ibus, sudo và pkexec giả. Phần quản trị gọi setup.sh nằm cạnh, nên để đó một tệp không làm gì
for name in gsettings ibus sudo pkexec; do printf '#!/bin/sh\n' > "$tmp/bin/$name"; done
chmod +x "$tmp/bin/"*
echo 'exit 0' > "$tmp/run/setup.sh"
cp "$root/desktop/linux/setup.sh" "$tmp/run/thu.sh"

# $1: tên ca, $2: thư mục cấu hình, còn lại: biến môi trường
check() {
  name=$1 dir=$2/vilex
  shift 2
  mkdir -p "$dir"
  touch "$dir/da-them-bo-go" "$dir/giu-lai"
  env -u XDG_CONFIG_HOME PATH="$tmp/bin:$PATH" "$@" sh "$tmp/run/thu.sh" --go >/dev/null
  [ ! -e "$dir/da-them-bo-go" ] || { echo "SAI: $name, dấu vẫn còn"; exit 1; }
  [ -e "$dir/giu-lai" ] || { echo "SAI: $name, mất tệp khác"; exit 1; }
}
check "thư mục mặc định" "$tmp/nha a/.config" HOME="$tmp/nha a"
check "XDG_CONFIG_HOME rỗng" "$tmp/nha b/.config" HOME="$tmp/nha b" XDG_CONFIG_HOME=
check "XDG_CONFIG_HOME riêng" "$tmp/cau hinh" HOME="$tmp/nha c" XDG_CONFIG_HOME="$tmp/cau hinh"
echo "linux-uninstall: đúng cả 3 ca"
