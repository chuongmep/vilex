# Telex và VNI hỏng ở đâu: 30 vấn đề

Trong 30 vấn đề, 14 do kiểu gõ, 7 do phần mềm, 9 do hệ điều hành và ứng dụng. Vilex đã xong 9, bớt được 12, còn nguyên 9. Chưa tìm thấy thí nghiệm nào so Telex với VNI trên người thật.

Số của các dự án khác do chính tác giả tự đo, không so trực tiếp với nhau được. "Phiếu" là báo lỗi đếm từ 1.293 phiếu GitHub trong một phân tích trước của dự án, chưa có trong repo.

## Do kiểu gõ

Telex lấy chữ cái làm dấu, VNI lấy chữ số làm dấu, nên một phím có hai nghĩa.

| Số | Vấn đề | Bằng chứng | Vilex |
| --- | --- | --- | --- |
| 1 | Tiếng Anh thành chữ vô nghĩa: server thành sẻver | Telex thuần hỏng 9,8% của 390.186 từ trong câu trộn ([vietype](https://github.com/tuanopoly/vietype)) | Đã xong. Đổi nhầm 0,05%, Telex có kiểm tra âm tiết 12,4% |
| 2 | Từ Anh trùng âm tiết Việt: mix thành mĩ | Khoảng 7,8% số từ trong phụ đề Anh. [Gõ Nhanh](https://github.com/khaphanspace/gonhanh.org) ghi là không nhận ra được | Bớt được. mix, box, test, docs, best, last, own đúng theo câu. too, car, own đứng lẻ còn sai |
| 3 | Gõ đôi để huỷ dấu làm mất chữ: pass thành pas | Người muốn [torr ra tor](https://github.com/khaphanspace/gonhanh.org/issues/430), người muốn [giữ pass](https://github.com/LotusInputMethod/fcitx5-lotus/issues/774) | Đã xong. Không cần gõ đôi |
| 4 | Phím w một mình thành ư | [OpenKey 29](https://github.com/tuyenvm/OpenKey/issues/29) xin bỏ, người khác xin thêm | Đã xong. tw ra tư, web giữ nguyên |
| 5 | Bỏ dấu tự do nối nhầm chữ ở xa: queue thành quêu | [XKey 339](https://github.com/xmannv/xkey/issues/339) | Bớt được. queue đứng một mình còn sai |
| 6 | Tốn phím | Telex 4,68, VNI 4,72 phím mỗi chữ ([Phan Anh Dũng, 2009](https://aptech.fpt.edu.vn/phan-tich-ky-thuat-cac-kieu-go-tieng-viet.html)) | Bớt được. Bỏ dấu mũ bớt 12% số phím, 2 tới 5% số từ cần sửa |
| 7 | VNI dồn phím lên hàng số | 27,7% số phím (cùng bài). 31% người dùng pinyin gõ được hàng số không nhìn ([Wang, 2001](https://scispace.com/pdf/chinese-input-with-keyboard-and-eye-tracking-an-anatomical-3j0i3tqxk4.pdf)) | Đã xong. Dùng chữ hay số đều được |
| 8 | Phím số đụng số thật: a71 thành aá | [OpenKey 344](https://github.com/tuyenvm/OpenKey/issues/344) | Bớt được. A4, mp3, covid19 giữ nguyên |
| 9 | VIQR chiếm dấu câu | Dấu chấm, dấu hỏi, dấu nháy đều là lệnh | Đã xong |
| 10 | Khó tự đoán ra luật | Chưa ai đo thời gian học | Còn nguyên. Chưa có người thật thử |
| 11 | Phải bật tắt Anh Việt | Ba bài báo nhắc tới, chưa bài nào đo ([ví dụ](https://arxiv.org/pdf/2405.02573)) | Đã xong. Sai từ nào đổi từ đó |
| 12 | Trượt phím ra chữ có thật khác | 68,3% lỗi chính tả là chữ có thật ([khảo sát 2010](https://hanoimoi.vn/loi-chinh-ta-tieng-viet-dang-o-muc-bao-dong-246564.html)) | Còn nguyên. Không tự sửa vì dễ sửa nhầm |
| 13 | Quên một phím dấu | Máy sửa an toàn được 3,5 tới 4,2% ([Tim Sen](https://github.com/ngosen/timsen), giả lập) | Bớt được. Bật Đoán dấu còn thiếu thì bù được dấu mũ, mặc định tắt |
| 14 | Gõ không dấu bị đoán sai | Báo chí đúng 97 tới 99%, bình luận mạng 81 tới 83% (Tim Sen) | Còn nguyên. Tin nhắn mới đúng 77% |

## Do phần mềm

| Số | Vấn đề | Bằng chứng | Vilex |
| --- | --- | --- | --- |
| 15 | Đặt dấu thanh sai chỗ, hoà hay hòa | [OpenKey 62](https://github.com/tuyenvm/OpenKey/issues/62): VNI ra hứơng | Đã xong. Chọn được cả hai kiểu |
| 16 | Luật chặt quá, chặn tên riêng | [Bắc Kạn, Hồng Kông](https://github.com/khaphanspace/gonhanh.org/issues/393) | Đã xong. Đắk Lắk, Krông Búk gõ được |
| 17 | Từ Việt bị hiểu thành tiếng Anh: sẽ thành sex | Một lần sửa làm giữ đúng từ Anh tụt [từ 92,8% xuống 87,5%](https://github.com/bamboo-vi/bamboo-core/issues/31) | Bớt được. Sai khoảng 0,13% số từ khi gõ đủ dấu |
| 18 | Xoá một chữ nhưng máy chỉ quên một phím | chuws, xoá, ajk ra chuwajk | Đã xong. Xoá theo chữ đang thấy |
| 19 | Gõ tắt, tiếng lóng bị sửa | [qc thành quảng cáo](https://github.com/khaphanspace/gonhanh.org/issues/360) | Bớt được. ko, dc giữ nguyên, chưa có bảng gõ tắt |
| 20 | Mã, đường dẫn bị thêm dấu | useEffect | Bớt được. Đúng cả 18 ca thử |
| 21 | Không gõ được chữ như Suárez | Khoảng 0,2% số từ trên Wikipedia (Tim Sen) | Còn nguyên |

## Do hệ điều hành và ứng dụng

Phần lớn vì bộ gõ xoá chữ cũ rồi gõ lại, còn ứng dụng không biết có chuyện đó.

| Số | Vấn đề | Bằng chứng | Vilex |
| --- | --- | --- | --- |
| 22 | Ô địa chỉ trình duyệt nhân đôi chữ | 147 phiếu trong 12 tháng, nhiều nhất | Bớt được. Đã sửa cho các trình duyệt phổ biến trên Windows và macOS. Chưa thử trên máy Mac thật |
| 23 | Terminal và công cụ AI rối chữ | 69 phiếu | Bớt được. Linux đưa ra chữ đã xong, Windows và macOS còn gõ lại |
| 24 | Notepad mới của Windows 11 nuốt chữ | [EVKey 85](https://github.com/lamquangminh/EVKey/issues/85): Telex có sẵn của Windows không bị | Còn nguyên. Cần đi qua TSF |
| 25 | Quay lại thêm dấu sau dấu cách thì hỏng | [viettelex 40](https://github.com/ptrinh/viettelex/issues/40) | Bớt được. Trang web làm được, desktop thì chưa |
| 26 | Wayland không cho biết chữ quanh con trỏ | [text-input-v3](https://coral.googlesource.com/wayland-protocols-imx/+/refs/heads/4.14.98/unstable/text-input/text-input-unstable-v3.xml) để là tuỳ chọn | Còn nguyên. Chưa thử trên Wayland |
| 27 | macOS mất quyền thì bộ gõ ngừng | 35 phiếu | Còn nguyên. Cần quyền Trợ năng, chưa chạy trên máy Mac nào |
| 28 | iPhone báo sai chữ đang có | [dictus 530](https://github.com/getdictus/dictus-ios/issues/530) | Còn nguyên. Chưa có bản iPhone |
| 29 | Máy từ xa, máy ảo | 13 phiếu | Còn nguyên |
| 30 | Enter vừa chốt chữ vừa gửi tin | [Hướng dẫn của Chrome](https://developer.chrome.com/docs/modern-web-guidance/guides/forms/ime-safe-enter-submit) | Bớt được. Desktop chốt chữ trước, chưa thử với ứng dụng nhắn tin |

## Vì sao Vilex làm như vậy

| Phát hiện | Số liệu | Quyết định trong Vilex |
| --- | --- | --- |
| Đổi phím quen làm chậm | 32 xuống 27 từ mỗi phút, 10 người ([Jokinen 2017](https://userinterfaces.aalto.fi/wp-content/uploads/pn1601-jokinenA-1.pdf)) | Giữ nguyên cách gõ Telex và VNI |
| Sửa một từ bị máy sửa sai rất lâu | 5,5 giây, 150 người ([Alharbi 2020](https://vvise.iat.sfu.ca/user/data/papers/autocorrectfrustration.pdf)) | Không chắc thì để yên |
| Lỗi 1 tới 2% chưa ảnh hưởng rõ, 5% thì có | Hiệu suất xuống khoảng 26%, 12 người ([Arif 2010](https://vvise.iat.sfu.ca/user/data/papers/errorcostmodel.pdf)) | Đặt mục tiêu đổi oan dưới 1% |
| Một phím lật lại từ sai là đủ | Bớt 94 tới 96% số lần chuyển tiếng, tính trên giấy ([TypeAny 2008](https://aclanthology.org/www.mt-archive.info/IJCNLP-2008-Ehara.pdf)) | Chạm Shift để đổi |
| Bảng chọn chữ làm chậm gấp đôi | 40,3 thành 85,1 giây, 12 người (Wang 2001) | Không có bảng chọn |
| Người gõ nhanh bấm chồng phím | 25% số phím, 168.960 người ([Dhakal 2018](https://www.pokristensson.com/pubs/DhakalEtAlCHI2018.pdf)) | Nhận phím dấu ở mọi thứ tự |
| Sửa lùi quá xa gây khó chịu | Nên giới hạn 2 tới 3 từ ([PhraseFlow 2021](https://drustz.com/assets/pdfs/phraseflow.pdf)) | Chỉ sửa lại từ gần nhất |

Dấu thanh mang gần hết thông tin, dấu mũ thì máy đoán được. Phép tính riêng trên 25,3 triệu âm tiết phụ đề, chưa nhìn từ xung quanh:

| Chỉ cần gõ | Phím mỗi âm tiết | Máy chọn đúng |
| --- | --- | --- |
| Chữ trơn | 3,18 | 78,8% |
| Chữ và dấu mũ | 3,76 | 86,2% |
| Chữ và dấu thanh | 3,87 | 96,1% |
| Đủ dấu | 4,45 | 100% |

## Chưa ai nghiên cứu

- Tốc độ, tỷ lệ lỗi và thời gian học của Telex so với VNI trên người thật.
- Bao nhiêu người dùng mỗi kiểu, và tỷ lệ tiếng Anh trong tin nhắn thường ngày.
- Người gõ nhận ra và sửa dấu máy đoán sai như thế nào.

Có thể bắt đầu từ bộ [phím bấm thật của 45 người gõ Telex](https://github.com/dongphuthanh/Vietnamese_keystrokes), dự án chưa tải được tệp này.

Mức đọc nguồn: khoảng 130 nguồn, phần lớn đọc bằng công cụ trích từ toàn văn. Số của Alharbi 2020, Arif 2010 và Phan Anh Dũng 2009 đã đối chiếu với nguyên văn.
