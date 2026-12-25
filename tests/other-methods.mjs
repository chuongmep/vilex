// So số phím và chữ ra đúng của các phương án trên cùng văn bản. Gõ Tâm và Gõ Kết dùng lõi cũ trong nhat-loi-cu.wasm.
// Chạy: node tests/other-methods.mjs tep-van-ban.txt ...
import fs from 'node:fs';
import path from 'node:path';
import { loadWasm, percent, root } from './helpers/core.mjs';

const LINES = 600;
const VIETNAMESE = /[ăâđêôơưàáảãạằắẳẵặầấẩẫậèéẻẽẹềếểễệìíỉĩịòóỏõọồốổỗộờớởỡợùúủũụừứửữựỳýỷỹỵ]/i;
const TONES = /[\u0300\u0301\u0303\u0309\u0323]/g;

const wasm = await loadWasm(new URL('model/nhat-loi-cu.wasm', root));

// lõi cũ dùng tên hàm fz_ thay vì gt_, còn cách truyền chữ thì giống
function call(fn, text, ...args) {
  const bytes = new TextEncoder().encode(text);
  const pointer = wasm.fz_alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer).set(bytes, pointer);
  const length = fn(pointer, bytes.length, ...args);
  wasm.fz_free(pointer, bytes.length);
  const start = wasm.fz_out();
  return new TextDecoder().decode(wasm.memory.buffer.slice(start, start + length));
}

// encode: chữ ra phím, gồm cả phím kết. decode: phím về chữ
const METHODS = [
  {
    name: 'Gõ Tâm',
    encode: word => call(wasm.tm_code, word, 0),
    decode: keys => call(wasm.tm_end, keys.slice(0, -1), 0),
  },
  {
    name: 'Gõ Kết',
    encode: word => call(wasm.kt_code, word, 0),
    decode: keys => call(wasm.kt_end, keys.slice(0, -1), keys.charCodeAt(keys.length - 1), 0),
  },
];

function measure(words, { encode, decode }) {
  let keyCount = 0;
  let typed = 0;
  let right = 0;
  let impossible = 0;
  for (const word of words) {
    const keys = encode(word);
    if (!keys) {
      impossible++;
      continue;
    }
    typed++;
    keyCount += keys.length;
    if (decode(keys).trim() === word) right++;
  }
  const perWord = (keyCount / typed).toFixed(3);
  return `${perWord} phím, ra đúng ${percent(right, typed, 1)}, không gõ được ${impossible}, n ${typed}`;
}

const hasTone = word => word.normalize('NFD').search(TONES) >= 0;

// số phím tính theo luật, gồm một phím cách
const toneOnlyKeys = word => word.length + (hasTone(word) ? 1 : 0) + 1;
function telexKeys(word) {
  const letters = word.normalize('NFD').replace(TONES, '').normalize('NFC').replace('ươ', 'uow');
  const marked = letters.match(/[ăâêôơưđ]/g)?.length ?? 0;
  return letters.length + marked + (hasTone(word) ? 1 : 0) + 1;
}
const average = (words, count) =>
  (words.reduce((sum, word) => sum + count(word), 0) / words.length).toFixed(3);

console.log('Số phím mỗi âm tiết có dấu, gồm phím kết');
for (const file of process.argv.slice(2)) {
  const text = fs.readFileSync(file, 'utf8').split('\n').slice(0, LINES).join(' ');
  const words = text
    .split(/\s+/)
    .filter(word => VIETNAMESE.test(word))
    .map(word => word.toLowerCase());
  const name = path.basename(file);
  for (const method of METHODS) console.log(name, method.name, measure(words, method));
  console.log(name, 'Vilex bỏ mũ', average(words, toneOnlyKeys), 'phím');
  console.log(name, 'Telex', average(words, telexKeys), 'phím');
}
