#!/bin/sh
# Uninstalling with setup.sh --go must remove the note that the input method was added, so reinstalling adds Vilex again.
# Run: sh tests/linux-uninstall.sh. Needs no admin rights and does not touch the real system
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/run"

# fake gsettings, ibus, sudo and pkexec. The admin part calls the setup.sh next to it, so put a file there that does nothing
for name in gsettings ibus sudo pkexec; do printf '#!/bin/sh\n' > "$tmp/bin/$name"; done
chmod +x "$tmp/bin/"*
echo 'exit 0' > "$tmp/run/setup.sh"
cp "$root/desktop/linux/setup.sh" "$tmp/run/thu.sh"

# $1: case name, $2: config folder, the rest: environment variables
check() {
  name=$1 dir=$2/vilex
  shift 2
  mkdir -p "$dir"
  touch "$dir/da-them-bo-go" "$dir/giu-lai"
  env -u XDG_CONFIG_HOME PATH="$tmp/bin:$PATH" "$@" sh "$tmp/run/thu.sh" --go >/dev/null
  [ ! -e "$dir/da-them-bo-go" ] || { echo "FAILED: $name, the note is still there"; exit 1; }
  [ -e "$dir/giu-lai" ] || { echo "FAILED: $name, another file was lost"; exit 1; }
}
check "default folder" "$tmp/nha a/.config" HOME="$tmp/nha a"
check "empty XDG_CONFIG_HOME" "$tmp/nha b/.config" HOME="$tmp/nha b" XDG_CONFIG_HOME=
check "custom XDG_CONFIG_HOME" "$tmp/cau hinh" HOME="$tmp/nha c" XDG_CONFIG_HOME="$tmp/cau hinh"
echo "linux-uninstall: all 3 cases passed"
