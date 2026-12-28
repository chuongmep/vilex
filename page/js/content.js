// Figures and text of the page. The numbers come from results/test_thuan.txt and test_cu.txt.
// The English version of every sentence here is in english.js, keyed by the exact Vietnamese sentence.

// Each example is [keys, text]. ^ is one tap on Shift.
export const EXAMPLES = [
  {
    title: 'Gõ như đang quen',
    text: 'Telex, VNI, hay mỗi từ một kiểu. Dấu đặt lúc nào cũng được, kể cả bấm hơi lộn thứ tự.',
    examples: [
      ['tooi yeeu tieengs vieejt ', 'tôi yêu tiếng việt'],
      ['to6i ye6u tie6ng1 vie6t5 ', 'tôi yêu tiếng việt'],
      ['dw suwcs ddi lamf ', 'dư sức đi làm'],
    ],
  },
  {
    title: 'Lười thì bỏ dấu mũ',
    text: 'Bật Đoán dấu còn thiếu rồi chỉ gõ dấu thanh, máy bù ă, â, ê, ô, ơ, ư, đ. Bỏ hết dấu cũng gõ được, nhưng hay sai hơn.',
    guessMarks: true,
    examples: [
      ['toi dang hocj cachs gox nhanh ', 'tôi đang học cách gõ nhanh'],
      ['truongf minhf duocj nghir ', 'trường mình được nghỉ'],
      ['hom nay troi dep ', 'hôm nay trời đẹp'],
    ],
  },
  {
    title: 'Sai thì chạm Shift',
    text: 'Chạm Shift, hoặc phím Đổi trên điện thoại, để đổi cả từ vừa gõ. Chạm tiếp để xem cách khác. Tiếng Anh xen giữa thường không cần chạm.',
    examples: [
      ['nghe nhacj too ^loud ', 'nghe nhạc too loud'],
      ['minhf cos meeting voiws team ', 'mình có meeting với team'],
      ['mix ddoof uoongs ', 'mix đồ uống'],
    ],
  },
];

// ours is the Vilex column, which is colored. value sets the length, label is shown.
export const CHARTS = [
  {
    title: 'Từ tiếng Anh bị đổi, trong 100 từ',
    max: 48.2,
    bars: [
      { name: 'Telex thuần', value: 48.2, label: '48,2' },
      { name: 'Telex có kiểm tra âm tiết', value: 12.4, label: '12,4' },
      { name: 'Vilex', value: 0.05, label: '0,05', ours: true },
      { name: 'VNI', value: 0, label: '0' },
    ],
  },
  {
    title: 'Số phím cho mỗi chữ trong tin nhắn',
    max: 4.46,
    bars: [
      { name: 'Telex', value: 4.46, label: '4,46' },
      { name: 'VNI', value: 4.46, label: '4,46' },
      { name: 'Vilex, gõ đủ dấu', value: 4.46, label: '4,46', ours: true },
      { name: 'Vilex, bỏ dấu mũ', value: 3.91, label: '3,91', ours: true },
    ],
  },
];

// cells: measure, Telex with syllable check, VNI, Vilex with all marks, Vilex without vowel marks
// best: the best columns in the row, shown in bold
export const COMPARISON = [
  {
    cells: ['Đúng ở câu đời thường', '99,56%', '99,99%', '99,89%', '98,04%'],
    best: [2],
  },
  {
    cells: ['Đúng ở câu tiếng Anh', '87,56%', '100%', '99,95%', '99,91%'],
    best: [2],
  },
  {
    cells: ['Đúng ở câu trộn Việt và Anh', '95,11%', '100%', '99,47%', '98,16%'],
    best: [2],
  },
  {
    cells: ['Đúng ở tin nhắn', '99,82%', '99,99%', '99,82%', '95,06%'],
    best: [2],
  },
  {
    cells: ['Số phím mỗi chữ', '4,46', '4,46', '4,46', '3,91'],
    best: [4],
  },
  {
    cells: ['Phím nằm trên hàng số', 'không', 'khoảng 28%', 'không', 'không'],
    best: [1, 3, 4],
  },
  {
    cells: ['Từ sai sửa được bằng một lần chạm', 'không có', 'không có', '92%', '80%'],
    best: [3],
  },
];

