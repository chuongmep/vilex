// Gõ thử qua cầu nối của trang web: gõ câu, xoá lùi, chạm Shift, dời con trỏ, luật cũ, và gõ trên văn bản giữ riêng.
// Chạy: GO_TEST=/duong/dan/van-ban-do/ node tests/typing.mjs        N=150 là số câu lấy ở mỗi tệp
import assert from 'node:assert/strict';
import { Typer } from '../page/js/core.js';
import { loadCore, percent, readHeldOut, typeKeys } from './helpers/core.mjs';

const core = await loadCore({ guessMarks: true });

// ---- câu có đáp án. Trong phím, < là xoá lùi và ^ là chạm Shift

const CASES = {
  vilex: [
    ['vietj nam ', 'việt nam '],
    ['Tooi yeeu Vieetj Nam. ', 'Tôi yêu Việt Nam. '],
    ['hom nay troi mua.', 'hôm nay trời mưa.'],
    ['thasy <a ', 'thấy '],
    ['thaa<<<<dduowcj ', 'được '],
    ['chuws<ajk ', 'chạk '],
    ['tooi dungf github.com/test nhes ', 'tôi dùng github.com/test nhé '],
    ['a@test.com ', 'a@test.com '],
    ['mix ^', 'mĩ '],
    ['mix ^^', 'mix '],
    ['sex ^', 'sex '],
    ['useEffect(test) ', 'useEffect(test) '],
    ['ddi hocj, rooif veef ', 'đi học, rồi về '],
    ['thaaysf ', 'thầy '],
    ['vieetsj ', 'việt '],
    ['server_test ', 'server_test '],
    ['nguyeexn ', 'nguyễn '],
    ['NGUYEENX ', 'NGUYỄN '],
    ['DDi AAm ', 'Đi Âm '],
    ['100% ddungs ', '100% đúng '],
    ['dduongf ', 'đường '],
    ['truongf hocj ', 'trường học '],
    ['test thuwr xem ', 'test thử xem '],
    ['mp3 ', 'mp3 '],
    ['toi6 di9 hoc5 ', 'tôi đi học '],
    ["don't worry ", "don't worry "],
  ],
  telex: [
    ['test ', 'tét '],
    ['server ', 'server '],
    ['tieengs vieejt ', 'tiếng việt '],
  ],
  vni: [['tie61ng ', 'tiếng ']],
};

let wrong = 0;
for (const [kind, cases] of Object.entries(CASES)) {
  for (const [keys, expected] of cases) {
    const { text } = typeKeys(core, keys, { kind, commands: true });
    if (text === expected) continue;
    wrong++;
    console.log(`SAI ${kind} ${JSON.stringify(keys)}\n  cần ${expected}\n  ra  ${text}`);
  }
}

// ---- dời con trỏ rồi gõ tiếp hoặc đổi từ cũ

{
  const typer = typeKeys(core, 'thay ^^ ', { commands: false });
  typer.setText(typer.text, 3);
  const steps = [`${typer.text}|${typer.pos}`];
  for (const key of 'as') {
    typer.pressKey(key);
    steps.push(`${typer.text}|${typer.pos}`);
  }
  console.log('gõ thêm vào giữa từ:', steps.join('  '));
}
{
  core.reset();
  const typer = new Typer(core);
  typer.setText('tôi thích bàn này', 9);
  typer.setText('tôi thích bàn này', 13);
  assert.ok(typer.choices().words.includes('bàn'));
  console.log('các cách hiểu của từ cũ:', typer.choices().words.join(' '));
  for (let i = 0; i < 2; i++) {
    typer.switchWord();
    console.log('  đổi:', typer.text, typer.pos);
  }
}
console.log(wrong ? `CÓ ${wrong} LỖI` : 'ĐẠT HẾT');

// ---- chỉ gõ thanh, từng phím một, trên văn bản giữ riêng. Kết quả phải khớp với bản đo bằng Rust

const LINES = Number(process.env.N) || 150;
const TONES = { '\u0301': 's', '\u0300': 'f', '\u0309': 'r', '\u0303': 'x', '\u0323': 'j' };

const removeMarks = text =>
  text
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .replace(/đ/g, 'd')
    .replace(/Đ/g, 'D');

function toToneKeys(word) {
  const mark = [...word.normalize('NFD')].find(char => TONES[char]);
  return removeMarks(word) + (mark ? TONES[mark] : '');
}

function measure(file) {
  let total = 0;
  let right = 0;
  let slowest = 0;
  core.reset();
  for (const line of readHeldOut(file).split('\n').slice(0, LINES)) {
    const words = line.split(' ').map(word => word.normalize('NFC'));
    const typer = new Typer(core);
    for (const key of words.map(toToneKeys).join(' ') + ' ') {
      const start = performance.now();
      typer.pressKey(key);
      slowest = Math.max(slowest, performance.now() - start);
    }
    const typed = typer.text.trim().split(' ');
    total += words.length;
    right += words.filter((word, i) => typed[i] === word).length;
    typer.dispose();
  }
  const accuracy = percent(right, total, 2);
  console.log(`${file} chỉ gõ thanh: ${accuracy}, phím lâu nhất ${slowest.toFixed(1)} ms`);
}
for (const file of ['chat.dev', 'tat_mix.dev']) measure(file);
process.exit(wrong ? 1 : 0);
