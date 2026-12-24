<div align="center">

<img src="desktop/ui/vilex.svg" width="88" alt="Biểu tượng Vilex">

# Vilex

**Gõ tiếng Việt bằng Telex, VNI hay trộn cả hai, xen tiếng Anh mà không cần chuyển chế độ**

[![License: MIT](docs/anh/badge/license.svg)](LICENSE)
[![Paper: PDF](docs/anh/badge/paper.svg)](paper/vilex.pdf)
[![Version 0.1.0](docs/anh/badge/version.svg)](desktop/Cargo.toml)
[![Rust](docs/anh/badge/rust.svg)](core)
[![Dependencies: 0](docs/anh/badge/dependencies.svg)](core/Cargo.toml)
[![Model: 4 MB](docs/anh/badge/model.svg)](docs/mo-hinh.md)
[![Platforms](docs/anh/badge/platform.svg)](#cài-trên-máy-tính)

[Cài đặt](#cài-trên-máy-tính) | [Cách dùng](#dùng) | [So với Telex và VNI](docs/so-sanh.md) | [Bài nghiên cứu](paper/vilex.pdf)

<img src="docs/anh/cua-so.png" width="900" alt="Cửa sổ Vilex mở rộng và thu nhỏ">

</div>

Thiếu dấu mũ thì máy tự bù theo câu. Máy hiểu sai từ nào, chạm Shift để đổi từ đó. Mọi thứ chạy trên máy bạn, không gửi gì ra ngoài.

| Bạn gõ | Vilex ra |
| --- | --- |
| `tooi vuwaf push code leen server` | tôi vừa push code lên server |
| `to6i ye6u tie6ng1 vie6t5` | tôi yêu tiếng việt |
| `toi dang hocj cachs gox nhanh` | tôi đang học cách gõ nhanh |

## Xem trước

Tạm dừng để dùng bộ gõ khác, giao diện tiếng Anh, và nền tối:

<img src="docs/anh/trang-thai.png" width="900" alt="Vilex khi tạm dừng, bản tiếng Anh và nền tối">

Trang gõ thử trên web, chạy ngay trong trình duyệt:

<img src="docs/anh/trang-web.png" width="900" alt="Trang gõ thử Vilex">

## Tài liệu

| Tệp | Nội dung |
| --- | --- |
| [paper/vilex.pdf](paper/vilex.pdf) | Bài nghiên cứu bằng tiếng Anh: mô hình, thí nghiệm, giới hạn |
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
| desktop | Bộ gõ cài được cho Windows, macOS và Linux. app.rs là phần chung, windows.rs, macos.rs và linux.rs nối với từng hệ máy, ui.rs và ui/cai-dat.html là cửa sổ |
| cai.sh, cai.ps1 | Bộ cài một dòng lệnh |
| model | ship.bin (mô hình 4 MB), vilex_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| docs | So sánh, mô hình, 30 vấn đề và ảnh |
| paper | Bài nghiên cứu (vilex.tex, vilex.pdf) và mã thí nghiệm |
| page | Trang gõ thử. go.js chỉ là cầu nối tới lõi Rust, app.js lo phần giao diện, en.js là bản tiếng Anh. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra trang web bằng Node. Kiểm tra lớp gõ nằm ở core/tests |
| results | Kết quả đo trên văn bản giữ riêng |

## Cài trên máy tính

macOS và Linux:

```
curl -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.sh | sh
```

Windows 10 trở lên, trong cmd hoặc PowerShell:

```
curl.exe -fsSL https://raw.githubusercontent.com/chuongmep/vilex/main/cai.ps1 | powershell -NoProfile -Command -
```

Cài xong Vilex tự mở và gõ được ngay. Chạy lại lệnh trên để cập nhật. Hai lệnh này chỉ chạy cho mọi người khi repo để công khai. Khi repo còn riêng tư, hãy tải tệp ở trang Releases.

| Hệ máy | Việc phải làm một lần | Gỡ |
| --- | --- | --- |
| Windows | Không có | Thoát Vilex, xoá thư mục %LOCALAPPDATA%\Programs\Vilex |
| macOS 11 trở lên | Bấm nút Cho phép trong cửa sổ Vilex, bật Vilex trong mục Trợ năng | Thoát Vilex, xoá Vilex.app |
| Linux có IBus | GNOME: nhấn Super+Space để chọn Vilex. Máy khác: thêm Tiếng Việt (Vilex) trong cài đặt bàn phím | Chạy cai-dat.sh --go trong gói tải về |

Một tệp chạy khoảng 4,6 MB, đã gồm mô hình và giao diện. Không cần mạng, không gửi gì đi.

## Dùng

| Thao tác | Việc |
| --- | --- |
| Chạm Shift | Đổi từ vừa gõ sang cách hiểu kế tiếp. Có thể chuyển sang phím Ctrl |
| Ctrl+Shift | Bật tắt |
| Bấm biểu tượng V | Windows: bấm để bật tắt, bấm đúp để mở cửa sổ, bấm phải để mở trình đơn. macOS và Linux: mở trình đơn |
| Đóng cửa sổ | Vilex vẫn chạy ở khay hoặc thanh trình đơn |
| Tạm dừng | Vilex không nhận phím nào nữa, kể cả Shift và Ctrl+Shift, để bạn dùng bộ gõ khác của máy. Mở lại Vilex thì hết tạm dừng |

Khi máy chuyển sang bộ gõ Trung, Nhật, Hàn, Vilex tự nhường và tự trở lại khi bạn chuyển về, không cần bấm Tạm dừng.

Cửa sổ và trình đơn có tiếng Việt và tiếng Anh, đổi ở góc trên của cửa sổ.

Cửa sổ là một tiến trình riêng của cùng tệp chạy, chỉ sống khi đang mở. Cài đặt và các từ bạn đã tự đổi nằm trong thư mục vilex ở %APPDATA%, ~/Library/Application Support hoặc ~/.config.

## Tự build bản máy tính

```
cd desktop
cargo build --release      # Windows, Linux. Linux cần gói libibus-1.0-dev
./linux/cai-dat.sh         # Linux: build rồi cài
./macos/dong-goi.sh        # macOS: tạo target/Vilex.app
```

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

## Chạy lại thí nghiệm của bài nghiên cứu

```
cd paper/experiments
cargo run --release -- ../../model/ship.bin /duong/dan/van-ban.txt
python3 information.py /duong/dan/vi_full.txt ../../core/src/syl.rs
cd .. && latexmk -pdf vilex.tex
```

van-ban.txt mỗi dòng một câu, không có dấu câu. vi_full.txt lấy từ FrequencyWords, bản 2018. Kết quả đã chạy nằm ở results/ablation_test.txt, ablation_dev.txt và information.txt.

## Giới hạn

- Mọi số đo là mô phỏng. Chưa có người thật nào gõ thử.
- Bản Windows mới thử trên Wine, bản Linux mới thử với IBus và GTK 3 trên X11. Bản macOS được build chéo từ Linux, ký tạm, và chưa chạy trên máy Mac nào. Việc tự nhường cho bộ gõ Trung, Nhật, Hàn chưa thử với bộ gõ thật.
- Windows và macOS sửa chữ bằng cách xoá lùi rồi gõ lại. Ô địa chỉ trình duyệt có tự điền, terminal, và Notepad mới của Windows 11 có thể rối chữ. Gặp thì bấm Ctrl+Shift để tắt tạm.
- Trên Windows, bộ gõ không nhận phím trong ứng dụng chạy quyền quản trị, và không biết đâu là ô mật khẩu. Hãy tắt khi gõ mật khẩu. Linux nhận ra ô mật khẩu khi ứng dụng có báo.
- Chưa có bản Fcitx5 và bản iPhone. Bản desktop không gồm tiếng Nhật.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.

## Giấy phép

Mã nguồn theo giấy phép [MIT](LICENSE). Ai cũng được sao chép, sửa, phân phối và dùng miễn phí, kể cả cho mục đích thương mại, chỉ cần giữ dòng bản quyền.

Vài phần đi kèm có giấy phép riêng, cũng dùng miễn phí:

| Phần | Giấy phép |
| --- | --- |
| Mô hình model/ship.bin | CC BY-SA 4.0, cần ghi nguồn, xem [docs/mo-hinh.md](docs/mo-hinh.md) |
| Từ điển Nhật trên trang gõ thử | [BSD của Mozc và IPAdic](GIAY-PHEP-MOZC-IPADIC.txt) |
| Phông Be Vietnam Pro | [SIL OFL](desktop/ui/OFL.txt) |

## Liên hệ

Copyright 2026 [@chuongmep](https://github.com/chuongmep). Liên hệ: chuongpqvn@gmail.com
