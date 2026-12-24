#!/bin/sh
# Đóng gói "Go Thuan.app" chạy được trên cả máy Apple Silicon và Intel
set -e
cd "$(dirname "$0")/.."
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
app="target/Go Thuan.app"
mkdir -p "$app/Contents/MacOS"
lipo -create -output "$app/Contents/MacOS/go-thuan" target/aarch64-apple-darwin/release/go-thuan target/x86_64-apple-darwin/release/go-thuan
cp macos/Info.plist "$app/Contents/Info.plist"
codesign --force --sign - "$app"
echo "$app"
