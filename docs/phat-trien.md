# Phát triển Vilex

Tài liệu cho người muốn sửa mã, tự build hoặc đo lại. Cách cài và cách dùng nằm ở [README](../README.md).

## Trong thư mục

| Thư mục | Nội dung |
| --- | --- |
| core | Lõi Rust, không dùng thư viện ngoài. typer.rs là lớp gõ dùng chung cho web và ba hệ máy, engine.rs đoán chữ, syl.rs là luật âm tiết, model.rs đọc mô hình, api.rs là cổng wasm, sim.rs và bin/bench.rs để đo, bin/train.rs để huấn luyện |
| desktop | Bộ gõ cài được cho Windows, macOS và Linux. app.rs là phần chung, windows.rs, macos.rs và linux.rs nối với từng hệ máy, ui.rs và ui/cai-dat.html là cửa sổ |
| cai.sh, cai.ps1 | Bộ cài một dòng lệnh, cũng được nhúng vào ứng dụng cho nút Cập nhật ở desktop/src/update.rs |
| model | ship.bin (mô hình 4 MB), vilex_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| docs | So sánh, mô hình, 30 vấn đề và ảnh |
| paper | Bài nghiên cứu (vilex.tex, vilex.pdf) và mã thí nghiệm |
| page | Trang gõ thử. go.js chỉ là cầu nối tới lõi Rust, app.js lo phần giao diện, en.js là bản tiếng Anh. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra trang web bằng Node. Kiểm tra lớp gõ nằm ở core/tests |
| results | Kết quả đo trên văn bản giữ riêng |

## Tự build bản máy tính

```
cd desktop
cargo build --release      # Windows, Linux. Linux cần gói libibus-1.0-dev
./linux/setup.sh           # Linux: build rồi cài
./macos/dong-goi.sh        # macOS: tạo target/Vilex.app
```

Vì sao làm cách này: hook bàn phím trên Windows và event tap trên macOS chỉ cần một tiến trình. TSF nạp bộ gõ vào từng ứng dụng, nên muốn nhẹ thì phải tách thêm một tiến trình phục vụ, để dành cho bản sau.

## Build lõi và trang web

Mở trang gõ thử trên máy, rồi vào http://localhost:8000:

```
python3 -m http.server 8000 --directory page
```

Đưa trang gõ thử lên Cloudflare, cấu hình ở wrangler.jsonc:

```
npx wrangler deploy
```

Lệnh build wasm và cập nhật trang web nằm ở [docs/mo-hinh.md](mo-hinh.md#vilex_corewasm).

## Kiểm tra

```
(cd core && cargo test)
(cd desktop && cargo test)
echo 'hom nay troi mua ' | desktop/target/release/vilex --thu
cd tests
GO_TEST=/duong/dan/van-ban-do/ node go_thu.mjs
NODE_DIR=/thu-muc-co-jsdom node trang.mjs
```

core/tests/many.rs tự sinh hơn 93.000 ca có đáp án chắc chắn và 12.000 chuỗi phím ngẫu nhiên, chạy khoảng 20 giây cùng các bộ dưới đây. Còn sai 37 ca, đều là chữ có hai cách hiểu, và con số này chỉ được giảm. Thêm 13.297 ca nhập nhằng, như xa có thể là xa, xã hay xá, được đếm riêng. Kết quả trước và sau khi sửa ở [results/nhieu_ca.txt](../results/nhieu_ca.txt).

Cùng tệp đó còn hai bộ câu. Đề nằm ở core/tests/anh_viet.txt và core/tests/cap_do.txt, thêm một dòng là có thêm hàng trăm ca:

- 18.058 câu lẫn Anh Việt, còn sai 98 câu.
- 59.801 ca chia bảy cấp, từ cụm hai tiếng tới đoạn văn hai thứ tiếng có gõ nhầm rồi sửa. Bộ này gồm cả 18.058 câu ở trên. Đúng 99,98% số từ, và bài kiểm tra báo lỗi nếu xuống dưới 99,9%.

core/tests/typing.rs có 81 ca khó, hiện đúng 76. Năm ca còn sai được ghi tên trong bài kiểm tra, không che. Dùng cargo test thường, vì cargo test --release lỗi liên kết khi bật LTO cùng cdylib.

Văn bản để đo và để huấn luyện không nằm trong repo vì giấy phép riêng của từng nguồn.

## Chạy lại thí nghiệm của bài nghiên cứu

```
cd paper/experiments
cargo run --release -- ../../model/ship.bin /duong/dan/van-ban.txt
python3 information.py /duong/dan/vi_full.txt ../../core/src/syl.rs
cd .. && latexmk -pdf vilex.tex
```

van-ban.txt mỗi dòng một câu, không có dấu câu. vi_full.txt lấy từ FrequencyWords, bản 2018. Kết quả đã chạy nằm ở results/ablation_test.txt, ablation_dev.txt và information.txt.

## Cài đặt được lưu ở đâu

Cửa sổ là một tiến trình riêng của cùng tệp chạy, chỉ sống khi đang mở. Cài đặt và các từ bạn đã tự đổi nằm trong thư mục vilex ở %APPDATA%, ~/Library/Application Support hoặc ~/.config.

## Giới hạn đầy đủ

- Mọi số đo là mô phỏng. Chưa có người thật nào gõ thử.
- Bản Windows mới thử trên Wine, bản Linux mới thử với IBus và GTK 3 trên X11. Bản macOS được build chéo từ Linux, ký tạm, và chưa chạy trên máy Mac nào. Việc tự nhường cho bộ gõ Trung, Nhật, Hàn chưa thử với bộ gõ thật.
- Windows và macOS sửa chữ bằng cách xoá lùi rồi gõ lại. Với trình duyệt trong danh sách is_browser ở desktop/src/app.rs, Vilex gõ trước một dấu cách hẹp để phần tự điền biến mất rồi mới xoá, nên cos không còn ra coó. Ô có tự điền ở ứng dụng khác như Excel, terminal, và Notepad mới của Windows 11 vẫn có thể rối chữ. Gặp thì bấm Ctrl+Shift để tắt tạm.
- Trên Windows, bộ gõ không nhận phím trong ứng dụng chạy quyền quản trị, và không biết đâu là ô mật khẩu. Hãy tắt khi gõ mật khẩu. Linux nhận ra ô mật khẩu khi ứng dụng có báo.
- Chưa có bản Fcitx5 và bản iPhone. Bản desktop không gồm tiếng Nhật.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.
