// Điểm bắt đầu của trang: nối khung gõ thử, bàn phím, tuỳ chọn, bài tự đo và hai thứ tiếng, rồi nạp lõi.
import { createCore } from './core.js';
import { byId, readStorage, showMessage, writeStorage } from './dom.js';
import { formatMegabytes, loadModule } from './download.js';
import { setEnglish, t, translatePage } from './i18n.js';
import { createJapanese } from './japanese.js';
import * as keyboard from './keyboard.js';
import * as selfTest from './self-test.js';
import { renderExamples, renderTables } from './tables.js';
import * as typingBox from './typing-box.js';

// tên khoá cũ được giữ để không mất lựa chọn của người dùng
const LANGUAGE_KEY = 'vilex-tieng';
const WELCOME = 'Tooi vuwaf push code leen server, hoom nay minhf cos meeting voiws team ';

// ---- tuỳ chọn

const method = byId('method');
const guessMarks = byId('guess-marks');
const modernTone = byId('modern-tone');

const readOptions = () => ({
  modernTone: modernTone.checked,
  guessMarks: guessMarks.checked,
  method: Number(method.value),
});
const applyOptions = () => typingBox.applyOptions(readOptions());
for (const control of [method, guessMarks, modernTone]) control.onchange = applyOptions;

function playExample(keys, needsGuess) {
  if (guessMarks.checked !== needsGuess || method.value !== '0') {
    guessMarks.checked = needsGuess;
    method.value = '0';
    applyOptions();
  }
  selfTest.leave(); // câu mẫu chạy ở khung gõ thử, đang đo dở cũng phải trả lõi về
  typingBox.playDemo(keys);
}

// ---- tiếng Nhật, từ điển nặng nên chỉ nạp khi bật lần đầu

let japanese = null;

function loadJapanese() {
  showMessage(t('Đang nạp từ điển Nhật'));
  return loadModule({
    wasmUrl: 'nhat-loi.txt',
    dataUrl: 'nhat-tu-dien.txt',
    wrap: createJapanese,
    onProgress: bytes => showMessage(t('Đang nạp từ điển Nhật, {0}', formatMegabytes(bytes))),
  });
}

byId('japanese').onchange = async ({ target: checkbox }) => {
  if (!checkbox.checked) {
    typingBox.setJapanese(null);
    return;
  }
  checkbox.disabled = true;
  try {
    japanese ??= await loadJapanese();
    typingBox.setJapanese(japanese.convert);
    showMessage(t('Đã bật tiếng Nhật. Thử gõ: hocj nihongo voiws sensei'));
  } catch {
    checkbox.checked = false;
    showMessage(t('Chưa nạp được từ điển Nhật. Tiếng Việt và tiếng Anh vẫn gõ được.'));
  }
  checkbox.disabled = false;
};

// ---- hai lá cờ

const languageButtons = [...byId('language').children];

function setLanguage(language) {
  setEnglish(language === 'en');
  for (const button of languageButtons) {
    button.setAttribute('aria-pressed', button.dataset.language === language);
  }
  translatePage();
  showMessage('');
  typingBox.refreshLanguage();
  keyboard.render();
  selfTest.leave();
  selfTest.render();
}

for (const button of languageButtons) {
  button.onclick = () => {
    setLanguage(button.dataset.language);
    writeStorage(LANGUAGE_KEY, button.dataset.language);
  };
}

// ---- nạp lõi và mô hình

async function loadCore() {
  try {
    return await loadModule({
      wasmUrl: 'loi.txt',
      dataUrl: 'mo-hinh.txt',
      wrap: createCore,
      onProgress: bytes =>
        typingBox.setHint(t('Đang nạp bộ gõ, {0} trên 5,2 MB', formatMegabytes(bytes))),
    });
  } catch {
    typingBox.setPlaceholder('Khung gõ chưa chạy được');
    typingBox.setHint(
      t('Không nạp được bộ gõ trên trình duyệt này. Phần còn lại của trang vẫn xem được.'),
    );
    return null;
  }
}

// Khi trang mở trong Claude, chữ đang gõ được giữ lại qua mỗi lần trang tự tải lại
function restoreText() {
  const hot = window.claude?.hot;
  const show = saved => {
    if (saved?.t) typingBox.showText(String(saved.t));
    else typingBox.showWelcome(WELCOME);
  };
  hot?.snapshot?.(() => ({ t: typingBox.input.value }));
  if (hot?.ready) hot.ready(show);
  else show(hot?.data);
}

async function main() {
  renderExamples(playExample);
  renderTables();
  keyboard.start({
    onKey(key) {
      typingBox.stopDemo();
      (selfTest.activeKeyHandler() ?? typingBox.pressKey)(key);
    },
    onToggle: typingBox.focus,
  });
  typingBox.input.addEventListener('focus', selfTest.leave);
  selfTest.render();

  const language = new URLSearchParams(location.search).get('lang') || readStorage(LANGUAGE_KEY);
  setLanguage(language === 'vi' ? 'vi' : 'en');
  delete document.documentElement.dataset.loading;

  const core = await loadCore();
  if (!core) return;
  typingBox.start(core, readOptions());
  selfTest.start(core);
  restoreText();
}

main();
