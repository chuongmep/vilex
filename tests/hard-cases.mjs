// Cases made hard on purpose: names, code, English that matches Vietnamese, slang, rare rhymes, late marks.
// The first run got 64 of 81: 7 cases had a wrong expected text (fixed here), 4 real bugs were fixed in the core, the rest was left.
// Run: node tests/hard-cases.mjs. It only prints results to look at, reports no failures.
import { loadCore, typeKeys } from './helpers/core.mjs';

// each case is [keys, expected text]. A single string means that the keys give exactly that text
const GROUPS = {
  'Names and places': [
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
  'Code, paths, numbers': [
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
  'English that matches Vietnamese': [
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
  'Slang, abbreviations': [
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
  'Rare rhymes': [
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
  'Overlapping keys, late marks': [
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
    else wrong.push(`${name}: ${keys} -> ${result} (expected ${expected})`);
  }
  console.log(name, `${right}/${cases.length}`);
  total += cases.length;
  passed += right;
}
console.log('total', `${passed}/${total}`);
console.log(wrong.join('\n'));
