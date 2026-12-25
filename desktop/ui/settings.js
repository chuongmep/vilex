// Cửa sổ cài đặt. Trang chỉ vẽ trạng thái và gửi lệnh, mọi việc do tiến trình Vilex làm (desktop/src/ui/commands.rs).
// Tệp này, settings.css và settings-text.js được nhúng vào settings.html lúc mở cửa sổ (desktop/src/ui/server.rs).

const TOKEN = '__KHOA__'; // máy chủ điền khoá của phiên vào đây
const POLL_MS = 1000;
const MAX_MISSES = 2; // lỡ nhiều lần gọi hơn thế này là mất kết nối
const CONFIRM_MS = 4000;

// Số hiệu các mục, khớp với Item ở desktop/src/app/item.rs
const ITEMS = { on: 1, guess: 2, newStyle: 3, ctrlSwitch: 4, login: 5, pause: 8 };
const METHOD_ITEMS = { mix: 9, telex: 10, vni: 11, english: 12 };
// Các bước của nút Cập nhật, khớp với desktop/src/update.rs
const UPDATE_STEPS = {
  '': 'idle',
  xem: 'checking',
  moi: 'latest',
  cai: 'installing',
  mang: 'offline',
  chua: 'none',
  loi: 'failed',
};

const byId = id => document.getElementById(id);
const root = document.documentElement;

// chỉ ghi khi chữ đổi, để trình đọc màn hình không đọc lại mỗi giây
function setText(element, text) {
  if (element.textContent !== text) element.textContent = text;
}

// ---- nói chuyện với tiến trình Vilex

// Trạng thái do tiến trình gửi về, đặt lại tên cho dễ đọc
const readState = json => ({
  os: json.he, // windows, macos hoặc linux
  version: json.ban,
  on: json.bat,
  method: json.kieu,
  guess: json.them,
  newStyle: json.moi,
  ctrlSwitch: json.ctrl,
  login: json.cung, // null: máy này không chỉnh được
  paused: json.nghi,
  wide: json.rong,
  language: json.en ? 'en' : 'vi',
  allowed: json.quyen, // null: máy này không cần xin quyền
  replaced: json.cu, // đã có cửa sổ mới hơn
  frameless: json.khung, // cửa sổ do Vilex dựng, không có thanh tiêu đề
  updateStep: UPDATE_STEPS[json.cap] ?? 'idle',
  words: json.tu, // mỗi từ là [phím, chữ], mới nhất đứng đầu
});

let misses = 0;
let lastRequest = 0;

const post = command => fetch('/lenh', { method: 'POST', body: `${TOKEN}\n${command}` });
// vẫn gửi được khi trang đang đóng
const sendClosing = () => navigator.sendBeacon('/lenh', `${TOKEN}\ndong`);

// Gửi một lệnh rồi vẽ trạng thái mới. Trả lời của lệnh cũ tới muộn thì bỏ.
async function run(command) {
  const request = ++lastRequest;
  try {
    const response = await post(command);
    if (!response.ok) throw new Error(response.status);
    const state = readState(await response.json());
    misses = 0;
    byId('lost').hidden = true;
    if (request === lastRequest) draw(state);
  } catch {
    if (++misses > MAX_MISSES) showLost(text.disconnected);
  }
}

const refresh = () => run('xem');
const toggle = item => run(`doi ${item}`);

function showLost(message) {
  setText(byId('lost'), message);
  byId('lost').hidden = false;
}

// ---- vẽ

let text = TEXT.vi;
let wide = null; // null: chưa vẽ lần nào

function draw(state) {
  if (state.replaced) {
    clearInterval(polling);
    showLost(text.replaced);
    sendClosing();
    close();
    return;
  }
  text = TEXT[state.language];
  root.lang = state.language;
  drawLabels(state);
  drawPower(state);
  drawSettings(state);
  drawWords(state);
  drawLayout(state);
}

function drawLabels({ language, os, version, updateStep }) {
  for (const element of document.querySelectorAll('[data-text]')) {
    setText(element, text[element.dataset.text]);
  }
  for (const button of byId('language').children) {
    button.setAttribute('aria-pressed', button.dataset.language === language);
  }
  drawWindowButton(byId('minimize'), text.minimize);
  drawWindowButton(byId('close-window'), text.close);
  byId('power').setAttribute('aria-label', text.power);
  byId('try-box').setAttribute('aria-label', text.tryBox);

  setText(byId('update'), text.update[updateStep]);
  byId('update').disabled = updateStep === 'checking' || updateStep === 'installing';
  setText(byId('closing-hint'), text.closingHint[os] || '');
  setText(byId('typing-hint'), text.typingHint[os] || '');
  setText(byId('version'), text.version(version));
}

function drawWindowButton(button, label) {
  if (button.title === label) return;
  button.title = label;
  button.setAttribute('aria-label', label);
}

