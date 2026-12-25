{
const $ = i => document.getElementById(i), el = (t, a = {}, ...k) => { const e = document.createElement(t); for (const [n, v] of Object.entries(a)) n in e ? e[n] = v : e.setAttribute(n, v); e.append(...k); return e; };
const ta = $('ta'), mark = $('mark'), tell = $('tell'), alt = $('alt'), old = $('old'), note = $('note');
const coarse = matchMedia('(pointer:coarse)').matches, HOC = 'go-thuan-nho-1';
// khung gõ thử chỉ để thử: chữ dài hơn thì mỗi phím chậm dần, và mỗi lần hoàn tác giữ một bản chữ
const DAI = 3000, quaDai = () => { note.textContent = T('Khung gõ thử giữ tối đa {0} ký tự.', DAI); };
// tên khoá cũ được giữ để không mất các từ người dùng đã đổi
let loi = null, g = null, tho = '', nhat = null, tieng = false, dangTap = false;

// ---- tiếng Việt hay tiếng Anh. T dịch câu do mã viết ra, dichTrang dịch chữ có sẵn trên trang
let anh = false; const goc = new WeakMap();
const T = (s, ...v) => { const t = (anh && EN[s]) || s; return t.replace(/\{(\d)\}/g, (_, i) => v[i]); };
const tp = s => anh ? s : s.replace('.', ',');
const dichTrang = () => {
  const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, n => n.parentElement.closest('script,#lang,#mark,#ta,#old,#alt,#kb,#td,.ex') ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT);
  for (let n; n = w.nextNode();) { if (!goc.has(n)) goc.set(n, n.data); const s = goc.get(n), k = s.trim(); const t = anh ? EN[k] ?? k.replace(/^(\d+),(\d+%?)$/, '$1.$2') : k; n.data = s.replace(k, () => t); }
  for (const d of document.querySelectorAll('td[data-l]')) { d.dataset.vi ??= d.dataset.l; d.dataset.l = T(d.dataset.vi); }
};

// ---- bảng và chữ
$('three').append(...VI_DU.map(v => el('div', {}, el('h3', { textContent: v.h }), el('p', { textContent: v.p }), el('div', { className: 'ex' }, ...v.e.map(([k, r]) => { const b = el('button', {}, el('kbd', { textContent: k.trim().replace('^', '[Shift] ') }), el('i', { textContent: r })); b.onclick = () => { if (!!v.doan !== $('og').checked || $('ok').value !== '0') { $('og').checked = !!v.doan; $('ok').value = '0'; chon(); } mau(k); }; return b; })))));
$('bars').append(...COT.map(c => el('div', {}, el('h3', { textContent: c.h }), ...c.r.map(([n, v, t, me]) => { const d = el('div', { className: 'b' + (me ? ' me' : '') }, el('span', { textContent: n }), el('strong', { textContent: t }), el('i')); d.lastChild.style.setProperty('--w', 100 * v / c.max + '%'); return d; }))));
const hang = (id, rows, fx) => $(id).tBodies[0].replaceChildren(...rows.map(r => { const t = el('tr'), h = [...$(id).tHead.rows[0].cells].map(c => c.textContent); r.forEach((x, i) => { const d = el('td', { textContent: x }); d.dataset.l = h[i]; if (!i) d.className = 'n'; t.append(d); }); fx?.(t, r); return t; }));
hang('tb1', DOAN); hang('tb4', HIEU_QUA.map(r => r.slice(0, 5))); HIEU_QUA.forEach((r, i) => r[5].forEach(c => $('tb4').tBodies[0].rows[i].cells[c].className = 'st x')); hang('tb3', PHUONG_AN, (t, r) => { if (r[0] === 'Vilex') t.lastChild.className = 'st x'; });
let loc = ''; const lop = { [X]: 'x', [B]: 'b', [C]: 'c' };
const bangVd = () => { hang('tb2', VAN_DE.filter(v => !loc || v[1] === loc), (t, r) => { t.cells[0].style.whiteSpace = 'normal'; t.cells[1].className = 'st ' + lop[r[1]]; });
  $('tally').replaceChildren(...[X, B, C].map(s => { const b = el('button', {}, el('strong', { textContent: VAN_DE.filter(v => v[1] === s).length }), el('span', { textContent: s })); b.setAttribute('aria-pressed', loc === s); b.onclick = () => { loc = loc === s ? '' : s; bangVd(); }; return b; })); dichTrang(); };