// typing style, everyday sentences, mixed with English, social media messages, keys per syllable
export const ACCURACY = [
  ['Đủ dấu, kiểu Telex', '99,9%', '99,5%', '99,8%', '4,46'],
  ['Đủ dấu, kiểu VNI', '99,9%', '99,8%', '99,9%', '4,46'],
  ['Chỉ dấu thanh, bỏ dấu mũ', '98,0%', '98,2%', '95,1%', '3,91'],
  ['Không dấu', '88,5%', '91,8%', '77,7%', '3,22'],
  ['Mỗi từ một kiểu, bốc ngẫu nhiên', '93,8%', '95,0%', '90,2%', '4,16'],
];

// option, keys per marked syllable, English words changed, to learn, verdict
export const OPTIONS = [
  ['Telex có kiểm tra âm tiết', '5,67', '12,4%', 'không', 'Quen tay nhất, hỏng ở tiếng Anh'],
  ['VNI', '5,67', '0%', 'không', 'Giữ tiếng Anh tốt nhất, dồn phím lên hàng số'],
  ['Gõ không dấu hoàn toàn', 'khoảng 4,2', '0,09%', 'không', 'Tin nhắn sai gần một phần tư số từ'],
  ['Vilex', '5,04 tới 5,67', '0,05%', '1 phím', 'Được chọn'],
];

export const Status = { DONE: 'Đã xong', PARTIAL: 'Bớt được', OPEN: 'Còn nguyên' };

