// Bài tự đo: gõ năm câu bằng luật cũ và năm câu bằng Vilex, rồi so tốc độ và số chữ sai.
import { SENTENCES } from './content.js';
import { Typer } from './core.js';
import { byId, create } from './dom.js';
import { formatDecimal, t } from './i18n.js';
import { captureKeys, Key } from './key-capture.js';
import * as keyboard from './keyboard.js';
import * as typingBox from './typing-box.js';

const ROUNDS = 10;
const CLASSIC_NAMES = { telex: 'Telex cũ', vni: 'VNI cũ' };

const panel = byId('self-test');

let core = null;
// { classic: 'telex' hoặc 'vni', index: câu đang gõ, rounds: [{ sentence, kind, ... }] }
let test = null;
let typer = null;
// nhận phím từ bàn phím trên trang khi người dùng đang ở ô của bài đo, null khi không
let pressTestKey = null;
let activeInput = false;
// lõi dùng chung với khung gõ thử: true là đã quên các từ người dùng dạy, để đo cho công bằng
let coreBorrowed = false;

export const activeKeyHandler = () => (activeInput ? pressTestKey : null);

// Gọi trước mỗi phím của bài đo. Chỉ quên một lần, nên từ vừa đổi trong câu vẫn được nhớ tới hết câu
function borrowCore() {
  if (coreBorrowed) return;
  typingBox.stopDemo(); // câu mẫu đang chạy dở sẽ dạy lõi thêm từ
  core.reset();
  coreBorrowed = true;
}

// Quên các từ đổi trong bài đo và dạy lại các từ của người dùng
function returnCore() {
  if (!coreBorrowed) return;
  typingBox.forgetDemo();
  coreBorrowed = false;
}

export function start(loadedCore) {
  core = loadedCore;
  render();
}

// Người dùng quay lại khung gõ thử: phím, bàn phím trên trang và các từ đã dạy về lại đó
export function leave() {
  returnCore();
  activeInput = false;
  keyboard.moveHome();
}

export function render() {
  returnCore(); // câu nào cũng bắt đầu từ lõi chưa học gì, hết bài đo thì lõi về lại khung gõ thử
  pressTestKey = null;
  activeInput = false;
  if (!test) renderStart();
  else if (test.index < test.rounds.length) renderRound(test.rounds[test.index]);
  else renderResult();
}

function quit() {
  test = null;
  render();
}

const createRow = (...children) =>
  create('div', { className: 'row', style: 'margin-top:12px' }, ...children);

// ---- trước khi đo

function createTest(classic) {
  const sentences = [...SENTENCES].sort(() => Math.random() - 0.5);
  const vilexFirst = Math.random() < 0.5;
  const rounds = sentences.slice(0, ROUNDS).map((sentence, i) => ({
    sentence,
    kind: i < ROUNDS / 2 === vilexFirst ? 'vilex' : classic,
  }));
  return { classic, index: 0, rounds };
}

function renderStart() {
  keyboard.moveHome();
  const select = create(
    'select',
    { id: 'classic-kind' },
    create('option', { value: 'telex', textContent: 'Telex' }),
    create('option', { value: 'vni', textContent: 'VNI' }),
  );
  const begin = create('button', {
    className: 'primary',
    textContent: t('Bắt đầu đo'),
    disabled: !core,
  });
  begin.onclick = () => {
    test = createTest(select.value);
    render();
  };
  panel.replaceChildren(
    create('p', {
      textContent: t('Bạn đang quen kiểu nào? Hãy tắt bộ gõ của máy trước khi đo.'),
    }),
    createRow(select, begin),
  );
}

// ---- đang đo

function countWrongWords(expected, typed) {
  const length = Math.max(expected.length, typed.length);
  let wrong = 0;
  for (let i = 0; i < length; i++) {
    if ((expected[i] || '').toLowerCase() !== (typed[i] || '').toLowerCase()) wrong++;
  }
  return wrong;
}

const splitWords = text => text.trim().normalize('NFC').split(/\s+/);

function describeRound({ kind }) {
  const vilex = kind === 'vilex';
  const name = vilex ? 'Vilex' : t(CLASSIC_NAMES[kind]);
  let text = t('Câu {0} trên 10, kiểu {1}.', test.index + 1, name);
  const isNewKind = test.index === 0 || test.rounds[test.index - 1].kind !== kind;
  if (isNewKind) {
    text += vilex
      ? t(' Gõ như thường, sai từ nào thì chạm Shift hoặc phím Đổi.')
      : t(' Gõ đủ dấu theo luật cũ, không có phím Đổi.');
  }
  return text;
}

