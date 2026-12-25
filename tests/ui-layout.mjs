// Kiểm tra bố cục cửa sổ cài đặt (desktop/ui/settings.html) trên trình duyệt thật, không cần cài gì thêm.
// Trang được dựng với dữ liệu giả ở hai cỡ cố định 300x430 và 480x500, qua mọi kiểu gõ, hai thứ tiếng, ba hệ máy,
// mọi bước cập nhật, danh sách từ trống, ngắn và dài, rồi soi từng ô chữ (helpers/layout-probe.js):
//   đè    hai ô chữ hay nút chồng lên nhau
//   tràn  chữ chạy ra ngoài khung của chính nó
//   ngoài một phần nằm ngoài cửa sổ
//   cuộn  cỡ mở rộng phải cuộn mới thấy hết phần Cách gõ, cỡ thu nhỏ phải cuộn mới thấy hết
//   trống ô có data-text mà không có chữ
//   nhỏ   nút nhỏ hơn 24x24 điểm ảnh (WCAG 2.5.8)
// Chạy: node tests/ui-layout.mjs        Trình duyệt khác: BROWSER=/duong/dan/chrome node tests/ui-layout.mjs
// Thêm CHI_TIET=1 để in mọi trạng thái hỏng của từng lỗi.
import fs from 'node:fs';
import { evaluateInBrowser } from './helpers/browser.mjs';
import { buildSettingsPage } from './helpers/settings-page.mjs';

const SHOWN_CASES = 3;
const showAll = Boolean(process.env.CHI_TIET);

// ---- các trạng thái

const LANGUAGES = ['vi', 'en'];
const SYSTEMS = ['windows', 'macos', 'linux'];
const METHODS = ['mix', 'telex', 'vni', 'english'];
const UPDATE_STEPS = ['', 'xem', 'moi', 'cai', 'mang', 'chua', 'loi'];
const WORD_LISTS = {
  trống: [],
  ngắn: [
    ['max', 'mã'],
    ['cos', 'có'],
    ['car', 'cả'],
  ],
  dài: Array.from({ length: 40 }, (_, i) =>
    i % 7 === 0
      ? [`nghieengsnghieengsnghieeng${i}`, `nghiếngnghiếngnghiêng${i}`]
      : [`tieengs${i}`, `tiếng${i}`],
  ),
};

// Trạng thái đúng như desktop/src/ui/commands.rs gửi về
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
    cu: false,
    khung: true,
    cap: '',
    tu: [],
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
        const create = (name, changes, tab = 'typing') => ({
          name: `${place} ${name}`,
          state: createState({ ...base, ...changes }),
          tab,
        });

        for (const method of METHODS) {
          for (const guess of [false, true]) {
            const english = method === 'english';
            const typing = { bat: !english, kieu: english ? 'mix' : method, them: guess };
            const name = guess ? `${method} đoán` : method;
            yield create(name, typing);
            if (!wide) continue;
            for (const [length, words] of Object.entries(WORD_LISTS)) {
              yield create(`${name} danh sách từ ${length}`, { ...typing, tu: words }, 'words');
            }
          }
        }
        for (const step of UPDATE_STEPS) yield create(`cập nhật "${step}"`, { cap: step });
        yield create('tạm dừng', { nghi: true });
        yield create('tắt', { bat: false });
        const login = system === 'linux' ? null : true;
        yield create('Ctrl, mở cùng máy', { ctrl: true, cung: login, moi: true });
        if (system === 'macos') yield create('chưa có quyền', { quyen: false });
      }
    }
  }
}

const cases = [...createCases()];
// font trên máy thật có thể dựng rộng hơn ở đây một chút: chạy lại mọi trạng thái với chữ giãn thêm 4% để còn dư
const spacedCases = cases.map(test => ({ ...test, name: `${test.name} chữ rộng`, spaced: true }));

// ---- chạy

const started = Date.now();
const probe = fs.readFileSync(new URL('helpers/layout-probe.js', import.meta.url), 'utf8');
const page = JSON.stringify(buildSettingsPage());
const results = await evaluateInBrowser(
  probe,
  `checkAll(${page}, ${JSON.stringify([...cases, ...spacedCases])})`,
);

// ---- báo cáo: gom theo lỗi, kèm số trạng thái hỏng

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
  `${results.length} trạng thái, ${passed} không lỗi, ${groups.size} lỗi khác nhau (${seconds} giây)`,
);
const byCount = [...groups.values()].sort((a, b) => b.names.length - a.names.length);
for (const { kind, what, detail, names } of byCount) {
  const more = detail ? ` (${detail})` : '';
  console.log(`\n[${kind}] ${what}${more}: ${names.length} trạng thái`);
  const shown = showAll ? names : names.slice(0, SHOWN_CASES);
  for (const name of shown) console.log(`   ${name}`);
  if (shown.length < names.length) {
    console.log(`   ... và ${names.length - shown.length} trạng thái nữa`);
  }
}
process.exit(groups.size ? 1 : 0);