bangVd();

// ---- khung gõ
const ve = () => {
  ta.value = g.text; ta.setSelectionRange(g.pos, g.pos); veDau();
};
const veDau = () => {
  const seg = [], l = g.last, c = g.cur; if (l && l.noi && g.text.slice(l.a, l.a + l.out.length) === l.out) seg.push([l.a, l.out.length, '']); if (c && c.out && g.text.slice(c.a, c.a + c.out.length) === c.out) seg.push([c.a, c.out.length, 'now']);
  mark.replaceChildren(); let at = 0; for (const [a, n, k] of seg.sort((x, y) => x[0] - y[0])) { mark.append(g.text.slice(at, a), el('u', { className: k, textContent: g.text.slice(a, a + n) })); at = a + n; } mark.append(g.text.slice(at) + '\n'); mark.scrollTop = ta.scrollTop;
  const w = g.cachKhac(); alt.replaceChildren();
  if (w && w.ds.length > 1) { const c = w.dangGo; tell.textContent = c && w.se && w.se !== w.out ? T('Hết từ sẽ ra {0}. Đổi:', w.se) : T('Từ {0}. Đổi thành:', w.out);
    alt.append(...w.ds.map((x, i) => [x, i]).filter(([x]) => x !== w.out).slice(0, 4).map(([x, i]) => { const b = el('button', { textContent: x }); b.onmousedown = e => e.preventDefault(); b.onclick = () => { g.doi(i); xong(); ta.focus({ preventScroll: true }); }; return b; })); }
  else tell.textContent = w ? T('Từ {0} không có cách hiểu nào khác.', w.out) : T('Gõ một câu bất kỳ, xen tiếng Anh cũng được.');
  old.textContent = tho ? tho.split(/(\s+)/).map(x => /\s/.test(x) || !x ? x : loi.classic(x, 0)).join('') : '';
};
const xong = () => { ve(); try { localStorage.setItem(HOC, JSON.stringify(nho)); } catch {} };
const nho = []; // các lần người dùng đổi từ, để lần sau mở trang vẫn nhớ
const dongBo = () => { if (ta.selectionStart !== ta.selectionEnd) { const a = ta.selectionStart; g.dat(ta.value.slice(0, a) + ta.value.slice(ta.selectionEnd), a); tho = ''; return true; } if (ta.value !== g.text || ta.selectionStart !== g.pos) g.dat(ta.value, ta.selectionStart); return false; };
const bam = k => { if (!loi) return; const chon = dongBo(); if (k.length === 1 && g.text.length >= DAI) { quaDai(); return; } if (k === 'xoa') { if (!chon) g.xoa(); tho = tho.slice(0, -1); } else if (k === 'doi') doi(); else { g.phim(k); if (g.pos === g.text.length) tho += k; else tho = ''; } if (!g.text) tho = ''; ve(); };
const doi = () => { const c = g.doi(); if (c) { const r = (c.raw + (c.r || '')).toLowerCase(), i = nho.findIndex(x => x[0] === r); if (i >= 0) nho.splice(i, 1); nho.push([r, c.out.toLowerCase()]); if (nho.length > 300) nho.shift(); xong(); note.textContent = T('Đã đổi thành {0}. Chạm nữa để xem cách khác.', c.out); } else note.textContent = T('Chưa có từ nào để đổi.'); };
const gan = (t, on) => { // nối một ô nhập với bộ gõ
  t.maxLength = DAI; // trình duyệt tự chặn khi dán
  t.addEventListener('beforeinput', e => { if (!loi) return; const k = e.inputType;
    if (e.isComposing || k === 'insertCompositionText') { note.textContent = T('Bộ gõ của máy đang bật. Hãy chuyển sang bàn phím tiếng Anh, hoặc bật bàn phím trên trang.'); return; }
    if ((k === 'insertText' || k === 'insertLineBreak') && t.value.length - (t.selectionEnd - t.selectionStart) >= DAI) { e.preventDefault(); quaDai(); return; }
    if (k === 'insertText' && e.data && [...e.data].length === 1) { e.preventDefault(); on(e.data); } else if (k === 'insertLineBreak') { e.preventDefault(); on('\n'); } else if (k === 'deleteContentBackward') { e.preventDefault(); on('xoa'); } });
  let t0 = 0; t.addEventListener('keydown', e => { if (e.key === 'Shift') { t0 = e.repeat ? t0 : performance.now(); return; } t0 = 0; if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === 'z') { e.preventDefault(); on('hoantac'); } });
  t.addEventListener('keyup', e => { if (e.key === 'Shift' && t0 && performance.now() - t0 < 400) on('doi'); t0 = 0; }); t.addEventListener('pointerdown', () => { t0 = 0; });
};
const hoanTac = () => { g.hoanTac(); tho = ''; ve(); };
let vuaMau = false; // câu mẫu có chỗ gõ thiếu dấu, đừng để máy tưởng đó là thói quen của người dùng
const tay = k => { if (vuaMau && k.length === 1) { loi.reset(); napNho(); vuaMau = false; } bam(k); };
gan(ta, k => { dung(); if (k === 'hoantac') hoanTac(); else tay(k); });
ta.addEventListener('input', () => { if (ta.value.length > DAI) { ta.value = ta.value.slice(0, DAI); quaDai(); } if (loi) { g.dat(ta.value, ta.selectionStart); tho = ''; veDau(); } });
ta.addEventListener('scroll', () => { mark.scrollTop = ta.scrollTop; });
document.addEventListener('selectionchange', () => { if (loi && document.activeElement === ta && ta.selectionStart === ta.selectionEnd && ta.selectionStart !== g.pos && ta.value === g.text) { g.dat(ta.value, ta.selectionStart); veDau(); } });
$('clr').onclick = () => { dung(); if (!loi) return; g._luu(); g.dat('', 0); tho = ''; ve(); ta.focus({ preventScroll: true }); };
$('und').onclick = () => { dung(); if (loi) hoanTac(); };
$('cp').onclick = () => { navigator.clipboard?.writeText(ta.value).then(() => { note.textContent = T('Đã chép.'); }, () => { ta.select(); note.textContent = T('Trình duyệt không cho chép tự động. Chữ đã được chọn sẵn.'); }); };

