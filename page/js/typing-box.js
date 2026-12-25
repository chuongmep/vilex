// Khung gõ thử ở đầu trang: gõ, đổi từ, hoàn tác, nhớ từ đã đổi và gõ mẫu.
import { Typer } from './core.js';
import { byId, create, readStorage, showMessage, writeStorage } from './dom.js';
import { t } from './i18n.js';
import { captureKeys, Key, MAX_LENGTH, showTooLong } from './key-capture.js';

// tên khoá cũ được giữ để không mất các từ người dùng đã đổi
const LEARNED_KEY = 'go-thuan-nho-1';
const MAX_LEARNED = 300;
const MAX_CHOICES = 4;
const DEMO_KEY_MS = 95;
// trong câu mẫu, dấu này là một lần chạm Shift
const DEMO_SWITCH = '^';

export const input = byId('typing-box');
const marks = byId('typing-marks');
const hint = byId('word-hint');
const choiceList = byId('word-choices');
const classicResult = byId('classic-result');

let core = null;
let typer = null;
let japanese = null;
// các phím đã gõ, để cho thấy Telex cũ ra gì. Chỉ giữ khi người dùng gõ nối ở cuối
let rawKeys = '';
// các lần người dùng đổi từ, mỗi lần là [phím, chữ], để lần sau mở trang vẫn nhớ
const learned = [];
// chữ còn lại sau mỗi lần gõ đè lên đoạn chọn. Lõi giữ cả bước này, nên lúc hoàn tác phải bỏ qua nó
const typedOver = [];
// đợt xoá lùi gần nhất: chữ và con trỏ trước khi xoá, chữ còn lại, và đã xoá hết từ nào chưa
let erased = null;
// câu mẫu có chỗ gõ thiếu dấu, đừng để máy tưởng đó là thói quen của người dùng
let afterDemo = false;
let demoTimer = 0;
let placeholder = 'Đang nạp bộ gõ';

const reducedMotion = () => matchMedia('(prefers-reduced-motion:reduce)').matches;

// ---- vẽ

export function render() {
  if (!typer) return;
  input.value = typer.text;
  input.setSelectionRange(typer.pos, typer.pos);
  renderHints();
}

// phần quanh ô nhập: gạch chân, gợi ý đổi từ, chữ theo Telex cũ
function renderHints() {
  renderMarks();
  renderChoices();
  classicResult.textContent = rawKeys
    .split(/(\s+)/)
    .map(part => (!part || /\s/.test(part) ? part : core.classic(part)))
    .join('');
}

// lớp chữ trong suốt nằm dưới ô nhập, chỉ để gạch chân từ đang gõ và từ vừa gõ
function renderMarks() {
  const { text, last, cur } = typer;
  const isShown = word => word?.out && text.slice(word.a, word.a + word.out.length) === word.out;
  const segments = [];
  if (last?.noi && isShown(last)) segments.push({ word: last, className: '' });
  if (isShown(cur)) segments.push({ word: cur, className: 'current' });
  segments.sort((a, b) => a.word.a - b.word.a);

  marks.replaceChildren();
  let end = 0;
  for (const { word, className } of segments) {
    marks.append(text.slice(end, word.a), create('u', { className, textContent: word.out }));
    end = word.a + word.out.length;
  }
  marks.append(text.slice(end) + '\n');
  marks.scrollTop = input.scrollTop;
}

function renderChoices() {
  const choices = typer.choices();
  choiceList.replaceChildren();
  if (!choices) {
    hint.textContent = t('Gõ một câu bất kỳ, xen tiếng Anh cũng được.');
    return;
  }
  const { word, words, typing } = choices;
  if (words.length < 2) {
    hint.textContent = t('Từ {0} không có cách hiểu nào khác.', word.out);
    return;
  }
  const willChange = typing && word.se && word.se !== word.out;
  hint.textContent = willChange
    ? t('Hết từ sẽ ra {0}. Đổi:', word.se)
    : t('Từ {0}. Đổi thành:', word.out);
  const others = words
    .map((text, index) => ({ text, index }))
    .filter(({ text }) => text !== word.out)
    .slice(0, MAX_CHOICES);
  choiceList.append(...others.map(createChoiceButton));
}

function createChoiceButton({ text, index }) {
  const button = create('button', { textContent: text });
  button.onmousedown = event => event.preventDefault(); // không lấy mất con trỏ của ô nhập
  button.onclick = () => {
    stopDemo();
    switchWord({ index });
    focus();
  };
  return button;
}

