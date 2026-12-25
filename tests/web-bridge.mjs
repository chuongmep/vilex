// 6,000 cases for the bridge between the web page (page/js/core.js) and the wasm core: non-Vietnamese text such as emoji, Chinese, characters outside the BMP
// before, after or between words. Browsers count positions in UTF-16, the Rust core counts characters, so they can easily drift.
// The answers are Vietnamese text from core/tests/thuan.txt. Run: node tests/web-bridge.mjs
import fs from 'node:fs';
import { loadCore, root, typeKeys } from './helpers/core.mjs';

const CASES = 6000;
const MAX_SHOWN = 6;
const VNI = 2; // method numbers in gt_opts
const VAGUE = '(Ambiguous, not counted)';

// non-Vietnamese text, some of it needs two UTF-16 units
const FOREIGN = '😀 👍🏽 👨‍👩‍👧 中文 日本 𝓧 𝄞 → © € ñ Ω 한국 🇻🇳'.split(' ');
// letters of another language attached to Vietnamese form one word with it: ban5日本 has two readings, counted separately
const isLetter = text => /\p{L}/u.test(text);
// max or mã, own or ơn: only the neighbouring words can tell, and here they are random, so "đã ơn" may also be "đã own"
// (see HINTS in core/src/engine/lexicon.rs and english_words_inside_vietnamese in core/tests/typing.rs)
const TWINS = new Set('max air best bots docs last low mix ops own row see six trust'.split(' '));

const core = await loadCore();

// ---- keys of a syllable

const VNI_TONES = { '\u0301': '1', '\u0300': '2', '\u0309': '3', '\u0303': '4', '\u0323': '5' };
const VNI_LETTERS = { ă: 'a8', â: 'a6', ê: 'e6', ô: 'o6', ơ: 'o7', ư: 'u7', đ: 'd9' };

// exactly as to_keys in the core does for Telex: vowel marks right after the letter, the tone at the end
function toVni(word) {
  let tone = '';
  const letters = [...word.normalize('NFD')].filter(char => {
    if (VNI_TONES[char]) tone = VNI_TONES[char];
    return !VNI_TONES[char];
  });
  const keys = [...letters.join('').normalize('NFC')].map(char => VNI_LETTERS[char] ?? char);
  return (keys.join('') + tone).replace('u7o7', 'uo7');
}

// ---- syllables with marks, taken from the Vietnamese part of the text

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

// ---- scoring

// random, but every run gives the same set of cases
let seed = 6000;
const pick = list => {
  seed = (seed * 1103515245 + 12345) % 2147483648;
  return list[seed % list.length];
};

const totals = new Map(); // group -> { wrong, count, shown }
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

// ---- the four groups of cases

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
    'F1. Foreign text before, between, after',
    text === expected && pos === expected.length,
    () => `${show(keys)} gives ${show(text)} pos ${pos}, expected ${show(expected)}`,
    TWINS.has(toKeys(first)) || TWINS.has(toKeys(second)),
  );
}

function gluedToForeign({ first, second, foreign, toKeys }) {
  const keys = `${toKeys(first)}${foreign} ${toKeys(second)}${foreign} `;
  const expected = `${first}${foreign} ${second}${foreign} `;
  const { text, pos } = typeKeys(core, keys);
  check(
    'F2. Foreign text attached after a word',
    text === expected && pos === expected.length,
    () => `${show(keys)} ra ${show(text)} pos ${pos}`,
    isLetter(foreign) || TWINS.has(toKeys(first)) || TWINS.has(toKeys(second)),
  );
}

// put the cursor at the end of the first word, after the foreign text, then delete one letter
function backspaceAfterForeign({ first, second, foreign, toKeys }) {
  const keys = `${foreign} ${toKeys(first)} ${toKeys(second)} `;
  const typer = typeKeys(core, keys);
  const before = typer.text;
  const at = foreign.length + 1 + first.length;
  typer.setText(before, at);
  typer.backspace();
  const expected = before.slice(0, at - 1) + before.slice(at);
  check(
    'F3. Cursor moved past foreign text, then delete',
    typer.text === expected && typer.pos === at - 1,
    () =>
      `${show(keys)} deleted at ${at}: gives ${show(typer.text)} pos ${typer.pos}, expected ${show(expected)}`,
  );
}

// a full cycle of Change after foreign text returns to the old text
function switchFullCircle({ first, foreign, toKeys }) {
  const keys = `${foreign} ${toKeys(first)} `;
  const typer = typeKeys(core, keys);
  const before = typer.text;
  const count = typer.choices()?.words.length ?? 0;
  if (count >= 2) for (let i = 0; i < count; i++) typer.switchWord();
  check(
    'F4. A full cycle of Change after foreign text',
    typer.text === before && before.startsWith(foreign) && typer.pos <= typer.text.length,
    () => `${show(keys)} cycle ${count}: gives ${show(typer.text)}, expected ${show(before)}`,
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

// ---- report

const sorted = [...totals].sort(([a], [b]) => a.localeCompare(b));
for (const [name, { wrong, count }] of sorted) console.log(`${name}: ${wrong} of ${count} wrong`);
for (const [, { shown }] of sorted) shown.forEach(line => console.log(line));
const wrong = sorted.reduce((sum, [name, total]) => sum + (name === VAGUE ? 0 : total.wrong), 0);
console.log(`web page total: ${CASES} cases, ${words.length} words, ${wrong} wrong`);
process.exit(wrong ? 1 : 0);