// công tắc chính và các nút quanh nó
function drawPower({ on, paused, allowed, wide }) {
  const typing = on && !paused;
  const needsPermission = allowed === false;

  root.classList.toggle('off', !typing);
  root.classList.toggle('pause', paused);
  byId('power').setAttribute('aria-checked', typing);
  setText(byId('power'), typing ? 'V' : 'E');

  let state = on ? text.stateOn : text.stateOff;
  let hint = on ? text.hintOn : text.hintOff;
  if (needsPermission) hint = text.hintAllow;
  if (paused) {
    state = text.statePaused;
    hint = text.hintPaused;
  }
  setText(byId('state'), state);
  setText(byId('state-hint'), hint);

  // chưa có quyền thì chưa có gì để tạm dừng
  const showAllow = needsPermission && !paused;
  byId('allow').hidden = !showAllow;
  byId('pause').hidden = showAllow;
  byId('pause').setAttribute('aria-pressed', paused);
  setText(byId('pause'), paused ? text.resume : text.pause);
  setText(byId('resize'), wide ? text.collapse : text.expand);
}

function drawSettings(state) {
  const method = state.on ? state.method : 'english';
  byId('try-box').placeholder = text.placeholder[method];
  setText(byId('method-detail'), text.methodDetail[method]);
  setText(byId('guess-detail'), state.guess ? text.guessOn : text.guessOff);

  for (const button of byId('method').children) {
    drawChoice(button, button.dataset.method === method);
  }
  for (const button of document.querySelectorAll('.switch')) {
    button.setAttribute('aria-checked', Boolean(state[button.dataset.item]));
  }
  for (const [group, off, on] of twoWayChoices()) {
    const value = state[group.dataset.item];
    drawChoice(off, !value);
    drawChoice(on, value);
  }
  byId('login-row').hidden = state.login === null;
}

function drawChoice(button, chosen) {
  button.setAttribute('aria-checked', chosen);
  button.tabIndex = chosen ? 0 : -1;
}

// các nhóm hai nút: nút đầu là tắt, nút sau là bật
const twoWayChoices = () =>
  [...document.querySelectorAll('.choice[data-item]')].map(group => [group, ...group.children]);

let shownWords = ''; // danh sách đang hiện, để không vẽ lại mỗi giây

function drawWords({ words, language, ctrlSwitch }) {
  byId('forget-all').hidden = words.length === 0;
  if (!confirmTimer) setText(byId('forget-all'), text.forgetAll);
  const key = ctrlSwitch ? 'Ctrl' : 'Shift';
  setText(byId('words-hint'), words.length ? text.wordsHint : text.noWords(key));

  const next = language + JSON.stringify(words);
  if (next === shownWords) return;
  shownWords = next;
  byId('words').replaceChildren(...words.map(createWordRow));
}

function createWordRow([keys, word]) {
  const row = document.createElement('li');
  row.dataset.keys = keys;
  const add = (tag, className, content) => {
    const element = document.createElement(tag);
    element.className = className;
    element.textContent = content;
    row.append(element);
    return element;
  };
  add('span', 'keys', text.typed(keys));
  add('span', 'result', word);
  const button = add('button', 'text-button', text.forget);
  button.setAttribute('aria-label', text.forgetWord(word));
  button.onclick = async () => {
    // hàng này sắp mất, nên đưa tiêu điểm sang hàng bên cạnh
    const neighbour = (row.nextElementSibling || row.previousElementSibling)?.dataset.keys;
    await run(`quen ${keys}`);
    const target = [...byId('words').children].find(({ dataset }) => dataset.keys === neighbour);
    (target?.lastChild || byId('tab-words')).focus();
  };
  return row;
}

// ---- cỡ cửa sổ

// Hai cỡ cố định của phần nội dung, khớp với size() ở desktop/src/ui/mod.rs
const SIZES = { small: [300, 430], wide: [480, 500] };
const MAX_RESIZES = 5;
const GROW_MS = 400;

// macOS và WebView2 thì tiến trình lo cỡ cửa sổ, và cửa sổ ở đó không kéo giãn được
let sizedByProcess = true;
let resizes = 0;
let growingUntil = 0;
let settleTimer = 0;

function drawLayout(state) {
  root.classList.toggle('frame', state.frameless);
  if (wide !== state.wide) {
    const firstDraw = wide === null;
    growingUntil = firstDraw ? 0 : Date.now() + GROW_MS;
    wide = state.wide;
    sizedByProcess = state.frameless;
    resizes = 0;
    fitWindow();
    setTimeout(applyLayout, GROW_MS + 20);
  }
  applyLayout();
}

// Lúc mở rộng, chờ cửa sổ to ra rồi mới hiện phần cài đặt để không chớp bố cục hẹp
function applyLayout() {
  const stillGrowing = innerWidth < 440 && Date.now() < growingUntil;
  root.classList.toggle('small', !wide || stillGrowing);
}

// Edge và Chrome bỏ qua cỡ lúc mở nếu trình duyệt đang chạy sẵn, và luôn cho kéo giãn, nên trang tự đưa cửa sổ về đúng cỡ
function fitWindow() {
  if (sizedByProcess) return;
  const [contentWidth, contentHeight] = wide ? SIZES.wide : SIZES.small;
  const width = Math.min(contentWidth + outerWidth - innerWidth, screen.availWidth);
  const height = Math.min(contentHeight + outerHeight - innerHeight, screen.availHeight);
  const fits = Math.abs(width - outerWidth) < 2 && Math.abs(height - outerHeight) < 2;
  if (fits) keepOnScreen();
  else if (resizes++ < MAX_RESIZES) resizeTo(width, height); // thẻ trình duyệt thường không cho đổi cỡ, nên chỉ thử vài lần
}

