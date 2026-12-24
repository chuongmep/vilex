// Số liệu và chữ của trang. Số lấy từ results/test_thuan.txt, test_cu.txt, ung_vien.txt.
const VI_DU = [
  { h: 'Gõ như đang quen', p: 'Telex, VNI, hay mỗi từ một kiểu. Dấu đặt lúc nào cũng được, kể cả bấm hơi lộn thứ tự.', e: [['tooi yeeu tieengs vieejt ', 'tôi yêu tiếng việt'], ['to6i ye6u tie6ng1 vie6t5 ', 'tôi yêu tiếng việt'], ['dw suwcs ddi lamf ', 'dư sức đi làm']] },
  { h: 'Lười thì bỏ dấu mũ', p: 'Chỉ cần dấu thanh, máy tự bù ă, â, ê, ô, ơ, ư, đ. Bỏ hết dấu cũng gõ được, nhưng hay sai hơn.', e: [['toi dang hocj cachs gox nhanh ', 'tôi đang học cách gõ nhanh'], ['truongf minhf duocj nghir ', 'trường mình được nghỉ'], ['hom nay troi dep ', 'hôm nay trời đẹp']] },
  { h: 'Sai thì chạm Shift', p: 'Chạm Shift, hoặc phím Đổi trên điện thoại, để đổi cả từ vừa gõ. Chạm tiếp để xem cách khác. Tiếng Anh xen giữa thường không cần chạm.', e: [['nghe nhacj too ^loud ', 'nghe nhạc too loud'], ['minhf cos meeting vois team ', 'mình có meeting với team'], ['mix ddoof uoongs ', 'mix đồ uống']] },
];
const COT = [
  { h: 'Từ tiếng Anh bị đổi, trong 100 từ', max: 45.1, r: [['Telex thuần', 45.1, '45,1'], ['Telex có kiểm tra âm tiết', 13.4, '13,4'], ['Gõ Thuận', .25, '0,25', 1], ['VNI', 0, '0']] },
  { h: 'Số phím cho mỗi chữ trong tin nhắn', max: 4.46, r: [['Telex', 4.46, '4,46'], ['VNI', 4.46, '4,46'], ['Gõ Thuận, gõ đủ dấu', 4.46, '4,46', 1], ['Gõ Thuận, bỏ dấu mũ', 3.91, '3,91', 1]] },
];
const DOAN = [
  ['Đủ dấu, kiểu Telex', '99,9%', '99,5%', '99,7%', '4,46'],
  ['Đủ dấu, kiểu VNI', '99,9%', '99,8%', '99,7%', '4,46'],
  ['Chỉ dấu thanh, bỏ dấu mũ', '98,0%', '98,2%', '95,1%', '3,91'],
  ['Không dấu', '88,5%', '91,8%', '77,1%', '3,22'],
  ['Mỗi từ một kiểu, bốc ngẫu nhiên', '93,8%', '95,0%', '89,7%', '4,16'],
];
const PHUONG_AN = [
  ['Telex có kiểm tra âm tiết', '5,67', '13,4%', 'không', 'Quen tay nhất, hỏng ở tiếng Anh'],
  ['VNI', '5,67', '0%', 'không', 'Giữ tiếng Anh tốt nhất, dồn phím lên hàng số'],
  ['Gõ Tâm', '5,55', 'gần 0', '5 điều', 'Tay ở hàng giữa, nhưng F và J ngược với Telex'],
  ['Gõ Kết', '4,40', '0,12%', '7 phím kết', 'Ít phím nhất, phải học lại nhiều nhất'],
  ['Gõ không dấu hoàn toàn', 'khoảng 4,2', '0,25%', 'không', 'Tin nhắn sai gần một phần tư số từ'],
  ['Gõ Thuận', '5,04 tới 5,67', '0,25%', '1 phím', 'Được chọn'],
];
const X = 'Đã xong', B = 'Bớt được', C = 'Còn nguyên';
const VAN_DE = [
  ['Tiếng Anh ra chữ vô nghĩa (server thành sẻver)', X, 'Đọc cả câu để biết đang viết tiếng nào. 0,25 từ trên 100 bị đổi, Telex có kiểm tra âm tiết là 13,4.'],
  ['Từ Anh trùng chữ Việt (mix và mĩ)', B, 'mix, box, test nhận đúng theo câu. too, car, own đứng lẻ vẫn sai, chạm Shift một lần.'],
  ['Gõ đôi để huỷ dấu làm mất chữ (pass thành pas)', X, 'Không cần gõ đôi để huỷ nữa. pass, coffee, messi giữ nguyên.'],
  ['Phím w một mình thành ư', X, 'tw ra tư, còn web và wow giữ nguyên.'],
  ['Bỏ dấu tự do nối nhầm chữ ở xa', B, 'vietje vẫn ra việt. queue đứng đầu câu vẫn thành quêu.'],
  ['Tốn phím', B, 'Bỏ dấu mũ thì bớt 12% số phím, đổi lại 2 tới 5 từ trên 100 cần sửa.'],
  ['VNI dồn phím lên hàng số', X, 'Dùng chữ hay số đều được, không bắt chọn.'],
  ['Phím số đụng số thật', B, 'A4, mp3, covid19 giữ nguyên. Từ thường dính số ở cuối vẫn có thể bị hiểu là dấu.'],
  ['VIQR chiếm dấu câu', X, 'Dấu câu chỉ là dấu câu.'],
  ['Khó học, khó tự đoán ra luật', C, 'Chưa có người thật thử nên chưa biết.'],
  ['Phải bật tắt Anh Việt', X, 'Không có nút chuyển. Từ nào đoán sai thì đổi riêng từ đó.'],
  ['Trượt phím ra một chữ có thật khác', C, 'Máy không tự sửa, vì sửa nhầm còn khó chịu hơn.'],
  ['Quên một phím dấu', B, 'Quên dấu mũ thì máy bù được. Quên dấu thanh thì máy để yên nếu bạn đang gõ đủ dấu.'],
  ['Gõ không dấu bị đoán sai', C, 'Tin nhắn mới đúng 77% số từ. Cần dữ liệu trò chuyện được phép dùng để học thêm.'],
  ['Đặt dấu thanh sai chỗ', X, 'Tự đặt lại khi gõ thêm chữ, chọn được hòa hay hoà.'],
  ['Chặn nhầm tên riêng', X, 'Đắk Lắk, Krông Búk, Bắc Kạn, Hồng Kông gõ được.'],
  ['Từ Việt bị hiểu thành tiếng Anh', B, 'Khoảng 0,17% số từ Việt trong tin nhắn ra sai khi gõ đủ dấu.'],
  ['Xoá lùi rồi gõ tiếp thì hỏng', X, 'Xoá theo chữ đang thấy, phím cũ của chữ đó cũng bị quên.'],
  ['Gõ tắt và tiếng lóng', B, 'ko, dc, vkl giữ nguyên. khphá chưa gõ được, và chưa có bảng gõ tắt.'],
  ['Mã, đường dẫn bị thêm dấu', B, 'Đúng 17 trên 18 ca khó. max-width bị đổi thành mã-width.'],
  ['Chữ nước ngoài có dấu (Suárez)', C, 'Chưa có cách gõ.'],
  ['Ô địa chỉ trình duyệt nhân đôi chữ', C, 'Do trình duyệt tự điền. Bản cài phải xử lý riêng từng trình duyệt.'],
  ['Terminal và công cụ AI rối chữ', C, 'Bản cài chỉ nên đưa ra chữ đã xong, không xoá rồi gõ lại.'],
  ['Notepad mới của Windows 11 nuốt chữ', C, 'Bản cài đi qua TSF thì tránh được.'],
  ['Quay lại thêm dấu sau dấu cách', B, 'Trong trang này được. Bản cài còn tuỳ ứng dụng có cho đọc chữ cũ hay không.'],
  ['Linux Wayland không cho biết chữ quanh con trỏ', C, 'Phải chờ các ứng dụng hỗ trợ.'],
  ['macOS đổi bản làm bộ gõ ngừng chạy', C, 'Đi qua InputMethodKit thì đỡ phải xin quyền Accessibility.'],
  ['iPhone báo sai chữ đang có', C, 'Bàn phím phải tự nhận ra và ngừng sửa.'],
  ['Máy từ xa, máy ảo, iPhone Mirroring', C, 'Kiểu gõ không can thiệp được.'],
  ['Enter vừa chốt chữ vừa gửi tin', C, 'Bản cài phải chốt chữ trước rồi mới chuyển Enter đi.'],
];
const CAU = ['Hôm nay trời đẹp nên tôi đi bộ đến chỗ làm', 'Bạn gửi giúp mình file báo cáo trước ba giờ nhé', 'Mình vừa update app xong mà vẫn còn lỗi cũ', 'Cuối tuần này cả nhà về quê thăm ông bà', 'Team đã review thiết kế và muốn đổi màu nút',
  'Chiều qua mưa to quá nên đường về ngập hết', 'Anh nhớ mua thêm sữa và bánh mì cho con', 'Khách muốn xem demo sản phẩm vào sáng thứ sáu', 'Quán này nấu ngon mà giá cũng dễ chịu lắm', 'Mình sẽ test lại trên iPhone rồi báo kết quả'];
