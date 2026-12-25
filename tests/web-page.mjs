// Runs the demo page in jsdom: loading, typing, changing, deleting, on-screen keyboard, Japanese, self-test, switching language.
// Run: bun install, then bun tests/web-page.mjs. Add COARSE=1 to act as a phone.
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { openPage } from './helpers/page.mjs';

const phone = Boolean(process.env.COARSE);
const { window, errors } = await openPage({ coarsePointer: phone, search: '?lang=vi' });
const { document } = window;
const byId = id => document.getElementById(id);
const box = byId('typing-box');

const waitFor = async (condition, what) => {
  for (let i = 0; i < 100; i++) {
    if (condition()) return;
    await sleep(100);
  }
  assert.fail(`Waited too long: ${what}`);
};
const check = (name, actual, expected) => {
  assert.deepEqual(actual, expected, name);
  console.log(
    `ok  ${name}: ${typeof actual === 'string' ? actual.trim() : JSON.stringify(actual)}`,
  );
};

// ---- user actions

const input = (target, inputType, data) =>
  target.dispatchEvent(
    new window.InputEvent('beforeinput', { inputType, data, cancelable: true, bubbles: true }),
  );
const type = (target, keys) => {
  for (const key of keys) input(target, 'insertText', key);
};
const backspace = target => input(target, 'deleteContentBackward');
const tapShift = target => {
  for (const name of ['keydown', 'keyup']) {
    target.dispatchEvent(new window.KeyboardEvent(name, { key: 'Shift', bubbles: true }));
  }
};
const findButton = (parent, text) =>
  [...parent.querySelectorAll('button')].find(button => button.textContent === text);
const tapKey = key => {
  const keyboard = byId('keyboard');
  const button = [...keyboard.querySelectorAll('button')].find(
    ({ dataset }) => dataset.key === key,
  );
  button.dispatchEvent(new window.MouseEvent('pointerdown', { bubbles: true, cancelable: true }));
  keyboard.dispatchEvent(new window.MouseEvent('pointerup', { bubbles: true }));
};
const clear = () => byId('clear').click();

// ---- typing box

await waitFor(() => !box.readOnly, 'the keyboard to load');
check('greeting', box.value, 'Tôi vừa push code lên server, hôm nay mình có meeting với team ');
check(
  'greeting in classic Telex',
  byId('classic-result').textContent,
  'Tôi vừa púh code lên sêvr, hôm nay mình có mêting với team ',
);

clear();
type(box, 'bij tes ');
check('examples leave no habits behind', box.value, 'bị té ');

clear();
type(box, 'mix ddoof uoongs, sex ');
check('typing a mixed sentence', box.value, 'mix đồ uống, sẽ ');
check('suggestions', byId('word-hint').textContent, 'Từ sẽ. Đổi thành:');
tapShift(box);
check('tap Shift', box.value, 'mix đồ uống, sex ');
check(
  'message after a change',
  byId('message').textContent,
  'Đã đổi thành sex. Chạm nữa để xem cách khác.',
);
const keyEvent = (name, key, held) =>
  box.dispatchEvent(new window.KeyboardEvent(name, { key, bubbles: true, ...held }));
const flags = { Control: 'ctrlKey', Alt: 'altKey', Meta: 'metaKey', AltGraph: 'modifierAltGraph' };
for (const [key, flag] of Object.entries(flags)) {
  const held = { [flag]: true };
  keyEvent('keydown', key, held);
  keyEvent('keydown', 'Shift', held);
  keyEvent('keyup', 'Shift', held);
  keyEvent('keyup', key);
  check(
    `holding ${key} and tapping Shift does not change the word`,
    box.value,
    'mix đồ uống, sex ',
  );
  keyEvent('keydown', 'Shift');
  keyEvent('keydown', key, held);
  keyEvent('keyup', 'Shift', held);
  keyEvent('keyup', key);
  check(
    `holding Shift and pressing ${key} does not change the word`,
    box.value,
    'mix đồ uống, sex ',
  );
}
byId('word-choices').children[0].click();
check('click a suggestion', box.value, 'mix đồ uống, sẽ ');
backspace(box);
backspace(box);
check('delete twice', box.value, 'mix đồ uống, s');
byId('undo').click();
check('undo', box.value, 'mix đồ uống, sex ');

// ---- the computer's own Vietnamese input method is on (Windows Telex): Vilex leaves the text to it

