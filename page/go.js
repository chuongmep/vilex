// Logic gõ của Gõ Thuận. Không đụng tới trang: nhận phím, trả về chữ và vị trí con trỏ. Chạy được cả trong Node để kiểm thử.
function LoiGo(ex) {
  const enc = new TextEncoder(), dec = new TextDecoder();
  const write = b => { const p = ex.gt_alloc(b.length); new Uint8Array(ex.memory.buffer).set(b, p); return p; };
  const call = (f, s, ...a) => { const b = enc.encode(s), p = write(b), n = f(p, b.length, ...a); ex.gt_free(p, b.length); return typeof n === 'number' && n > 0 ? dec.decode(new Uint8Array(ex.memory.buffer).slice(ex.gt_out(), ex.gt_out() + n)) : ''; };
  return {
    load(m) { const p = write(m), r = ex.gt_load(p, m.length); ex.gt_free(p, m.length); return r === 1; },
    // ctx: [[chữ, tiếng]...], toks: [[phím, chữ đã khoá]...]
    decode: (ctx, toks) => JSON.parse(call(ex.gt_decode, ctx.flat().join('\t') + '\n' + toks.map(t => t[0] + '\t' + (t[1] || '')).join('\n')) || '[]'),
    learn: i => ex.gt_learn(i), fix: (raw, t) => { call(ex.gt_fix, raw + '\t' + t); }, reset: () => ex.gt_reset(), opts: f => ex.gt_opts(f),
    keys: s => call(ex.gt_keys, s), classic: (s, f) => call(ex.gt_classic, s, f),
  };
}

const LA_CHU = /[\p{L}\p{M}0-9']/u, CUOI_TU = /[\p{L}\p{M}0-9']+$/u, DAU_TU = /^[\p{L}\p{M}0-9']+/u;
const tron = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/đ/g, 'd').replace(/Đ/g, 'D').normalize('NFC');

