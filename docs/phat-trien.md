# Phát triển Vilex

Tài liệu cho người muốn sửa mã, tự build hoặc đo lại. Cách cài và cách dùng nằm ở [README](../README.md).

## Trong thư mục

| Thư mục | Nội dung |
| --- | --- |
| core | Lõi Rust, không dùng thư viện ngoài. src/typer là lớp gõ dùng chung cho web và ba hệ máy, src/engine đoán chữ, syl.rs là luật âm tiết, model.rs đọc mô hình, api.rs là cổng wasm, sim.rs và bin/bench.rs để đo, bin/train.rs để huấn luyện |
| desktop | Bộ gõ cài được cho Windows, macOS và Linux. src/app là phần chung, src/windows, src/macos và src/linux nối với từng hệ máy, src/ui và ui/settings.html là cửa sổ |
| cai.sh, cai.ps1 | Bộ cài một dòng lệnh, cũng được nhúng vào ứng dụng cho nút Cập nhật ở desktop/src/update.rs |
| model | ship.bin (mô hình 4 MB), vilex_core.wasm (lõi đã build), nhat-loi-cu.wasm (lõi tiếng Nhật và các kiểu gõ cũ để so) |
| docs | So sánh, mô hình, 30 vấn đề và ảnh |
| paper | Bài nghiên cứu (vilex.tex, vilex.pdf) và mã thí nghiệm |
| page | Trang gõ thử. Mã nằm ở page/js, không có bước build. Các tệp .txt là base64 của mô hình và wasm |
| tests | Kiểm tra trang web và bố cục cửa sổ cài đặt bằng Node. Phần dùng chung nằm ở tests/helpers. Kiểm tra lớp gõ nằm ở core/tests |
| results | Kết quả đo trên văn bản giữ riêng |

## Sửa gì thì mở tệp nào

| Muốn sửa | Mở tệp |
| --- | --- |
| Tham số đoán chữ | core/src/engine/params.rs |
| Từ Anh trùng phím với chữ Việt, danh sách từ riêng | core/src/engine/lexicon.rs |
| Luật đọc phím Telex, VNI của một từ | core/src/engine/readings.rs |
| Chọn chữ theo cả câu | core/src/engine/decode.rs |
| Con trỏ, xoá lùi, hoàn tác, hết từ | core/src/typer/mod.rs |
| Chạm Shift để đổi từ | core/src/typer/choices.rs |
| Phím mà bản máy tính nhận và chữ gửi đi | desktop/src/app/mod.rs |
| Tệp cài đặt và các từ đã nhớ | desktop/src/app/config.rs |
| Hook bàn phím trên Windows, event tap trên macOS | desktop/src/windows/keyboard.rs, desktop/src/macos/keyboard.rs |
| Cửa sổ cài đặt | desktop/ui/settings.html, settings.css, settings.js và settings-text.js (chữ ở hai thứ tiếng) |
| Khung gõ thử trên web | page/js/typing-box.js |
| Chữ, số liệu và bảng trên web | page/index.html, page/js/content.js, rồi thêm bản tiếng Anh vào page/js/english.js |
| Bàn phím trên trang, bài tự đo | page/js/keyboard.js, page/js/self-test.js |

## Format mã

Rust dùng rustfmt với cấu hình ở rustfmt.toml. JavaScript, HTML, CSS và JSON dùng Prettier với cấu hình ở .prettierrc.json. Chạy trước khi commit:

```
(cd core && cargo fmt)
(cd desktop && cargo fmt)
(cd paper/experiments && cargo fmt)
npm install                # lần đầu, để có Prettier và jsdom
npm run format
```

## Tự build bản máy tính

```
cd desktop
cargo build --release      # Windows, Linux. Linux cần gói libibus-1.0-dev
./linux/setup.sh           # Linux: build rồi cài
./macos/package-app.sh        # macOS: tạo target/Vilex.app
./macos/package-dmg.sh        # macOS: tạo vilex-macos.dmg, kéo Vilex vào Applications là cài xong
./linux/package-deb.sh        # Linux: tạo vilex-linux-x64.deb, bấm đúp để cài. Cần dpkg-deb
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
echo 'hoom nay trowif muwa ' | desktop/target/release/vilex --thu
npm install                     # lần đầu, để có jsdom
node tests/web-bridge.mjs       # cầu nối giữa trang web và lõi
node tests/web-page.mjs         # chạy cả trang gõ thử trong jsdom
node tests/ui-layout.mjs        # bố cục cửa sổ cài đặt, cần Edge hoặc Chrome
npm test                        # cả ba bài trên
GO_TEST=/duong/dan/van-ban-do/ node tests/typing.mjs
```

