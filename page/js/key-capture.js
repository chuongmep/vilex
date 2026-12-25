// Connects an input box to the input method: blocks the browser's text, turns it into keys and calls onKey.
import { showMessage } from './dom.js';
import { t } from './i18n.js';

// Keys that are not text. For text and line breaks the character itself is passed.
export const Key = { BACKSPACE: 'backspace', SWITCH: 'switch', UNDO: 'undo' };

// The typing box is only for trying out: longer text makes each key slower, and each undo step keeps a copy of the text
export const MAX_LENGTH = 3000;
// Holding Shift longer than this is for capitals, not a tap
const TAP_MS = 400;
// After this many keys in a row that skip the computer's input method, it counts as switched off again
const KEYS_TO_RESUME = 4;

// Ctrl, Alt, AltGr or Cmd is held: Ctrl+Shift, Alt+Shift are system shortcuts, such as switching keyboards
const inShortcut = event =>
  event.ctrlKey || event.altKey || event.metaKey || event.getModifierState('AltGraph');

export const showTooLong = () => showMessage(t('Khung gõ thử giữ tối đa {0} ký tự.', MAX_LENGTH));

const OWN_INPUT_METHOD =
  'Bộ gõ của máy đang bật. Hãy chuyển sang bàn phím tiếng Anh, hoặc bật bàn phím trên trang.';

// A key from a real keyboard that the computer's input method took (Windows Telex, macOS Telex, IBus):
// the browser reports it as key code 229 but still knows which key it was. Phone keyboards also send 229,
// but with no key code, and those keep working with Vilex
const tookByInputMethod = event =>
  (event.keyCode === 229 || event.key === 'Process') && event.code !== '';

export function captureKeys(input, onKey, isReady = () => true) {
  input.maxLength = MAX_LENGTH; // the browser blocks this itself when pasting

  // While the computer's own Vietnamese input method is on, it already adds the marks and fixes the text
  // in the box. Vilex then leaves every key to it: two input methods changing the same text drop letters
  // (lên kế hoạch came out as ên ế awchj). The page only reads the text back, in the input event
  let otherInputMethod = false;
  let plainKeys = 0;

  input.addEventListener('beforeinput', event => {
    if (!isReady()) return;
    const { inputType: type, data } = event;

    if (otherInputMethod || event.isComposing || type === 'insertCompositionText') {
      showMessage(t(OWN_INPUT_METHOD));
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
  input.addEventListener('keydown', event => {
    if (tookByInputMethod(event)) {
      otherInputMethod = true;
      plainKeys = 0;
      return;
    }
    if (otherInputMethod && event.key.length === 1 && ++plainKeys >= KEYS_TO_RESUME) {
      otherInputMethod = false;
    }
    if (event.key === 'Shift') {
      if (inShortcut(event)) shiftDownAt = 0;
      else if (!event.repeat) shiftDownAt = performance.now();
      return;
    }
    shiftDownAt = 0;
    const command = event.ctrlKey || event.metaKey;
    if (command && !event.shiftKey && event.key.toLowerCase() === 'z') {
      event.preventDefault();
      onKey(Key.UNDO);
    }
  });
  input.addEventListener('keyup', event => {
    if (otherInputMethod) {
      shiftDownAt = 0;
      return;
    }
    const tapped = shiftDownAt && performance.now() - shiftDownAt < TAP_MS && !inShortcut(event);
    if (event.key === 'Shift' && tapped) onKey(Key.SWITCH);
    shiftDownAt = 0;
  });
  input.addEventListener('pointerdown', () => {
    shiftDownAt = 0;
  });
}
