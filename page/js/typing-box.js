// The typing box at the top of the page: typing, changing words, undo, remembering changed words and playing examples.
import { Typer } from './core.js';
import { byId, create, readStorage, showMessage, writeStorage } from './dom.js';
import { t } from './i18n.js';
import { captureKeys, Key, MAX_LENGTH, showTooLong } from './key-capture.js';

// the old key name is kept so that the user's changed words are not lost
const LEARNED_KEY = 'go-thuan-nho-1';
const MAX_LEARNED = 300;
const MAX_CHOICES = 4;
const DEMO_KEY_MS = 95;
// in an example, this character is one tap on Shift
const DEMO_SWITCH = '^';

export const input = byId('typing-box');
const marks = byId('typing-marks');
const hint = byId('word-hint');
const choiceList = byId('word-choices');
const classicResult = byId('classic-result');

let core = null;
let typer = null;
let japanese = null;
// the keys typed, to show what classic Telex would give. Only kept while the user types at the end
let rawKeys = '';
// the words the user changed, each one is [keys, text], so the next visit remembers them
const learned = [];
// the text left after typing over a selection. The core keeps this step too, so undo must skip it
const typedOver = [];
// the latest run of backspaces: text and cursor before it, the text left, and whether a whole word is gone yet
let erased = null;
// examples have places with missing marks, do not let the machine take that as the user's habit
let afterDemo = false;
let demoTimer = 0;
let placeholder = 'Đang nạp bộ gõ';

const reducedMotion = () => matchMedia('(prefers-reduced-motion:reduce)').matches;

// ---- drawing

export function render() {
  if (!typer) return;
  input.value = typer.text;
  input.setSelectionRange(typer.pos, typer.pos);
  renderHints();
}

// around the input box: underline, suggestions, the classic Telex text
function renderHints() {
  renderMarks();
  renderChoices();
  classicResult.textContent = rawKeys
    .split(/(\s+)/)
    .map(part => (!part || /\s/.test(part) ? part : core.classic(part)))
    .join('');
}

// a layer of transparent text under the input box, only to underline the current word and the last one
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
  button.onmousedown = event => event.preventDefault(); // does not take the cursor away from the input box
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

// called after the page changes language
export function refreshLanguage() {
  input.setAttribute('aria-label', t('Khung gõ thử'));
  setPlaceholder(placeholder);
  render();
}

// ---- keys

// Brings the core to the text and cursor in the box. Returns true if there was a selection, which is deleted.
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

// the letters of a word, matching is_word in core/src/typer/word.rs
const ONE_WORD = /^[\p{Alphabetic}\u0300-\u036f0-9']+$/u;

// Moves the core's cursor to the word selected for changing, deletes nothing. Returns false if the selection is not inside one word
function moveToSelectedWord() {
  const { value, selectionStart: start, selectionEnd } = input;
  // a double click on Windows also selects the space after the word
  const selected = value.slice(start, selectionEnd).trimEnd();
  if (!ONE_WORD.test(selected)) return false;
  const end = start + selected.length;
  // the core still remembers the raw keys of the current or last word, do not move the cursor or they are lost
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

// One key from the user, from the computer's keyboard or the on-screen one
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

// index is the reading the user picked, leave it out for the next one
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

// The core remembers nothing on setText, so call this before replacing the text
function saveUndo() {
  typer.saveUndo();
  erased = null;
}

// The core does not keep the text when a whole word is deleted, so remember here the text before deleting began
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
  // the text just taken back may be identical to the current one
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

// ---- remembering changed words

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
    // if the old data is broken, start over
  }
}

const teachLearned = () => learned.forEach(([keys, word]) => core.learn(keys, word));

// the core also learns from examples, so forget everything and teach the user's words again
export function forgetDemo() {
  core.reset();
  teachLearned();
}

// ---- playing examples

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

// ---- options

export function applyOptions(options) {
  if (!typer) return;
  core.setOptions(options);
  typer.dismiss();
  renderHints();
}

// convert is the function that converts romaji, or null to turn Japanese off
export function setJapanese(convert) {
  japanese = convert;
  if (typer) typer.japanese = convert;
}

// ---- start

// Called when the core has loaded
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

// the greeting already in the box, typed all at once instead of key by key like playDemo
export function showWelcome(keys) {
  for (const char of keys) {
    typer.pressKey(char);
    rawKeys += char;
  }
  afterDemo = true;
  render();
}

captureKeys(input, pressKey, () => typer !== null);

// text that enters the box without keys: paste, drag and drop, the browser's autocorrect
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