// ---- bàn phím trên trang
let hoa = 0, so = false, dich = null; const kb = $('kb');
const CHU = ['qwertyuiop', 'asdfghjkl', 'zxcvbnm'], SO = ['1234567890', '-/:;()&@"', ".,?!'_#"];
const veKb = () => { const P = so ? SO : CHU, nut = (t, k, c = '') => { const b = el('button', { textContent: t, className: c, type: 'button', tabIndex: -1 }); b.dataset.k = k; return b; };
  kb.replaceChildren(...P.map((r, i) => el('div', {}, ...(i === 2 ? [nut(T('Hoa'), 'hoa', 'w' + (hoa ? ' on' : ''))] : []), ...[...r].map(c => nut(hoa && !so ? c.toUpperCase() : c, hoa && !so ? c.toUpperCase() : c)), ...(i === 2 ? [nut(T('Xóa'), 'xoa', 'w')] : []))), el('div', {}, nut(so ? 'abc' : '123', 'so', 'w'), nut(',', ','), nut(T('cách'), ' ', 'sp'), nut('.', '.'), nut(T('Đổi'), 'doi', 'd'), nut(T('Dòng'), '\n', 'w'))); };
let lap = 0; const thoiLap = () => { clearTimeout(lap); lap = 0; };
kb.addEventListener('pointerdown', e => { const b = e.target.closest('button'); if (!b) return; e.preventDefault(); const k = b.dataset.k; b.classList.add('on'); setTimeout(() => b.classList.remove('on'), 110);
  if (k === 'hoa') { hoa = hoa ? 0 : 1; veKb(); return; } if (k === 'so') { so = !so; veKb(); return; } dung(); (dich || tay)(k); if (hoa && k.length === 1) { hoa = 0; veKb(); }
  if (k === 'xoa') { const f = () => { (dich || bam)('xoa'); lap = setTimeout(f, 90); }; lap = setTimeout(f, 420); } });
