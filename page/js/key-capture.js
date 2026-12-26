// Connects an input box to the input method: blocks the browser's text, turns it into keys and calls onKey.
import { showMessage } from './dom.js';
import { t } from './i18n.js';

// Keys that are not text. For text and line breaks the character itself is passed.
export const Key = { BACKSPACE: 'backspace', SWITCH: 'switch', UNDO: 'undo' };

// The typing box is only for trying out: longer text makes each key slower, and each undo step keeps a copy of the text
export const MAX_LENGTH = 3000;
// Holding Shift longer than this is for capitals, not a tap
const TAP_MS = 400;
// Shift pressed this soon after another key is a finger brushing it while typing on, not a tap
const MIN_PAUSE_MS = 200;

// Ctrl, Alt, AltGr or Cmd is held: Ctrl+Shift, Alt+Shift are system shortcuts, such as switching keyboards
const inShortcut = event =>
  event.ctrlKey || event.altKey || event.metaKey || event.getModifierState('AltGraph');

export const showTooLong = () => showMessage(t('Khung gõ thử giữ tối đa {0} ký tự.', MAX_LENGTH));

export function captureKeys(input, onKey, isReady = () => true) {
  input.maxLength = MAX_LENGTH; // the browser blocks this itself when pasting

  input.addEventListener('beforeinput', event => {
    if (!isReady()) return;
    const { inputType: type, data } = event;

    if (event.isComposing || type === 'insertCompositionText') {
      showMessage(
        t(
          'Bộ gõ của máy đang bật. Hãy chuyển sang bàn phím tiếng Anh, hoặc bật bàn phím trên trang.',
        ),
      );
      return;
    }

    const selected = input.selectionEnd - input.selectionStart;
    const inserting = type === 'insertText' || type === 'insertLineBreak';
    if (inserting && input.value.length - selected >= MAX_LENGTH) {
      event.preventDefault();
      showTooLong();
      return;
    }

    let key = null;
    if (type === 'insertText' && data && [...data].length === 1) key = data;
    else if (type === 'insertLineBreak') key = '\n';
    else if (type === 'deleteContentBackward') key = Key.BACKSPACE;
    if (key) {
      event.preventDefault();
      onKey(key);
    }
  });

  // a tap on Shift alone changes the word. It does not count if another key comes in or is held
  let shiftDownAt = 0;
  let lastKeyAt = -Infinity;
  input.addEventListener('keydown', event => {
    if (event.key === 'Shift') {
      const brushed = performance.now() - lastKeyAt < MIN_PAUSE_MS;
      if (inShortcut(event) || brushed) shiftDownAt = 0;
      else if (!event.repeat) shiftDownAt = performance.now();
      return;
    }
    shiftDownAt = 0;
    if (event.key.length === 1 || event.key === 'Backspace') lastKeyAt = performance.now();
    const command = event.ctrlKey || event.metaKey;
    if (command && !event.shiftKey && event.key.toLowerCase() === 'z') {
      event.preventDefault();
      onKey(Key.UNDO);
    }
  });
  input.addEventListener('keyup', event => {
    const tapped = shiftDownAt && performance.now() - shiftDownAt < TAP_MS && !inShortcut(event);
    if (event.key === 'Shift' && tapped) onKey(Key.SWITCH);
    shiftDownAt = 0;
  });
  input.addEventListener('pointerdown', () => {
    shiftDownAt = 0;
  });
}