const imeKey = (code, data) => {
  box.dispatchEvent(
    new window.KeyboardEvent('keydown', { key: 'Process', keyCode: 229, code, bubbles: true }),
  );
  const event = new window.InputEvent('beforeinput', {
    inputType: 'insertText',
    data,
    cancelable: true,
    bubbles: true,
  });
  box.dispatchEvent(event);
  return event.defaultPrevented;
};
// what the input method writes into the box itself, as the browser would
const imeWrites = text => {
  box.value = text;
  box.selectionStart = box.selectionEnd = text.length;
  box.dispatchEvent(new window.InputEvent('input', { bubbles: true }));
};
clear();
check('a key the input method took is left to it', imeKey('KeyL', 'l'), false);
imeWrites('l');
imeKey('KeyE', 'e');
imeWrites('le');
imeKey('KeyE', 'ê');
imeWrites('lê');
check('Vilex does not change what the input method wrote', box.value, 'lê');
check(
  'and says why',
  byId('message').textContent,
  'Bộ gõ của máy đang bật. Hãy chuyển sang bàn phím tiếng Anh, hoặc bật bàn phím trên trang.',
);
const plainKey = key => {
  box.dispatchEvent(
    new window.KeyboardEvent('keydown', { key, code: 'Key' + key.toUpperCase(), bubbles: true }),
  );
  input(box, 'insertText', key);
};
// the input method was switched off after lê: the first three keys still go to the browser as typed
for (const key of 'n a') plainKey(key);
check(
  'right after switching the input method off, keys still go through as typed',
  box.value,
  'lê',
);
imeWrites('lên a');
for (const key of 'bc leen ') plainKey(key);
check('a few keys later Vilex types again', box.value, 'lên abc lên ');
clear();
for (const key of 'leen ') {
  box.dispatchEvent(
    new window.KeyboardEvent('keydown', {
      key: 'Unidentified',
      keyCode: 229,
      code: '',
      bubbles: true,
    }),
  );
  input(box, 'insertText', key);
}
check('phone keyboards also send 229, with no key code, and still work', box.value, 'lên ');

const examples = [...document.querySelectorAll('.examples button')];
check('number of examples', examples.length, 9);
for (const example of examples) {
  example.click();
  const [keys, result] = [...example.children].map(child => child.textContent);
  check(`example ${keys}`, box.value.trim(), result);
}
check('examples are not remembered', JSON.parse(window.localStorage.getItem('go-thuan-nho-1')), [
  ['sex', 'sẽ'],
]);

// ---- on-screen keyboard

const keyboard = byId('keyboard');
const toggle = byId('keyboard-toggle');
check('keyboard is closed until the user asks for it', keyboard.hidden, true);
check('only phones keep the system keyboard away', box.inputMode, phone ? 'none' : 'text');
box.click();
check('tapping the typing box opens it only on phones', keyboard.hidden, !phone);
if (phone) {
  toggle.click();
  box.click();
  check('turned off by the user, a tap does not reopen it', keyboard.hidden, true);
  check('the system keyboard is back', box.inputMode, 'text');
}
toggle.click();
check('the button opens the keyboard', keyboard.hidden, false);
check('the system keyboard makes room', box.inputMode, 'none');
clear();
for (const key of ['caps', 'D', 'd', 'i', ' ', 'h', 'o', 'c', 'j', ' ', 'switch']) tapKey(key);
check('typing with the on-screen keyboard', box.value, 'Đi hocj ');

// ---- tap Shift with text selected: changes the word, does not delete the selection

clear();
type(box, 'mua mix ngon');
box.setSelectionRange(0, 3);
tapShift(box);
check('tap Shift with one word selected', box.value, 'mùa mix ngon');
box.setSelectionRange(0, 4);
tapShift(box);
check('the space after the word is selected too', box.value, 'mua mix ngon');
box.setSelectionRange(9, 11);
tapKey('switch');
check('part of the current word selected', box.value, 'mua mix ngôn');
box.select();
tapShift(box);
check('tap Shift with several words selected', box.value, 'mua mix ngôn');
check('the selection stays', [box.selectionStart, box.selectionEnd], [0, 12]);
check(
  'message when several words are selected',
  byId('message').textContent,
  'Hãy chọn một từ thôi để đổi.',
);

// ---- Japanese

