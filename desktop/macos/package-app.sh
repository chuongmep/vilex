#!/bin/sh
# Packages "Vilex.app" for Macs with an Apple chip (M1 or later). Macs with an Intel chip are not supported
set -e
cd "$(dirname "$0")/.."
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin
app="target/Vilex.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp macos/vilex.icns "$app/Contents/Resources/"
cp target/aarch64-apple-darwin/release/vilex "$app/Contents/MacOS/vilex"
cp macos/Info.plist "$app/Contents/Info.plist"
# hardened runtime: macOS refuses DYLD_INSERT_LIBRARIES and unknown libraries, so nobody can inject code into Vilex to borrow its Accessibility permission
codesign --force --options runtime --sign - "$app"
echo "$app"