// kieu: 'thuan' là kiểu mới; 'telex' và 'vni' là luật cũ, dùng để so
class BoGo {
  constructor(loi, kieu = 'thuan') { this.loi = loi; this.kieu = kieu; this.nhat = null; this.text = ''; this.pos = 0; this.boQua(); this.lui = []; this.dem = { phim: 0, xoa: 0, doi: 0 }; }
  // quên từ đang gõ, ví dụ khi con trỏ nhảy đi chỗ khác
  boQua() { this.cur = null; this.last = null; this.ctx = []; }
  dat(text, pos) { if (text !== this.text || pos !== this.pos) { this.text = text; this.pos = pos; this.boQua(); } }
  _thay(a, b, s) { this.text = this.text.slice(0, a) + s + this.text.slice(b); }
  _luu() { const t = this.lui; if (!t.length || t[t.length - 1][0] !== this.text) { t.push([this.text, this.pos]); if (t.length > 200) t.shift(); } }
  hoanTac() { const x = this.lui.pop(); if (!x) return; [this.text, this.pos] = x; this.boQua(); }
  _nguCanh() { // hai từ ngay trước, nếu chưa có dấu câu chen vào
    const l = this.last; return l && l.noi ? [...this.ctx.slice(-1), [l.out, l.l]] : this.ctx.slice(-2);
  }
  _mo() { // bắt đầu hoặc quay lại một từ tại con trỏ
    const left = this.text.slice(0, this.pos), L = (CUOI_TU.exec(left) || [''])[0], R = (DAU_TU.exec(this.text.slice(this.pos)) || [''])[0];
    const a = this.pos - L.length, truoc = left[a - 1] || '', khuc = /\S*$/.exec(left.slice(0, a))[0];
    const ma = /[@_\\#]$|:\/\/|^\/./.test(khuc) || (/[^\s.]\.$/.test(khuc)) || (/\/$/.test(khuc) && /[.:~\\]|^\//.test(khuc));
    const l = this.last;
    if (ma && l && l.a + l.out.length === a - 1 && l.out !== l.raw && truoc !== '/') { const d = l.raw.length - l.out.length; this._thay(l.a, l.a + l.out.length, l.raw); l.out = l.raw; this.pos += d; this.cur = { a: a + d, raw: '', r: '', out: '', ma }; this.last = null; return; }
    if (l && !(l.noi && a === l.a + l.out.length + 1 && truoc === ' ')) { if (L || R || truoc !== ' ') this.ctx = []; this.last = null; }
    this.cur = { a, raw: ma ? L : this._phim(L), r: ma ? R : this._phim(R), out: L + R, ma };
  }
  _phim(s) { return /^[\x00-\x7f]*$/.test(s) ? s : this.loi.keys(s); }
  _ve(c, moi, conTro) { this._thay(c.a, c.a + c.out.length, moi); c.out = moi; this.pos = c.a + conTro; }
  _hien() { // vẽ lại từ đang gõ: chỉ áp những dấu đã gõ, phần đoán chờ tới khi hết từ
    const c = this.cur, all = c.raw + c.r; let t = all; c.se = all; c.ds = null;
    if (this.kieu !== 'thuan') { if (!c.ma) t = this.loi.classic(all, this.kieu === 'vni' ? 1 : 0); c.se = t; }
    else if (!c.ma) { const d = this.loi.decode(this._nguCanh(), [[all]]).pop(); if (d) { c.se = d.t; t = d.l === 1 && !d.e && all === tron(all) ? all : d.t; } }
    this._ve(c, t, t.length - (c.r ? tron(this.loi.classic(c.r, 0)).length : 0));
  }
  phim(ch) {
    this.dem.phim++;
    if (LA_CHU.test(ch)) {
      const c = this.cur; if (!c || c.a + c.out.length - (c.r ? c.out.length - (this.pos - c.a) : 0) !== this.pos || c.a > this.pos) { this._luu(); this._mo(); }
      const x = this.cur; if (x.khoa) { x.khoa = 0; if (x.out === x.raw + x.r) x.ma = true; else x.raw = this._phim(x.out); }
      x.raw += ch; this._hien(); return;
    }
    this.ket(ch);
  }
  // hết một từ: chốt từ đó, và được sửa lại đúng một từ ngay trước nó
  ket(sep) {
    const c = this.cur;
    if (c && c.out) {
      const l = this.last, noi = l && l.noi, maSau = /[@_\\]/.test(sep);
      if (this.kieu !== 'thuan') { const all = c.raw + c.r; if (!c.ma) this._ve(c, this.loi.classic(all, (this.kieu === 'vni' ? 1 : 0) | 2), c.out.length); c.l = 0; }
      else if (c.ma || maSau) { if (maSau && !c.khoa) this._ve(c, c.raw + c.r, 0); c.l = 2; if (noi) this.ctx.push([l.out, l.l]); }
      else {
        const mem = !!noi && !l.khoa && !l.ma, d = this.loi.decode(noi ? this.ctx.slice(-2) : [], [...(noi ? [[l.raw, mem ? '' : l.out]] : []), [c.raw + c.r, c.khoa ? c.out : '']]);
        if (noi) { const y = d[0]; if (mem && y.t !== l.out) { const k = y.t.length - l.out.length; this._thay(l.a, l.a + l.out.length, y.t); l.out = y.t; l.ds = null; c.a += k; this.vuaSua = y.t; } l.l = y.l; this.loi.learn(0); this.ctx.push([l.out, l.l]); }
        const z = d[d.length - 1]; if (z) { let t = z.t; c.l = z.l; c.m = z.m; c.biet = z.k; c.dau = z.e;
          if (this.nhat && z.l === 2 && z.k < 2 && !c.khoa) { const j = this.nhat(c.raw + c.r); if (j) { t = j[0]; c.ja = j; c.khoa = 1; } }
          this._ve(c, t, t.length); }
      }
      this.pos = c.a + c.out.length; c.raw += c.r; c.r = ''; c.khoa = c.khoa || 0; c.ds = null; this.last = c; this.cur = null; this.ctx = this.ctx.slice(-2);
    } else if (this.last && sep === ' ' && this.text[this.pos - 1] === ' ') this.last.noi = false;
    this._thay(this.pos, this.pos, sep); this.pos += sep.length;
    if (this.last) { const ok = sep === ' ' && this.last.a + this.last.out.length + 1 === this.pos; if (this.last.noi && !ok) this.ctx = []; this.last.noi = ok; if (!ok) this.ctx = []; }
  }
  xoa() {
    this.dem.phim++; this.dem.xoa++; if (!this.pos) return;
    const c = this.cur, l = this.last;
    if (c && c.a + c.out.length === this.pos && !c.r) {
      const g = [...c.out], t = g.slice(0, -1).join(''); this._ve(c, t, t.length); c.raw = c.ma ? t : this._phim(t); c.khoa = 0; c.ds = null; c.se = t; if (!t) this.cur = null; return;
    }
    if (!c && l && l.noi && this.pos === l.a + l.out.length + 1) { this._thay(this.pos - 1, this.pos, ''); this.pos--; this.cur = l; l.khoa = l.khoa || 0; this.last = null; return; }
    this._luu(); const k = [...this.text.slice(0, this.pos)].pop().length; this._thay(this.pos - k, this.pos, ''); this.pos -= k; this.boQua();
  }
  // các cách hiểu khác của từ vừa gõ, từ hợp nhất tới ít hợp hơn, luôn có đúng những phím đã gõ
  cachKhac() {
    let c = this.cur || this.last; const w = this._tuTaiConTro();
    if (!c || (w && w.a !== c.a) || this.text.slice(c.a, c.a + c.out.length) !== c.out || (!this.cur && this.pos > c.a + c.out.length + 2)) { if (!w) return null; c = { ...w, raw: this._phim(w.out), r: '', la: true, noi: false }; }
    if (!c.ds) {
      const raw = c.raw + c.r, cx = c === this.cur ? this._nguCanh() : c.la ? this._ben(c.a) : this.ctx.slice(-2);
      let a = this.loi.decode(cx, [[c.la ? tron(c.out) : raw]]).pop()?.a || []; if (c.la && raw !== tron(c.out)) a = [...a, ...(this.loi.decode(cx, [[raw]]).pop()?.a || []).filter(x => x[0] !== raw)];
      let ds = [c.out, ...(c.ja || []), ...a.filter(x => x[2] < 24).map(x => x[0])].filter((x, i, v) => v.indexOf(x) === i);
      if (this.nhat && !c.ja) { const j = this.nhat(raw); if (j) ds.push(...j.filter(x => !ds.includes(x))); }
      const tho = c.la ? tron(c.out) : raw, goc = ds.indexOf(tho); if (goc < 0 || goc > 2) { ds = ds.filter(x => x !== tho); ds.splice(2, 0, tho); }
      c.ds = ds.slice(0, 8); c.i = 0;
    }
    return c;
  }
  _ben(a) { return (/(?:([\p{L}\p{M}]+) )?([\p{L}\p{M}]+) $/u.exec(this.text.slice(0, a)) || []).slice(1).filter(Boolean).map(w => [w, 1]); }
  _tuTaiConTro() { const L = (CUOI_TU.exec(this.text.slice(0, this.pos)) || [''])[0], R = (DAU_TU.exec(this.text.slice(this.pos)) || [''])[0], out = L + R; return out ? { a: this.pos - L.length, out } : null; }
  // phím sửa duy nhất: đổi cả từ sang cách hiểu kế tiếp, bấm hết vòng thì về như cũ
  doi(chon) {
    if (this.kieu !== 'thuan') return null; const c = this.cachKhac(); if (!c || c.ds.length < 2) return null; this.dem.doi++; this._luu();
    c.i = chon === undefined ? (c.i + 1) % c.ds.length : chon; const t = c.ds[c.i], k = t.length - c.out.length, sau = this.pos >= c.a + c.out.length;
    this._thay(c.a, c.a + c.out.length, t); if (sau) this.pos += k; else this.pos = c.a + t.length; c.out = t; c.khoa = 1;
    if (c === this.cur) c.r = c.r && ''; this.loi.fix(c.raw + (c.r || ''), t);
    if (c.la) { const p = this.pos; this.boQua(); this.pos = p; this._la = c; }
    return c;
  }
}
if (typeof module !== 'undefined') module.exports = { LoiGo, BoGo, tron };