function renderRound(round) {
  typer?.dispose();
  typer = new Typer(core, round.kind);

  const input = create('textarea', {
    id: 'test-input',
    ariaLabel: t('Gõ lại câu ở trên'),
    autocomplete: 'off',
    spellcheck: false,
    inputMode: keyboard.inputMode(),
  });
  input.setAttribute('autocorrect', 'off');
  input.setAttribute('autocapitalize', 'off');
  const next = create('button', { className: 'primary', textContent: t('Câu tiếp') });
  const stop = create('button', { textContent: t('Bỏ bài đo') });
  let startedAt = 0;
  let endedAt = 0;

  pressTestKey = key => {
    borrowCore();
    startedAt ||= performance.now();
    if (input.value !== typer.text || input.selectionStart !== typer.pos) {
      typer.setText(input.value, input.selectionStart);
    }
    if (key === '\n') {
      finishRound();
      return;
    }
    // chữ mới thay đoạn đang chọn, phím xoá thì xoá đúng đoạn đó. Đổi từ và hoàn tác không đụng tới nó
    const { value, selectionStart: start, selectionEnd: end } = input;
    const replacing = start !== end && key !== Key.SWITCH && key !== Key.UNDO;
    if (replacing) {
      typer.saveUndo();
      typer.setText(value.slice(0, start) + value.slice(end), start);
    }
    if (replacing && key === Key.BACKSPACE) typer.counts.keys++;
    else if (key === Key.BACKSPACE) typer.backspace();
    else if (key === Key.SWITCH) typer.switchWord();
    else if (key === Key.UNDO) typer.undo();
    else typer.pressKey(key);
    endedAt = performance.now();
    input.value = typer.text;
    input.setSelectionRange(typer.pos, typer.pos);
  };
  activeInput = true;

  const finishRound = () => {
    if (!startedAt) {
      input.focus();
      return;
    }
    borrowCore();
    if (typer.cur) typer.endWord(' ');
    const expected = splitWords(round.sentence);
    const { keys, switches } = typer.counts;
    Object.assign(round, {
      seconds: (endedAt - startedAt) / 1000,
      wrong: countWrongWords(expected, splitWords(typer.text)),
      words: expected.length,
      keys: keys + switches,
      switches,
    });
    test.index++;
    render();
    byId('test-input')?.focus({ preventScroll: true });
  };

  captureKeys(input, pressTestKey);
  next.onclick = finishRound;
  stop.onclick = quit;
  panel.replaceChildren(
    create('p', { textContent: describeRound(round) }),
    create('p', { className: 'sentence', textContent: round.sentence }),
    input,
    createRow(next, stop),
  );
  if (keyboard.isVisible()) keyboard.moveInto(panel);
}

panel.addEventListener('focusin', event => {
  if (event.target.id !== 'test-input') return;
  activeInput = true;
  if (keyboard.isVisible()) keyboard.moveInto(panel);
});

// ---- kết quả

function summarize(rounds) {
  const total = field => rounds.reduce((sum, round) => sum + round[field], 0);
  const words = total('words');
  const switches = total('switches');
  return {
    speed: ((60 * words) / total('seconds')).toFixed(0),
    wrong: formatDecimal(((100 * total('wrong')) / words).toFixed(1)),
    keys: formatDecimal((total('keys') / words).toFixed(1)),
    switches,
  };
}

function renderResult() {
  const classicName = t(CLASSIC_NAMES[test.classic]);
  const classic = summarize(test.rounds.filter(({ kind }) => kind !== 'vilex'));
  const vilex = summarize(test.rounds.filter(({ kind }) => kind === 'vilex'));
  const switched = t(', đổi {0} lần', vilex.switches);

  const createCard = (name, { speed, wrong, keys }, more = '') =>
    create(
      'div',
      {},
      create('span', { textContent: name }),
      create('strong', { textContent: t('{0} chữ/phút', speed) }),
      create('span', {
        textContent: t('Sai {0}% số chữ, {1} phím mỗi chữ', wrong, keys) + more,
      }),
    );
  const describe = (name, { speed, wrong, keys }) =>
    t('{0}: {1} chữ/phút, sai {2}%, {3} phím mỗi chữ', name, speed, wrong, keys);
  const device = t(keyboard.isVisible() ? 'Bàn phím trên trang' : 'Bàn phím máy');
  const report = `${describe(classicName, classic)}. ${describe('Vilex', vilex)}${switched}. ${device}.`;

  const copy = create('button', { className: 'primary', textContent: t('Chép kết quả') });
  const again = create('button', { textContent: t('Đo lại') });
  const note = create('p', {
    className: 'note',
    textContent: t(
      'Mười câu của một người chỉ cho cảm nhận ban đầu. Đo lại vào ngày khác, nhất là khi lần đầu bạn còn lạ phím Đổi.',
    ),
  });
  copy.onclick = async () => {
    if (!navigator.clipboard) return;
    try {
      await navigator.clipboard.writeText(report);
      copy.textContent = t('Đã chép');
    } catch {
      note.textContent = report; // không chép được thì hiện ra để người dùng tự chép
    }
  };
  again.onclick = quit;

  keyboard.moveHome();
  panel.replaceChildren(
    create('h3', { textContent: t('Kết quả của bạn') }),
    create(
      'div',
      { className: 'results' },
      createCard(classicName, classic),
      createCard('Vilex', vilex, switched),
    ),
    note,
    createRow(copy, again),
  );
}
