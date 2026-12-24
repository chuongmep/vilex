# Gõ Thuận (tên tạm)

Bản thử một kiểu gõ tiếng Việt: gõ Telex, VNI hay trộn cả hai, thiếu dấu mũ thì máy tự bù theo câu, tiếng Anh không cần chuyển chế độ, sai thì chạm Shift để đổi từ vừa gõ.

Trang gõ thử: https://claude.ai/artifact/Sapfnbe8uNXAY43tjRkPaR
Bản nghiên cứu 30 vấn đề: https://claude.ai/artifact/Awkz66MCyRwBKyKbKBsvbp

## Trong thư mục

| Thư mục | Nội dung |
| --- | --- |
| core | Lõi Rust, không dùng thư viện ngoài. engine.rs đoán chữ, syl.rs là luật âm tiết, model.rs đọc mô hình, api.rs là cổng wasm, sim.rs và bin/bench.rs để đo, bin/train.rs để huấn luyện |
| model | ship.bin (mô hình 4 MB), go_thuan_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| page | Trang gõ thử. go.js là lớp gõ, dùng lại được cho ứng dụng khác. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra bằng Node |
| results | Kết quả đo trên văn bản giữ riêng |

## Build

```
cd core
cargo build --release
cargo build --release --lib --target wasm32-unknown-unknown
base64 -w0 target/wasm32-unknown-unknown/release/go_thuan_core.wasm > ../page/loi.txt
base64 -w0 ../model/ship.bin > ../page/mo-hinh.txt
```

## Kiểm tra

```
cd tests
node pha.mjs
node thu.mjs
GO_TEST=/duong/dan/van-ban-do/ node go_thu.mjs
NODE_DIR=/thu-muc-co-jsdom node trang.mjs
```

pha.mjs có 81 ca khó, hiện đúng 74. Bảy ca còn sai được in ra và để nguyên, không che.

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
- Chưa cài được vào Windows, macOS, Linux hay iPhone. Đây là lõi và trang thử.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.
