#!/bin/sh
# setup.sh thêm và bớt Vilex trong danh sách bàn phím GNOME.
# Chạy: sh tests/linux-gnome-sources.sh. Không cần quyền quản trị, không đụng tới máy thật
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/run" "$tmp/nha"

# gsettings giả, danh sách nằm trong một tệp
cat > "$tmp/bin/gsettings" <<EOF
#!/bin/sh
case \$1 in get) cat "$tmp/ds" ;; set) echo "\$4" > "$tmp/ds" ;; esac
EOF
for name in ibus sudo pkexec; do printf '#!/bin/sh\n' > "$tmp/bin/$name"; done
# có sẵn vilex nên setup.sh không build. Phần quản trị gọi setup.sh nằm cạnh, nên để đó một tệp không làm gì
printf '#!/bin/sh\n' > "$tmp/run/vilex"
chmod +x "$tmp/bin/"* "$tmp/run/vilex"
touch "$tmp/run/vilex.svg"
echo 'exit 0' > "$tmp/run/setup.sh"
cp "$root/desktop/linux/setup.sh" "$tmp/run/thu.sh"

wrong=0
# $1: danh sách trước, $2: danh sách phải có, $3: --go hoặc trống
check() {
  echo "$1" > "$tmp/ds"
  env -u XDG_CONFIG_HOME HOME="$tmp/nha" PATH="$tmp/bin:$PATH" sh "$tmp/run/thu.sh" $3 >/dev/null
  now=$(cat "$tmp/ds")
  [ "$now" = "$2" ] || { echo "SAI ${3:-cài}: $1 ra $now, phải là $2"; wrong=1; }
}
us="('xkb', 'us')" vn="('xkb', 'vn')" vilex="('ibus', 'vilex')"
check "[$us, $vilex]" "[$us]" --go
check "[$vilex, $us]" "[$us]" --go
check "[$us, $vilex, $vn]" "[$us, $vn]" --go
check "[$vilex]" "[$us]" --go
check "[$us]" "[$us]" --go
check "@a(ss) []" "@a(ss) []" --go
check "[$us]" "[$us, $vilex]"
check "[$us, $vilex]" "[$us, $vilex]"
check "@a(ss) []" "[$us, $vilex]"
[ $wrong = 0 ] && echo "linux-gnome-sources: đúng cả 9 ca"
