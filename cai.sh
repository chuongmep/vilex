#!/bin/sh
# Install or update Vilex on macOS and Linux:
#   curl -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.sh | sh
set -eu
repo=chuongmep/vilex
base="${VILEX_NGUON:-https://github.com/$repo/releases/latest/download}"
die() { echo "$1" >&2; exit 1; }

fetch() {
  # while the repo is private, only accounts with access that are signed in to gh can download
  curl -fsSL "$base/$1" -o "$tmp/$1" 2>/dev/null || gh release download -R "$repo" -p "$1" -D "$tmp" 2>/dev/null || die "Không tải được $1 từ $base"
}

# process numbers of this user's Vilex copies on macOS
running() { ps -xo pid=,comm= | awk '{ pid = $1; sub(/.*\//, ""); sub(/^ *[0-9]+ +/, ""); if ($0 == "vilex") print pid }'; }

# the installing itself is one function, so a download cut off halfway runs nothing
main() {
  case "$(uname -s)-$(uname -m)" in
    # ask the chip itself, because in a Terminal under Rosetta uname -m still says x86_64
    Darwin-*) [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || die "Vilex chỉ chạy trên máy Mac chip Apple (M1 trở lên)."; file=vilex-macos-arm64.tar.gz ;;
    Linux-x86_64) file=vilex-linux-x64.tar.gz ;;
    *) die "Chưa có bản sẵn cho máy này. Hãy build từ mã nguồn: https://github.com/$repo" ;;
  esac
  if [ "$file" = vilex-linux-x64.tar.gz ] && ! command -v ibus >/dev/null; then die "Vilex cần IBus. Hãy cài gói ibus trước, ví dụ: sudo apt install ibus"; fi

  tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
  echo "Đang tải Vilex..."
  fetch SHA256SUMS.txt
  # the name up to beta.5. It changed because the Update button of those versions freezes the Mac, and now it stops here instead
  if [ "$file" = vilex-macos-arm64.tar.gz ] && ! grep -q "$file" "$tmp/SHA256SUMS.txt"; then file=vilex-macos.tar.gz; fi
  fetch "$file"
  want=$(awk -v f="$file" '$2 == f { print $1 }' "$tmp/SHA256SUMS.txt")
  if command -v sha256sum >/dev/null; then got=$(sha256sum "$tmp/$file"); else got=$(shasum -a 256 "$tmp/$file"); fi
  [ -n "$want" ] && [ "${got%% *}" = "$want" ] || die "Tệp tải về không khớp mã kiểm tra, không cài."
  tar -xzf "$tmp/$file" -C "$tmp"

  if [ "$file" = vilex-linux-x64.tar.gz ]; then "$tmp/vilex/setup.sh"; return; fi

  dir=/Applications; [ -w "$dir" ] || { dir="$HOME/Applications"; mkdir -p "$dir"; }
  # stop every copy, also one running from another folder, so that two input methods never run together.
  # Not pkill: the Update button runs this script below Vilex itself, and pkill on macOS skips its own parents.
  # Go on only when all are gone: taking the permission away from a running copy freezes the keyboard and mouse
  n=0; while pids=$(running) && [ -n "$pids" ]; do
    if [ $n -lt 25 ]; then kill $pids; else kill -9 $pids; fi 2>/dev/null || true
    n=$((n + 1)); [ $n -le 50 ] || die "Vilex cũ chưa thoát được. Hãy thoát Vilex rồi thử lại."
    sleep 0.1
  done
  if [ -d "$dir/Vilex.app" ]; then
    # the Accessibility permission belongs to the old build, macOS only asks again once it is removed
    tccutil reset Accessibility io.github.chuongmep.vilex >/dev/null 2>&1 || true
    rm -rf "$dir/Vilex.app"
  fi
  mv "$tmp/Vilex.app" "$dir/"
  open "$dir/Vilex.app"
  echo "Đã cài vào $dir. Làm theo cửa sổ Vilex để cấp quyền là gõ được. Mỗi lần cài bản mới, macOS cần bạn cấp lại quyền."
}
main
