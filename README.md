# Vilex

Bản thử một kiểu gõ tiếng Việt: gõ Telex, VNI hay trộn cả hai, thiếu dấu mũ thì máy tự bù theo câu, tiếng Anh không cần chuyển chế độ, sai thì chạm Shift để đổi từ vừa gõ.

Trang gõ thử: https://claude.ai/artifact/Sapfnbe8uNXAY43tjRkPaR
Bản nghiên cứu 30 vấn đề: https://claude.ai/artifact/Awkz66MCyRwBKyKbKBsvbp

Mục lục: [Dùng trên máy tính](#dùng-trên-máy-tính), [So với Telex và VNI](#so-với-telex-và-vni), [Mô hình](#mô-hình), [Kiểm tra](#kiểm-tra), [Giới hạn](#giới-hạn), [Tham khảo](#tham-khảo)

## Trong thư mục

| Thư mục | Nội dung |
| --- | --- |
| core | Lõi Rust, không dùng thư viện ngoài. typer.rs là lớp gõ dùng chung cho web và ba hệ máy, engine.rs đoán chữ, syl.rs là luật âm tiết, model.rs đọc mô hình, api.rs là cổng wasm, sim.rs và bin/bench.rs để đo, bin/train.rs để huấn luyện |
| desktop | Bộ gõ cài được cho Windows, macOS và Linux. app.rs là phần chung, windows.rs, macos.rs và linux.rs nối với từng hệ máy |
| model | ship.bin (mô hình 4 MB), vilex_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| page | Trang gõ thử. go.js chỉ là cầu nối tới lõi Rust, app.js lo phần giao diện. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra trang web bằng Node. Kiểm tra lớp gõ nằm ở core/tests |
| results | Kết quả đo trên văn bản giữ riêng |

## Dùng trên máy tính

Một tệp chạy khoảng 4,5 MB, đã gồm mô hình. Không cần mạng, không gửi gì đi.

| Hệ máy | Cài | Ghi chú |
| --- | --- | --- |
| Windows | Mở vilex.exe | Biểu tượng V ở khay. Bấm trái để bật tắt, bấm phải để mở trình đơn |
| macOS 11 trở lên | Mở Vilex.app, cấp quyền Trợ năng | Chữ V trên thanh trình đơn. Bản này chưa ký với Apple nên lần đầu phải cho phép trong phần Quyền riêng tư và bảo mật |
| Linux có IBus | Chạy cai-dat.sh, rồi thêm Tiếng Việt (Vilex) trong cài đặt bàn phím | Chạy trên cả X11 lẫn Wayland. Gỡ bằng cai-dat.sh --go |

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

## So với Telex và VNI

Tóm tắt: khi gõ đủ dấu, VNI vẫn chính xác nhất. Vilex hơn Telex rõ nhất ở câu có tiếng Anh, và là kiểu duy nhất trong bảng cho bỏ dấu mũ. Telex có kiểm tra âm tiết nhỉnh hơn Vilex một chút ở tin nhắn gõ đủ dấu.

Telex và VNI trong các bảng dưới là bản viết lại theo luật cũ (hàm classic trong core/src/sim.rs), không phải UniKey, EVKey hay Gõ Nhanh. "Có kiểm tra âm tiết" nghĩa là kết quả không thành âm tiết tiếng Việt thì trả lại phím thô. Mọi số là máy mô phỏng, chưa có người thật gõ thử.

### Tỷ lệ từ ra đúng

| Kiểu gõ | Câu đời thường | Câu tiếng Anh | Câu trộn Việt Anh | Tin nhắn mạng xã hội |
| --- | --- | --- | --- | --- |
| Telex thuần | 98,73% | 54,94% | 81,89% | 99,27% |
| Telex có kiểm tra âm tiết | 99,56% | 86,56% | 95,11% | 99,82% |
| VNI | 99,99% | 100% | 100% | 99,98% |
| Vilex, đủ dấu kiểu Telex | 99,89% | 99,75% | 99,47% | 99,72% |
| Vilex, đủ dấu kiểu VNI | 99,87% | 99,75% | 99,76% | 99,68% |
| Vilex, chỉ dấu thanh, bỏ dấu mũ | 98,04% | 99,75% | 98,16% | 95,08% |
| Vilex, không dấu | 88,48% | 99,75% | 91,80% | 77,05% |

Telex và VNI không gõ được hai kiểu cuối, vì không tự bù dấu.

### Số phím cho mỗi chữ trong tin nhắn

| Cách gõ | Phím mỗi chữ, chưa tính dấu cách |
| --- | --- |
| Telex, VNI, hoặc Vilex đủ dấu | 4,46 |
| Vilex, bỏ dấu mũ | 3,91 (bớt 12%) |
| Vilex, không dấu | 3,22 (bớt 28%, nhưng sai gần một phần tư số từ) |

### Cùng một từ, mỗi kiểu ra gì

Bảng này chạy trực tiếp từ mã trong repo, mỗi từ gõ đứng một mình.

| Gõ | Telex thuần | Telex có kiểm tra | VNI | Vilex |
| --- | --- | --- | --- | --- |
| server | sêvr | server | server | server |
| pass | pas | pass | pass | pass |
| mix | mĩ | mĩ | mix | mix |
| test | tét | tét | test | test |
| web | ưeb | web | web | web |
| A4 | A4 | A4 | Ã | A4 |
| too | tô | tô | too | tô (sai) |
| car | cả | cả | car | cả (sai) |
| own | ơn | ơn | own | ơn (sai) |
| queue | quêu | quêu | queue | quêu (sai) |
| max-width | mẵ-idth | max-width | max-width | mã-width (sai) |

Gặp từ sai, chạm Shift một lần để đổi. Có thêm từ xung quanh thì Vilex đoán tốt hơn, ví dụ `nghe nhacj too ^loud` ra "nghe nhạc too loud" (dấu ^ là lệnh giữ nguyên chữ trong bản thử).

### Mỗi kiểu tốt và chưa tốt ở đâu

| Kiểu | Làm tốt | Chưa tốt |
| --- | --- | --- |
| Telex | Quen tay với nhiều người, tay ở vùng chữ cái, không cần mô hình | Chữ cái vừa là chữ vừa là dấu nên hỏng tiếng Anh. Thường phải bật tắt Anh Việt |
| VNI | Chính xác nhất khi gõ đủ dấu, không đụng tiếng Anh, luật dễ hiểu | Dồn phím lên hàng số. Đụng số thật như A4 |
| Vilex | Nhận cả hai cách gõ, giữ tiếng Anh trong câu, tự bù dấu mũ, sai thì đổi bằng một phím | Vẫn đoán sai từ Anh trùng chữ Việt. Không dấu thì kém ở tin nhắn. Cần thêm mô hình 4 MB. Chưa có người thật thử |

Khi gõ đủ dấu kiểu Telex ở tin nhắn, 83% số từ sai của Vilex sửa được bằng một lần chạm Shift.

Trong 30 vấn đề của [bản nghiên cứu](https://claude.ai/artifact/Awkz66MCyRwBKyKbKBsvbp), trang gõ thử giải quyết xong 9, giảm bớt 9, và còn nguyên 12. Phần còn nguyên chủ yếu do hệ điều hành và ứng dụng, cùng ba việc của kiểu gõ: chưa đo độ khó học, không tự sửa khi trượt phím, và đoán chữ không dấu còn yếu.

Bản nghiên cứu cũng xét hai kiểu mới là Gõ Tâm và Gõ Kết. Tính cả dấu cách trong tin nhắn, Gõ Kết ít phím nhất (4,40 mỗi chữ, so với 5,67 của Telex và 5,04 của Vilex bỏ dấu mũ) nhưng phải học lại nhiều nhất. Vilex được chọn vì người quen Telex hay VNI gõ được ngay.

### Cách đo

- Máy đổi văn bản đúng thành phím theo từng kiểu gõ, gõ lại, rồi so từng từ với bản gốc. Từ sai được tính trước khi người dùng bấm Shift.
- Câu đời thường và tiếng Anh lấy từ Tatoeba, tin nhắn lấy từ ViLexNorm. Theo ghi chép của dự án, hai nguồn này không dùng để huấn luyện.
- Tham số chỉ chỉnh trên tập dev, không chạm vào tập test.
- Tệp kết quả gốc: [results/test_cu.txt](results/test_cu.txt) cho Telex và VNI, [results/test_thuan.txt](results/test_thuan.txt) cho Vilex, [results/ung_vien.txt](results/ung_vien.txt) cho Gõ Tâm và Gõ Kết, [results/pha.txt](results/pha.txt) cho 81 ca khó.
- Tệp kết quả còn có số đo trên Wikipedia. Bảng trên không dùng số đó, vì mô hình cũng học từ Wikipedia và repo không lưu bằng chứng phần đo đã được tách riêng.
- Cách tạo tập câu trộn Việt Anh chưa được ghi lại trong repo.

## Mô hình

### Mô hình lấy ở đâu

Mô hình tự huấn luyện, không tải mô hình có sẵn và không gọi dịch vụ AI nào khi gõ. Đây là mô hình thống kê đếm bộ ba âm tiết (trigram), không phải mạng nơ ron. Tệp là [model/ship.bin](model/ship.bin), khoảng 4 MB, được nhúng thẳng vào tệp chạy.

| Bên trong ship.bin | Số lượng |
| --- | --- |
| Âm tiết tiếng Việt | 6.895 |
| Từ nước ngoài hay gặp trong văn bản tiếng Việt | 6.000 |
| Cặp hai âm tiết | 400.000 |
| Bộ ba âm tiết | 650.000 |
| Từ tiếng Anh kèm tần suất | 40.000 |
| Bảng bộ ba chữ cái, để chấm từ Anh lạ | 19.683 ô |

### Nguồn dữ liệu

| Nguồn | Dùng để | Giấy phép |
| --- | --- | --- |
| [viwik18](https://github.com/NTT123/viwik18), Wikipedia tiếng Việt bản tháng 8 năm 2018 | đếm âm tiết, cặp và bộ ba | CC BY-SA, theo Wikipedia |
| [FrequencyWords](https://github.com/hermitdave/FrequencyWords), tần suất từ trong phụ đề OpenSubtitles | tần suất văn nói tiếng Việt | CC BY-SA 4.0 cho dữ liệu |
| [wordfreq](https://github.com/rspeer/wordfreq) | tần suất từ tiếng Việt và tiếng Anh | CC BY-SA 4.0 cho dữ liệu |
| Danh sách từ mượn trong core/src/engine.rs | từ Anh hay chen vào câu Việt | tự soạn |
| [Từ điển Mozc](https://github.com/google/mozc) | gõ tiếng Nhật trên trang web, tuỳ chọn | BSD, kèm giấy phép IPAdic, xem GIAY-PHEP-MOZC-IPADIC.txt |
| [Tatoeba](https://tatoeba.org/en/downloads) | chỉ để đo | CC BY 2.0 FR |
| [ViLexNorm](https://github.com/ngxtnhi/ViLexNorm), bài báo [EACL 2024](https://aclanthology.org/2024.eacl-long.85) | chỉ để đo | CC BY-NC-SA 4.0, cấm thương mại |

Còn một điểm cần xác nhận: mã huấn luyện có thể đọc thêm tệp lời nói talk.txt. Repo không ghi tệp này có được dùng cho ship.bin hay không, và nếu có thì lấy từ đâu. Theo ghi chép của dự án, ship.bin không dùng dữ liệu cấm thương mại, nhưng nên xác nhận điểm này trước khi bán sản phẩm.

Khi phát hành phải ghi nguồn, và phần mô hình nên giữ CC BY-SA. Chưa có luật sư nào xem phần này. Mã nguồn của repo hiện chưa có tệp giấy phép.

### Đào tạo ra sao

Mã nằm ở [core/src/bin/train.rs](core/src/bin/train.rs):

1. Đọc Wikipedia, cắt thành đoạn, bỏ các dãy chữ số đã bị đổi thành lời đọc.
2. Lập từ vựng. Trong các âm tiết hợp luật thấy ở bước 1, giữ những âm tiết có ít nhất 12 lần, hoặc 40 lần trong phụ đề, hoặc có trong wordfreq. Thêm 6.000 từ nước ngoài hay gặp nhất.
3. Đếm từng âm tiết, từng cặp và từng bộ ba liền nhau.
4. Tính tần suất âm tiết đơn bằng cách trộn 30% Wikipedia, 45% phụ đề và 25% wordfreq, để bớt giọng bách khoa.
5. Tỉa. Cặp phải gặp ít nhất 2 lần, bộ ba ít nhất 3 lần. Sau đó chỉ giữ những cặp và bộ ba giúp đoán tốt hơn nhiều nhất so với mức ngắn hơn.
6. Nén. Mỗi xác suất còn 1 byte, mỗi khoá còn 2 byte trong bảng băm. Vì khoá bị rút ngắn nên đôi khi có thể trùng, đổi lại tệp nhỏ.
7. Chỉnh tham số bằng [core/src/bin/tune.rs](core/src/bin/tune.rs): thử tăng giảm từng tham số, giữ thay đổi nào làm giảm lỗi trên tập dev.

### Khi gõ, mô hình được dùng thế nào

1. Với mỗi chuỗi phím, lõi lập các cách hiểu: âm tiết Việt khớp với dấu đã gõ, hoặc từ Anh giữ nguyên.
2. Mỗi cách hiểu được chấm theo độ hợp với hai từ đứng trước, thói quen gõ gần đây, và khả năng câu đang chuyển sang tiếng Anh.
3. Lõi giữ 40 đường tốt nhất, chọn đường có tổng điểm cao nhất, và có thể sửa lại từ ngay trước đó.
4. Khi người dùng chạm Shift đổi một từ, lựa chọn đó được nhớ trên máy. Mô hình không học lại và không gửi gì đi.

### Huấn luyện lại

Cần một thư mục dữ liệu như sau. Dữ liệu không có trong repo vì giấy phép riêng của từng nguồn.

| Tệp | Nội dung |
| --- | --- |
| wiki/ | các tệp trong thư mục dataset của viwik18 |
| vi_sub.txt | mỗi dòng: từ, dấu cách, số lần (FrequencyWords) |
| vi_wf.txt | mỗi dòng: từ, dấu tab, tần suất (wordfreq tiếng Việt) |
| en_wf.txt | mỗi dòng: từ chữ thường a tới z, dấu tab, tần suất (wordfreq tiếng Anh) |
| talk.txt | không bắt buộc, văn bản lời nói, mỗi dòng một câu |

```
cd core
cargo build --release
./target/release/train /duong/dan/du-lieu moi.bin 400000 650000 1
./target/release/tune moi.bin 600 300 /duong/dan/cac-tap-dev
```

Hai số 400000 và 650000 là số cặp và bộ ba giữ lại, khớp với ship.bin hiện tại. Số cuối là trọng số của talk.txt. Trọng số đã dùng cho ship.bin không được ghi lại, nên chưa chắc tạo lại được tệp giống hệt.

## Build lõi và trang web

```
cd core
cargo build --release
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/vilex_core.wasm ../model/
base64 -w0 ../model/vilex_core.wasm > ../page/loi.txt
base64 -w0 ../model/ship.bin > ../page/mo-hinh.txt
```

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

Đo lại bằng: `MAX=100000 ./target/release/bench ../model/ship.bin Telex,Vni,Tone,Bare,Mixed <các tệp văn bản>`

Văn bản để đo và văn bản để huấn luyện không nằm trong thư mục này vì giấy phép riêng của từng nguồn.

## Giới hạn

- Mọi số đo là mô phỏng. Chưa có người thật nào gõ thử.
- Bản Windows mới thử trên Wine, bản Linux mới thử với IBus và GTK 3 trên X11. Bản macOS mới qua bước kiểm tra kiểu của trình biên dịch, chưa build và chưa chạy trên máy Mac nào.
- Windows và macOS sửa chữ bằng cách xoá lùi rồi gõ lại. Ô địa chỉ trình duyệt có tự điền, terminal, và Notepad mới của Windows 11 có thể rối chữ. Gặp thì bấm Ctrl+Shift để tắt tạm.
- Trên Windows, bộ gõ không nhận phím trong ứng dụng chạy quyền quản trị, và không biết đâu là ô mật khẩu. Hãy tắt khi gõ mật khẩu. Linux nhận ra ô mật khẩu khi ứng dụng có báo.
- Chưa có bản Fcitx5 và bản iPhone. Bản desktop không gồm tiếng Nhật.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.

## Tham khảo

Bằng chứng đầy đủ cho từng vấn đề nằm trong [bản nghiên cứu 30 vấn đề](https://claude.ai/artifact/Awkz66MCyRwBKyKbKBsvbp). Các nguồn chính được dẫn trong đó:

- [Phan Anh Dũng, 2009](https://aptech.fpt.edu.vn/phan-tich-ky-thuat-cac-kieu-go-tieng-viet.html): đếm phím của Telex và VNI trên Truyện Kiều. VNI dồn 27,7% số phím lên hàng số.
- [vietype](https://github.com/tuanopoly/vietype): Telex thuần làm hỏng 9,8% số từ trong câu trộn Anh Việt, theo số tự đo của tác giả.
- [Gõ Nhanh](https://github.com/khaphanspace/gonhanh.org): ghi nhận mix, box, six là loại từ khó nhận ra chỉ bằng luật âm tiết.
- [Tim Sen](https://github.com/ngosen/timsen): khôi phục dấu, báo chí đúng 97 tới 99%, bình luận mạng xã hội 81 tới 83%.
- [Alharbi 2020](https://vvise.iat.sfu.ca/user/data/papers/autocorrectfrustration.pdf): sửa một từ bị máy tự sửa sai mất khoảng 5,5 giây.

Số của các dự án khác do chính tác giả đo trên bộ dữ liệu của họ, nên không so trực tiếp được với bảng ở trên. Chưa có nghiên cứu nào được tìm thấy so Telex với VNI trên người thật.
