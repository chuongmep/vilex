// Checks the layout of the settings window (desktop/ui/settings.html) in a real browser, nothing else to install.
// The page is built with fake data at the two fixed sizes 300x430 and 480x500, over every method, two languages, three systems,
// every update step, shortcuts, and empty, short and long lists, then each text box is inspected (helpers/layout-probe.js):
//   overlap  two text boxes or buttons on top of each other
//   spill    text runs out of its own box
//   outside  a part lies outside the window
//   scroll   expanded: scrolling is needed to see all of the Typing tab, collapsed: scrolling is needed at all
//   empty    a box with data-text but no text
//   small    a button smaller than 24x24 pixels (WCAG 2.5.8)
// Run: bun tests/ui-layout.mjs        Another browser: BROWSER=/path/to/chrome bun tests/ui-layout.mjs
// Add CHI_TIET=1 to print every failing state of each problem.
import fs from 'node:fs';
import { evaluateInBrowser } from './helpers/browser.mjs';
import { buildSettingsPage } from './helpers/settings-page.mjs';

const SHOWN_CASES = 3;
const showAll = Boolean(process.env.CHI_TIET);

// ---- the states

const LANGUAGES = ['vi', 'en'];
const SYSTEMS = ['windows', 'macos', 'linux'];
const METHODS = ['mix', 'telex', 'vni', 'english'];
const UPDATE_STEPS = ['', 'xem', 'moi', 'cai', 'mang', 'chua', 'loi'];
const WORD_LISTS = {
  empty: [],
  short: [
    ['max', 'mã'],
    ['cos', 'có'],
    ['car', 'cả'],
  ],
  long: Array.from({ length: 40 }, (_, i) =>
    i % 7 === 0
      ? [`nghieengsnghieengsnghieeng${i}`, `nghiếngnghiếngnghiêng${i}`]
      : [`tieengs${i}`, `tiếng${i}`],
  ),
};

const SHORTHAND_LISTS = {
  empty: [],
  short: [
    ['vn', 'Việt Nam'],
    ['ko', 'không'],
  ],
  long: Array.from({ length: 40 }, (_, i) =>
    i % 7 === 0
      ? [
          `mmmmmmmmmmmmmmmmm${i}`,
          'Kính gửi anh chị, em xin phép gửi lại tài liệu của buổi họp. '.repeat(4),
        ]
      : [`q${i}`, `quận ${i}`],
  ),
};
// none, a usual one, and the longest
const SHORTCUTS = [
  ['tat', ''],
  ['alt+z', 'Option+Z'],
  ['ctrl+alt+shift+cmd+space', 'Ctrl+Option+Shift+Cmd+Space'],
];

// A state exactly as desktop/src/ui/commands.rs sends it
function createState({ system, language, wide, ...changes }) {
  const state = {
    he: system,
    ban: '0.1.0-beta.1',
    bat: true,
    kieu: 'mix',
    them: false,
    moi: false,
    ctrl: false,
    cung: false,
    nghi: false,
    rong: wide,
    en: language === 'en',
    quyen: null,
    ghide: false,
    cu: false,
    khung: true,
    cap: '',
    tu: [],
    tat: [],
    phim: 'ctrl+shift',
    tenphim: 'Ctrl+Shift',
    tuchoi: false,
    ...changes,
  };
  if (system === 'linux') Object.assign(state, { khung: false, cung: null });
  return state;
}

function* createCases() {
  for (const language of LANGUAGES) {
    for (const system of SYSTEMS) {
      for (const wide of [false, true]) {
        const base = { language, system, wide };
        const place = `${language} ${system} ${wide ? '480x500' : '300x430'}`;
        const create = (name, changes, tab = 'typing', recording = false) => ({
          name: `${place} ${name}`,
          state: createState({ ...base, ...changes }),
          tab,
          recording,
        });

        for (const method of METHODS) {
          for (const guess of [false, true]) {
            const english = method === 'english';
            const typing = { bat: !english, kieu: english ? 'mix' : method, them: guess };
            const name = guess ? `${method} guessing` : method;
            yield create(name, typing);
            if (!wide) continue;
            for (const [length, words] of Object.entries(WORD_LISTS)) {
              yield create(`${name} word list ${length}`, { ...typing, tu: words }, 'words');
            }
          }
        }
        for (const step of UPDATE_STEPS) yield create(`update "${step}"`, { cap: step });
        for (const [id, label] of SHORTCUTS) {
          for (const on of [true, false]) {
            yield create(`shortcut ${id}`, { phim: id, tenphim: label, bat: on });
          }
        }
        if (wide) {
          yield create('recording a shortcut', {}, 'typing', true);
          for (const [length, tat] of Object.entries(SHORTHAND_LISTS)) {
            yield create(`shorthand ${length}`, { tat }, 'shorthand');
          }
        }
        yield create('paused', { nghi: true });
        yield create('off', { bat: false });
        const login = system === 'linux' ? null : true;
        yield create('Ctrl, open at login', { ctrl: true, cung: login, moi: true });
        if (system === 'macos') {
          yield create('no permission yet', { quyen: false });
          yield create('no permission yet, macOS 27.3', { quyen: false, ghide: true });
        }
      }
    }
  }
}

const cases = [...createCases()];
// fonts on a real computer may render slightly wider: run every state again with text stretched by 4% to leave room
const spacedCases = cases.map(test => ({ ...test, name: `${test.name} wide text`, spaced: true }));

// ---- run

const started = Date.now();
const probe = fs.readFileSync(new URL('helpers/layout-probe.js', import.meta.url), 'utf8');
const page = JSON.stringify(buildSettingsPage());
const results = await evaluateInBrowser(
  probe,
  `checkAll(${page}, ${JSON.stringify([...cases, ...spacedCases])})`,
);

// ---- report: grouped by problem, with the number of failing states

const groups = new Map();
for (const { name, problems } of results) {
  for (const problem of problems) {
    const key = `${problem.kind}|${problem.what}`;
    if (!groups.has(key)) groups.set(key, { ...problem, names: [] });
    groups.get(key).names.push(name);
  }
}
const passed = results.filter(({ problems }) => problems.length === 0).length;
const seconds = ((Date.now() - started) / 1000).toFixed(1);
console.log(
  `${results.length} states, ${passed} passed, ${groups.size} different problems (${seconds} seconds)`,
);
const byCount = [...groups.values()].sort((a, b) => b.names.length - a.names.length);
for (const { kind, what, detail, names } of byCount) {
  const more = detail ? ` (${detail})` : '';
  console.log(`\n[${kind}] ${what}${more}: ${names.length} states`);
  const shown = showAll ? names : names.slice(0, SHOWN_CASES);
  for (const name of shown) console.log(`   ${name}`);
  if (shown.length < names.length) {
    console.log(`   ... and ${names.length - shown.length} more states`);
  }
}
process.exit(groups.size ? 1 : 0);