byId('japanese').click();
await waitFor(() => !byId('japanese').disabled, 'the Japanese dictionary to load');
check(
  'turn on Japanese',
  byId('message').textContent,
  'Đã bật tiếng Nhật. Thử gõ: hocj nihongo voiws sensei',
);
clear();
type(box, 'hocj nihongo voiws sensei ');
check('typing Japanese', box.value, 'học 日本語 với 先生 ');
byId('japanese').click();

// ---- undo brings back deleted text

const pressUndo = () =>
  box.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'z', ctrlKey: true }));
// the browser changes the text first and reports afterwards, as with cut and paste
const browserEdit = value => {
  box.value = value;
  box.dispatchEvent(new window.InputEvent('input', { bubbles: true }));
};
const typeAll = () => {
  clear();
  type(box, 'mua hai ba boosn');
};
const FULL = 'mua hai ba bốn';

typeAll();
box.select();
backspace(box);
check('delete the selection', box.value, '');
pressUndo();
check('undo after deleting the selection', box.value, FULL);
typeAll();
browserEdit('');
pressUndo();
check('undo after cutting', box.value, FULL);
browserEdit(`${FULL} DAN`);
pressUndo();
check('undo after pasting', box.value, FULL);
typeAll();
box.select();
type(box, 'xin');
check('type over the selection', box.value, 'xin');
pressUndo();
check('undo after typing over', box.value, FULL);
pressUndo();
check('undo once more to the step before', box.value, 'mua hai ba ');
clear();
type(box, 'mua hai ');
for (let i = 0; i < 4; i++) backspace(box);
check('backspace through a word', box.value, 'mua ');
pressUndo();
check('undo after backspacing through a word', box.value, 'mua hai ');
clear();
clear();
pressUndo();
check('undo after clearing twice', box.value, 'mua hai ');

// ---- table of 30 problems

const issueRows = () => byId('table-issues').tBodies[0].rows.length;
const counters = () => [...byId('issue-counts').children];
check(
  'number of problems',
  counters().map(counter => counter.textContent),
  ['9Đã xong', '12Bớt được', '9Còn nguyên'],
);
check('no filter', issueRows(), 30);
counters()[0].click();
check('filter solved problems', issueRows(), 9);

// ---- two languages

const heading = document.querySelector('#cach-go h2');
const vietnamese = heading.textContent;
document.querySelector('[data-language=en]').click();
check('English', heading.textContent, 'Nothing to relearn, just one extra key');
const translatedLabel = byId('table-issues').querySelector('td').dataset.label;
check('English column label', translatedLabel, 'Problem');
document.querySelector('[data-language=vi]').click();
check('back to Vietnamese', heading.textContent, vietnamese);

const firstVisit = await openPage();
const firstRoot = firstVisit.window.document.documentElement;
check('the first visit is in English', firstRoot.lang, 'en');
check(
  'text on the first visit',
  firstRoot.querySelector('#cach-go h2').textContent,
  'Nothing to relearn, just one extra key',
);
check('the page is still hidden', 'loading' in firstRoot.dataset, false);
const firstBox = firstRoot.querySelector('#typing-box');
await waitFor(() => !firstBox.readOnly, 'the keyboard to load on the English page');
check('typing box in English', firstBox.placeholder, 'Type here');
check('the English page reports no errors', firstVisit.errors, []);
firstVisit.window.close();

// ---- self-test: type all ten sentences correctly

const TONE_KEYS = { '\u0301': 's', '\u0300': 'f', '\u0309': 'r', '\u0303': 'x', '\u0323': 'j' };
const LETTER_KEYS = { ă: 'aw', â: 'aa', ê: 'ee', ô: 'oo', ơ: 'ow', ư: 'uw', đ: 'dd', Đ: 'DD' };
const toTelex = sentence =>
  sentence
    .split(' ')
    .map(word => {
      const marks = word.normalize('NFD');
      const tone = Object.keys(TONE_KEYS).find(mark => marks.includes(mark));
      const letters = (tone ? marks.replace(tone, '') : marks)
        .normalize('NFC')
        .replace(/ươ/g, 'uow')
        .replace(/[ăâêôơưđĐ]/g, letter => LETTER_KEYS[letter]);
      return letters + (tone ? TONE_KEYS[tone] : '');
    })
    .join(' ');

const panel = byId('self-test');
findButton(panel, 'Bắt đầu đo').click();
check('the keyboard is inside the self-test', keyboard.parentNode === panel, true);

