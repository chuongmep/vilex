// The on-screen keyboard, so that phones can type without their own input method.
import { byId, create } from './dom.js';
import { t } from './i18n.js';
import { Key } from './key-capture.js';

const LETTERS = ['qwertyuiop', 'asdfghjkl', 'zxcvbnm'];
const DIGITS = ['1234567890', '-/:;()&@"', ".,?!'_#"];
// keys that only change the keyboard face and are not sent
const CAPS = 'caps';
const LAYOUT = 'layout';

const REPEAT_DELAY_MS = 420;
const REPEAT_MS = 90;
const FLASH_MS = 110;

const keyboard = byId('keyboard');
const toggle = byId('keyboard-toggle');
const home = document.querySelector('.hero .paper');

let capital = false;
let digits = false;
let repeatTimer = 0;
let sendKey = () => {};
// true means the input boxes use this keyboard, even while it is still closed, and not the phone's own
let preferred = false;

export const isVisible = () => !keyboard.hidden;

function createKey(label, key, className = '') {
  const button = create('button', { textContent: label, className, type: 'button', tabIndex: -1 });
  button.dataset.key = key;
  return button;
}

export function render() {
  const rows = (digits ? DIGITS : LETTERS).map(row =>
    [...row].map(char => {
      const shown = capital && !digits ? char.toUpperCase() : char;
      return createKey(shown, shown);
    }),
  );
  rows[2].unshift(createKey(t('Hoa'), CAPS, capital ? 'wide active' : 'wide'));
  rows[2].push(createKey(t('Xóa'), Key.BACKSPACE, 'wide'));
  rows.push([
    createKey(digits ? 'abc' : '123', LAYOUT, 'wide'),
    createKey(',', ','),
    createKey(t('cách'), ' ', 'space'),
    createKey('.', '.'),
    createKey(t('Đổi'), Key.SWITCH, 'switch'),
    createKey(t('Dòng'), '\n', 'wide'),
  ]);
  keyboard.replaceChildren(...rows.map(row => create('div', {}, ...row)));
}

function press(key) {
  if (key === CAPS) {
    capital = !capital;
    render();
  } else if (key === LAYOUT) {
    digits = !digits;
    render();
  } else {
    sendKey(key);
    if (capital && key.length === 1) {
      capital = false; // capital for one letter only
      render();
    }
  }
}

function startRepeat() {
  const repeat = () => {
    sendKey(Key.BACKSPACE);
    repeatTimer = setTimeout(repeat, REPEAT_MS);
  };
  repeatTimer = setTimeout(repeat, REPEAT_DELAY_MS);
}

function stopRepeat() {
  clearTimeout(repeatTimer);
  repeatTimer = 0;
}

keyboard.addEventListener('pointerdown', event => {
  const button = event.target.closest('button');
  if (!button) return;
  event.preventDefault(); // the cursor stays in the input box
  button.classList.add('active');
  setTimeout(() => button.classList.remove('active'), FLASH_MS);
  const { key } = button.dataset;
  press(key);
  if (key === Key.BACKSPACE) startRepeat();
});
for (const type of ['pointerup', 'pointercancel', 'pointerleave']) {
  keyboard.addEventListener(type, stopRepeat);
}
// screen readers press the button without a pointerdown
keyboard.addEventListener('click', event => {
  const button = event.target.closest('button');
  if (button && event.detail === 0) press(button.dataset.key);
});

function setVisible(visible) {
  keyboard.hidden = !visible;
  toggle.setAttribute('aria-pressed', visible);
}

// Choosing this keyboard turns off the phone's keyboard in the input boxes, and the other way round
function setPreferred(value) {
  preferred = value;
  for (const input of [byId('typing-box'), byId('test-input')]) {
    if (input) input.inputMode = inputMode();
  }
}

export const inputMode = () => (preferred ? 'none' : 'text');

// Called when the user taps an input box. Does nothing if the user chose the phone's own keyboard
export function openOnTap() {
  if (!preferred || isVisible()) return;
  setVisible(true);
  keyboard.scrollIntoView({ block: 'nearest' });
}

// Moves the keyboard to the end of another block, for example right under the self-test input
export function moveInto(parent) {
  if (keyboard.parentNode !== parent) parent.append(keyboard);
}

// Back to its old place, under the typing box
export function moveHome() {
  if (home.nextElementSibling !== keyboard) home.after(keyboard);
}

export function start({ onKey, onToggle }) {
  sendKey = onKey;
  toggle.onclick = () => {
    setVisible(!isVisible());
    setPreferred(isVisible());
    onToggle();
  };
  render();
  // phones use this keyboard, but it stays closed until the user taps an input box
  setPreferred(matchMedia('(pointer:coarse)').matches);
}
