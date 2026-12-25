// Chạy trang gõ thử trong jsdom: nạp, gõ, đổi, xoá, bàn phím trên trang, tiếng Nhật, tự đo, đổi thứ tiếng.
// Chạy: npm install, rồi node tests/web-page.mjs. Thêm COARSE=1 để giả làm điện thoại.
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
  assert.fail(`Chờ quá lâu: ${what}`);
};
const check = (name, actual, expected) => {
  assert.deepEqual(actual, expected, name);
  console.log(
    `đạt  ${name}: ${typeof actual === 'string' ? actual.trim() : JSON.stringify(actual)}`,
  );
};

// ---- thao tác của người dùng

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

// ---- khung gõ

await waitFor(() => !box.readOnly, 'nạp bộ gõ');
check('câu chào', box.value, 'Tôi vừa push code lên server, hôm nay mình có meeting với team ');
check(
  'câu chào theo Telex cũ',
  byId('classic-result').textContent,
  'Tôi vừa púh code lên sêvr, hôm nay mình có mêting với team ',
);

clear();
type(box, 'bij tes ');
check('câu mẫu không để lại thói quen', box.value, 'bị té ');

clear();
type(box, 'mix ddoof uoongs, sex ');
check('gõ câu trộn', box.value, 'mix đồ uống, sẽ ');
check('gợi ý', byId('word-hint').textContent, 'Từ sẽ. Đổi thành:');
tapShift(box);
check('chạm Shift', box.value, 'mix đồ uống, sex ');
check(
  'thông báo sau khi đổi',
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
  check(`giữ ${key} rồi chạm Shift thì không đổi từ`, box.value, 'mix đồ uống, sex ');
  keyEvent('keydown', 'Shift');
  keyEvent('keydown', key, held);
  keyEvent('keyup', 'Shift', held);
  keyEvent('keyup', key);
  check(`giữ Shift rồi nhấn ${key} thì không đổi từ`, box.value, 'mix đồ uống, sex ');
}
byId('word-choices').children[0].click();
check('bấm một gợi ý', box.value, 'mix đồ uống, sẽ ');
backspace(box);
backspace(box);
check('xoá hai lần', box.value, 'mix đồ uống, s');
byId('undo').click();
check('hoàn tác', box.value, 'mix đồ uống, sex ');

const examples = [...document.querySelectorAll('.examples button')];
check('số ví dụ', examples.length, 9);
for (const example of examples) {
  example.click();
  const [keys, result] = [...example.children].map(child => child.textContent);
  check(`ví dụ ${keys}`, box.value.trim(), result);
}
check('câu mẫu không được nhớ', JSON.parse(window.localStorage.getItem('go-thuan-nho-1')), [
  ['sex', 'sẽ'],
]);

// ---- bàn phím trên trang

const keyboard = byId('keyboard');
check('bàn phím chỉ mở sẵn trên điện thoại', keyboard.hidden, !phone);
if (!phone) byId('keyboard-toggle').click();
check('bàn phím máy nhường chỗ', box.inputMode, 'none');
clear();
for (const key of ['caps', 'D', 'd', 'i', ' ', 'h', 'o', 'c', 'j', ' ', 'switch']) tapKey(key);
check('gõ bằng bàn phím trên trang', box.value, 'Đi hocj ');

// ---- chạm Shift khi đang chọn chữ: đổi từ, không xoá đoạn chọn

clear();
type(box, 'mua mix ngon');
box.setSelectionRange(0, 3);
tapShift(box);
check('chạm Shift khi chọn một từ', box.value, 'mùa mix ngon');
box.setSelectionRange(0, 4);
tapShift(box);
check('chọn cả dấu cách sau từ', box.value, 'mua mix ngon');
box.setSelectionRange(9, 11);
tapKey('switch');
check('chọn một phần của từ đang gõ', box.value, 'mua mix ngôn');
box.select();
tapShift(box);
check('chạm Shift khi chọn nhiều từ', box.value, 'mua mix ngôn');
check('đoạn chọn còn nguyên', [box.selectionStart, box.selectionEnd], [0, 12]);
check('thông báo khi chọn nhiều từ', byId('message').textContent, 'Hãy chọn một từ thôi để đổi.');

// ---- tiếng Nhật

byId('japanese').click();
await waitFor(() => !byId('japanese').disabled, 'nạp từ điển Nhật');
check(
  'bật tiếng Nhật',
  byId('message').textContent,
  'Đã bật tiếng Nhật. Thử gõ: hocj nihongo voiws sensei',
);
clear();
type(box, 'hocj nihongo voiws sensei ');
check('gõ tiếng Nhật', box.value, 'học 日本語 với 先生 ');
byId('japanese').click();

// ---- hoàn tác lấy lại chữ đã xoá

const pressUndo = () =>
  box.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'z', ctrlKey: true }));
// trình duyệt tự đổi chữ rồi mới báo, như khi cắt và dán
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
check('xoá đoạn chọn', box.value, '');
pressUndo();
check('hoàn tác sau khi xoá đoạn chọn', box.value, FULL);
typeAll();
browserEdit('');
pressUndo();
check('hoàn tác sau khi cắt', box.value, FULL);
browserEdit(`${FULL} DAN`);
pressUndo();
check('hoàn tác sau khi dán', box.value, FULL);
typeAll();
box.select();
type(box, 'xin');
check('gõ đè lên đoạn chọn', box.value, 'xin');
pressUndo();
check('hoàn tác sau khi gõ đè', box.value, FULL);
pressUndo();
check('hoàn tác tiếp về bước trước nữa', box.value, 'mua hai ba ');
clear();
type(box, 'mua hai ');
for (let i = 0; i < 4; i++) backspace(box);
check('xoá lùi qua một từ', box.value, 'mua ');
pressUndo();
check('hoàn tác sau khi xoá lùi qua một từ', box.value, 'mua hai ');
clear();
clear();
pressUndo();
check('hoàn tác sau khi xoá hết hai lần', box.value, 'mua hai ');

