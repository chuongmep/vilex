// Kiểm tra bố cục cửa sổ cài đặt (desktop/ui/cai-dat.html) trên trình duyệt thật, không cần cài gì thêm:
// mở Edge hoặc Chrome không giao diện qua DevTools Protocol, dựng trang với dữ liệu giả ở hai cỡ cố định 300x430 và 480x500,
// qua mọi kiểu gõ, hai thứ tiếng, ba hệ máy, mọi bước cập nhật, danh sách từ trống, ngắn và dài, rồi soi từng ô chữ:
//   đè    hai ô chữ hay nút chồng lên nhau
//   tràn  chữ chạy ra ngoài khung của chính nó
//   ngoài một phần nằm ngoài cửa sổ
//   cuộn  cỡ mở rộng phải cuộn mới thấy hết phần Cách gõ, cỡ thu nhỏ phải cuộn mới thấy hết
//   trống ô có data-t mà không có chữ
//   nhỏ   nút nhỏ hơn 24x24 điểm ảnh (WCAG 2.5.8)
// Chạy: node tests/ui-layout.mjs        Trình duyệt khác: BROWSER=/duong/dan/chrome node tests/ui-layout.mjs
// Thêm CHI_TIET=1 để in mọi trạng thái hỏng của từng lỗi.
import fs from 'fs'; import os from 'os'; import path from 'path'; import { spawn } from 'child_process'; import { pathToFileURL } from 'url';

const ui = new URL('../desktop/ui/', import.meta.url);
const html = fs.readFileSync(new URL('cai-dat.html', ui), 'utf8')
  .replace(/url\(\/([\w-]+\.woff2)\)/g, (_, f) => `url(${new URL(f, ui).href})`);

function browser() {
  if (process.env.BROWSER) return process.env.BROWSER;
  const c = process.platform === 'win32'
    ? [`${process.env['ProgramFiles(x86)']}\\Microsoft\\Edge\\Application\\msedge.exe`, `${process.env.ProgramFiles}\\Microsoft\\Edge\\Application\\msedge.exe`, `${process.env.ProgramFiles}\\Google\\Chrome\\Application\\chrome.exe`, `${process.env.LOCALAPPDATA}\\Google\\Chrome\\Application\\chrome.exe`]
    : process.platform === 'darwin' ? ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge']
    : ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/microsoft-edge'];
  const f = c.find(p => p && fs.existsSync(p)); if (!f) { console.error('Không tìm thấy Edge hay Chrome. Đặt BROWSER=...'); process.exit(2); } return f;
}

// ---- các trạng thái ----
const WAYS = ['mix', 'telex', 'vni', 'english'], OSES = ['windows', 'macos', 'linux'], STEPS = ['', 'xem', 'moi', 'cai', 'mang', 'chua', 'loi'];
const word = (r, t) => [r, t];
const WORDS = {
  trong: [],
  ngan: [word('max', 'mã'), word('cos', 'có'), word('car', 'cả')],
  dai: Array.from({ length: 40 }, (_, i) => i % 7 === 0 ? word('nghieengsnghieengsnghieeng' + i, 'nghiếngnghiếngnghiêng' + i) : word('tieengs' + i, 'tiếng' + i)),
};
function state(o) {
  const s = { he: 'windows', ban: '0.1.0-beta.1', bat: true, kieu: 'mix', them: false, moi: false, ctrl: false, cung: false, nghi: false, rong: false, en: false, quyen: null, cu: false, khung: true, cap: '', tu: [], ...o };
  if (s.he === 'linux') { s.khung = false; s.cung = null; } if (s.he !== 'macos') s.quyen = null;
  return s;
}
const cases = [];
const add = (name, o, tab = 1) => cases.push({ name, s: state(o), tab });
for (const en of [false, true]) for (const he of OSES) for (const way of WAYS) for (const them of [false, true]) for (const rong of [false, true]) {
  const o = { en, he, rong, them, bat: way !== 'english', kieu: way === 'english' ? 'mix' : way };
  const name = `${en ? 'en' : 'vi'} ${he} ${rong ? '480x500' : '300x430'} ${way}${them ? ' đoán' : ''}`;
  add(name, o);
  if (rong) for (const [k, tu] of Object.entries(WORDS)) add(`${name} tab từ ${k}`, { ...o, tu }, 2);
}
for (const en of [false, true]) for (const he of OSES) for (const cap of STEPS) for (const rong of [false, true]) add(`${en ? 'en' : 'vi'} ${he} ${rong ? '480x500' : '300x430'} cập nhật "${cap}"`, { en, he, cap, rong });
for (const en of [false, true]) for (const rong of [false, true]) {
  const n = `${en ? 'en' : 'vi'} ${rong ? '480x500' : '300x430'}`;
  add(`${n} macos chưa có quyền`, { en, rong, he: 'macos', quyen: false });
  for (const he of OSES) { add(`${n} ${he} tạm dừng`, { en, rong, he, nghi: true }); add(`${n} ${he} tắt`, { en, rong, he, bat: false }); add(`${n} ${he} Ctrl, mở cùng máy`, { en, rong, he, ctrl: true, cung: true, moi: true }); }
}

