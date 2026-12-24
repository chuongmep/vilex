# Telex và VNI hỏng ở đâu: 30 vấn đề và bằng chứng

Cập nhật ngày 24 tháng 12 năm 2026. Phần so sánh số liệu và mô hình của Vilex nằm trong [README](../README.md).

Mục lục: [Do kiểu gõ](#do-kiểu-gõ-14-vấn-đề), [Do phần mềm](#do-phần-mềm-7-vấn-đề), [Do hệ điều hành và ứng dụng](#do-hệ-điều-hành-và-ứng-dụng-9-vấn-đề), [Nghiên cứu về gõ phím](#nghiên-cứu-chung-về-gõ-phím-nói-gì), [Dấu thanh và dấu mũ](#dấu-thanh-mang-gần-hết-thông-tin-dấu-mũ-thì-máy-đoán-được), [Luật thiết kế](#luật-thiết-kế-rút-ra), [Vilex giải quyết tới đâu](#vilex-giải-quyết-tới-đâu), [Chỗ chưa ai nghiên cứu](#chỗ-chưa-ai-nghiên-cứu), [Nguồn](#nguồn-và-mức-đọc)

Trong 30 vấn đề tìm được, 14 do chính kiểu gõ, 7 do phần mềm, 9 do hệ điều hành và ứng dụng. Một kiểu gõ mới chỉ chữa được hai nhóm đầu. Nhóm thứ ba cần bản cài riêng cho từng máy, và một phần phải chờ Microsoft, Apple, Google hoặc tác giả ứng dụng sửa.

Không có thí nghiệm nào từng so Telex với VNI trên người thật, về tốc độ, lỗi hay thời gian học. Mọi số so sánh hai kiểu gõ đều là phép đếm phím.

## Do kiểu gõ: 14 vấn đề

Gốc chung là Telex lấy chữ cái làm dấu, VNI lấy chữ số làm dấu. Một phím vì vậy có hai nghĩa.

| Số | Vấn đề | Bằng chứng | Đã ai giải quyết | Trong Vilex |
| --- | --- | --- | --- | --- |
| 1 | Từ tiếng Anh bị biến dạng, ra chữ vô nghĩa: server thành sẻver | Telex thuần làm hỏng 9,8% của 390.186 từ trong câu trộn Anh Việt ([vietype](https://github.com/tuanopoly/vietype), tự đo) | Gần xong. Luật âm tiết giữ đúng 93 đến 99% từ Anh, theo số tự đo của từng dự án | Đã xong. Đọc cả câu để biết đang viết tiếng nào. 0,25 từ trên 100 bị đổi, Telex có kiểm tra âm tiết là 13,4. |
| 2 | Từ tiếng Anh trùng một âm tiết Việt: mix thành mĩ, this thành thí | Khoảng 7,8% số từ trong phụ đề tiếng Anh (tính riêng) | Chưa. [Gõ Nhanh](https://github.com/khaphanspace/gonhanh.org) ghi rõ mix, box, six là không nhận ra được. Phải nhìn cả câu | Bớt được. mix, box, test nhận đúng theo câu. too, car, own đứng lẻ vẫn sai, chạm Shift một lần. |
| 3 | Gõ đôi để huỷ dấu làm mất chữ: pass thành pas | Người này muốn [torr ra tor](https://github.com/khaphanspace/gonhanh.org/issues/430), người kia muốn [pass vẫn là pass](https://github.com/LotusInputMethod/fcitx5-lotus/issues/774) | Vá bằng từ điển, tên riêng vẫn sai | Đã xong. Không cần gõ đôi để huỷ nữa. pass, coffee, messi giữ nguyên. |
| 4 | Phím w đứng một mình thành ư | Có người xin thêm, có người [xin bỏ](https://github.com/tuyenvm/OpenKey/issues/29) | Chỉ bằng cách bắt người dùng chọn biến thể Telex | Đã xong. tw ra tư, còn web và wow giữ nguyên. |
| 5 | Bỏ dấu tự do nối nhầm hai chữ ở xa nhau: queue thành quêu | [XKey 339](https://github.com/xmannv/xkey/issues/339). Nhưng nhiều người cần cách gõ này | Chưa, đang là đánh đổi | Bớt được. vietje vẫn ra việt. queue đứng một mình vẫn thành quêu. |
| 6 | Tốn phím | Telex 4,68 và VNI 4,72 lần bấm mỗi chữ, đếm trên Truyện Kiều ([Phan Anh Dũng, 2009](https://aptech.fpt.edu.vn/phan-tich-ky-thuat-cac-kieu-go-tieng-viet.html)) | Gõ tắt bớt 18 đến 35%, nhưng phải học luật mới | Bớt được. Bỏ dấu mũ thì bớt 12% số phím, đổi lại 2 tới 5 từ trên 100 cần sửa. |
| 7 | VNI dồn phím lên hàng số | 27,7% số phím, trong khi hàng giữa chỉ 25,8% (cùng bài). Khảo sát 127 người dùng pinyin: 31% gõ được hàng số không nhìn ([Wang, 2001](https://scispace.com/pdf/chinese-input-with-keyboard-and-eye-tracking-an-anatomical-3j0i3tqxk4.pdf)) | Telex tránh được, đổi lấy vấn đề 1 tới 5 | Đã xong. Dùng chữ hay số đều được, không bắt chọn. |
| 8 | Phím số của VNI đụng số thật: a71 thành aá | [OpenKey 344](https://github.com/tuyenvm/OpenKey/issues/344) | Một phần | Bớt được. A4, mp3, covid19 giữ nguyên. Từ thường dính số ở cuối vẫn có thể bị hiểu là dấu. |
| 9 | VIQR chiếm dấu câu | Dấu chấm, dấu hỏi, dấu nháy đều là lệnh | Nay ít người dùng | Đã xong. Dấu câu chỉ là dấu câu. |
| 10 | Khó tự đoán ra luật | Chỉ có ý kiến, chưa ai đo thời gian học | Chưa | Còn nguyên. Chưa có người thật thử nên chưa biết. |
| 11 | Phải bật tắt Anh Việt, quên thì ra "Xin chafo" | Ba bài báo coi đây là một loại lỗi, chưa bài nào đo tỷ lệ ([ví dụ](https://arxiv.org/pdf/2405.02573)) | Một phần, bằng nhớ theo ứng dụng | Đã xong. Không cần chuyển chế độ khi gõ tiếng Anh. Từ nào đoán sai thì đổi riêng từ đó. |
| 12 | Trượt một phím vẫn ra chữ có thật | 68,3% lỗi chính tả trong văn bản là chữ có thật ([khảo sát 2010](https://hanoimoi.vn/loi-chinh-ta-tieng-viet-dang-o-muc-bao-dong-246564.html)) | Yếu. Sửa an toàn được khoảng 27% lỗi giả lập ([Tim Sen](https://github.com/ngosen/timsen)) | Còn nguyên. Máy không tự sửa, vì sửa nhầm còn khó chịu hơn. |
| 13 | Quên một phím dấu thì máy khó cứu | Sửa an toàn chỉ được 3,5 đến 4,2% (Tim Sen, giả lập) | Chưa | Bớt được. Quên dấu mũ thì máy bù được. Quên dấu thanh thì máy để yên nếu bạn đang gõ đủ dấu. |
| 14 | Bỏ dấu cho nhanh thì máy đoán kém nhất ở chỗ hay dùng nhất | Báo chí đúng 97 đến 99%, bình luận mạng xã hội 81 đến 83% (Tim Sen) | Chưa | Còn nguyên. Tin nhắn mới đúng 77% số từ. Cần dữ liệu trò chuyện được phép dùng để học thêm. |

## Do phần mềm: 7 vấn đề

| Số | Vấn đề | Ví dụ | Đã ai giải quyết | Trong Vilex |
| --- | --- | --- | --- | --- |
| 15 | Đặt dấu thanh sai chỗ, tranh cãi hoà và hòa | [VNI ra hứơng](https://github.com/tuyenvm/OpenKey/issues/62) | Rồi, cộng một tuỳ chọn | Đã xong. Tự đặt lại khi gõ thêm chữ, chọn được hòa hay hoà. |
| 16 | Luật quá chặt, chặn tên riêng | [Bắc Kạn, Hồng Kông](https://github.com/khaphanspace/gonhanh.org/issues/393), Đắk Lắk, loòng | Phần lớn | Đã xong. Đắk Lắk, Krông Búk, Bắc Kạn, Hồng Kông gõ được. |
| 17 | Từ Việt bị hiểu thành tiếng Anh | sẽ thành sex, á thành as | Một phần. Sửa bên này thường hỏng bên kia: một lần sửa làm tỷ lệ giữ đúng từ Anh tụt [từ 92,8% xuống 87,5%](https://github.com/bamboo-vi/bamboo-core/issues/31) | Bớt được. Khoảng 0,17% số từ Việt trong tin nhắn ra sai khi gõ đủ dấu. |
| 18 | Xoá lùi một chữ nhưng máy chỉ quên một phím | chuws, xoá, rồi ajk ra chuwajk | Có cách: nhớ phím theo từng chữ | Đã xong. Xoá theo chữ đang thấy, phím cũ của chữ đó cũng bị quên. |
| 19 | Gõ tắt và tiếng lóng bị sửa | [qc bung thành quảng cáo](https://github.com/khaphanspace/gonhanh.org/issues/360) | Một phần | Bớt được. ko, dc, vkl giữ nguyên. khphá chưa gõ được, và chưa có bảng gõ tắt. |
| 20 | Mã, đường dẫn, mật khẩu bị thêm dấu | useEffect | Phần lớn | Bớt được. Đúng 17 trên 18 ca khó. max-width bị đổi thành mã-width. |
| 21 | Không gõ được chữ nước ngoài có dấu | Suárez, khoảng 0,2% số từ trên Wikipedia (Tim Sen) | Chưa | Còn nguyên. Chưa có cách gõ. |

## Do hệ điều hành và ứng dụng: 9 vấn đề

Phần lớn xảy ra vì bộ gõ xoá chữ cũ rồi gõ lại chữ mới, còn ứng dụng không biết có chuyện đó.

| Số | Vấn đề | Bằng chứng | Kiểu gõ mới có chữa được không | Trong Vilex |
| --- | --- | --- | --- | --- |
| 22 | Ô địa chỉ trình duyệt nhân đôi chữ: gỡ thành goỡ | 147 báo lỗi trong 12 tháng, nhiều nhất trong mọi nhóm (phân tích 1.293 phiếu trước đó của dự án) | Không. Bớt được nếu ít phải xoá | Còn nguyên. Windows và macOS vẫn xoá rồi gõ lại nên còn bị. Tắt tạm bằng Ctrl+Shift. |
| 23 | Terminal và công cụ AI rối chữ | 69 báo lỗi (cùng nguồn) | Không. Bớt được nếu chỉ đưa ra chữ đã xong | Bớt được. Linux đưa ra chữ đã xong. Windows và macOS còn xoá rồi gõ lại. |
| 24 | Notepad mới của Windows 11 nuốt chữ | [Cùng một máy](https://github.com/lamquangminh/EVKey/issues/85): EVKey lỗi, Telex có sẵn của Windows thì không | Không, nhưng bản cài đi qua TSF thì được | Còn nguyên. Bản Windows dùng hook bàn phím, chưa đi qua TSF, nên có thể còn bị. |
| 25 | Gõ dấu cách rồi quay lại thêm dấu thì hỏng | [thasy, cách, xoá, a ra tháya](https://github.com/ptrinh/viettelex/issues/40) | Một phần, khi ứng dụng cho đọc chữ quanh con trỏ | Bớt được. Trang gõ thử làm được. Bản desktop chưa đọc lại chữ cũ quanh con trỏ. |
| 26 | Linux Wayland không cho biết chữ quanh con trỏ | [text-input-v3](https://coral.googlesource.com/wayland-protocols-imx/+/refs/heads/4.14.98/unstable/text-input/text-input-unstable-v3.xml) để mục này là tuỳ chọn | Không | Còn nguyên. Bản Linux không cần đọc chữ quanh con trỏ, nhưng chưa thử trên Wayland. |
| 27 | macOS đổi bản hoặc mất quyền thì bộ gõ ngừng chạy | 35 báo lỗi (cùng phân tích) | Không | Còn nguyên. Bản macOS cần quyền Trợ năng, nên mất quyền là ngừng gõ. Chưa chạy trên máy Mac nào. |
| 28 | iPhone: chữ mà bàn phím đọc được có thể sai | [Báo cáo của một nhà phát triển bàn phím](https://github.com/getdictus/dictus-ios/issues/530) | Không, chỉ có thể tự ngừng sửa khi nghi ngờ | Còn nguyên. Chưa có bản iPhone. |
| 29 | Máy từ xa, máy ảo, iPhone Mirroring | 13 báo lỗi (cùng phân tích) | Không | Còn nguyên. Kiểu gõ không can thiệp được. |
| 30 | Enter vừa chốt chữ vừa gửi tin | [Hướng dẫn của Chrome](https://developer.chrome.com/docs/modern-web-guidance/guides/forms/ime-safe-enter-submit) | Một phần, nếu chốt chữ trước khi chuyển Enter đi | Bớt được. Bản desktop chốt chữ trước rồi mới đưa Enter đi. Đã thử với IBus và Wine, chưa thử với ứng dụng nhắn tin. |

## Nghiên cứu chung về gõ phím nói gì

Máy đoán sai thì đắt hơn nhiều so với gõ thêm một phím, và bắt người ta học lại cũng đắt.

| Phát hiện | Số liệu | Nguồn |
| --- | --- | --- |
| Sửa một từ máy tự sửa sai mất rất lâu | 5,50 giây. 36% số lần sai không ai sửa. 150 người | [Alharbi 2020](https://vvise.iat.sfu.ca/user/data/papers/autocorrectfrustration.pdf) |
| Mức lỗi chịu được là rất thấp | Lỗi 1 đến 2% không ảnh hưởng rõ. Lỗi 5% kéo hiệu suất xuống khoảng 26%. Lỗi 10 tới 20% làm tốc độ còn một nửa. 12 người | [Arif 2010](https://vvise.iat.sfu.ca/user/data/papers/errorcostmodel.pdf) |
| Tự sửa có thể phản tác dụng ngoài tiếng Anh | Người Phần Lan gõ 45,9 từ mỗi phút khi tắt tự sửa, 40,7 khi bật | [Leino 2024](https://assets-eu.researchsquare.com/files/rs-4654512/v1_covered_61bbbf01-4100-4bdf-ac54-5aad7100af93.pdf), chưa bình duyệt |
| Tự đổi ngôn ngữ một mình không đủ | Cho xem trước kết quả giảm lỗi chế độ từ 75,1% xuống 41,3% ở bàn phím Hàn Anh | [Lee 2019](https://www.springerprofessional.de/doi/10.1145/3290605.3300255), mới đọc tóm tắt |
| Một phím lật lại từ đoán sai là đủ | Bớt 94 tới 96% số lần chuyển tiếng, tính trên giấy | [TypeAny 2008](https://aclanthology.org/www.mt-archive.info/IJCNLP-2008-Ehara.pdf) |
| Đổi vài phím quen cũng làm chậm | Đổi chỗ bốn chữ cái: từ 32 xuống 27 từ mỗi phút. 10 người | [Jokinen 2017](https://userinterfaces.aalto.fi/wp-content/uploads/pn1601-jokinenA-1.pdf) |
| Bấm hợp âm học rất lâu | 4,3 lên 26,2 từ mỗi phút sau 400 phút tập. 10 người | [Lyons 2004](https://hci.rwth-aachen.de/materials/conferences/CHI2004/1p671.pdf) |
| Bảng chọn chữ làm chậm gấp đôi | 40,3 giây thành 85,1 giây ở bộ gõ pinyin. 12 người | [Wang 2001](https://scispace.com/pdf/chinese-input-with-keyboard-and-eye-tracking-an-anatomical-3j0i3tqxk4.pdf) |
| Người gõ nhanh bấm phím chồng lên nhau | 25% số phím, tới 40 đến 70% ở người gõ nhanh. 168.960 người | [Dhakal 2018](https://www.pokristensson.com/pubs/DhakalEtAlCHI2018.pdf) |
| Sửa lùi quá xa gây khó chịu | Nên giới hạn 2 đến 3 từ gần nhất, có gạch chân | [PhraseFlow 2021](https://drustz.com/assets/pdfs/phraseflow.pdf) |

## Dấu thanh mang gần hết thông tin, dấu mũ thì máy đoán được

Không thấy bài báo nào nói điều này. Đây là phép tính riêng trên 25,3 triệu âm tiết phụ đề phim, chưa nhìn từ xung quanh, và cần đo lại trên văn bản khác.

| Người gõ chỉ cần gõ | Số phím mỗi âm tiết | Máy chọn đúng chữ |
| --- | --- | --- |
| Chữ trơn, không dấu | 3,18 | 78,8% |
| Chữ và dấu mũ, bỏ thanh | 3,76 | 86,2% |
| Chữ và dấu thanh, bỏ mũ | 3,87 | 96,1% |
| Đủ hết như Telex | 4,45 | 100% |

Bỏ phím mũ bớt được 13% số phím mà máy vẫn đoán đúng gần hết. Bỏ phím thanh thì không.

Đo lại trên văn bản giữ riêng, có nhìn các từ phía trước: bớt 12% số phím, đúng 98,0% ở câu đời thường và 95,1% ở tin nhắn mạng xã hội.

## Luật thiết kế rút ra

1. **Không bắt học lại.** Telex, VNI hay trộn cả hai đều phải gõ được ngay.
2. **Dấu người dùng đã gõ là sự thật.** Máy chỉ được đoán phần còn thiếu.
3. **Không chắc thì để yên.** Từ bị đổi oan phải dưới 1%, không bao giờ quá 2%.
4. **Giữ tiếng Anh, mã và tên riêng cẩn thận nhất.** Ở các bộ gõ tự nhận tiếng, thứ tiếng ít dùng hơn luôn chịu thiệt.
5. **Một phím sửa duy nhất, không phải chữ cái.** Bấm một lần đổi cả từ, bấm nữa quay lại.
6. **Không có bảng chọn chữ** trong lúc gõ bình thường, không có nút chuyển Anh Việt.
7. **Chỉ được sửa lùi một hoặc hai từ gần nhất**, có gạch chân mờ, sau đó khoá hẳn.
8. **Nhận phím dấu ở mọi thứ tự**, vì người gõ nhanh hay bấm chồng phím.
9. **Nhớ ngay lựa chọn của từng người** sau một lần sửa.

## Vilex giải quyết tới đâu

Vilex nhận Telex, VNI hay trộn cả hai, tự bù dấu mũ còn thiếu, và chạm Shift thì đổi từ vừa gõ. Tính cả trang gõ thử và bản desktop: 9 vấn đề đã xong, 11 bớt được, 10 còn nguyên. Tình trạng từng vấn đề nằm ở cột cuối của ba bảng trên.

VNI vẫn chắc hơn khi gõ đủ dấu. Vài từ Anh đứng lẻ như too, car, own vẫn bị Vilex hiểu là tiếng Việt. Bảng tỷ lệ đúng, số phím và cách đo nằm ở mục [So với Telex và VNI](../README.md#so-với-telex-và-vni). Mọi số đo là mô phỏng, chưa có người thật gõ thử.

## Chỗ chưa ai nghiên cứu

- Tốc độ, tỷ lệ lỗi và thời gian học của Telex so với VNI trên người thật.
- Tỷ lệ lỗi gõ thật. Một bài năm 2024 phải tự đặt con số theo kinh nghiệm và nói rõ là chưa có khảo sát nào.
- Bao nhiêu người dùng Telex, bao nhiêu người dùng VNI.
- Tỷ lệ tiếng Anh trong tin nhắn tiếng Việt thường ngày.
- Người gõ tiếng Việt nhận ra và sửa một dấu máy đoán sai như thế nào.
- Gõ vuốt, đồng hồ thông minh, và người khiếm thị gõ tiếng Việt.
- Gõ lẫn Việt và Anh trên bàn phím có sẵn của iPhone, Gboard và Samsung: không có nguồn nào đọc được.

Có một bộ dữ liệu phím bấm thật của 45 người gõ Telex ([kho dữ liệu](https://github.com/dongphuthanh/Vietnamese_keystrokes)). Nó có thể cho ra tỷ lệ lỗi thật đầu tiên, nhưng tệp nằm trên Google Drive và chưa tải được.

## Nguồn và mức đọc

Đã xem khoảng 130 nguồn. Phần lớn bài báo được đọc bằng công cụ trích câu trả lời từ toàn văn, không phải đọc từng dòng. Các con số trong bảng nghiên cứu chung của Alharbi 2020, Arif 2010 và Phan Anh Dũng 2009 đã được đối chiếu lại với nguyên văn.

- **Số tự đo:** mọi con số độ chính xác của các bộ gõ là do chính tác giả đo trên bộ từ của họ, không so trực tiếp với nhau được.
- **Báo lỗi:** đọc kỹ 30 phiếu trên GitHub, chọn qua tìm kiếm nên không cho biết tần suất. Tần suất lấy từ phân tích 1.293 phiếu trước đó của dự án, bản này chưa có trong repo.
- **Mới đọc tóm tắt:** nghiên cứu Hàn Anh của Lee 2019.
- **Không mở được:** bài "Thử tìm kiểu gõ dấu chữ Việt nhanh nhất" của Trần Tư Bình, bài về nhầm chế độ gõ ở INTERACT 2021, các chủ đề trên Tinh tế và Apple Community.

Các nguồn bổ sung: [v7, IJCAI 2025](https://github.com/ducngg/v7), [CVNSS4.0](https://chuvietnhanh.sourceforge.net/ChuVNSongSong.htm), [Chữ Việt Nhanh](https://chuvietnhanh.sourceforge.net/Sach-ChuVietNhanh.pdf), [khôi phục dấu bằng ByT5](https://www.arxiv.org/pdf/2201.13242), [Vikey](https://github.com/tonyminibot/Vikey/blob/main/DECISIONS.md), [m17n Telex](https://github.com/mike-fabian/m17n-db/pull/18).