tests/ui-layout.mjs mở Edge hoặc Chrome không giao diện, dựng ui/settings.html với dữ liệu giả ở hai cỡ cố định 300x430 và 480x500, qua hai thứ tiếng, ba hệ máy, bốn kiểu gõ, mọi bước cập nhật, danh sách từ trống, ngắn và dài. Mỗi trạng thái chạy hai lần, lần sau giãn chữ thêm 4% vì font trên máy thật có thể dựng rộng hơn. Bài báo lỗi khi chữ đè nhau, chữ tràn khỏi khung, có phần nằm ngoài cửa sổ, phải cuộn mới thấy hết, ô thiếu chữ, hoặc nút nhỏ hơn 24x24. Hiện có 728 trạng thái, không lỗi nào. Thêm CHI_TIET=1 để in mọi trạng thái hỏng, BROWSER=... để chọn trình duyệt.

core/tests/many.rs tự sinh hơn 93.000 ca có đáp án chắc chắn và 12.000 chuỗi phím ngẫu nhiên, chạy khoảng 30 tới 45 giây cùng các bộ dưới đây. Còn sai 28 ca, đều là chữ có hai cách hiểu, và con số này chỉ được giảm. Thêm 13.297 ca nhập nhằng, như xa có thể là xa, xã hay xá, được đếm riêng. Kết quả trước và sau khi sửa ở [results/nhieu_ca.txt](../results/nhieu_ca.txt).

Cùng tệp đó còn ba bộ câu. Đề nằm ở core/tests/anh_viet.txt, cap_do.txt và thuan.txt, thêm một dòng là có thêm hàng trăm ca:

- 18.058 câu lẫn Anh Việt, còn sai 78 câu. Bật đoán dấu thì sai 107 câu.
- 59.801 ca chia bảy cấp, từ cụm hai tiếng tới đoạn văn hai thứ tiếng có gõ nhầm rồi sửa. Bộ này gồm cả 18.058 câu ở trên. Đúng 99,987% số từ, và bài kiểm tra báo lỗi nếu xuống dưới 99,9%.
- 50.000 ca chỉ một thứ tiếng: 25.000 ca toàn tiếng Việt và 25.000 ca toàn tiếng Anh, mỗi thứ năm cấp từ cụm hai từ tới đoạn văn có gõ nhầm rồi xoá. Lần chạy đầu đúng 99,803% và 99,921% số từ, sau khi sửa là 99,993% và 99,976%. Ca còn sai chủ yếu là cow, car, hair đứng đầu câu hoặc đứng lẻ, và mã ra max.
- 68.441 ca cho hai kiểu Telex và VNI khi chọn riêng: gõ đúng kiểu phải ra đủ dấu, dấu của kiểu kia và câu tiếng Anh phải giữ nguyên. VNI không sai ca nào. Telex còn sai 30 ca, đều là phím có hai cách hiểu như queen, max, cow.

Các bộ này chạy ở chế độ mặc định, tức là tắt đoán dấu và kiểu Mix, trừ bộ cuối.

core/tests/vni.rs có 70.536 ca cho kiểu VNI, chạy khoảng hai giây. Bộ này kiểm tra mọi âm tiết gõ đủ dấu, và nhất là việc sửa dấu. Gõ vi2 rồi bấm 1 phải ra ví, ma2 rồi 3 ra mả, ma2 rồi 0 ra ma. Các ca được kiểm tra khi đổi một lần hay hai lần, khi chưa gõ dấu cách, giữa từ, giữa câu, viết hoa, sau khi xoá rồi gõ lại, ở kiểu Mix và qua lớp bộ gõ hệ thống. Trước khi sửa, bộ này sai 27.448 ca, giờ không sai ca nào và chỉ được giữ như vậy. Ở kiểu Mix, chữ chỉ có một nguyên âm như u23, a12 vẫn được hiểu là mã. Chữ kèm số 10 tới 50 như win10, top10, ba10 là số thật, có 2.460 ca riêng cho việc này. Ở kiểu VNI, số 0 chỉ bỏ thanh khi chữ có thanh trước đó là âm tiết có thật, nên ba10 ra ba mà win10 vẫn là win10.