// font trên máy thật có thể dựng rộng hơn ở đây một chút: chạy lại mọi trạng thái với chữ giãn thêm 4% để còn dư
for (const c of [...cases]) cases.push({ ...c, name: c.name + ' chữ rộng', wider: true });

// ---- phần chạy trong trình duyệt ----
const probe = String.raw`
async function check(page, c) {
  const [W, H] = c.s.rong ? [480, 500] : [300, 430];
  const f = document.createElement('iframe'); f.style.cssText = 'border:0;width:' + W + 'px;height:' + H + 'px;position:absolute;left:0;top:0';
  const mock = '<script>window.__S=' + JSON.stringify(c.s) + ';history.replaceState=()=>{};navigator.sendBeacon=()=>true;window.close=()=>{};window.resizeTo=window.moveTo=()=>{};' +
    'window.fetch=async()=>({ok:true,json:async()=>JSON.parse(JSON.stringify(window.__S))});<\/script>' + (c.wider ? '<style>body{letter-spacing:.04em}</style>' : '');
  f.srcdoc = page.replace('<head>', '<head>' + mock);
  document.body.replaceChildren(f);
  await new Promise(r => f.onload = r);
  const w = f.contentWindow, d = f.contentDocument;
  for (let i = 0; i < 100 && !d.getElementById('say').textContent; i++) await new Promise(r => setTimeout(r, 10));
  await d.fonts.ready;
  if (c.tab === 2) d.getElementById('t2').click();
  await new Promise(r => w.requestAnimationFrame(() => w.requestAnimationFrame(r)));
  const bad = [], seen = new Set(), say = (kind, what, more = '') => { const k = kind + '|' + what; if (!seen.has(k)) { seen.add(k); bad.push({ kind, what, more }); } };
  const shown = e => { if (!e.getClientRects().length) return false; const st = w.getComputedStyle(e); return st.visibility !== 'hidden' && +st.opacity !== 0; };
  const label = e => { const t = (e.getAttribute('aria-label') || e.textContent || '').trim().replace(/\s+/g, ' ').slice(0, 40); return e.tagName.toLowerCase() + (e.id ? '#' + e.id : '') + (t ? ' "' + t + '"' : ''); };
  // khung nhìn thấy được: cắt theo mọi tổ tiên có overflow khác visible
  const clip = (e, r) => { let x = { l: r.left, t: r.top, r: r.right, b: r.bottom }; for (let p = e.parentElement; p && p !== d.documentElement; p = p.parentElement) { const st = w.getComputedStyle(p); if (st.overflowX !== 'visible' || st.overflowY !== 'visible') { const q = p.getBoundingClientRect(); x = { l: Math.max(x.l, q.left), t: Math.max(x.t, q.top), r: Math.min(x.r, q.right), b: Math.min(x.b, q.bottom) }; } } return x.r - x.l > 0.5 && x.b - x.t > 0.5 ? x : null; };
  const textRects = e => { const out = []; for (const n of e.childNodes) if (n.nodeType === 3 && n.textContent.trim()) { const g = d.createRange(); g.selectNodeContents(n); for (const r of g.getClientRects()) if (r.width > 0.5) out.push(r); } return out; };
  const leaves = [...d.body.querySelectorAll('b,p,span,a,button,h1,textarea,li>span')].filter(e => shown(e) && !e.closest('[hidden]'));
  const boxes = [];
  for (const e of leaves) {
    if (e.hasAttribute('data-t') && !e.textContent.trim()) say('trống', label(e));
    const own = e.getBoundingClientRect(), isBlock = w.getComputedStyle(e).display !== 'inline';
    const parts = e.tagName === 'BUTTON' || e.tagName === 'TEXTAREA' ? [own] : textRects(e);
    for (const r of parts) {
      if (isBlock && e.tagName !== 'BUTTON' && (r.left < own.left - 1 || r.right > own.right + 1 || r.bottom > own.bottom + 1 || r.top < own.top - 1)) say('tràn', label(e), 'chữ ra khỏi khung của nó');
      const v = clip(e, r); if (!v) continue;
      if (v.l < -0.5 || v.t < -0.5 || v.r > W + 0.5 || v.b > H + 0.5) say('ngoài', label(e), 'ra ngoài cửa sổ ' + W + 'x' + H);
      boxes.push({ e, v });
    }
    if (e.tagName === 'BUTTON' && !e.closest('#words') && (own.width < 24 || own.height < 24)) say('nhỏ', label(e), Math.round(own.width) + 'x' + Math.round(own.height));
    if (e.tagName === 'BUTTON' && e.scrollWidth > e.clientWidth + 1) say('tràn', label(e), 'chữ bị cắt trong nút');
  }
  for (let i = 0; i < boxes.length; i++) for (let j = i + 1; j < boxes.length; j++) {
    const a = boxes[i], b = boxes[j]; if (a.e === b.e || a.e.contains(b.e) || b.e.contains(a.e)) continue;
    const ox = Math.min(a.v.r, b.v.r) - Math.max(a.v.l, b.v.l), oy = Math.min(a.v.b, b.v.b) - Math.max(a.v.t, b.v.t);
    if (ox > 0.5 && oy > 0.5) say('đè', [label(a.e), label(b.e)].sort().join(' với '));
  }
  // khối nào cũng phải chứa hết nội dung của nó. Trình duyệt được phép ép một dòng thấp hơn nội dung (flex-shrink),
  // khi đó chữ tràn xuống và đè dòng dưới, có khi chỉ một hai điểm ảnh ở đây mà rõ hơn nhiều trên máy thật
  for (const e of d.body.querySelectorAll('*')) {
    if (!shown(e) || e.closest('[hidden]') || e.closest('#words li')) continue;
    const st = w.getComputedStyle(e); if (st.display === 'inline' || st.display === 'contents') continue;
    // lề âm cố ý (nút đóng sát mép, thanh cuộn nằm trong phần đệm) thì để kiểm tra ngoài cửa sổ và đè lo
    const neg = side => [...e.children].some(k => side.some(s => parseFloat(w.getComputedStyle(k)['margin' + s]) < 0));
    if (st.overflowY === 'visible' && e.scrollHeight > e.clientHeight + 1 && e.clientHeight > 0 && !neg(['Top', 'Bottom'])) say('tràn', label(e), 'nội dung cao ' + e.scrollHeight + ' mà khung chỉ ' + e.clientHeight);
    if (st.overflowX === 'visible' && e.scrollWidth > e.clientWidth + 1 && e.clientWidth > 0 && !neg(['Left', 'Right'])) say('tràn', label(e), 'nội dung rộng ' + e.scrollWidth + ' mà khung chỉ ' + e.clientWidth);
  }
  const scroller = c.s.rong ? d.querySelector('main') : d.querySelector('aside');
  if (c.tab === 1 && scroller.scrollHeight > scroller.clientHeight + 1) say('cuộn', label(scroller), 'cần ' + scroller.scrollHeight + ' mà chỉ có ' + scroller.clientHeight);
  return bad;
}
window.runAll = async (page, cases) => { const out = []; for (const c of cases) out.push({ name: c.name, bad: await check(page, c) }); return out; };
`;