function keepOnScreen() {
  const left = screen.availLeft || 0;
  const top = screen.availTop || 0;
  const x = Math.max(left, Math.min(screenX, left + screen.availWidth - outerWidth));
  const y = Math.max(top, Math.min(screenY, top + screen.availHeight - outerHeight));
  if (x !== screenX || y !== screenY) moveTo(x, y);
}

addEventListener('resize', () => {
  applyLayout();
  clearTimeout(settleTimer);
  settleTimer = setTimeout(() => {
    fitWindow();
    settleTimer = setTimeout(() => {
      resizes = 0;
    }, 1000);
  }, 150);
});

// ---- nút bấm

const onClick = (id, action) => {
  byId(id).onclick = action;
};
onClick('minimize', () => run('xuong'));
onClick('close-window', () => run('thoat'));
onClick('update', () => run('cap-nhat'));
onClick('allow', () => run('quyen'));
onClick('power', () => toggle(ITEMS.on));
onClick('pause', () => toggle(ITEMS.pause));
onClick('resize', () => run(`rong ${wide ? 0 : 1}`));

for (const button of byId('language').children) {
  button.onclick = () => run(`tieng ${button.dataset.language}`);
}
for (const button of document.querySelectorAll('.switch')) {
  button.onclick = () => toggle(ITEMS[button.dataset.item]);
}
// cửa sổ trên macOS không tự mở liên kết ra ngoài, nên nhờ tiến trình mở bằng ứng dụng mặc định
for (const link of document.querySelectorAll('[data-open]')) {
  link.onclick = event => {
    event.preventDefault();
    run(`mo ${link.dataset.open}`);
  };
}
// WKWebView không có app-region, nên báo cho tiến trình kéo giúp
document.querySelector('aside').onmousedown = event => {
  if (event.button || event.target.closest('button')) return;
  window.webkit?.messageHandlers?.keo?.postMessage('');
};

// Nhóm nút chọn một: bấm, hoặc dùng phím mũi tên để đi vòng qua các nút
function connectChoices(group, choose) {
  const buttons = [...group.children];
  const pick = button => {
    button.focus();
    choose(button);
  };
  group.onclick = event => {
    const button = event.target.closest('button');
    if (button) pick(button);
  };
  group.onkeydown = event => {
    const step = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const at = buttons.indexOf(document.activeElement) + step;
    pick(buttons[(at + buttons.length) % buttons.length]);
  };
}
connectChoices(byId('method'), button => toggle(METHOD_ITEMS[button.dataset.method]));
for (const [group] of twoWayChoices()) {
  connectChoices(group, button => {
    // tiến trình chỉ biết đảo, nên bấm vào nút đang chọn thì không gửi gì
    if (button.getAttribute('aria-checked') !== 'true') toggle(ITEMS[group.dataset.item]);
  });
}

// ---- hai thẻ Cách gõ và Từ đã đổi

const tabs = [byId('tab-typing'), byId('tab-words')];

function showTab(shown) {
  for (const tab of tabs) {
    const selected = tab === shown;
    tab.setAttribute('aria-selected', selected);
    tab.tabIndex = selected ? 0 : -1;
    byId(tab.getAttribute('aria-controls')).hidden = !selected;
  }
}
for (const tab of tabs) {
  tab.onclick = () => showTab(tab);
  tab.onkeydown = event => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    const other = tabs.find(candidate => candidate !== tab);
    showTab(other);
    other.focus();
  };
}

// ô một dòng, Enter để gõ câu khác
byId('try-box').onkeydown = event => {
  if (event.key !== 'Enter' || event.isComposing) return;
  event.preventDefault();
  event.target.value = '';
};

// ---- quên hết: bấm hai lần mới xoá

let confirmTimer = 0; // khác 0: đang chờ bấm lần hai

function stopConfirming() {
  clearTimeout(confirmTimer);
  confirmTimer = 0;
  setText(byId('forget-all'), text.forgetAll);
}
onClick('forget-all', () => {
  if (confirmTimer) {
    stopConfirming();
    run('quen-het');
    return;
  }
  setText(byId('forget-all'), text.confirmForgetAll);
  confirmTimer = setTimeout(stopConfirming, CONFIRM_MS);
});

// ---- bắt đầu

// địa chỉ mở trang chỉ dùng được một lần, đổi sang khoá của phiên để tải lại vẫn chạy
history.replaceState(null, '', `/?k=${TOKEN}`);
showTab(tabs[0]);

addEventListener('pagehide', sendClosing);
addEventListener('pageshow', refresh);
document.addEventListener('visibilitychange', () => {
  if (!document.hidden && byId('lost').hidden) refresh();
});
const polling = setInterval(refresh, POLL_MS);