core/tests/phu.rs có 47.046 ca phủ chỗ các bộ trên chưa thử: xoá lùi rồi kết thúc từ, Telex đổi thanh và bỏ dấu bằng z, kiểu hoà thuý, quay con trỏ về từ cũ, chạm Shift đủ vòng và hoàn tác, chữ hoa và dấu câu khi đổi thanh, tên viết hoa giữa từ, từ dài và gõ dư rồi xoá. Lần chạy đầu sai 1.468 ca, đã sửa hết và giờ không được sai ca nào:

- Xoá lùi rồi kết thúc từ. Gõ đầu rồi xoá chữ u, gõ dấu cách thì từng ra ddaaf thay vì đầ, vì phím thô suy ra từ chữ còn lại không thành âm tiết nào. Chữ ươ còn mất móc của ư, trướ ra truớ. Giờ xoá lùi xong mà không gõ thêm thì giữ đúng chữ có dấu đang thấy. Chữ không dấu như nghin vẫn được giải mã như thường, nên ra nghìn.
- Tên viết hoa giữa từ. Từ VNI chỉ có một chữ số, đứng cạnh tên như MacBook hay ChatGPT, từng trở về phím thô: bang2 MacBook ra bang2. Giờ tên kiểu này không đổi thứ tiếng của câu, nên ra bàng MacBook.

desktop/src/app/tests.rs có thêm 3.000 ca ở lớp desktop: Ctrl+Shift giữa câu, Tạm dừng rồi bật lại, Enter chốt từ, đổi kiểu gõ giữa câu. tests/web-bridge.mjs có 6.000 ca cho cầu nối trang web, với emoji, chữ Hán và ký tự ngoài BMP xen giữa chữ Việt, kiểm tra cả vị trí con trỏ theo UTF-16. Hai bộ này không sai ca nào. Chữ Việt dính liền chữ cái của thứ tiếng khác, như ban5日本, được đếm riêng vì có hai cách hiểu.

core/tests/typing.rs có 81 ca khó, hiện đúng 76. Năm ca còn sai được ghi tên trong bài kiểm tra, không che. Dùng cargo test thường, vì cargo test --release lỗi liên kết khi bật LTO cùng cdylib.

Từ Anh nằm giữa câu tiếng Việt mà trùng phím với chữ Việt, như docs và dóc, được xử lý trong core/src/engine theo ba cách:

- Nhóm bound trong bảng HINTS ở lexicon.rs, gồm air, best, bots, docs, last, low, mix, ops, own, row, see, six, trust. Chữ Việt trùng phím với chúng hầu như chỉ đi với vài từ quen, như ơn trong cảm ơn. Đứng cạnh từ quen thì ra chữ Việt, đứng cạnh từ lạ thì giữ từ Anh. Từ quen lấy từ bảng cặp của mô hình và từ danh sách tự soạn. Muốn thêm một từ thì thêm một dòng vào bảng này.
- Âm tiết rất hiếm, như pút của puts, cũng phải đứng cạnh từ quen mới được chọn.
- Từ Anh phải gõ đè thanh mới ra chữ Việt, như cars ra cá, thì nghiêng về từ Anh.

Chữ Việt đứng tự do được, như mã, cả, tô, cát, hải, thì vẫn ưu tiên chữ Việt. Vì vậy max, car, too, cats, hair giữa câu tiếng Việt vẫn cần chạm Shift.

Văn bản để đo và để huấn luyện không nằm trong repo vì giấy phép riêng của từng nguồn.

## Chạy lại thí nghiệm của bài nghiên cứu

```
cd paper/experiments
cargo run --release --bin vilex-experiments -- ../../model/ship.bin /duong/dan/van-ban.txt
cargo run --release --bin english -- ../../model/ship.bin /duong/dan/tieng-anh.txt
python3 information.py /duong/dan/vi_full.txt ../../core/src/syl.rs
cd .. && latexmk -pdf vilex.tex
```

van-ban.txt mỗi dòng một câu, không có dấu câu. vi_full.txt lấy từ FrequencyWords, bản 2018. Kết quả đã chạy nằm ở results/ablation_test.txt, ablation_dev.txt và information.txt.

## Cài đặt được lưu ở đâu