for (const x of ['pointerup', 'pointercancel', 'pointerleave']) kb.addEventListener(x, thoiLap);
kb.addEventListener('click', e => { if (e.detail === 0) { const b = e.target.closest('button'); if (b) (dich || tay)(b.dataset.k); } });
const batKb = v => { kb.hidden = !v; $('kbt').setAttribute('aria-pressed', v); for (const t of [ta, $('tin')]) if (t) t.inputMode = v ? 'none' : 'text'; };
$('kbt').onclick = () => { batKb(kb.hidden); ta.focus({ preventScroll: true }); }; veKb(); batKb(coarse);

// ---- gõ mẫu
let hen = 0; const dung = () => { clearInterval(hen); hen = 0; };
function mau(s) { if (!loi) return; dung(); g.dat('', 0); tho = ''; ve(); loi.reset(); napNho(); vuaMau = true; const q = [...s]; const go = () => { const c = q.shift(); if (c === undefined) return dung(); if (c === '^') { const n = nho.slice(); doi(); nho.length = 0; nho.push(...n); } else bam(c); }; ta.scrollIntoView({ block: 'center', behavior: matchMedia('(prefers-reduced-motion:reduce)').matches ? 'auto' : 'smooth' }); if (matchMedia('(prefers-reduced-motion:reduce)').matches) while (q.length) go(); else hen = setInterval(go, 95); }
const napNho = () => { for (const [r, t] of nho) loi.fix(r, t); };

// ---- tuỳ chọn
const chon = () => { loi?.opts(($('on').checked ? 1 : 0) | ($('og').checked ? 2 : 0) | $('ok').value << 2); if (g) { g.boQua(); veDau(); } };
$('ok').onchange = $('og').onchange = $('on').onchange = chon;
const tai = async (ten, xem) => { const r = await fetch(ten); if (!r.ok) throw new Error(ten); const len = +r.headers.get('content-length') || 0; if (!r.body?.getReader) return await r.text(); const d = r.body.getReader(), v = []; let n = 0; for (;;) { const { done, value } = await d.read(); if (done) break; v.push(value); n += value.length; xem?.(n, len); } return new TextDecoder().decode(await new Blob(v).arrayBuffer()); };
const b64 = s => { const t = atob(s.trim()), u = new Uint8Array(t.length); for (let i = 0; i < t.length; i++) u[i] = t.charCodeAt(i); return u; };
const mb = n => tp((n / 1048576).toFixed(1)) + ' MB';
$('oj').onchange = async e => { if (!e.target.checked) { tieng = false; g.nhat = null; return; } e.target.disabled = true; try { if (!nhat) { note.textContent = T('Đang nạp từ điển Nhật'); const [w, m] = await Promise.all([tai('nhat-loi.txt'), tai('nhat-tu-dien.txt', n => { note.textContent = T('Đang nạp từ điển Nhật, {0}', mb(n)); })]); nhat = LoiNhat((await WebAssembly.instantiate(b64(w), {})).instance.exports); if (!nhat.load(b64(m))) throw 0; } tieng = true; g.nhat = x => nhat.doi(x); note.textContent = T('Đã bật tiếng Nhật. Thử gõ: hocj nihongo voiws sensei'); } catch { e.target.checked = false; note.textContent = T('Chưa nạp được từ điển Nhật. Tiếng Việt và tiếng Anh vẫn gõ được.'); } e.target.disabled = false; };

