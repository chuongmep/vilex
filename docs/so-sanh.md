# So sánh Telex, VNI và Vilex

- **VNI** chính xác nhất khi gõ đủ dấu.
- **Vilex** giữ tiếng Anh gần như nguyên vẹn mà vẫn dùng phím Telex, và là kiểu duy nhất ở đây cho bỏ dấu mũ.
- **Telex có kiểm tra âm tiết** ngang Vilex ở tin nhắn gõ đủ dấu, nhưng làm hỏng khoảng 12 trên 100 từ tiếng Anh.

Số do máy mô phỏng trên bản 0.1.0-alpha.3, chưa có người thật gõ thử. Bản 0.1.0-beta.1 chưa được đo lại trên hai văn bản này, vì chúng không nằm trong repo; các bộ ca tự sinh ở [phát triển](phat-trien.md#kiểm-tra) thì đã chạy lại. Telex và VNI là bản viết lại theo luật cũ, không phải UniKey, EVKey hay Gõ Nhanh.

## Tỷ lệ từ ra đúng

| Kiểu gõ | Tiếng Anh trên web | Tin nhắn tiếng Việt |
| --- | --- | --- |
| Telex thuần | 51,80% | 99,30% |
| Telex có kiểm tra âm tiết | 87,56% | 99,82% |
| VNI | 100% | 99,99% |
| Vilex mặc định, phím Telex | 99,95% | 99,82% |
| Vilex mặc định, phím VNI | 99,95% | 99,88% |
| Vilex bật đoán dấu, gõ đủ dấu | 99,91% | 99,79% |
| Vilex bật đoán dấu, bỏ dấu mũ | 99,91% | 95,06% |
| Vilex bật đoán dấu, không dấu | 99,91% | 77,68% |

Từ sai được tính trước khi bấm Shift. Ở tin nhắn gõ đủ dấu kiểu Telex, 92% số từ sai của Vilex sửa được bằng một lần chạm.

## Viết câu toàn tiếng Anh

Ngoài chữ cuối cùng còn phải xem chữ có nhảy lung tung lúc đang gõ không. Đo trên 171.530 từ:

| Bộ gõ | Đúng khi xong câu | Đúng ngay khi bấm dấu cách | Số phím làm chữ đang gõ hiện khác |
| --- | --- | --- | --- |
| Telex có kiểm tra âm tiết | 87,56% | 87,56% | 26,73% |
| Vilex alpha.2, đoán dấu bật sẵn | 99,78% | 99,53% | 1,84% |
| Vilex alpha.3, bật đoán dấu | 99,91% | 99,83% | 0,21% |
| Vilex alpha.3, mặc định tắt | 99,95% | 99,91% | 0,21% |

Vì vậy từ bản alpha.3, mục Đoán dấu còn thiếu mặc định tắt. Tắt thì chỉ ra những dấu đã gõ: toi di hoc giữ nguyên, tooi ddi hocj ra tôi đi học. Người hay gõ không dấu nên bật lại.

## Mix hay chọn riêng một kiểu

Mặc định là Mix, nhận cả Telex, VNI và tiếng Anh. Nếu bạn chỉ dùng một kiểu, chọn riêng Telex hoặc VNI thì phím của kiểu kia không bao giờ thành dấu. Chọn VNI là chắc nhất cho người viết nhiều tiếng Anh, vì dấu gõ bằng số nên không trùng với chữ tiếng Anh nào. Chọn Telex thì vẫn còn vài từ hai cách hiểu như Mix: queen, max, cow.

## Số phím mỗi chữ trong tin nhắn

Chưa tính dấu cách: Telex, VNI và Vilex đủ dấu đều 4,46. Vilex bỏ dấu mũ 3,91, bớt 12%. Vilex không dấu 3,22, bớt 28% nhưng sai hơn một phần năm số từ.

## Cùng một từ, mỗi kiểu ra gì

Mỗi từ gõ đứng một mình, chạy từ mã trong repo.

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
| max-width | mẵ-idth | max-width | max-width | max-width |

## Tốt và chưa tốt

| Kiểu | Làm tốt | Chưa tốt |
| --- | --- | --- |
| Telex | Quen tay, tay ở vùng chữ cái, không cần mô hình | Hỏng tiếng Anh, thường phải bật tắt Anh Việt |
| VNI | Chính xác nhất, không đụng tiếng Anh | Dồn phím lên hàng số, đụng số thật như A4 |
| Vilex | Nhận cả hai cách gõ, giữ tiếng Anh, bù dấu mũ nếu bật, sửa bằng một phím | Sai từ Anh trùng chữ Việt, kém khi không dấu, cần mô hình 4 MB |

Dự án từng xét hai kiểu mới. Tính cả dấu cách, Gõ Kết ít phím nhất (4,40 mỗi chữ, Telex 5,67) nhưng phải học lại nhiều nhất. Gõ Tâm 5,55, nhưng phím F và J ngược với Telex. Vilex được chọn vì người quen Telex hay VNI gõ được ngay.

## Cách đo

- Máy đổi văn bản đúng thành phím, gõ lại, rồi so từng từ với bản gốc.
- Tiếng Anh lấy từ phần train của [UD English EWT](https://github.com/UniversalDependencies/UD_English-EWT) (CC BY-SA 4.0), chỉ đo sau khi đã sửa xong luật. Phần test và dev của bộ này đã được xem lỗi khi sửa. Tin nhắn lấy từ [ViLexNorm](https://github.com/ngxtnhi/ViLexNorm) (CC BY-NC-SA 4.0, cấm thương mại). Theo ghi chép của dự án, hai nguồn này chỉ để đo, không dùng để huấn luyện.
- Tham số ban đầu chỉnh trên tập dev. Các vòng sửa sau có xem cả tập test của ViLexNorm để tránh làm hỏng, nên số tin nhắn có thể hơi đẹp hơn thực tế.
- Kết quả gốc trong [results](../results): english.txt (tiếng Anh), ablation_test.txt và ablation_dev.txt (tin nhắn), nhieu_ca.txt (ca tự sinh), test_cu.txt và test_thuan.txt (bản đầu, đo trên Tatoeba), ung_vien.txt (Gõ Tâm, Gõ Kết), pha.txt (81 ca khó).
- Số đo trên Wikipedia không đưa vào bảng, vì mô hình cũng học từ Wikipedia.
- Bản đầu đo trên câu Tatoeba: câu trộn Việt Anh đúng 99,47%, Telex có kiểm tra 95,11%, VNI 100%. Cách tạo tập câu trộn đó chưa được ghi lại nên không đo lại được.
- Tin nhắn qua các bản, gõ đủ dấu kiểu Telex: 99,72%, rồi 99,79%, nay 99,82%. Không dấu: 76,27%, rồi 77,69%, nay 77,68%.
- Thử bỏ từng phần của mô hình cho thấy bảng bộ ba âm tiết, chiếm 55% dung lượng, không giúp tin nhắn mà còn làm giảm 0,02 tới 0,33 điểm nếu người gõ giữ một thói quen. Chưa đo trên loại văn bản khác nên bản hiện tại vẫn giữ. Chi tiết trong [bài nghiên cứu](../paper/vilex.pdf).
- max và mã gõ cùng dãy phím trong Telex. Vilex nhìn từ đứng trước và đứng sau để chọn: giá max, mã giảm giá. Đứng một mình thì ra max, gõ tiếp số thì thành mã số. Câu không có gợi ý rõ vẫn có thể sai, khi đó chạm Shift.

Đo lại: xem [Chạy lại thí nghiệm](phat-trien.md#chạy-lại-thí-nghiệm-của-bài-nghiên-cứu).
