# Các tệp trong thư mục model

Dự án có hai loại tệp trong model: dữ liệu đã huấn luyện (ship.bin) và lõi Rust đã build ra wasm. Mọi thứ do dự án tự tạo từ dữ liệu mở, không tải mô hình có sẵn, không gọi dịch vụ AI nào khi gõ.

| Tệp | Là gì | Từ đâu ra | Ai dùng | Tạo lại được không |
| --- | --- | --- | --- | --- |
| ship.bin (4 MB) | Mô hình đoán chữ | Huấn luyện bằng core/src/bin/train.rs | Desktop và trang web | Được nếu có dữ liệu, nhưng có thể không giống hệt |
| vilex_core.wasm (242 KB) | Lõi gõ cho trình duyệt | Build từ thư mục core | Trang web và tests | Được, bản build lại giống từng byte |
| nhat-loi-cu.wasm (230 KB) | Lõi của bản thử trước, có tiếng Nhật, Gõ Tâm và Gõ Kết | Build từ mã Rust cũ | Gõ tiếng Nhật trên trang web, và tests/ung_vien.mjs | Chưa, mã nguồn cũ không có trong repo |

Trang web không đọc thẳng thư mục model mà đọc bản base64 trong page:

| Tệp trong page | Bản gốc |
| --- | --- |
| mo-hinh.txt | model/ship.bin |
| loi.txt | model/vilex_core.wasm |
| nhat-loi.txt | model/nhat-loi-cu.wasm |
| nhat-tu-dien.txt | Từ điển tiếng Nhật 5,9 MB, chỉ có trong page. Dựng từ dữ liệu Mozc ở bản thử trước, mã dựng không có trong repo |

## ship.bin

Đây là mô hình thống kê đếm bộ ba âm tiết (trigram), không phải mạng nơ ron. Bên trong có:

| Phần | Số lượng |
| --- | --- |
| Âm tiết tiếng Việt, kèm tần suất | 6.895 |
| Từ nước ngoài hay gặp trong văn bản tiếng Việt | 6.000 |
| Cặp hai âm tiết | 400.000 |
| Bộ ba âm tiết | 650.000 |
| Từ tiếng Anh, kèm tần suất | 40.000 |
| Bộ ba chữ cái, để chấm từ Anh lạ | 19.683 ô |

### Nguồn dữ liệu

| Nguồn | Dùng để | Giấy phép |
| --- | --- | --- |
| [viwik18](https://github.com/NTT123/viwik18), Wikipedia tiếng Việt tháng 8 năm 2018 | đếm âm tiết, cặp, bộ ba | CC BY-SA, theo Wikipedia |
| [FrequencyWords](https://github.com/hermitdave/FrequencyWords), phụ đề OpenSubtitles | tần suất văn nói | CC BY-SA 4.0 |
| [wordfreq](https://github.com/rspeer/wordfreq) | tần suất tiếng Việt và tiếng Anh | CC BY-SA 4.0 |

Cần xác nhận: train.rs có thể đọc thêm tệp lời nói talk.txt. Repo không ghi tệp này có được dùng cho ship.bin không, và lấy từ đâu. Theo ghi chép của dự án, ship.bin không dùng dữ liệu cấm thương mại. Nên làm rõ trước khi bán sản phẩm.

### Các bước đào tạo

1. Đọc Wikipedia, cắt đoạn, bỏ các dãy chữ số đã đổi thành lời đọc.
2. Lập từ vựng: âm tiết hợp luật có ít nhất 12 lần, hoặc 40 lần trong phụ đề, hoặc có trong wordfreq. Thêm 6.000 từ nước ngoài hay gặp nhất.
3. Đếm âm tiết đơn, cặp và bộ ba liền nhau.
4. Trộn tần suất đơn: 30% Wikipedia, 45% phụ đề, 25% wordfreq, để bớt giọng bách khoa.
5. Tỉa: cặp gặp dưới 2 lần và bộ ba dưới 3 lần bị bỏ, rồi chỉ giữ những mục giúp đoán tốt hơn nhiều nhất.
6. Nén: mỗi xác suất 1 byte, mỗi khoá 2 byte. Đôi khi hai khoá có thể trùng, đổi lại tệp nhỏ.
7. Chỉnh tham số của lõi bằng tune.rs trên tập dev. Tham số nằm trong core/src/engine/params.rs, không nằm trong ship.bin.

### Khi gõ

Lõi lập các cách hiểu cho chuỗi phím, chấm từng cách theo hai từ đứng trước, thói quen gõ và khả năng đang viết tiếng Anh, rồi chọn cách có tổng điểm tốt nhất. Khi bạn chạm Shift đổi từ, lựa chọn được nhớ trên máy, mô hình không học lại.

### Huấn luyện lại

Dữ liệu không có trong repo vì giấy phép riêng của từng nguồn. Chuẩn bị một thư mục gồm:

| Tệp | Nội dung mỗi dòng |
| --- | --- |
| wiki/ | các tệp trong thư mục dataset của viwik18 |
| vi_sub.txt | từ, dấu cách, số lần (FrequencyWords) |
| vi_wf.txt | từ, dấu tab, tần suất (wordfreq tiếng Việt) |
| en_wf.txt | từ chữ thường a tới z, dấu tab, tần suất (wordfreq tiếng Anh) |
| talk.txt | không bắt buộc, một câu lời nói |

```
cd core
cargo build --release
./target/release/train /duong/dan/du-lieu moi.bin 400000 650000 1
./target/release/tune moi.bin 600 300 /duong/dan/cac-tap-dev
```

400000 và 650000 là số cặp và bộ ba giữ lại, khớp với ship.bin hiện tại. Số cuối là trọng số của talk.txt. Trọng số đã dùng cho ship.bin không được ghi lại. Lệnh trên mới được chạy thử với dữ liệu giả nhỏ.

## vilex_core.wasm

Cùng mã Rust với bản desktop, chỉ khác cổng gọi ở core/src/api.rs. Tệp này không chứa mô hình, trang web nạp ship.bin riêng.

```
cd core
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/vilex_core.wasm ../model/
base64 -w0 ../model/vilex_core.wasm > ../page/loi.txt
base64 -w0 ../model/ship.bin > ../page/mo-hinh.txt
```

Bản desktop không cần tệp wasm: nó biên dịch thẳng core và nhúng ship.bin vào tệp chạy.

## nhat-loi-cu.wasm

Chỉ nạp khi bật tiếng Nhật trên trang gõ thử. Nó đi cùng page/nhat-tu-dien.txt, trong đó có từ điển và bảng nối từ của [Mozc](https://github.com/google/mozc). Ví dụ: `toukyou` ra 東京. Giấy phép là BSD, kèm giấy phép IPAdic, xem [GIAY-PHEP-MOZC-IPADIC.txt](../GIAY-PHEP-MOZC-IPADIC.txt).

Muốn sửa phần tiếng Nhật thì phải tìm lại mã cũ hoặc viết lại. Bản desktop không dùng tệp này.

## Giấy phép

Khi phát hành phải ghi nguồn, và ship.bin nên giữ CC BY-SA. Mã nguồn của repo theo giấy phép [MIT](../LICENSE). Chưa có luật sư nào xem phần này.
