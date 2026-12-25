// 6.000 ca cho cầu nối trang web (page/js/core.js) với lõi wasm: chữ ngoài tiếng Việt như emoji, chữ Hán, ký tự ngoài BMP
// đứng trước, sau hoặc giữa các từ. Trình duyệt đếm vị trí theo UTF-16, lõi Rust đếm theo ký tự, nên dễ lệch.
// Đáp án là chính chữ tiếng Việt lấy từ core/tests/thuan.txt. Chạy: node tests/web-bridge.mjs
import fs from 'node:fs';
import { loadCore, root, typeKeys } from './helpers/core.mjs';

const CASES = 6000;
const MAX_SHOWN = 6;
const VNI = 2; // số hiệu kiểu gõ trong gt_opts
const VAGUE = '(Nhập nhằng, không tính)';

// chữ ngoài tiếng Việt, có chữ cần hai đơn vị UTF-16
const FOREIGN = '😀 👍🏽 👨‍👩‍👧 中文 日本 𝓧 𝄞 → © € ñ Ω 한국 🇻🇳'.split(' ');
// chữ cái của thứ tiếng khác dính liền thì thành một từ với chữ Việt: ban5日本 có hai cách hiểu, đếm riêng
const isLetter = text => /\p{L}/u.test(text);
// max hay mã, own hay ơn: chỉ từ bên cạnh mới phân biệt được, mà ở đây từ bên cạnh lấy ngẫu nhiên nên "đã ơn" cũng có thể là "đã own"
// (xem HINTS ở core/src/engine/lexicon.rs và english_words_inside_vietnamese ở core/tests/typing.rs)
const TWINS = new Set('max air best bots docs last low mix ops own row see six trust'.split(' '));

const core = await loadCore();

// ---- phím của một âm tiết

const VNI_TONES = { '\u0301': '1', '\u0300': '2', '\u0309': '3', '\u0303': '4', '\u0323': '5' };
const VNI_LETTERS = { ă: 'a8', â: 'a6', ê: 'e6', ô: 'o6', ơ: 'o7', ư: 'u7', đ: 'd9' };

// theo đúng cách to_keys của lõi làm với Telex: dấu mũ ngay sau chữ, thanh ở cuối
function toVni(word) {
  let tone = '';
  const letters = [...word.normalize('NFD')].filter(char => {
    if (VNI_TONES[char]) tone = VNI_TONES[char];
    return !VNI_TONES[char];
  });
  const keys = [...letters.join('').normalize('NFC')].map(char => VNI_LETTERS[char] ?? char);
  return (keys.join('') + tone).replace('u7o7', 'uo7');
}

// ---- âm tiết có dấu, lấy từ phần tiếng Việt của đề

const SYLLABLE = /^[a-zàáảãạăằắẳẵặâầấẩẫậđèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵ]+$/;
const words = [
  ...new Set(
    fs
      .readFileSync(new URL('core/tests/thuan.txt', root), 'utf8')
      .split('\n')
      .filter(line => !line.startsWith('#') && !line.startsWith('['))
      .flatMap(line => line.replace(/^\w+ = /, '').split(/[^\p{L}]+/u))
      .map(word => word.toLowerCase())
      .filter(word => /[^a-z]/.test(word) && SYLLABLE.test(word)),
  ),
].sort();

// ---- chấm điểm

// bốc ngẫu nhiên nhưng lần nào chạy cũng ra cùng một bộ ca
let seed = 6000;
const pick = list => {
  seed = (seed * 1103515245 + 12345) % 2147483648;
  return list[seed % list.length];
};

const totals = new Map(); // nhóm -> { wrong, count, shown }
function check(group, ok, describe, vague = false) {
  const name = vague ? VAGUE : group;
  if (!totals.has(name)) totals.set(name, { wrong: 0, count: 0, shown: [] });
  const total = totals.get(name);
  total.count++;
  if (ok) return;
  total.wrong++;
  if (total.shown.length < MAX_SHOWN) total.shown.push(`${name}: ${describe()}`);
}

