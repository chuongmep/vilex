// The settings window. The page only draws the state and sends commands, the Vilex process does all the work (desktop/src/ui/commands.rs).
// This file, settings.css and settings-text.js are embedded in settings.html when the window opens (desktop/src/ui/server.rs).

const TOKEN = '__KHOA__'; // the server fills in the session key here
const POLL_MS = 1000;
const MAX_MISSES = 2; // more missed calls than this means the connection is lost
const CONFIRM_MS = 4000;
const MAX_NAME = 17; // letters of the shortcut that fit in the red area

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
  needsOverride: json.ghide, // macOS 27.3 or later: no dialog, people add Vilex by hand
  refused: json.tuchoi, // what this command asked for is not possible
  replaced: json.cu, // there is a newer window
  frameless: json.khung, // a window made by Vilex, without a title bar
  updateStep: UPDATE_STEPS[json.cap] ?? 'idle',
  words: json.tu, // each word is [keys, text], newest first
  shorthand: json.tat, // each is [short word, text], newest first
  shortcut: json.phim, // turns Vietnamese on or off: ctrl+shift, alt+z, or tat for none
  shortcutName: json.tenphim, // as people write it, empty for none
});

let misses = 0;
let lastRequest = 0;

const post = command => fetch('/lenh', { method: 'POST', body: `${TOKEN}\n${command}` });
// can still be sent while the page is closing
const sendClosing = () => navigator.sendBeacon('/lenh', `${TOKEN}\ndong`);

