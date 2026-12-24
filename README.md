# Gõ Thuận (tên tạm)

Bản thử một kiểu gõ tiếng Việt: gõ Telex, VNI hay trộn cả hai, thiếu dấu mũ thì máy tự bù theo câu, tiếng Anh không cần chuyển chế độ, sai thì chạm Shift để đổi từ vừa gõ.

Trang gõ thử: https://claude.ai/artifact/Sapfnbe8uNXAY43tjRkPaR
Bản nghiên cứu 30 vấn đề: https://claude.ai/artifact/Awkz66MCyRwBKyKbKBsvbp

## Trong thư mục

| Thư mục | Nội dung |
| --- | --- |
| core | Lõi Rust, không dùng thư viện ngoài. typer.rs là lớp gõ dùng chung cho web và ba hệ máy, engine.rs đoán chữ, syl.rs là luật âm tiết, model.rs đọc mô hình, api.rs là cổng wasm, sim.rs và bin/bench.rs để đo, bin/train.rs để huấn luyện |
| desktop | Bộ gõ cài được cho Windows, macOS và Linux. app.rs là phần chung, windows.rs, macos.rs và linux.rs nối với từng hệ máy |
| model | ship.bin (mô hình 4 MB), go_thuan_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| page | Trang gõ thử. go.js chỉ là cầu nối tới lõi Rust, app.js lo phần giao diện. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra trang web bằng Node. Kiểm tra lớp gõ nằm ở core/tests |
| results | Kết quả đo trên văn bản giữ riêng |

## Dùng trên máy tính

Một tệp chạy khoảng 4,5 MB, đã gồm mô hình. Không cần mạng, không gửi gì đi.

| Hệ máy | Cài | Ghi chú |
| --- | --- | --- |
| Windows | Mở go-thuan.exe | Biểu tượng V ở khay. Bấm trái để bật tắt, bấm phải để mở trình đơn |
| macOS 11 trở lên | Mở Go Thuan.app, cấp quyền Trợ năng | Chữ V trên thanh trình đơn. Bản này chưa ký với Apple nên lần đầu phải cho phép trong phần Quyền riêng tư và bảo mật |
| Linux có IBus | Chạy cai-dat.sh, rồi thêm Tiếng Việt (Gõ Thuận) trong cài đặt bàn phím | Chạy trên cả X11 lẫn Wayland. Gỡ bằng cai-dat.sh --go |

Khi GitHub Actions chạy được, tệp cho cả ba hệ máy nằm ở mục Artifacts của mỗi lần chạy. Tự build:

```
cd desktop
cargo build --release      # Windows, Linux. Linux cần gói libibus-1.0-dev
./linux/cai-dat.sh         # Linux: build rồi cài
./macos/dong-goi.sh        # macOS: tạo target/Go Thuan.app
```

| Phím | Việc |
| --- | --- |
| Chạm Shift | Đổi từ vừa gõ sang cách hiểu kế tiếp. Có thể chuyển sang phím Ctrl trong trình đơn |
| Ctrl+Shift | Bật tắt |

Cài đặt và các từ bạn đã tự đổi nằm trong thư mục go-thuan ở %APPDATA%, ~/Library/Application Support hoặc ~/.config.

Vì sao làm cách này: hook bàn phím trên Windows và event tap trên macOS chỉ cần một tiến trình. TSF nạp bộ gõ vào từng ứng dụng, nên muốn nhẹ thì phải tách thêm một tiến trình phục vụ, để dành cho bản sau.

## Build lõi và trang web

```
cd core
cargo build --release
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/go_thuan_core.wasm ../model/
base64 -w0 ../model/go_thuan_core.wasm > ../page/loi.txt
base64 -w0 ../model/ship.bin > ../page/mo-hinh.txt
```

## Kiểm tra

```
(cd core && cargo test)
(cd desktop && cargo test)
echo 'hom nay troi mua ' | desktop/target/release/go-thuan --thu
cd tests
GO_TEST=/duong/dan/van-ban-do/ node go_thu.mjs
NODE_DIR=/thu-muc-co-jsdom node trang.mjs
```

core/tests/typing.rs có 81 ca khó, hiện đúng 74. Bảy ca còn sai được ghi tên trong bài kiểm tra, không che. Dùng cargo test thường, vì cargo test --release lỗi liên kết khi bật LTO cùng cdylib.

Đo lại bằng: `MAX=100000 ./target/release/bench ../model/ship.bin Telex,Vni,Tone,Bare,Mixed <các tệp văn bản>`

Văn bản để đo và văn bản để huấn luyện không nằm trong thư mục này vì giấy phép riêng của từng nguồn.

## Giấy phép dữ liệu

| Dữ liệu | Dùng để | Giấy phép |
| --- | --- | --- |
| viwik18, Wikipedia tiếng Việt | huấn luyện mô hình | CC BY-SA |
| FrequencyWords, tần suất phụ đề | huấn luyện mô hình | CC BY-SA 4.0 |
| wordfreq | huấn luyện mô hình | CC BY-SA 4.0 |
| Từ điển Mozc | gõ tiếng Nhật, tuỳ chọn | BSD, kèm giấy phép IPAdic, xem GIAY-PHEP-MOZC-IPADIC.txt |
| Tatoeba | chỉ để đo | CC BY 2.0 FR |
| ViLexNorm | chỉ để đo | CC BY-NC-SA |

Mô hình ship.bin không dùng dữ liệu cấm thương mại. Khi phát hành phải ghi nguồn, và phần mô hình nên giữ CC BY-SA. Chưa có luật sư nào xem phần này.

## Giới hạn

- Mọi số đo là mô phỏng. Chưa có người thật nào gõ thử.
- Bản Windows mới thử trên Wine, bản Linux mới thử với IBus và GTK 3 trên X11. Bản macOS mới qua bước kiểm tra kiểu của trình biên dịch, chưa build và chưa chạy trên máy Mac nào.
- Windows và macOS sửa chữ bằng cách xoá lùi rồi gõ lại. Ô địa chỉ trình duyệt có tự điền, terminal, và Notepad mới của Windows 11 có thể rối chữ. Gặp thì bấm Ctrl+Shift để tắt tạm.
- Trên Windows, bộ gõ không nhận phím trong ứng dụng chạy quyền quản trị, và không biết đâu là ô mật khẩu. Hãy tắt khi gõ mật khẩu. Linux nhận ra ô mật khẩu khi ứng dụng có báo.
- Chưa có bản Fcitx5 và bản iPhone. Bản desktop không gồm tiếng Nhật.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.
