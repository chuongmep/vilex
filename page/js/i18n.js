// The two languages of the page. Vietnamese is in the code and HTML, English is looked up by the Vietnamese sentence in english.js.
import { ENGLISH } from './english.js';

// These parts are drawn by code, or are sample text that must stay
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
const originals = new WeakMap(); // text node -> its original Vietnamese sentence

export function setEnglish(value) {
  english = value;
  document.documentElement.lang = value ? 'en' : 'vi';
}

// Translates a sentence written by code. {0}, {1} are replaced with the values given.
export function t(text, ...values) {
  const translated = (english && ENGLISH[text]) || text;
  return translated.replace(/\{(\d)\}/g, (_, i) => values[i]);
}

// Vietnamese writes 1,5 and English writes 1.5
export const formatDecimal = text => (english ? text : text.replace('.', ','));

function translateText(text) {
  const key = text.trim().replace(/\s+/g, ' ');
  const translated = ENGLISH[key] ?? key.replace(/^(\d+),(\d+%?)$/, '$1.$2');
  const [, before, after] = text.match(/^(\s*)[^]*?(\s*)$/);
  return before + translated + after;
}

// Translates the text already on the page, and the labels of table cells (shown on narrow screens)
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