// Sends a command, draws the new state and returns it. A late answer to an older command is not drawn.
async function run(command) {
  const request = ++lastRequest;
  try {
    const response = await post(command);
    if (!response.ok) throw new Error(response.status);
    const state = readState(await response.json());
    misses = 0;
    byId('lost').hidden = true;
    if (request === lastRequest) draw(state);
    return state;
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
let guiding = false; // showing how to give the permission, which needs the whole window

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
  drawShortcut(state);
  drawShorthand(state);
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
  byId('typing-hint').hidden = !text.typingHint[os];
  setText(byId('version'), text.version(version));
}

function drawWindowButton(button, label) {
  if (button.title === label) return;
  button.title = label;
  button.setAttribute('aria-label', label);
}

// the main switch and the buttons around it
function drawPower({ on, paused, allowed, needsOverride, wide, shortcutName }) {
  const typing = on && !paused;
  const needsPermission = allowed === false;

  root.classList.toggle('off', !typing);
  root.classList.toggle('pause', paused);
  byId('power').setAttribute('aria-checked', typing);
  setText(byId('power'), typing ? 'V' : 'E');

  // a long name would need a second line. The settings below show it in full
  const shownName = shortcutName.length <= MAX_NAME ? shortcutName : '';
  let state = on ? text.stateOn : text.stateOff;
  let hint = (on ? text.hintOn : text.hintOff)(shownName);
  if (needsPermission) hint = text.hintAllow;
  if (paused) {
    state = text.statePaused;
    hint = text.hintPaused;
  }
  guiding = needsPermission && needsOverride && !paused;
  if (guiding) state = text.stateGuide;
  root.classList.toggle('guiding', guiding);
  byId('guide').hidden = !guiding;
  byId('state-hint').hidden = guiding;
  setText(byId('state'), state);
  setText(byId('state-hint'), hint);

  // without the permission there is nothing to pause yet
  const showAllow = needsPermission && !paused;
  byId('allow').hidden = !showAllow;
  setText(byId('allow'), guiding ? text.openPermission : text.allow);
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

let recording = false; // waiting for new keys
let refused = false; // the keys just pressed cannot be used
let wasOn = null;

function drawShortcut({ on, shortcutName }) {
  // the old shortcut never gets to this page, but it still turns Vilex on or off
  if (wasOn !== on) recording = false;
  wasOn = on;
  setText(byId('shortcut'), recording ? text.pressShortcut : shortcutName || text.noShortcut);
  byId('shortcut').setAttribute('aria-pressed', recording);
  let detail = text.shortcutDetail;
  if (recording) detail = refused ? text.shortcutTaken : text.pressShortcutDetail;
  setText(byId('shortcut-detail'), detail);
}

// Draws a list again only when it changed, not every second
const shownLists = {};

function drawList(id, language, pairs, createRow) {
  const next = language + JSON.stringify(pairs);
  if (next === shownLists[id]) return;
  shownLists[id] = next;
  byId(id).replaceChildren(...pairs.map(createRow));
}

let badShorthand = false; // the last pair could not be added

function drawShorthand({ shorthand, language, ctrlSwitch }) {
  for (const [id, label, example] of [
    ['short', text.shortField, text.shortExample],
    ['long', text.longField, text.longExample],
  ]) {
    byId(id).setAttribute('aria-label', label);
    byId(id).placeholder = example;
  }
  let hint = shorthand.length
    ? text.shorthandHint(ctrlSwitch ? 'Ctrl' : 'Shift')
    : text.noShorthand;
  if (badShorthand) hint = text.badShorthand;
  setText(byId('shorthand-hint'), hint);
  drawList('shorthand', language, shorthand, ([short, long]) =>
    createRow({
      id: short,
      label: short,
      word: long,
      button: text.remove,
      buttonLabel: text.removeWord(short),
      command: `bo-go-tat ${short}`,
      emptyFocus: 'short',
    }),
  );
}

function drawWords({ words, language, ctrlSwitch }) {
  byId('forget-all').hidden = words.length === 0;
  if (!confirmTimer) setText(byId('forget-all'), text.forgetAll);
  const key = ctrlSwitch ? 'Ctrl' : 'Shift';
  setText(byId('words-hint'), words.length ? text.wordsHint : text.noWords(key));

  drawList('words', language, words, ([keys, word]) =>
    createRow({
      id: keys,
      label: text.typed(keys),
      word,
      button: text.forget,
      buttonLabel: text.forgetWord(word),
      command: `quen ${keys}`,
      emptyFocus: 'tab-words',
    }),
  );
}

// A line of a list, with a button that removes it. emptyFocus: gets the focus after the last line is gone
function createRow({ id, label, word, button: buttonText, buttonLabel, command, emptyFocus }) {
  const row = document.createElement('li');
  row.dataset.id = id;
  const add = (tag, className, content) => {
    const element = document.createElement(tag);
    element.className = className;
    element.textContent = content;
    row.append(element);
    return element;
  };
  add('span', 'keys', label);
  add('span', 'result', word);
  const button = add('button', 'text-button', buttonText);
  button.setAttribute('aria-label', buttonLabel);
  button.onclick = async () => {
    // this row is about to go, so move the focus to the one next to it
    const list = row.parentElement;
    const neighbour = (row.nextElementSibling || row.previousElementSibling)?.dataset.id;
    await run(command);
    const target = [...list.children].find(({ dataset }) => dataset.id === neighbour);
    (target?.lastChild || byId(emptyFocus)).focus();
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
  root.classList.toggle('small', !wide || stillGrowing || guiding);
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

// ---- tabs

const tabs = [byId('tab-typing'), byId('tab-shorthand'), byId('tab-words')];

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
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!step) return;
    const other = tabs[(tabs.indexOf(tab) + step + tabs.length) % tabs.length];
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

// ---- shorthand

byId('shorthand-form').onsubmit = async event => {
  event.preventDefault();
  const [short, long] = [byId('short'), byId('long')];
  const state = await run(`go-tat ${short.value}\t${long.value}`);
  if (!state) return;
  badShorthand = state.refused;
  draw(state);
  if (!badShorthand) short.value = long.value = '';
  short.focus();
};
for (const id of ['short', 'long']) {
  byId(id).oninput = () => {
    badShorthand = false;
  };
}

// ---- the shortcut that turns Vietnamese on or off

// The name of a key by its place, as desktop/src/app/shortcut.rs writes it. undefined: this key cannot be used
function keyName(code) {
  if (code === 'Space') return 'space';
  if (code === 'Backquote') return '`';
  return /^(?:Key([A-Z])|Digit(\d)|(F\d+))$/.exec(code)?.slice(1).find(Boolean).toLowerCase();
}

function record(start) {
  [recording, refused] = [start, false];
  refresh();
}

async function useShortcut(id) {
  const state = await run(`phim ${id}`);
  if (!state) return;
  recording = refused = state.refused;
  draw(state);
}

let bothHeld = false; // Ctrl and Shift are down, and no other key was pressed

onClick('shortcut', () => record(!recording));
addEventListener(
  'keydown',
  event => {
    if (!recording) return;
    event.preventDefault();
    event.stopPropagation();
    const { ctrlKey, altKey, shiftKey, metaKey, key, code } = event;
    if (['Control', 'Shift', 'Alt', 'Meta'].includes(key)) {
      bothHeld = ctrlKey && shiftKey && !altKey && !metaKey;
      return;
    }
    bothHeld = false;
    const plain = !ctrlKey && !altKey && !shiftKey && !metaKey;
    if (plain && key === 'Escape') return record(false);
    if (plain && key === 'Backspace') return useShortcut('tat');
    const held = [ctrlKey && 'ctrl', altKey && 'alt', shiftKey && 'shift', metaKey && 'cmd'];
    useShortcut([...held.filter(Boolean), keyName(code)].join('+'));
  },
  true,
);
addEventListener('keyup', () => {
  if (recording && bothHeld) useShortcut('ctrl+shift');
  bothHeld = false;
});
// a click elsewhere, or another window
addEventListener('pointerdown', event => {
  if (recording && event.target !== byId('shortcut')) record(false);
});
addEventListener('blur', () => {
  if (recording) record(false);
});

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
