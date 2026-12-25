// Hai thứ tiếng của trang. Tiếng Việt nằm ngay trong mã và HTML, bản tiếng Anh tra theo câu tiếng Việt ở english.js.
import { ENGLISH } from './english.js';

// Những chỗ này do mã tự vẽ, hoặc là chữ mẫu phải giữ nguyên
const NOT_TRANSLATED = [
  'script',
  '#language',
  '#typing-marks',
  '#typing-box',
  '#classic-result',
  '#word-choices',
  '#keyboard',
  '#self-test',
  '.examples',
].join(',');

let english = false;
const originals = new WeakMap(); // nút chữ -> câu tiếng Việt lúc đầu

export function setEnglish(value) {
  english = value;
  document.documentElement.lang = value ? 'en' : 'vi';
}

// Dịch một câu do mã viết ra. {0}, {1} được thay bằng các giá trị đi kèm.
export function t(text, ...values) {
  const translated = (english && ENGLISH[text]) || text;
  return translated.replace(/\{(\d)\}/g, (_, i) => values[i]);
}

// Tiếng Việt viết 1,5 còn tiếng Anh viết 1.5
export const formatDecimal = text => (english ? text : text.replace('.', ','));

function translateText(text) {
  const key = text.trim().replace(/\s+/g, ' ');
  const translated = ENGLISH[key] ?? key.replace(/^(\d+),(\d+%?)$/, '$1.$2');
  const [, before, after] = text.match(/^(\s*)[^]*?(\s*)$/);
  return before + translated + after;
}

// Dịch chữ có sẵn trên trang, và nhãn của các ô trong bảng (hiện ở màn hình hẹp)
export function translatePage() {
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, node =>
    node.parentElement.closest(NOT_TRANSLATED) || !node.data.trim()
      ? NodeFilter.FILTER_REJECT
      : NodeFilter.FILTER_ACCEPT,
  );
  for (let node; (node = walker.nextNode());) {
    if (!originals.has(node)) originals.set(node, node.data);
    const original = originals.get(node);
    node.data = english ? translateText(original) : original;
  }
  for (const cell of document.querySelectorAll('td[data-label]')) {
    cell.dataset.vietnamese ??= cell.dataset.label;
    cell.dataset.label = t(cell.dataset.vietnamese);
  }
}