// ---- bảng 30 vấn đề

const issueRows = () => byId('table-issues').tBodies[0].rows.length;
const counters = () => [...byId('issue-counts').children];
check(
  'số vấn đề',
  counters().map(counter => counter.textContent),
  ['9Đã xong', '12Bớt được', '9Còn nguyên'],
);
check('chưa lọc', issueRows(), 30);
counters()[0].click();
check('lọc vấn đề đã xong', issueRows(), 9);

// ---- hai thứ tiếng

const heading = document.querySelector('#cach-go h2');
const vietnamese = heading.textContent;
document.querySelector('[data-language=en]').click();
check('tiếng Anh', heading.textContent, 'Nothing to relearn, just one extra key');
const translatedLabel = byId('table-issues').querySelector('td').dataset.label;
check('nhãn cột tiếng Anh', translatedLabel, 'Problem');
document.querySelector('[data-language=vi]').click();
check('trở lại tiếng Việt', heading.textContent, vietnamese);

const firstVisit = await openPage();
const firstRoot = firstVisit.window.document.documentElement;
check('lần đầu vào là tiếng Anh', firstRoot.lang, 'en');
check(
  'chữ lần đầu vào',
  firstRoot.querySelector('#cach-go h2').textContent,
  'Nothing to relearn, just one extra key',
);
check('trang đã hiện', 'loading' in firstRoot.dataset, false);
const firstBox = firstRoot.querySelector('#typing-box');
await waitFor(() => !firstBox.readOnly, 'nạp bộ gõ ở trang tiếng Anh');
check('khung gõ thử bằng tiếng Anh', firstBox.placeholder, 'Type here');
check('trang tiếng Anh không báo lỗi', firstVisit.errors, []);
firstVisit.window.close();

// ---- tự đo: gõ đúng cả mười câu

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
check('bàn phím nằm trong bài đo', keyboard.parentNode === panel, true);

// đoạn đang chọn trong ô của bài đo
const testBox = byId('test-input');
const selectInTest = (text, start, end) => {
  testBox.value = text;
  testBox.setSelectionRange(start, end);
};
selectInTest('abc def', 0, 7);
type(testBox, 'x');
check('gõ đè cả đoạn đang chọn', testBox.value, 'x');
selectInTest('abc def', 0, 7);
backspace(testBox);
check('xoá cả đoạn đang chọn', testBox.value, '');
selectInTest('abc def ghi', 4, 8);
type(testBox, 'm');
check('gõ đè đoạn ở giữa', [testBox.value, testBox.selectionStart], ['abc mghi', 5]);
selectInTest('abc def ghi', 4, 8);
backspace(testBox);
check('xoá đoạn ở giữa', [testBox.value, testBox.selectionStart], ['abc ghi', 4]);
selectInTest('abc def', 0, 7);
tapShift(testBox);
check('phím Đổi không xoá đoạn đang chọn', testBox.value, 'abc def');
selectInTest('abc def', 0, 7);
type(testBox, 'x');
const undoInTest = () =>
  testBox.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'z', ctrlKey: true }));
undoInTest(); // bỏ chữ x
undoInTest();
check('hoàn tác trả lại đoạn vừa bị gõ đè', testBox.value, 'abc def');
findButton(panel, 'Bỏ bài đo').click();
check('bỏ bài đo thì bàn phím về chỗ cũ', keyboard.previousElementSibling.className, 'paper');

// các từ người dùng đã dạy: bài đo không dùng tới, và khung gõ thử không bị mất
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
    findButton(panel, 'Bỏ bài đo').click(); // kiểu gõ trước được chọn ngẫu nhiên
  }
};
typeInBox('mix ');
tapShift(box);
check('dạy một từ', box.value, 'mĩ ');
let testInput = startVilexRound();
type(testInput, 'mix sex ');
check('bài đo không dùng từ đã dạy', testInput.value, 'mix sẽ ');
tapShift(testInput);
type(testInput, 'sex ');
check('bài đo nhớ từ vừa đổi trong câu', testInput.value, 'mix sex sex ');
check('bỏ dở bài đo, từ đã dạy vẫn còn', typeInBox('mix '), 'mĩ ');
type(testInput, 'mix ');
check('quay lại bài đo thì lại đo công bằng', testInput.value, 'mix sex sex mix ');
examples[0].click();
type(testInput, 'mix ');
check('xem câu mẫu giữa bài đo', testInput.value, 'mix sex sex mix mix ');
findButton(panel, 'Bỏ bài đo').click();
clear();
type(box, 'mix ');
check('bỏ bài đo, từ đã dạy vẫn còn', box.value, 'mĩ ');

const untaught = typeInBox('max ');
testInput = startVilexRound();
type(testInput, 'max ');
tapShift(testInput);
type(testInput, 'max ');
check('đổi một từ khác trong bài đo', testInput.value, 'mã mã ');
check('từ đổi trong bài đo không lẫn sang khung gõ thử', typeInBox('max '), untaught);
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
console.log(`đạt  tự đo: ${result.slice(0, 160)}`);
clear();
type(box, 'mix ');
check('đo xong, từ đã dạy vẫn còn', box.value, 'mĩ ');

check('trang không báo lỗi', errors, []);
window.close();
process.exit(); // trang còn hẹn giờ và wasm đang mở
