// Nối một ô nhập với bộ gõ: chặn chữ của trình duyệt, đổi thành phím và gọi onKey.
import { showMessage } from './dom.js';
import { t } from './i18n.js';

// Phím không phải là chữ. Chữ và dấu xuống dòng thì truyền đúng ký tự đó.
export const Key = { BACKSPACE: 'backspace', SWITCH: 'switch', UNDO: 'undo' };

// Khung gõ thử chỉ để thử: chữ dài hơn thì mỗi phím chậm dần, và mỗi lần hoàn tác giữ một bản chữ
export const MAX_LENGTH = 3000;
// Giữ Shift lâu hơn thế này là để viết hoa, không phải chạm
const TAP_MS = 400;

// Đang giữ Ctrl, Alt, AltGr hay Cmd: Ctrl+Shift, Alt+Shift là phím tắt của máy, như đổi bàn phím
const inShortcut = event =>
  event.ctrlKey || event.altKey || event.metaKey || event.getModifierState('AltGraph');

export const showTooLong = () => showMessage(t('Khung gõ thử giữ tối đa {0} ký tự.', MAX_LENGTH));

export function captureKeys(input, onKey, isReady = () => true) {
  input.maxLength = MAX_LENGTH; // trình duyệt tự chặn khi dán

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

  // chạm Shift một mình là đổi từ. Có phím khác xen vào hay đang giữ thì không tính
  let shiftDownAt = 0;
  input.addEventListener('keydown', event => {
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
    const tapped = shiftDownAt && performance.now() - shiftDownAt < TAP_MS && !inShortcut(event);
    if (event.key === 'Shift' && tapped) onKey(Key.SWITCH);
    shiftDownAt = 0;
  });
  input.addEventListener('pointerdown', () => {
    shiftDownAt = 0;
  });
}
