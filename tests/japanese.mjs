// Types Japanese mixed with Vietnamese, and checks whether turning on Japanese breaks Vietnamese or English.
// Run: GO_TEST=/path/to/test-text/ node tests/japanese.mjs
import fs from 'node:fs';
import { createJapanese } from '../page/js/japanese.js';
import { loadCore, loadWasm, readHeldOut, root, typeKeys } from './helpers/core.mjs';

const SENTENCES = [
  'hom nay minh co kaigi voi sensei luc 9h ',
  'arigatou nhes ',
  'tooi hocj nihongo owr toukyou ',
  'konnichiwa ',
  'minh an ramen va sushi ',
  'tanaka san oi ',
  'kyou wa ii tenki desu ',
  'ganbatte nhe ban ',
];
const LINES = 400;
const MAX_SHOWN = 12;

const core = await loadCore({ guessMarks: true });
const japanese = createJapanese(await loadWasm(new URL('model/nhat-loi-cu.wasm', root)));
const dictionary = fs.readFileSync(new URL('page/nhat-tu-dien.txt', root), 'utf8');
if (!japanese.load(Buffer.from(dictionary, 'base64')))
  throw new Error('Could not read the dictionary');

const type = keys => typeKeys(core, keys, { japanese: japanese.convert }).text;

for (const sentence of SENTENCES) console.log(sentence, '->', type(sentence));

const isAscii = word => /^[\x00-\x7f]*$/.test(word);
for (const file of ['tat_mix.dev', 'chat.dev', 'tat_en.dev']) {
  const lines = readHeldOut(file).split('\n').slice(0, LINES);
  const changed = [];
  let total = 0;
  for (const line of lines) {
    const words = line.normalize('NFC').split(' ');
    const keys = words.map(word => (isAscii(word) ? word : core.toKeys(word)));
    total += words.length;
    changed.push(...(type(keys.join(' ') + ' ').match(/[\u3040-\u30ff\u4e00-\u9fff]+/g) ?? []));
  }
  const shown = changed.slice(0, MAX_SHOWN).join(' ');
  console.log(`${file} words wrongly turned into Japanese: ${changed.length} / ${total} ${shown}`);
}