export const focus = () => input.focus({ preventScroll: true });

export function setHint(text) {
  hint.textContent = text;
}

export function setPlaceholder(text) {
  placeholder = text;
  input.placeholder = t(text);
}

// gọi sau khi đổi thứ tiếng của trang
export function refreshLanguage() {
  input.setAttribute('aria-label', t('Khung gõ thử'));
  setPlaceholder(placeholder);
  render();
}

// ---- phím

// Đưa lõi về đúng chữ và con trỏ đang có trong ô. Trả về true nếu có đoạn đang chọn, và đoạn đó bị xoá.
function syncFromInput() {
  const { value, selectionStart: start, selectionEnd: end } = input;
  if (start !== end) {
    saveUndo();
    typer.setText(value.slice(0, start) + value.slice(end), start);
    rawKeys = '';
    return true;
  }
  if (value !== typer.text || start !== typer.pos) typer.setText(value, start);
  return false;
}

// chữ của một từ, khớp với is_word ở core/src/typer/word.rs
const ONE_WORD = /^[\p{Alphabetic}\u0300-\u036f0-9']+$/u;

// Đưa con trỏ của lõi tới từ đang chọn để đổi, không xoá gì. Trả về false nếu đoạn chọn không nằm gọn trong một từ
function moveToSelectedWord() {
  const { value, selectionStart: start, selectionEnd } = input;
  // bấm đúp trên Windows chọn luôn dấu cách sau từ
  const selected = value.slice(start, selectionEnd).trimEnd();
  if (!ONE_WORD.test(selected)) return false;
  const end = start + selected.length;
  // từ đang gõ hay vừa gõ thì lõi còn nhớ phím thô, đừng dời con trỏ kẻo mất
  const word = value === typer.text && typer.choices()?.word;
  const isTarget = word && word.a <= start && end <= word.a + word.out.length;
  if (!isTarget) typer.setText(value, end);
  return true;
}

function applyKey(key) {
  if (key === Key.SWITCH && input.selectionStart !== input.selectionEnd) {
    if (moveToSelectedWord()) switchWord();
    else showMessage(t('Hãy chọn một từ thôi để đổi.'));
    return;
  }
  const selectionRemoved = syncFromInput();
  if (key.length === 1 && typer.text.length >= MAX_LENGTH) {
    showTooLong();
    return;
  }
  if (key === Key.BACKSPACE) {
    if (!selectionRemoved) backspace();
    rawKeys = rawKeys.slice(0, -1);
  } else if (key === Key.SWITCH) {
    switchWord();
  } else {
    const before = typer.text;
    typer.pressKey(key);
    if (selectionRemoved && typer.cur) typedOver.push(before);
    rawKeys = typer.pos === typer.text.length ? rawKeys + key : '';
  }
  if (!typer.text) rawKeys = '';
  render();
}

// Một phím của người dùng, từ bàn phím máy hay bàn phím trên trang
export function pressKey(key) {
  stopDemo();
  if (!typer) return;
  if (key === Key.UNDO) {
    undo();
    return;
  }
  if (afterDemo && key.length === 1) {
    forgetDemo();
    afterDemo = false;
  }
  applyKey(key);
}

// index là cách hiểu người dùng chọn, bỏ trống thì sang cách kế tiếp
function switchWord({ index, remember = true } = {}) {
  const word = typer.switchWord(index);
  if (!word) {
    showMessage(t('Chưa có từ nào để đổi.'));
    return;
  }
  if (remember) rememberWord((word.raw + word.r).toLowerCase(), word.out.toLowerCase());
  render();
  showMessage(t('Đã đổi thành {0}. Chạm nữa để xem cách khác.', word.out));
}

// Lõi không nhớ gì khi setText, nên gọi hàm này trước khi thay chữ
function saveUndo() {
  typer.saveUndo();
  erased = null;
}

// Lõi không giữ chữ khi xoá lùi hết một từ, nên nhớ lại ở đây chữ trước khi bắt đầu xoá
function backspace() {
  const { text, pos, cur } = typer;
  const start = erased?.after === text ? erased : { text, pos, wordGone: false };
  typer.backspace();
  const wordGone = start.wordGone || Boolean(cur && !typer.cur);
  erased = { ...start, wordGone, after: typer.text };
}

function undoOnce() {
  if (erased?.wordGone && erased.after === typer.text) {
    typer.setText(erased.text, erased.pos);
    erased = null;
    return;
  }
  typer.undo();
  if (typedOver.length && typedOver.at(-1) === typer.text) {
    typedOver.pop();
    typer.undo();
  }
}

function undo() {
  const { text } = typer;
  undoOnce();
  // chữ vừa lấy ra có thể giống hệt chữ đang có
  if (typer.text === text) undoOnce();
  rawKeys = '';
  render();
}

function clear() {
  saveUndo();
  typer.setText('', 0);
  rawKeys = '';
  render();
}

// ---- nhớ từ đã đổi

function rememberWord(keys, word) {
  const old = learned.findIndex(([learnedKeys]) => learnedKeys === keys);
  if (old >= 0) learned.splice(old, 1);
  learned.push([keys, word]);
  if (learned.length > MAX_LEARNED) learned.shift();
  writeStorage(LEARNED_KEY, JSON.stringify(learned));
}

function restoreLearned() {
  try {
    learned.push(...JSON.parse(readStorage(LEARNED_KEY) || '[]'));
  } catch {
    // dữ liệu cũ hỏng thì bắt đầu lại từ đầu
  }
}

const teachLearned = () => learned.forEach(([keys, word]) => core.learn(keys, word));

// lõi học cả câu mẫu, nên quên hết rồi dạy lại các từ của người dùng
export function forgetDemo() {
  core.reset();
  teachLearned();
}

// ---- gõ mẫu

export function stopDemo() {
  clearInterval(demoTimer);
  demoTimer = 0;
}

export function playDemo(keys) {
  if (!typer) return;
  stopDemo();
  typer.setText('', 0);
  rawKeys = '';
  render();
  forgetDemo();
  afterDemo = true;

  const queue = [...keys];
  const pressNext = () => {
    const key = queue.shift();
    if (key === undefined) stopDemo();
    else if (key === DEMO_SWITCH) switchWord({ remember: false });
    else applyKey(key);
  };
  const instant = reducedMotion();
  input.scrollIntoView({ block: 'center', behavior: instant ? 'auto' : 'smooth' });
  if (instant) while (queue.length) pressNext();
  else demoTimer = setInterval(pressNext, DEMO_KEY_MS);
}

// ---- tuỳ chọn

export function applyOptions(options) {
  if (!typer) return;
  core.setOptions(options);
  typer.dismiss();
  renderHints();
}

// convert là hàm đổi romaji, hoặc null để tắt tiếng Nhật
export function setJapanese(convert) {
  japanese = convert;
  if (typer) typer.japanese = convert;
}

// ---- bắt đầu

// Gọi khi lõi đã nạp xong
export function start(loadedCore, options) {
  core = loadedCore;
  restoreLearned();
  teachLearned();
  typer = new Typer(core);
  typer.japanese = japanese;
  applyOptions(options);
  input.readOnly = false;
  setPlaceholder('Gõ ở đây');
}

export function showText(text) {
  const kept = text.slice(0, MAX_LENGTH);
  typer.setText(kept, kept.length);
  render();
}

// câu chào có sẵn trong khung, gõ xong ngay chứ không gõ từng phím như playDemo
export function showWelcome(keys) {
  for (const char of keys) {
    typer.pressKey(char);
    rawKeys += char;
  }
  afterDemo = true;
  render();
}

captureKeys(input, pressKey, () => typer !== null);

// chữ vào ô mà không qua phím: dán, kéo thả, tự sửa lỗi của trình duyệt
input.addEventListener('input', () => {
  if (input.value.length > MAX_LENGTH) {
    input.value = input.value.slice(0, MAX_LENGTH);
    showTooLong();
  }
  if (!typer) return;
  if (input.value !== typer.text) saveUndo();
  typer.setText(input.value, input.selectionStart);
  rawKeys = '';
  renderHints();
});
input.addEventListener('scroll', () => {
  marks.scrollTop = input.scrollTop;
});
document.addEventListener('selectionchange', () => {
  if (!typer || document.activeElement !== input) return;
  const { value, selectionStart: start, selectionEnd: end } = input;
  if (start !== end || start === typer.pos || value !== typer.text) return;
  typer.setText(value, start);
  renderHints();
});

byId('clear').onclick = () => {
  stopDemo();
  if (!typer) return;
  clear();
  focus();
};
byId('undo').onclick = () => {
  stopDemo();
  if (typer) undo();
};
byId('copy').onclick = async () => {
  if (!navigator.clipboard) return;
  try {
    await navigator.clipboard.writeText(input.value);
    showMessage(t('Đã chép.'));
  } catch {
    input.select();
    showMessage(t('Trình duyệt không cho chép tự động. Chữ đã được chọn sẵn.'));
  }
};