// text selected in the self-test box
const testBox = byId('test-input');
const selectInTest = (text, start, end) => {
  testBox.value = text;
  testBox.setSelectionRange(start, end);
};
selectInTest('abc def', 0, 7);
type(testBox, 'x');
check('type over the whole selection', testBox.value, 'x');
selectInTest('abc def', 0, 7);
backspace(testBox);
check('delete the whole selection', testBox.value, '');
selectInTest('abc def ghi', 4, 8);
type(testBox, 'm');
check(
  'type over a selection in the middle',
  [testBox.value, testBox.selectionStart],
  ['abc mghi', 5],
);
selectInTest('abc def ghi', 4, 8);
backspace(testBox);
check('delete a selection in the middle', [testBox.value, testBox.selectionStart], ['abc ghi', 4]);
selectInTest('abc def', 0, 7);
tapShift(testBox);
check('the Change key does not delete the selection', testBox.value, 'abc def');
selectInTest('abc def', 0, 7);
type(testBox, 'x');
const undoInTest = () =>
  testBox.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'z', ctrlKey: true }));
undoInTest(); // removes the x
undoInTest();
check('undo brings back the text typed over', testBox.value, 'abc def');
findButton(panel, 'Bỏ bài đo').click();
check(
  'quitting the self-test puts the keyboard back',
  keyboard.previousElementSibling.className,
  'paper',
);

// words the user taught: the self-test does not use them, and the typing box does not lose them
const typeInBox = keys => {
  box.dispatchEvent(new window.FocusEvent('focus'));
  clear();
  type(box, keys);
  return box.value;
};
const startVilexRound = () => {
  for (;;) {
    findButton(panel, 'Bắt đầu đo').click();
    if (panel.querySelector('p').textContent.includes('kiểu Vilex')) return byId('test-input');
    findButton(panel, 'Bỏ bài đo').click(); // which method comes first is random
  }
};
typeInBox('mix ');
tapShift(box);
check('teach a word', box.value, 'mĩ ');
let testInput = startVilexRound();
type(testInput, 'mix sex ');
check('the self-test does not use taught words', testInput.value, 'mix sẽ ');
tapShift(testInput);
type(testInput, 'sex ');
check('the self-test remembers a word changed in the sentence', testInput.value, 'mix sex sex ');
check('self-test left halfway, taught words remain', typeInBox('mix '), 'mĩ ');
type(testInput, 'mix ');
check('back in the self-test, it is fair again', testInput.value, 'mix sex sex mix ');
examples[0].click();
type(testInput, 'mix ');
check('an example played during the self-test', testInput.value, 'mix sex sex mix mix ');
findButton(panel, 'Bỏ bài đo').click();
clear();
type(box, 'mix ');
check('self-test quit, taught words remain', box.value, 'mĩ ');

const untaught = typeInBox('max ');
testInput = startVilexRound();
type(testInput, 'max ');
tapShift(testInput);
type(testInput, 'max ');
check('change another word in the self-test', testInput.value, 'mã mã ');
check('words changed in the self-test do not reach the typing box', typeInBox('max '), untaught);
findButton(panel, 'Bỏ bài đo').click();

findButton(panel, 'Bắt đầu đo').click();
for (let round = 1; round <= 10; round++) {
  const keys = toTelex(panel.querySelector('.sentence').textContent);
  assert.match(panel.querySelector('p').textContent, new RegExp(`^Câu ${round} trên 10, kiểu `));
  await sleep(5);
  type(byId('test-input'), keys.slice(0, 5));
  await sleep(12);
  type(byId('test-input'), keys.slice(5));
  findButton(panel, 'Câu tiếp').click();
}
const result = panel.textContent;
assert.match(
  result,
  /^Kết quả của bạnTelex cũ\d+ chữ\/phútSai [\d,]+% số chữ, [\d,]+ phím mỗi chữ/,
);
assert.match(result, /Vilex\d+ chữ\/phútSai [\d,]+% số chữ, [\d,]+ phím mỗi chữ, đổi 0 lần/);
console.log(`ok  self-test: ${result.slice(0, 160)}`);
clear();
type(box, 'mix ');
check('self-test finished, taught words remain', box.value, 'mĩ ');

check('the page reports no errors', errors, []);
window.close();
process.exit(); // the page still has timers and the wasm open
