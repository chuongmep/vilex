# Vilex

Bản thử một kiểu gõ tiếng Việt: gõ Telex, VNI hay trộn cả hai, thiếu dấu mũ thì máy tự bù theo câu, tiếng Anh không cần chuyển chế độ, sai thì chạm Shift để đổi từ vừa gõ.

## Tài liệu

| Tệp | Nội dung |
| --- | --- |
| [docs/so-sanh.md](docs/so-sanh.md) | So với Telex và VNI: tỷ lệ đúng, số phím, cái nào tốt cái nào chưa |
| [docs/mo-hinh.md](docs/mo-hinh.md) | Từng tệp trong thư mục model lấy từ đâu, đào tạo ra sao, tạo lại thế nào |
| [docs/30-van-de.md](docs/30-van-de.md) | 30 vấn đề của Telex và VNI, bằng chứng, và Vilex đã giải quyết tới đâu |

Tóm tắt so sánh, tỷ lệ từ ra đúng khi máy mô phỏng:

| Kiểu gõ | Câu tiếng Anh | Câu trộn Việt Anh | Tin nhắn |
| --- | --- | --- | --- |
| Telex có kiểm tra âm tiết | 86,56% | 95,11% | 99,82% |
| VNI | 100% | 100% | 99,98% |
| Vilex, đủ dấu kiểu Telex | 99,75% | 99,47% | 99,72% |
| Vilex, bỏ dấu mũ | 99,75% | 98,16% | 95,08% |

Mở trang gõ thử trên máy, rồi vào http://localhost:8000:

```
python3 -m http.server 8000 --directory page
```

## Trong thư mục

| Thư mục | Nội dung |
| --- | --- |
| core | Lõi Rust, không dùng thư viện ngoài. typer.rs là lớp gõ dùng chung cho web và ba hệ máy, engine.rs đoán chữ, syl.rs là luật âm tiết, model.rs đọc mô hình, api.rs là cổng wasm, sim.rs và bin/bench.rs để đo, bin/train.rs để huấn luyện |
| desktop | Bộ gõ cài được cho Windows, macOS và Linux. app.rs là phần chung, windows.rs, macos.rs và linux.rs nối với từng hệ máy |
| model | ship.bin (mô hình 4 MB), vilex_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| docs | So sánh, mô hình và bản nghiên cứu |
| page | Trang gõ thử. go.js chỉ là cầu nối tới lõi Rust, app.js lo phần giao diện. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra trang web bằng Node. Kiểm tra lớp gõ nằm ở core/tests |
| results | Kết quả đo trên văn bản giữ riêng |

## Dùng trên máy tính

Một tệp chạy khoảng 4,5 MB, đã gồm mô hình. Không cần mạng, không gửi gì đi.

| Hệ máy | Cài | Ghi chú |
| --- | --- | --- |
| Windows | Mở vilex.exe | Biểu tượng V ở khay. Bấm trái để bật tắt, bấm phải để mở trình đơn |
| macOS 11 trở lên | Mở Vilex.app, cấp quyền Trợ năng | Chữ V trên thanh trình đơn. Bản này chưa ký với Apple nên lần đầu phải cho phép trong phần Quyền riêng tư và bảo mật |
| Linux có IBus | Chạy cai-dat.sh, rồi thêm Tiếng Việt (Vilex) trong cài đặt bàn phím | Đã thử trên X11, chưa thử trên Wayland. Gỡ bằng cai-dat.sh --go |

Khi GitHub Actions chạy được, tệp cho cả ba hệ máy nằm ở mục Artifacts của mỗi lần chạy. Tự build:

```
cd desktop
cargo build --release      # Windows, Linux. Linux cần gói libibus-1.0-dev
./linux/cai-dat.sh         # Linux: build rồi cài
./macos/dong-goi.sh        # macOS: tạo target/Vilex.app
```

| Phím | Việc |
| --- | --- |
| Chạm Shift | Đổi từ vừa gõ sang cách hiểu kế tiếp. Có thể chuyển sang phím Ctrl trong trình đơn |
| Ctrl+Shift | Bật tắt |

Cài đặt và các từ bạn đã tự đổi nằm trong thư mục vilex ở %APPDATA%, ~/Library/Application Support hoặc ~/.config.

Vì sao làm cách này: hook bàn phím trên Windows và event tap trên macOS chỉ cần một tiến trình. TSF nạp bộ gõ vào từng ứng dụng, nên muốn nhẹ thì phải tách thêm một tiến trình phục vụ, để dành cho bản sau.

## Build lõi và trang web

Đưa trang gõ thử lên Cloudflare, cấu hình ở wrangler.jsonc:

```
npx wrangler deploy
```

Lệnh build wasm và cập nhật trang web nằm ở [docs/mo-hinh.md](docs/mo-hinh.md#vilex_corewasm).

## Kiểm tra

```
(cd core && cargo test)
(cd desktop && cargo test)
echo 'hom nay troi mua ' | desktop/target/release/vilex --thu
cd tests
GO_TEST=/duong/dan/van-ban-do/ node go_thu.mjs
NODE_DIR=/thu-muc-co-jsdom node trang.mjs
```

core/tests/typing.rs có 81 ca khó, hiện đúng 74. Bảy ca còn sai được ghi tên trong bài kiểm tra, không che. Dùng cargo test thường, vì cargo test --release lỗi liên kết khi bật LTO cùng cdylib.

Văn bản để đo và để huấn luyện không nằm trong repo vì giấy phép riêng của từng nguồn.

## Giới hạn

- Mọi số đo là mô phỏng. Chưa có người thật nào gõ thử.
- Bản Windows mới thử trên Wine, bản Linux mới thử với IBus và GTK 3 trên X11. Bản macOS mới qua bước kiểm tra kiểu của trình biên dịch, chưa build và chưa chạy trên máy Mac nào.
- Windows và macOS sửa chữ bằng cách xoá lùi rồi gõ lại. Ô địa chỉ trình duyệt có tự điền, terminal, và Notepad mới của Windows 11 có thể rối chữ. Gặp thì bấm Ctrl+Shift để tắt tạm.
- Trên Windows, bộ gõ không nhận phím trong ứng dụng chạy quyền quản trị, và không biết đâu là ô mật khẩu. Hãy tắt khi gõ mật khẩu. Linux nhận ra ô mật khẩu khi ứng dụng có báo.
- Chưa có bản Fcitx5 và bản iPhone. Bản desktop không gồm tiếng Nhật.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.
