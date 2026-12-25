#!/bin/sh
# Packages vilex-linux-x64.deb. On Ubuntu, Debian, Mint: double-click the file, the software manager opens, click Install.
# On the first launch of Vilex, or the first login after installing, Vilex adds itself to the GNOME keyboard list.
# Same paths as setup.sh, so that the Update button and the uninstall command of setup.sh still work
set -e
cd "$(dirname "$0")/.."
[ -x target/release/vilex ] || cargo build --release
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1 | sed 's/-/~/') # 0.1.0-beta.1 becomes 0.1.0~beta.1, so that the final 0.1.0 counts as newer
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"

install -D -m 755 target/release/vilex "$root/usr/local/bin/vilex"
install -D -m 644 ui/vilex.svg "$root/usr/share/icons/hicolor/scalable/apps/vilex.svg"
install -d "$root/usr/share/applications" "$root/etc/xdg/autostart" "$root/DEBIAN"
cat > "$root/usr/share/applications/vilex.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Vilex
Comment=Cài đặt bộ gõ tiếng Việt Vilex
Exec=/usr/local/bin/vilex
Icon=vilex
Categories=Settings;Utility;
EOF
cat > "$root/etc/xdg/autostart/vilex-dang-ky.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Vilex
Comment=Thêm Vilex vào danh sách bàn phím, một lần
Exec=/usr/local/bin/vilex --dang-ky
NoDisplay=true
OnlyShowIn=GNOME;Unity;
X-GNOME-Autostart-Phase=Applications
EOF
chmod 644 "$root/usr/share/applications/vilex.desktop" "$root/etc/xdg/autostart/vilex-dang-ky.desktop"

cat > "$root/DEBIAN/control" <<EOF
Package: vilex
Version: $ver
Section: utils
Priority: optional
Architecture: amd64
Depends: ibus, libibus-1.0-5, libc6
Maintainer: chuongmep <https://github.com/chuongmep/vilex>
Homepage: https://github.com/chuongmep/vilex
Description: Bộ gõ tiếng Việt Telex, VNI và tiếng Anh cùng lúc
 Vilex là một engine IBus. Gõ đủ dấu thì ra tiếng Việt, câu tiếng Anh thì giữ nguyên.
 Đoán sai thì chạm Shift để đổi từ đó. Mọi thứ chạy trên máy, không gửi gì ra ngoài.
EOF
# the IBus component file holds the path of the executable, so create it once the executable is in place
cat > "$root/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = configure ]; then
  mkdir -p /usr/share/ibus/component
  /usr/local/bin/vilex --xml > /usr/share/ibus/component/vilex.xml
  chmod 644 /usr/share/ibus/component/vilex.xml
fi
EOF
cat > "$root/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = remove ] || [ "$1" = purge ]; then rm -f /usr/share/ibus/component/vilex.xml; fi
EOF
chmod 755 "$root/DEBIAN/postinst" "$root/DEBIAN/postrm"

out=vilex-linux-x64.deb
dpkg-deb --root-owner-group --build "$root" "$out" >/dev/null
echo "$out"
