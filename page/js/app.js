// Starting point of the page: connects the typing box, keyboard, options, self-test and both languages, then loads the core.
import { createCore } from './core.js';
import { byId, readStorage, showMessage, writeStorage } from './dom.js';
import { formatMegabytes, loadModule } from './download.js';
import { setEnglish, t, translatePage } from './i18n.js';
import { createJapanese } from './japanese.js';
import * as keyboard from './keyboard.js';
import * as selfTest from './self-test.js';
import { renderExamples, renderTables } from './tables.js';
import * as typingBox from './typing-box.js';

// the old key name is kept so that the user's choice is not lost
const LANGUAGE_KEY = 'vilex-tieng';
const WELCOME = 'Tooi vuwaf push code leen server, hoom nay minhf cos meeting voiws team ';

// ---- options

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
  selfTest.leave(); // examples run in the typing box, so a self-test in progress must give the core back
  typingBox.playDemo(keys);
}

// ---- Japanese, loaded on first use because the dictionary is large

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

// ---- the two flags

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

// ---- loading the core and the model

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

// When the page is open in Claude, the typed text is kept each time the page reloads itself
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
  typingBox.input.addEventListener('click', keyboard.openOnTap);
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
