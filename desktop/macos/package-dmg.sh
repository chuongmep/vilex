#!/bin/sh
# Đóng gói vilex-macos.dmg: mở ra là thấy Vilex và thư mục Applications, kéo Vilex sang là xong.
# Có chứng chỉ Developer ID thì ký và gửi Apple công chứng, để máy mở được ngay không cảnh báo:
#   VILEX_KY="Developer ID Application: Tên (MÃNHÓM)"   tên chứng chỉ trong Keychain
#   VILEX_CONG_CHUNG=hồ-sơ                              hồ sơ đã lưu bằng: xcrun notarytool store-credentials
# Không có thì app chỉ được ký tạm, macOS sẽ chặn lần mở đầu (xem README)
set -e
cd "$(dirname "$0")/.."
# luôn build lại, để .dmg không chứa app cũ sau khi sửa mã
./macos/package-app.sh
app=target/Vilex.app
if [ -n "${VILEX_KY:-}" ]; then
  codesign --force --options runtime --timestamp --sign "$VILEX_KY" "$app"
fi

out=vilex-macos.dmg
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
cp -R "$app" "$stage/"
ln -s /Applications "$stage/Applications"
rm -f "$out"
hdiutil create -volname Vilex -srcfolder "$stage" -fs HFS+ -format UDZO -ov "$out" >/dev/null

if [ -n "${VILEX_KY:-}" ]; then
  codesign --force --timestamp --sign "$VILEX_KY" "$out"
  if [ -n "${VILEX_CONG_CHUNG:-}" ]; then
    xcrun notarytool submit "$out" --keychain-profile "$VILEX_CONG_CHUNG" --wait
    xcrun stapler staple "$out"
  fi
fi
echo "$out"
