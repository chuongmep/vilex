#!/bin/sh
# Packages vilex-macos.dmg: it opens to Vilex and the Applications folder, drag Vilex across to install.
# With a Developer ID certificate it signs and sends the app to Apple for notarization, so it opens without a warning:
#   VILEX_KY="Developer ID Application: Name (TEAMID)"  certificate name in the Keychain
#   VILEX_CONG_CHUNG=profile                            profile saved with: xcrun notarytool store-credentials
# Without one the app only gets an ad hoc signature and macOS blocks the first launch (see README)
set -e
cd "$(dirname "$0")/.."
# always build again, so the .dmg never holds an old app after code changes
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
