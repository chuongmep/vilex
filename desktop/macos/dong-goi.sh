#!/bin/sh
# Đóng gói "Vilex.app" chạy được trên cả máy Apple Silicon và Intel
set -e
cd "$(dirname "$0")/.."
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
app="target/Vilex.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp macos/vilex.icns "$app/Contents/Resources/"
lipo -create -output "$app/Contents/MacOS/vilex" target/aarch64-apple-darwin/release/vilex target/x86_64-apple-darwin/release/vilex
cp macos/Info.plist "$app/Contents/Info.plist"
codesign --force --sign - "$app"
echo "$app"
