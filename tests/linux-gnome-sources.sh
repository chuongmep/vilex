#!/bin/sh
# setup.sh adds and removes Vilex in the GNOME keyboard list.
# Run: sh tests/linux-gnome-sources.sh. Needs no admin rights and does not touch the real system
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin" "$tmp/run" "$tmp/nha"

# fake gsettings, the list is in a file
cat > "$tmp/bin/gsettings" <<EOF
#!/bin/sh
case \$1 in get) cat "$tmp/ds" ;; set) echo "\$4" > "$tmp/ds" ;; esac
EOF
for name in ibus sudo pkexec; do printf '#!/bin/sh\n' > "$tmp/bin/$name"; done
# vilex is already there, so setup.sh does not build. The admin part calls the setup.sh next to it, so put a file there that does nothing
printf '#!/bin/sh\n' > "$tmp/run/vilex"
chmod +x "$tmp/bin/"* "$tmp/run/vilex"
touch "$tmp/run/vilex.svg"
echo 'exit 0' > "$tmp/run/setup.sh"
cp "$root/desktop/linux/setup.sh" "$tmp/run/thu.sh"

wrong=0
# $1: list before, $2: list expected, $3: --go or empty
check() {
  echo "$1" > "$tmp/ds"
  env -u XDG_CONFIG_HOME HOME="$tmp/nha" PATH="$tmp/bin:$PATH" sh "$tmp/run/thu.sh" $3 >/dev/null
  now=$(cat "$tmp/ds")
  [ "$now" = "$2" ] || { echo "FAILED ${3:-install}: $1 gives $now, should be $2"; wrong=1; }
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
[ $wrong = 0 ] && echo "linux-gnome-sources: all 9 cases passed"