// ---- tự đo
const td = $('td'); let bai = null, hCu = null; const KQ = [];
const veTd = () => {
  if (!bai) { const s = el('select', { id: 'cu' }, el('option', { value: 'telex', textContent: 'Telex' }), el('option', { value: 'vni', textContent: 'VNI' })), b = el('button', { className: 'go', textContent: T('Bắt đầu đo'), disabled: !loi }); b.onclick = () => { const cs = [...CAU].sort(() => Math.random() - .5), truoc = Math.random() < .5, cu = s.value; bai = { cu, i: 0, luot: [...Array(10)].map((_, i) => ({ cau: cs[i], kieu: (i < 5) === truoc ? 'vilex' : cu })), t0: 0 }; veTd(); };
    td.replaceChildren(el('p', { textContent: T('Bạn đang quen kiểu nào? Hãy tắt bộ gõ của máy trước khi đo.') }), el('div', { className: 'row', style: 'margin-top:12px' }, s, b)); return; }
  if (bai.i >= bai.luot.length) return ketQua();
  const x = bai.luot[bai.i], h = (hCu?.bo(), hCu = new BoGo(loi, x.kieu)), t = el('textarea', { id: 'tin', ariaLabel: T('Gõ lại câu ở trên'), autocomplete: 'off', spellcheck: false }), n = el('button', { className: 'go', textContent: T('Câu tiếp') }); t.setAttribute('autocorrect', 'off'); t.setAttribute('autocapitalize', 'off'); t.inputMode = kb.hidden ? 'text' : 'none'; let t0 = 0, t1 = 0;
  loi.reset(); if (bai.hist) for (const w of bai.hist) loi.fix(...w);
  const on = k => { if (!t0) t0 = performance.now(); if (t.value !== h.text || t.selectionStart !== h.pos) h.dat(t.value, t.selectionStart); if (k === '\n') return n.onclick(); if (k === 'xoa') h.xoa(); else if (k === 'doi') h.doi(); else if (k === 'hoantac') h.hoanTac(); else h.phim(k); t1 = performance.now(); t.value = h.text; t.setSelectionRange(h.pos, h.pos); };
  gan(t, on); dich = on;
  n.onclick = () => { if (!t0) { t.focus(); return; } if (h.cur) h.ket(' '); const c = s => s.trim().normalize('NFC').split(/\s+/), a = c(x.cau), b = c(h.text); let sai = 0; for (let i = 0; i < Math.max(a.length, b.length); i++) if ((a[i] || '').toLowerCase() !== (b[i] || '').toLowerCase()) sai++; Object.assign(x, { giay: (t1 - t0) / 1000, sai, tu: a.length, phim: h.dem.phim + h.dem.doi, doi: h.dem.doi, xoa: h.dem.xoa }); bai.i++; dich = null; veTd(); $('tin')?.focus({ preventScroll: true }); };
  const doiKieu = !bai.i || bai.luot[bai.i - 1].kieu !== x.kieu, ten = x.kieu === 'vilex' ? 'Vilex' : T(x.kieu === 'vni' ? 'VNI cũ' : 'Telex cũ');
  td.replaceChildren(el('p', { textContent: T('Câu {0} trên 10, kiểu {1}.', bai.i + 1, ten) + (doiKieu ? T(x.kieu === 'vilex' ? ' Gõ như thường, sai từ nào thì chạm Shift hoặc phím Đổi.' : ' Gõ đủ dấu theo luật cũ, không có phím Đổi.') : '') }), el('p', { className: 'q', textContent: x.cau }), t, el('div', { className: 'row', style: 'margin-top:12px' }, n, (() => { const b = el('button', { textContent: T('Bỏ bài đo') }); b.onclick = () => { bai = null; dich = null; veTd(); }; return b; })()));
  if (!kb.hidden) td.append(kb); 
};
const ketQua = () => { const tb = k => { const v = bai.luot.filter(x => (x.kieu === 'vilex') === k), s = f => v.reduce((a, x) => a + f(x), 0); return { tpm: 60 * s(x => x.tu) / s(x => x.giay), sai: 100 * s(x => x.sai) / s(x => x.tu), phim: s(x => x.phim) / s(x => x.tu), doi: s(x => x.doi) }; }, a = tb(false), b = tb(true), f = (x, d = 0) => tp(x.toFixed(d)), ten = T(bai.cu === 'vni' ? 'VNI cũ' : 'Telex cũ');
  const o = (t, r) => el('div', {}, el('span', { textContent: t }), el('strong', { textContent: T('{0} chữ/phút', f(r.tpm)) }), el('span', { textContent: T('Sai {0}% số chữ, {1} phím mỗi chữ', f(r.sai, 1), f(r.phim, 1)) + (t === 'Vilex' ? T(', đổi {0} lần', r.doi) : '') })), dong = (t, r) => T('{0}: {1} chữ/phút, sai {2}%, {3} phím mỗi chữ', t, f(r.tpm), f(r.sai, 1), f(r.phim, 1)), txt = `${dong(ten, a)}. ${dong('Vilex', b)}${T(', đổi {0} lần', b.doi)}. ${T(kb.hidden ? 'Bàn phím máy' : 'Bàn phím trên trang')}.`;
  const c = el('button', { className: 'go', textContent: T('Chép kết quả') }), l = el('button', { textContent: T('Đo lại') }), p = el('p', { className: 'note', textContent: T('Mười câu của một người chỉ cho cảm nhận ban đầu. Đo lại vào ngày khác, nhất là khi lần đầu bạn còn lạ phím Đổi.') });
  c.onclick = () => navigator.clipboard?.writeText(txt).then(() => { c.textContent = T('Đã chép'); }, () => { p.textContent = txt; }); l.onclick = () => { bai = null; veTd(); };
  traKb(); td.replaceChildren(el('h3', { textContent: T('Kết quả của bạn') }), el('div', { className: 'res' }, o(ten, a), o('Vilex', b)), p, el('div', { className: 'row', style: 'margin-top:12px' }, c, l)); };