export const ISSUES = [
  {
    issue: 'Tiếng Anh ra chữ vô nghĩa (server thành sẻver)',
    status: Status.DONE,
    answer:
      'Đọc cả câu để biết đang viết tiếng nào. 0,05 từ trên 100 bị đổi, Telex có kiểm tra âm tiết là 12,4.',
  },
  {
    issue: 'Từ Anh trùng chữ Việt (mix và mĩ)',
    status: Status.PARTIAL,
    answer: 'mix, box, test nhận đúng theo câu. car, cow, own đứng lẻ vẫn sai, chạm Shift một lần.',
  },
  {
    issue: 'Gõ đôi để huỷ dấu làm mất chữ (pass thành pas)',
    status: Status.DONE,
    answer: 'Không cần gõ đôi để huỷ nữa. pass, coffee, messi giữ nguyên.',
  },
  {
    issue: 'Phím w một mình thành ư',
    status: Status.DONE,
    answer: 'tw ra tư, còn web và wow giữ nguyên.',
  },
  {
    issue: 'Bỏ dấu tự do nối nhầm chữ ở xa',
    status: Status.PARTIAL,
    answer: 'vietje vẫn ra việt. queue đứng đầu câu vẫn thành quêu.',
  },
  {
    issue: 'Tốn phím',
    status: Status.PARTIAL,
    answer: 'Bỏ dấu mũ thì bớt 12% số phím, đổi lại 2 tới 5 từ trên 100 cần sửa.',
  },
  {
    issue: 'VNI dồn phím lên hàng số',
    status: Status.DONE,
    answer: 'Dùng chữ hay số đều được, không bắt chọn.',
  },
  {
    issue: 'Phím số đụng số thật',
    status: Status.PARTIAL,
    answer: 'A4, mp3, covid19 giữ nguyên. Từ thường dính số ở cuối vẫn có thể bị hiểu là dấu.',
  },
  {
    issue: 'VIQR chiếm dấu câu',
    status: Status.DONE,
    answer: 'Dấu câu chỉ là dấu câu.',
  },
  {
    issue: 'Khó học, khó tự đoán ra luật',
    status: Status.OPEN,
    answer: 'Chưa có người thật thử nên chưa biết.',
  },
  {
    issue: 'Phải bật tắt Anh Việt',
    status: Status.DONE,
    answer: 'Không có nút chuyển. Từ nào đoán sai thì đổi riêng từ đó.',
  },
  {
    issue: 'Trượt phím ra một chữ có thật khác',
    status: Status.OPEN,
    answer: 'Máy không tự sửa, vì sửa nhầm còn khó chịu hơn.',
  },
  {
    issue: 'Quên một phím dấu',
    status: Status.PARTIAL,
    answer:
      'Bật Đoán dấu còn thiếu thì máy bù được dấu mũ. Mặc định tắt, để câu tiếng Anh không bị thêm dấu.',
  },
  {
    issue: 'Gõ không dấu bị đoán sai',
    status: Status.OPEN,
    answer: 'Tin nhắn mới đúng 77% số từ. Cần dữ liệu trò chuyện được phép dùng để học thêm.',
  },
  {
    issue: 'Đặt dấu thanh sai chỗ',
    status: Status.DONE,
    answer: 'Tự đặt lại khi gõ thêm chữ, chọn được hòa hay hoà.',
  },
  {
    issue: 'Chặn nhầm tên riêng',
    status: Status.DONE,
    answer: 'Đắk Lắk, Krông Búk, Bắc Kạn, Hồng Kông gõ được.',
  },
  {
    issue: 'Từ Việt bị hiểu thành tiếng Anh',
    status: Status.PARTIAL,
    answer: 'Khoảng 0,13% số từ Việt trong tin nhắn ra sai khi gõ đủ dấu.',
  },
  {
    issue: 'Xoá lùi rồi gõ tiếp thì hỏng',
    status: Status.DONE,
    answer: 'Xoá theo chữ đang thấy, phím cũ của chữ đó cũng bị quên.',
  },
  {
    issue: 'Gõ tắt và tiếng lóng',
    status: Status.PARTIAL,
    answer:
      'ko, dc, vkl giữ nguyên. Bản máy tính có bảng gõ tắt, trang web thì chưa. khphá chưa gõ được.',
  },
  {
    issue: 'Mã, đường dẫn bị thêm dấu',
    status: Status.PARTIAL,
    answer: 'Đúng cả 18 ca khó đã thử.',
  },
  {
    issue: 'Chữ nước ngoài có dấu (Suárez)',
    status: Status.OPEN,
    answer: 'Chưa có cách gõ.',
  },
  {
    issue: 'Ô địa chỉ trình duyệt nhân đôi chữ',
    status: Status.PARTIAL,
    answer: 'Do trình duyệt tự điền. Bản cài đã xử lý cho các trình duyệt phổ biến.',
  },
  {
    issue: 'Terminal và công cụ AI rối chữ',
    status: Status.PARTIAL,
    answer: 'Linux đưa ra chữ đã xong. Windows và macOS còn xoá rồi gõ lại.',
  },
  {
    issue: 'Notepad mới của Windows 11 nuốt chữ',
    status: Status.OPEN,
    answer: 'Bản cài đi qua TSF thì tránh được.',
  },
  {
    issue: 'Quay lại thêm dấu sau dấu cách',
    status: Status.PARTIAL,
    answer: 'Trong trang này được. Bản cài còn tuỳ ứng dụng có cho đọc chữ cũ hay không.',
  },
  {
    issue: 'Linux Wayland không cho biết chữ quanh con trỏ',
    status: Status.OPEN,
    answer: 'Phải chờ các ứng dụng hỗ trợ.',
  },
  {
    issue: 'macOS đổi bản làm bộ gõ ngừng chạy',
    status: Status.OPEN,
    answer: 'Đi qua InputMethodKit thì đỡ phải xin quyền Accessibility.',
  },
  {
    issue: 'iPhone báo sai chữ đang có',
    status: Status.OPEN,
    answer: 'Bàn phím phải tự nhận ra và ngừng sửa.',
  },
  {
    issue: 'Máy từ xa, máy ảo, iPhone Mirroring',
    status: Status.OPEN,
    answer: 'Kiểu gõ không can thiệp được.',
  },
  {
    issue: 'Enter vừa chốt chữ vừa gửi tin',
    status: Status.PARTIAL,
    answer: 'Bản cài chốt chữ trước rồi mới chuyển Enter đi. Chưa thử với ứng dụng nhắn tin.',
  },
];

// Sentences for the self-test, ten are drawn each time
export const SENTENCES = [
  'Hôm nay trời đẹp nên tôi đi bộ đến chỗ làm',
  'Bạn gửi giúp mình file báo cáo trước ba giờ nhé',
  'Mình vừa update app xong mà vẫn còn lỗi cũ',
  'Cuối tuần này cả nhà về quê thăm ông bà',
  'Team đã review thiết kế và muốn đổi màu nút',
  'Chiều qua mưa to quá nên đường về ngập hết',
  'Anh nhớ mua thêm sữa và bánh mì cho con',
  'Khách muốn xem demo sản phẩm vào sáng thứ sáu',
  'Quán này nấu ngon mà giá cũng dễ chịu lắm',
  'Mình sẽ test lại trên iPhone rồi báo kết quả',
];