// ---- DevTools Protocol ----
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'vilex-ui-'));
fs.writeFileSync(path.join(dir, 'h.html'), '<!DOCTYPE html><meta charset="utf-8"><body style="margin:0"></body><script>' + probe + '</script>');
const proc = spawn(browser(), ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${path.join(dir, 'p')}`, '--no-first-run', '--disable-gpu', '--allow-file-access-from-files', '--force-device-scale-factor=1', '--window-size=600,600', 'about:blank'], { stdio: 'ignore' });
const stop = code => { try { proc.kill(); } catch {} setTimeout(() => { try { fs.rmSync(dir, { recursive: true, force: true }); } catch {} process.exit(code); }, 300); };
let port; for (let i = 0; i < 100 && !port; i++) { await new Promise(r => setTimeout(r, 100)); try { port = fs.readFileSync(path.join(dir, 'p', 'DevToolsActivePort'), 'utf8').split('\n')[0]; } catch {} }
if (!port) { console.error('Trình duyệt không mở được cổng gỡ lỗi'); stop(2); }
const tab = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find(t => t.type === 'page');
const ws = new WebSocket(tab.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r);
let id = 0; const wait = new Map(); ws.onmessage = m => { const x = JSON.parse(m.data); if (wait.has(x.id)) { wait.get(x.id)(x); wait.delete(x.id); } };
const cdp = (method, params = {}) => new Promise(r => { const n = ++id; wait.set(n, r); ws.send(JSON.stringify({ id: n, method, params })); });
await cdp('Page.enable'); await cdp('Page.navigate', { url: pathToFileURL(path.join(dir, 'h.html')).href }); await new Promise(r => setTimeout(r, 800));
const started = Date.now();
const res = await cdp('Runtime.evaluate', { expression: `runAll(${JSON.stringify(html)}, ${JSON.stringify(cases)})`, awaitPromise: true, returnByValue: true, timeout: 600000 });
if (res.result?.exceptionDetails || !res.result?.result?.value) { console.error('Lỗi khi chạy:', JSON.stringify(res.result?.exceptionDetails || res, null, 1).slice(0, 2000)); stop(2); }
const results = res.result.result.value;

// ---- báo cáo: gom theo lỗi, kèm số trạng thái hỏng ----
const groups = new Map();
for (const r of results) for (const b of r.bad) { const k = b.kind + ' | ' + b.what; if (!groups.has(k)) groups.set(k, { ...b, cases: [] }); groups.get(k).cases.push(r.name); }
const okCount = results.filter(r => !r.bad.length).length;
console.log(`${results.length} trạng thái, ${okCount} không lỗi, ${groups.size} lỗi khác nhau (${((Date.now() - started) / 1000).toFixed(1)} giây)`);
for (const [k, g] of [...groups].sort((a, b) => b[1].cases.length - a[1].cases.length)) {
  console.log(`\n[${g.kind}] ${g.what}${g.more ? ' (' + g.more + ')' : ''}: ${g.cases.length} trạng thái`);
  for (const n of process.env.CHI_TIET ? g.cases : g.cases.slice(0, 3)) console.log('   ' + n);
  if (!process.env.CHI_TIET && g.cases.length > 3) console.log(`   ... và ${g.cases.length - 3} trạng thái nữa`);
}
stop(groups.size ? 1 : 0);
