// The settings window. The page only draws the state and sends commands, the Vilex process does all the work (desktop/src/ui/commands.rs).
// This file, settings.css and settings-text.js are embedded in settings.html when the window opens (desktop/src/ui/server.rs).

const TOKEN = '__KHOA__'; // the server fills in the session key here
const POLL_MS = 1000;
const MAX_MISSES = 2; // more missed calls than this means the connection is lost
const CONFIRM_MS = 4000;

// Item numbers, matching Item in desktop/src/app/item.rs
const ITEMS = { on: 1, guess: 2, newStyle: 3, ctrlSwitch: 4, login: 5, pause: 8 };
const METHOD_ITEMS = { mix: 9, telex: 10, vni: 11, english: 12 };
// Steps of the Update button, matching desktop/src/update.rs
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

// only write when the text changes, so that screen readers do not read it again every second
function setText(element, text) {
  if (element.textContent !== text) element.textContent = text;
}

// ---- talking to the Vilex process

// The state sent by the process, with names that are easier to read
const readState = json => ({
  os: json.he, // windows, macos or linux
  version: json.ban,
  on: json.bat,
  method: json.kieu,
  guess: json.them,
  newStyle: json.moi,
  ctrlSwitch: json.ctrl,
  login: json.cung, // null: this system cannot change it
  paused: json.nghi,
  wide: json.rong,
  language: json.en ? 'en' : 'vi',
  allowed: json.quyen, // null: this system needs no permission
  replaced: json.cu, // there is a newer window
  frameless: json.khung, // a window made by Vilex, without a title bar
  updateStep: UPDATE_STEPS[json.cap] ?? 'idle',
  words: json.tu, // each word is [keys, text], newest first
});

let misses = 0;
let lastRequest = 0;

const post = command => fetch('/lenh', { method: 'POST', body: `${TOKEN}\n${command}` });
// can still be sent while the page is closing
const sendClosing = () => navigator.sendBeacon('/lenh', `${TOKEN}\ndong`);

// Sends a command, then draws the new state. A late answer to an older command is dropped.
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

// ---- drawing

let text = TEXT.vi;
let wide = null; // null: never drawn yet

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

// the main switch and the buttons around it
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

  // without the permission there is nothing to pause yet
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

// groups of two buttons: the first is off, the second is on
const twoWayChoices = () =>
  [...document.querySelectorAll('.choice[data-item]')].map(group => [group, ...group.children]);

let shownWords = ''; // the list being shown, to avoid drawing it again every second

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
    // this row is about to go, so move the focus to the one next to it
    const neighbour = (row.nextElementSibling || row.previousElementSibling)?.dataset.keys;
    await run(`quen ${keys}`);
    const target = [...byId('words').children].find(({ dataset }) => dataset.keys === neighbour);
    (target?.lastChild || byId('tab-words')).focus();
  };
  return row;
}

// ---- window size

// Two fixed content sizes, matching size() in desktop/src/ui/mod.rs
const SIZES = { small: [300, 430], wide: [480, 500] };
const MAX_RESIZES = 5;
const GROW_MS = 400;

// on macOS and WebView2 the process handles the window size, and the window there cannot be resized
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

// When expanding, wait for the window to grow before showing the settings, to avoid a flash of the narrow layout
function applyLayout() {
  const stillGrowing = innerWidth < 440 && Date.now() < growingUntil;
  root.classList.toggle('small', !wide || stillGrowing);
}

// Edge and Chrome ignore the opening size if the browser is already running, and always allow resizing, so the page restores the size itself
function fitWindow() {
  if (sizedByProcess) return;
  const [contentWidth, contentHeight] = wide ? SIZES.wide : SIZES.small;
  const width = Math.min(contentWidth + outerWidth - innerWidth, screen.availWidth);
  const height = Math.min(contentHeight + outerHeight - innerHeight, screen.availHeight);
  const fits = Math.abs(width - outerWidth) < 2 && Math.abs(height - outerHeight) < 2;
  if (fits) keepOnScreen();
  else if (resizes++ < MAX_RESIZES) resizeTo(width, height); // a normal browser tab does not allow resizing, so only try a few times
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

// ---- buttons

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
// the macOS window does not open outside links by itself, so ask the process to use the default app
for (const link of document.querySelectorAll('[data-open]')) {
  link.onclick = event => {
    event.preventDefault();
    run(`mo ${link.dataset.open}`);
  };
}
// WKWebView has no app-region, so ask the process to help with dragging
document.querySelector('aside').onmousedown = event => {
  if (event.button || event.target.closest('button')) return;
  window.webkit?.messageHandlers?.keo?.postMessage('');
};

// A group with one selected button: click, or use the arrow keys to go around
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
    // the process can only toggle, so clicking the selected button sends nothing
    if (button.getAttribute('aria-checked') !== 'true') toggle(ITEMS[group.dataset.item]);
  });
}

// ---- the Typing and Changed words tabs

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

// a one-line box, Enter starts another sentence
byId('try-box').onkeydown = event => {
  if (event.key !== 'Enter' || event.isComposing) return;
  event.preventDefault();
  event.target.value = '';
};

// ---- forget all: deletes only on the second click

let confirmTimer = 0; // not 0: waiting for the second click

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

// ---- start

// the opening address works only once, switch to the session key so that reloading still works
history.replaceState(null, '', `/?k=${TOKEN}`);
showTab(tabs[0]);

addEventListener('pagehide', sendClosing);
addEventListener('pageshow', refresh);
document.addEventListener('visibilitychange', () => {
  if (!document.hidden && byId('lost').hidden) refresh();
});
const polling = setInterval(refresh, POLL_MS);
