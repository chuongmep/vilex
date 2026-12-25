// Các ca cố ý làm khó: tên riêng, mã, từ Anh trùng chữ Việt, tiếng lóng, vần hiếm, bỏ dấu muộn.
// Lần chạy đầu đúng 64 trên 81: 7 ca do viết sai mong muốn (đã sửa ở đây), 4 lỗi thật đã sửa trong lõi, còn lại để nguyên.
// Chạy: node tests/hard-cases.mjs. Bài này chỉ in kết quả để xem, không báo lỗi.
import { loadCore, typeKeys } from './helpers/core.mjs';

// mỗi ca là [phím gõ, chữ mong muốn]. Chỉ ghi một chuỗi khi phím nào ra đúng chữ đó
const GROUPS = {
  'Tên riêng, địa danh': [
    ['DDawks Lawks', 'Đắk Lắk'],
    ['Krông Buks', 'Krông Búk'],
    ['Bawcs Kanj', 'Bắc Kạn'],
    'Pleiku',
    ['Nguyeexn Vawn Huyf', 'Nguyễn Văn Hùy'],
    'Erling Haaland',
    ['Messi vaf Ronaldo', 'Messi và Ronaldo'],
    'Suarez',
    'Lionel Messi',
    ['Hoaf Lacj', 'Hòa Lạc'],
    'Taylor Swift',
    ['anh Tuaans', 'anh Tuấn'],
  ],
  'Mã, đường dẫn, số': [
    'useEffect',
    'git push origin main',
    'npm run dev',
    'https://vnexpress.net/the-thao',
    'file_name_test.txt',
    'user@test.com',
    'C:\\Users\\test',
    'for (let i = 0; i < 10; i++)',
    'SELECT * FROM users',
    'max-width: 100px',
    'sha256',
    'arm64',
    'A4',
    ['phongf 101', 'phòng 101'],
    '100W',
    '11h30',
    'return res.json(err)',
    'class Foo extends Bar',
  ],
  'Anh trùng âm tiết Việt': [
    ['mix ddoof', 'mix đồ'],
    ['box nayf', 'box này'],
    ['sex vaf cos', 'sẽ và có'],
    ['haf nooij', 'hà nội'],
    'is this ok',
    'six of us',
    ['tooi ddi gym', 'tôi đi gym'],
    'now or never',
    ['nghe nhacj too quas', 'nghe nhạc too quá'],
    ['queue ddaayf', 'queue đầy'],
    ['form ddawng kys', 'form đăng ký'],
    ['car naf nhaf', 'cả nà nhà'],
    'own',
    ['nhaf cos car', 'nhà có car'],
    'her booster',
    'as you wish',
  ],
  'Tiếng lóng, viết tắt': [
    'ko dc',
    'vkl',
    ['zaayj har', 'zậy hả'],
    ['khphas', 'khphá'],
    'ntn r',
    'j z tr',
    ['gheej', 'ghệ'],
    ['luoon ddi mas', 'luôn đi má'],
    'hihi haha',
    'okie nha',
  ],
  'Vần hiếm': [
    ['loongf ngwcj', 'lồng ngực'],
    ['xooong nooif', 'xoong nồi'],
    ['huow tay', 'huơ tay'],
    ['uyjch', 'uỵch'],
    ['khuyur tay', 'khuỷu tay'],
    ['ngoawnf ngoeof', 'ngoằn ngoèo'],
    ['quows', 'quớ'],
    ['thuowr aays', 'thuở ấy'],
    ['gif', 'gì'],
    ['giuwowngf', 'giường'],
    ['quoocs', 'quốc'],
    ['gioongs', 'giống'],
  ],
  'Gõ chồng phím, bỏ dấu muộn': [
    ['vieejt', 'việt'],
    ['vietje', 'việt'],
    ['vietej', 'việt'],
    ['ddduowcj', 'được'],
    ['duowcdj', 'được'],
    ['dduocwj', 'được'],
    ['nguwowif', 'người'],
    ['nguoiwf', 'người'],
    ['nguoiwf ta', 'người ta'],
    ['ngwowif', 'người'],
    ['thasng', 'tháng'],
    ['hojc', 'học'],
    ['tuyeen', 'tuyên'],
  ],
};

const core = await loadCore({ guessMarks: true });
const wrong = [];
let total = 0;
let passed = 0;
for (const [name, cases] of Object.entries(GROUPS)) {
  let right = 0;
  for (const item of cases) {
    const [keys, expected] = Array.isArray(item) ? item : [item, item];
    const result = typeKeys(core, keys + ' ').text.trim();
    if (result === expected) right++;
    else wrong.push(`${name}: ${keys} -> ${result} (muốn ${expected})`);
  }
  console.log(name, `${right}/${cases.length}`);
  total += cases.length;
  passed += right;
}
console.log('tổng', `${passed}/${total}`);
console.log(wrong.join('\n'));
