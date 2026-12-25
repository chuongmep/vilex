// Cầu nối từ trang tới lõi Rust. Toàn bộ logic gõ nằm ở core/src/typer.rs, tệp này chỉ chuyển chữ qua lại.
function LoiGo(ex) {
  const enc = new TextEncoder(), dec = new TextDecoder();
  const write = b => { const p = ex.gt_alloc(b.length); new Uint8Array(ex.memory.buffer).set(b, p); return p; };
  const read = n => typeof n === 'number' && n > 0 ? dec.decode(new Uint8Array(ex.memory.buffer).slice(ex.gt_out(), ex.gt_out() + n)) : '';
  const call = (f, s, ...a) => { const b = enc.encode(s), p = write(b), n = f(p, b.length, ...a); ex.gt_free(p, b.length); return read(n); };
  return {
    ex, read, call,
    load(m) { const p = write(m), r = ex.gt_load(p, m.length); ex.gt_free(p, m.length); return r === 1; },
    fix: (raw, t) => { call(ex.gt_fix, raw + '\t' + t); }, reset: () => ex.gt_reset(), opts: f => ex.gt_opts(f),
    keys: s => call(ex.gt_keys, s), classic: (s, f) => call(ex.gt_classic, s, f),
  };
}

// kieu: 'vilex' là kiểu mới; 'telex' và 'vni' là luật cũ, dùng để so
class BoGo {
  constructor(loi, kieu = 'vilex') { this.loi = loi; this.id = loi.ex.gt_typer(['vilex', 'telex', 'vni'].indexOf(kieu)); this.nhat = null; this.text = ''; this.pos = 0; this.cur = this.last = null; this.dem = { phim: 0, xoa: 0, doi: 0 }; }
  _nhan(s) { Object.assign(this, s); }
  _goi(op, arg = 0) { this._nhan(JSON.parse(this.loi.read(this.loi.ex.gt_type(this.id, op, arg)))); }
  // từ điển Nhật nằm ở một wasm khác, nên hỏi trước rồi đưa kết quả cho lõi
  _hoiNhat() { if (!this.nhat) return; const { ex, read, call } = this.loi, k = read(ex.gt_target(this.id)); call((p, n) => ex.gt_ja(this.id, p, n), ((k && this.nhat(k)) || []).join('\t')); }
  dat(text, pos) { this._nhan(JSON.parse(this.loi.call((p, n) => this.loi.ex.gt_set(this.id, p, n, pos), text))); }
  phim(ch) { this.dem.phim++; this._hoiNhat(); this._goi(0, ch.codePointAt(0)); }
  xoa() { this.dem.phim++; this.dem.xoa++; this._goi(1); }
  hoanTac() { this._goi(2); }
  _luu() { this._goi(3); }
  // ô nhập bỏ đi: trả bộ nhớ của nó cho lõi
  bo() { this.loi.ex.gt_drop?.(this.id); }
  boQua() { this._goi(4); }
  ket(sep) { this._hoiNhat(); this._goi(5, sep.codePointAt(0)); }
  // các cách hiểu khác của từ vừa gõ
  cachKhac() { this._hoiNhat(); const s = this.loi.read(this.loi.ex.gt_choices(this.id)); if (!s) return null; const r = JSON.parse(s); return { ...r.w, ds: r.ds, dangGo: r.o === 0 }; }
  // đổi cả từ sang cách hiểu kế tiếp, hoặc cách thứ i
  doi(i = -1) { this._hoiNhat(); const s = this.loi.read(this.loi.ex.gt_switch(this.id, i)); if (!s) return null; const r = JSON.parse(s); this.dem.doi++; this._nhan(r.s); return r.w; }
}
if (typeof module !== 'undefined') module.exports = { LoiGo, BoGo };