const traKb = () => { if (kb.parentNode === td) document.querySelector('.hero .paper').after(kb); };

ta.addEventListener('focus', () => { dich = null; traKb(); }); td.addEventListener('focusin', e => { if (e.target.id === 'tin' && !kb.hidden && kb.parentNode !== td) td.append(kb); });
veTd();

// ---- hai lá cờ
let goiY = 'Đang nạp bộ gõ'; const datGoiY = s => { goiY = s; ta.placeholder = T(s); };
const doiTieng = v => { anh = v; document.documentElement.lang = v ? 'en' : 'vi'; for (const b of $('lang').children) b.setAttribute('aria-pressed', (b.dataset.l === 'en') === v);
  dichTrang(); note.textContent = ''; ta.setAttribute('aria-label', T('Khung gõ thử')); datGoiY(goiY); veKb(); if (g) ve(); dich = null; traKb(); veTd(); };
for (const b of $('lang').children) b.onclick = () => { doiTieng(b.dataset.l === 'en'); try { localStorage.setItem('vilex-tieng', b.dataset.l); } catch {} };
let luu = new URLSearchParams(location.search).get('lang'); try { luu ||= localStorage.getItem('vilex-tieng'); } catch {}
if (luu === 'en') doiTieng(true);

// ---- nạp
(async () => {
  try {
    const [w, m] = await Promise.all([tai('loi.txt'), tai('mo-hinh.txt', n => { tell.textContent = T('Đang nạp bộ gõ, {0} trên 5,2 MB', mb(n)); })]);
    const l = LoiGo((await WebAssembly.instantiate(b64(w), {})).instance.exports); if (!l.load(b64(m))) throw new Error('mo hinh'); loi = l;
  } catch (e) { datGoiY('Khung gõ chưa chạy được'); tell.textContent = T('Không nạp được bộ gõ trên trình duyệt này. Phần còn lại của trang vẫn xem được.'); return; }
  try { nho.push(...JSON.parse(localStorage.getItem(HOC) || '[]')); } catch {} napNho();
  g = new BoGo(loi); chon(); ta.readOnly = false; datGoiY('Gõ ở đây'); veTd();
  const cu = window.claude?.hot, bat = d => { if (d?.t) { const s = String(d.t).slice(0, DAI); g.dat(s, s.length); ve(); } else { for (const c of 'Tooi vuwaf push code leen server, hoom nay minhf cos meeting voiws team ') { g.phim(c); tho += c; } vuaMau = true; ve(); } };
  cu?.snapshot?.(() => ({ t: ta.value })); cu?.ready ? cu.ready(bat) : bat(cu?.data);
})();
}
