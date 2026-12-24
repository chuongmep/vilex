# So sánh Telex, VNI và Vilex

- **VNI** chính xác nhất khi gõ đủ dấu.
- **Vilex** hơn Telex rõ ở câu có tiếng Anh, và là kiểu duy nhất ở đây cho bỏ dấu mũ.
- **Telex có kiểm tra âm tiết** nhỉnh hơn Vilex một chút ở tin nhắn gõ đủ dấu.

Số do máy mô phỏng, chưa có người thật gõ thử. Telex và VNI là bản viết lại theo luật cũ, không phải UniKey, EVKey hay Gõ Nhanh.

## Tỷ lệ từ ra đúng

| Kiểu gõ | Câu đời thường | Câu tiếng Anh | Câu trộn Việt Anh | Tin nhắn |
| --- | --- | --- | --- | --- |
| Telex thuần | 98,73% | 54,94% | 81,89% | 99,27% |
| Telex có kiểm tra âm tiết | 99,56% | 86,56% | 95,11% | 99,82% |
| VNI | 99,99% | 100% | 100% | 99,98% |
| Vilex, đủ dấu kiểu Telex | 99,89% | 99,75% | 99,47% | 99,72% |
| Vilex, đủ dấu kiểu VNI | 99,87% | 99,75% | 99,76% | 99,68% |
| Vilex, bỏ dấu mũ | 98,04% | 99,75% | 98,16% | 95,08% |
| Vilex, không dấu | 88,48% | 99,75% | 91,80% | 77,05% |

Từ sai được tính trước khi bấm Shift. Ở tin nhắn gõ đủ dấu kiểu Telex, 83% số từ sai của Vilex sửa được bằng một lần chạm.

## Số phím mỗi chữ trong tin nhắn

Chưa tính dấu cách: Telex, VNI và Vilex đủ dấu đều 4,46. Vilex bỏ dấu mũ 3,91, bớt 12%. Vilex không dấu 3,22, bớt 28% nhưng sai gần một phần tư số từ.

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
| Vilex | Nhận cả hai cách gõ, giữ tiếng Anh, tự bù dấu mũ, sửa bằng một phím | Sai từ Anh trùng chữ Việt, kém khi không dấu, cần mô hình 4 MB |

Dự án từng xét hai kiểu mới. Tính cả dấu cách, Gõ Kết ít phím nhất (4,40 mỗi chữ, Telex 5,67) nhưng phải học lại nhiều nhất. Gõ Tâm 5,55, nhưng phím F và J ngược với Telex. Vilex được chọn vì người quen Telex hay VNI gõ được ngay.

## Cách đo

- Máy đổi văn bản đúng thành phím, gõ lại, rồi so từng từ với bản gốc.
- Câu đời thường và tiếng Anh lấy từ [Tatoeba](https://tatoeba.org/en/downloads) (CC BY 2.0 FR). Tin nhắn lấy từ [ViLexNorm](https://github.com/ngxtnhi/ViLexNorm) (CC BY-NC-SA 4.0, cấm thương mại). Theo ghi chép của dự án, hai nguồn này chỉ để đo, không dùng để huấn luyện.
- Tham số chỉnh trên tập dev, không chạm tập test.
- Kết quả gốc trong [results](../results): test_cu.txt (Telex, VNI), test_thuan.txt (Vilex), ung_vien.txt (Gõ Tâm, Gõ Kết), pha.txt (81 ca khó).
- Số đo trên Wikipedia không đưa vào bảng, vì mô hình cũng học từ Wikipedia.
- Các bảng trên đo trước khi sửa lỗi tes ra tế. Đo lại riêng phần thay đổi trên tập test của ViLexNorm, tách câu theo cách khác nên số không so thẳng với bảng: Telex 99,71% thành 99,72%, bỏ dấu mũ giữ 94,97%. Người gõ bỏ dấu mũ mà Vilex chưa kịp quen thì giảm từ 93,45% còn 92,85%.
- Sau đó bộ ca tự sinh tìm ra thêm khoảng mười lỗi, trong đó có lỗi trùng mã trong bảng của mô hình. Sửa xong, trên cùng tập test: Telex 99,75%, VNI 99,79%, bỏ dấu mũ 95,11%, không dấu từ 76,27% lên 77,62%. Các bảng trên và bài nghiên cứu vẫn là số của bản trước.
- Vòng sửa tiếp theo, trên tin nhắn thật của ViLexNorm (tập test, tập dev): gõ đủ dấu Telex 99,79% và 99,83%, VNI 99,85% và 99,93%. Bỏ dấu mũ 95,07% và 95,26%, không dấu 77,69% và 77,98%. Khoảng một phần năm số lỗi Telex còn lại là dữ liệu đặt dấu kiểu cũ như hoá, thuỷ.
- Thử bỏ từng phần của mô hình cho thấy bảng bộ ba âm tiết, chiếm 55% dung lượng, không giúp tin nhắn mà còn làm giảm 0,05 tới 1,7 điểm. Chưa đo trên loại văn bản khác nên bản hiện tại vẫn giữ. Chi tiết trong [bài nghiên cứu](../paper/vilex.pdf).
- max và mã gõ cùng dãy phím trong Telex. Vilex nhìn từ đứng trước và đứng sau để chọn: giá max, mã giảm giá. Đứng một mình thì ra max, gõ tiếp số thì thành mã số. Câu không có gợi ý rõ vẫn có thể sai, khi đó chạm Shift.
- Cách tạo tập câu trộn Việt Anh chưa được ghi lại.

Đo lại: `MAX=100000 ./target/release/bench ../model/ship.bin Telex,Vni,Tone,Bare,Mixed <các tệp văn bản>` trong thư mục core.
