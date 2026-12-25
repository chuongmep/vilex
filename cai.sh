#!/bin/sh
# Cài hoặc cập nhật Vilex trên macOS và Linux:
#   curl -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.sh | sh
set -eu
repo=chuongmep/vilex
base="${VILEX_NGUON:-https://github.com/$repo/releases/latest/download}"
die() { echo "$1" >&2; exit 1; }

# cả script nằm trong một hàm, để tải dở giữa chừng thì không có gì chạy
main() {
  case "$(uname -s)-$(uname -m)" in
    # hỏi thẳng chip, vì Terminal chạy qua Rosetta thì uname -m vẫn báo x86_64
    Darwin-*) [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || die "Vilex chỉ chạy trên máy Mac chip Apple (M1 trở lên)."; file=vilex-macos.tar.gz ;;
    Linux-x86_64) file=vilex-linux-x64.tar.gz ;;
    *) die "Chưa có bản sẵn cho máy này. Hãy build từ mã nguồn: https://github.com/$repo" ;;
  esac
  if [ "$file" = vilex-linux-x64.tar.gz ] && ! command -v ibus >/dev/null; then die "Vilex cần IBus. Hãy cài gói ibus trước, ví dụ: sudo apt install ibus"; fi

  tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
  echo "Đang tải Vilex..."
  for f in "$file" SHA256SUMS.txt; do
    # repo còn riêng tư thì chỉ tài khoản có quyền, đã đăng nhập gh, mới tải được
    curl -fsSL "$base/$f" -o "$tmp/$f" 2>/dev/null || gh release download -R "$repo" -p "$f" -D "$tmp" 2>/dev/null || die "Không tải được $f từ $base"
  done
  want=$(awk -v f="$file" '$2 == f { print $1 }' "$tmp/SHA256SUMS.txt")
  if command -v sha256sum >/dev/null; then got=$(sha256sum "$tmp/$file"); else got=$(shasum -a 256 "$tmp/$file"); fi
  [ -n "$want" ] && [ "${got%% *}" = "$want" ] || die "Tệp tải về không khớp mã kiểm tra, không cài."
  tar -xzf "$tmp/$file" -C "$tmp"

  if [ "$file" = vilex-linux-x64.tar.gz ]; then "$tmp/vilex/setup.sh"; return; fi

  dir=/Applications; [ -w "$dir" ] || { dir="$HOME/Applications"; mkdir -p "$dir"; }
  pkill -x vilex 2>/dev/null || true # kể cả bản đang chạy ở thư mục khác, để không có hai bộ gõ cùng lúc
  if [ -d "$dir/Vilex.app" ]; then
    # quyền Trợ năng gắn với đúng bản cũ, phải xoá thì macOS mới hỏi lại cho bản mới
    tccutil reset Accessibility io.github.chuongmep.vilex >/dev/null 2>&1 || true
    rm -rf "$dir/Vilex.app"
  fi
  mv "$tmp/Vilex.app" "$dir/"
  open "$dir/Vilex.app"
  echo "Đã cài vào $dir. Cho phép Vilex trong mục Trợ năng một lần là gõ được."
}
main
