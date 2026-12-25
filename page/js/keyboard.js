// Bàn phím trên trang, để điện thoại gõ được mà không qua bộ gõ của máy.
import { byId, create } from './dom.js';
import { t } from './i18n.js';
import { Key } from './key-capture.js';

const LETTERS = ['qwertyuiop', 'asdfghjkl', 'zxcvbnm'];
const DIGITS = ['1234567890', '-/:;()&@"', ".,?!'_#"];
// phím chỉ đổi mặt bàn phím, không gửi đi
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
      capital = false; // chỉ viết hoa một chữ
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
  event.preventDefault(); // con trỏ ở lại trong ô nhập
  button.classList.add('active');
  setTimeout(() => button.classList.remove('active'), FLASH_MS);
  const { key } = button.dataset;
  press(key);
  if (key === Key.BACKSPACE) startRepeat();
});
for (const type of ['pointerup', 'pointercancel', 'pointerleave']) {
  keyboard.addEventListener(type, stopRepeat);
}
// trình đọc màn hình bấm nút mà không có pointerdown
keyboard.addEventListener('click', event => {
  const button = event.target.closest('button');
  if (button && event.detail === 0) press(button.dataset.key);
});

// Bật bàn phím này thì tắt bàn phím của điện thoại ở các ô nhập, và ngược lại
export function setVisible(visible) {
  keyboard.hidden = !visible;
  toggle.setAttribute('aria-pressed', visible);
  for (const input of [byId('typing-box'), byId('test-input')]) {
    if (input) input.inputMode = inputMode();
  }
}

export const inputMode = () => (isVisible() ? 'none' : 'text');

// Đưa bàn phím xuống cuối một khối khác, ví dụ ngay dưới ô nhập của bài tự đo
export function moveInto(parent) {
  if (keyboard.parentNode !== parent) parent.append(keyboard);
}

// Về chỗ cũ, dưới khung gõ thử
export function moveHome() {
  if (home.nextElementSibling !== keyboard) home.after(keyboard);
}

export function start({ onKey, onToggle }) {
  sendKey = onKey;
  toggle.onclick = () => {
    setVisible(keyboard.hidden);
    onToggle();
  };
  render();
  setVisible(matchMedia('(pointer:coarse)').matches);
}
