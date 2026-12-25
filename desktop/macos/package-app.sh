#!/bin/sh
# Đóng gói "Vilex.app" cho máy Mac chip Apple (M1 trở lên). Máy Mac chip Intel không được hỗ trợ
set -e
cd "$(dirname "$0")/.."
rustup target add aarch64-apple-darwin
cargo build --release --target aarch64-apple-darwin
app="target/Vilex.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp macos/vilex.icns "$app/Contents/Resources/"
cp target/aarch64-apple-darwin/release/vilex "$app/Contents/MacOS/vilex"
cp macos/Info.plist "$app/Contents/Info.plist"
# hardened runtime: macOS không nhận DYLD_INSERT_LIBRARIES hay thư viện lạ, để không ai chèn mã vào Vilex mà mượn quyền Trợ năng
codesign --force --options runtime --sign - "$app"
echo "$app"