Cửa sổ là một tiến trình riêng của cùng tệp chạy, chỉ sống khi đang mở. Cài đặt (cai-dat.txt) và các từ bạn đã tự đổi (tu-da-doi.txt) nằm trong thư mục vilex ở %APPDATA%, ~/Library/Application Support hoặc ~/.config.

Cửa sổ không có thanh tiêu đề của hệ thống trên Windows và macOS: nút thu xuống, nút đóng và vùng kéo nằm trong ui/settings.html. Phần đầu dùng chung màu nền với nội dung. Đổi --background trong ui/settings.css thì đổi cả theme-color trong ui/settings.html, là màu thanh tiêu đề khi mượn Edge hoặc Chrome, và LIGHT, DARK trong windows/window.rs, là nền lúc trang chưa vẽ xong.

| Hệ máy | Cửa sổ | Tệp |
| --- | --- | --- |
| Windows | WebView2 có sẵn trong Windows 10 và 11. Máy thiếu hoặc quá cũ thì mở bằng Edge hoặc Chrome, có khung của trình duyệt | windows/window.rs |
| macOS | WKWebView | macos/window.rs |
| Linux | Chrome hoặc trình duyệt mặc định, có khung của trình duyệt | ui/browser.rs |

Khi mượn trình duyệt, Vilex mở bằng hồ sơ riêng và tắt tiện ích, để biểu tượng của tiện ích không chen vào cửa sổ. Hồ sơ này nằm ở %LOCALAPPDATA%\Vilex, ~/.cache/vilex, hoặc thư mục snap của Chromium.

Trên Windows, sau khi mở trang Vilex tự soi màn hình trong mười giây. Trang không hiện thì đóng cửa sổ đó và mở bằng trình duyệt. Từng bước được ghi vào %LOCALAPPDATA%\Vilex\cua-so.txt, không có chữ nào bạn gõ.

Phần khung trên Windows được thử trong Wine với một WebView2 giả và trên một máy Windows 11 thật. Bản đầu trên máy thật chỉ hiện màu đỏ, bản sửa đã hiện đúng. Bố cục ở hai cỡ cửa sổ được kiểm tra bằng tests/ui-layout.mjs.

Kiểu gõ lưu ở khoá kieu-go (mix, telex, vni) trong cai-dat.txt. English không phải một kiểu riêng mà là bat=0, nên Ctrl+Shift luôn quay lại đúng kiểu vừa dùng.

Trên macOS, quyền Trợ năng gắn với đúng bản đã được cấp. Mỗi lần mở, Vilex so tệp chạy với lần trước (ban-da-mo.txt). Là bản mới mà chưa có quyền thì Vilex tự xoá quyền cũ của chính nó bằng tccutil rồi xin lại, nên chỉ cần bật Vilex trong mục Trợ năng.

## Giới hạn đầy đủ

- Mọi số đo là mô phỏng. Chưa có người thật nào gõ thử.
- Bản Windows được thử trên Wine và một máy Windows 11 thật, chưa thử trên Windows 10. Bản Linux mới thử với IBus và GTK 3 trên X11, gói .deb được cài thử trong Ubuntu 22.04. Bản macOS được build chéo từ Linux, ký tạm, và chưa chạy trên máy Mac nào. Việc tự nhường cho bộ gõ Trung, Nhật, Hàn chưa thử với bộ gõ thật.
- Windows và macOS sửa chữ bằng cách xoá lùi rồi gõ lại. Với trình duyệt trong danh sách is_browser ở desktop/src/app/browser.rs, Vilex gõ trước một dấu cách hẹp để phần tự điền biến mất rồi mới xoá, nên cos không còn ra coó. Ô có tự điền ở ứng dụng khác như Excel, terminal, và Notepad mới của Windows 11 vẫn có thể rối chữ. Gặp thì bấm Ctrl+Shift để tắt tạm.
- Trên Windows, bộ gõ không nhận phím trong ứng dụng chạy quyền quản trị, và không biết đâu là ô mật khẩu. Hãy tắt khi gõ mật khẩu. Linux nhận ra ô mật khẩu khi ứng dụng có báo.
- Chưa có bản Fcitx5 và bản iPhone. Bản desktop không gồm tiếng Nhật.
- Chưa xem được trang trên iPhone thật. Trang mới được kiểm tra bằng trình duyệt giả lập, không có hình.
- Không đánh dấu gì thì tin nhắn chỉ đúng khoảng 77%.
- Telex và VNI để so là bản viết lại theo luật cũ, không phải UniKey hay Gõ Nhanh.
