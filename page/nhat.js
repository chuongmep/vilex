// Tiếng Nhật, chỉ nạp khi bật. Dùng lại lõi và từ điển Mozc của prototype trước trong dự án.
function LoiNhat(ex) {
  const enc = new TextEncoder(), dec = new TextDecoder(), nho = new Map();
  const write = b => { const p = ex.fz_alloc(b.length); new Uint8Array(ex.memory.buffer).set(b, p); return p; };
  return {
    load(m) { const p = write(m), r = ex.fz_load(p, m.length); ex.fz_free(p, m.length); return r === 1; },
    // trả về các cách viết tiếng Nhật, hoặc null nếu không phải romaji trọn vẹn
    doi(raw) {
      if (!/^[a-z][a-z'-]{2,}$/.test(raw)) return null; if (nho.has(raw)) return nho.get(raw);
      const b = enc.encode(raw), p = write(b), n = ex.fz_ja(p, b.length); ex.fz_free(p, b.length);
      const t = n ? JSON.parse(dec.decode(new Uint8Array(ex.memory.buffer).slice(ex.fz_out(), ex.fz_out() + n))) : [], x = t[0];
      const r = x && x.l === 3 ? [...new Set([x.t, ...x.c.filter(y => y[0] === 3).map(y => y[1])])].slice(0, 5) : null;
      if (nho.size > 2000) nho.clear(); nho.set(raw, r); return r;
    },
  };
}
if (typeof module !== 'undefined') module.exports = { LoiNhat };