const show = JSON.stringify;

// ---- bốn nhóm ca

function surroundedByForeign({ first, second, foreign, toKeys }, i) {
  const place = [
    (a, b) => `${foreign} ${a} ${b} `,
    (a, b) => `${a} ${foreign} ${b} `,
    (a, b) => `${a} ${b} ${foreign} `,
  ][i % 3];
  const keys = place(toKeys(first), toKeys(second));
  const expected = place(first, second);
  const { text, pos } = typeKeys(core, keys);
  check(
    'F1. Chữ lạ trước, giữa, sau',
    text === expected && pos === expected.length,
    () => `${show(keys)} ra ${show(text)} pos ${pos}, cần ${show(expected)}`,
    TWINS.has(toKeys(first)) || TWINS.has(toKeys(second)),
  );
}

function gluedToForeign({ first, second, foreign, toKeys }) {
  const keys = `${toKeys(first)}${foreign} ${toKeys(second)}${foreign} `;
  const expected = `${first}${foreign} ${second}${foreign} `;
  const { text, pos } = typeKeys(core, keys);
  check(
    'F2. Chữ lạ dính liền sau từ',
    text === expected && pos === expected.length,
    () => `${show(keys)} ra ${show(text)} pos ${pos}`,
    isLetter(foreign) || TWINS.has(toKeys(first)) || TWINS.has(toKeys(second)),
  );
}

// đặt con trỏ về cuối từ đầu, sau chữ lạ, rồi xoá lùi một chữ
function backspaceAfterForeign({ first, second, foreign, toKeys }) {
  const keys = `${foreign} ${toKeys(first)} ${toKeys(second)} `;
  const typer = typeKeys(core, keys);
  const before = typer.text;
  const at = foreign.length + 1 + first.length;
  typer.setText(before, at);
  typer.backspace();
  const expected = before.slice(0, at - 1) + before.slice(at);
  check(
    'F3. Dời con trỏ sau chữ lạ rồi xoá',
    typer.text === expected && typer.pos === at - 1,
    () =>
      `${show(keys)} xoá ở ${at}: ra ${show(typer.text)} pos ${typer.pos}, cần ${show(expected)}`,
  );
}

// chạm Đổi đủ một vòng sau chữ lạ thì về chữ cũ
function switchFullCircle({ first, foreign, toKeys }) {
  const keys = `${foreign} ${toKeys(first)} `;
  const typer = typeKeys(core, keys);
  const before = typer.text;
  const count = typer.choices()?.words.length ?? 0;
  if (count >= 2) for (let i = 0; i < count; i++) typer.switchWord();
  check(
    'F4. Chạm Đổi đủ một vòng sau chữ lạ',
    typer.text === before && before.startsWith(foreign) && typer.pos <= typer.text.length,
    () => `${show(keys)} vòng ${count}: ra ${show(typer.text)}, cần ${show(before)}`,
  );
}

const groups = [surroundedByForeign, gluedToForeign, backspaceAfterForeign, switchFullCircle];
for (let i = 0; i < CASES; i++) {
  const useVni = i % 2 === 1;
  core.setOptions({ method: useVni ? VNI : 0 });
  const sample = {
    first: pick(words),
    second: pick(words),
    foreign: pick(FOREIGN),
    toKeys: useVni ? toVni : core.toKeys,
  };
  groups[i % groups.length](sample, i);
}

// ---- báo cáo

const sorted = [...totals].sort(([a], [b]) => a.localeCompare(b));
for (const [name, { wrong, count }] of sorted) console.log(`${name}: sai ${wrong} trên ${count}`);
for (const [, { shown }] of sorted) shown.forEach(line => console.log(line));
const wrong = sorted.reduce((sum, [name, total]) => sum + (name === VAGUE ? 0 : total.wrong), 0);
console.log(`tổng trang web: ${CASES} ca, ${words.length} từ, sai ${wrong}`);
process.exit(wrong ? 1 : 0);
