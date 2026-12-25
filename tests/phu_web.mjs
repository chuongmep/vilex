// 6.000 ca cho cầu nối trang web (page/go.js) với lõi wasm: chữ ngoài tiếng Việt như emoji, chữ Hán, ký tự ngoài BMP
// đứng trước, sau hoặc giữa các từ. Trình duyệt đếm vị trí theo UTF-16, lõi Rust đếm theo ký tự, nên dễ lệch.
// Đáp án là chính chữ tiếng Việt lấy từ core/tests/thuan.txt. Chạy: node phu_web.mjs
import fs from 'fs'; import { createRequire } from 'module';
const { LoiGo, BoGo } = createRequire(import.meta.url)('../page/go.js');
const loi = LoiGo((await WebAssembly.instantiate(fs.readFileSync(new URL('../model/vilex_core.wasm', import.meta.url)), {})).instance.exports);
loi.load(fs.readFileSync(new URL('../model/ship.bin', import.meta.url))); loi.opts(0);

// từ một âm tiết có dấu, lấy từ phần tiếng Việt của đề
const src = fs.readFileSync(new URL('../core/tests/thuan.txt', import.meta.url), 'utf8');
const words = [...new Set(src.split('\n').filter(l => !l.startsWith('#') && !l.startsWith('[')).flatMap(l => l.replace(/^\w+ = /, '').split(/[^\p{L}]+/u))
  .map(w => w.toLowerCase()).filter(w => w && /[^a-z]/.test(w) && /^[a-zàáảãạăằắẳẵặâầấẩẫậđèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵ]+$/.test(w)))].sort();
// phím VNI, theo đúng cách to_keys của lõi làm với Telex: dấu mũ ngay sau chữ, thanh ở cuối
const TONE = { 'á': 1, 'à': 2, 'ả': 3, 'ã': 4, 'ạ': 5 };
const vni = w => { let o = '', t = 0; for (const c of w.normalize('NFD')) { const m = { '\u0301': 1, '\u0300': 2, '\u0309': 3, '\u0303': 4, '\u0323': 5 }[c]; if (m) { t = m; continue; } o += c; }
  o = o.normalize('NFC'); let k = ''; for (const c of o) k += ({ 'ă': 'a8', 'â': 'a6', 'ê': 'e6', 'ô': 'o6', 'ơ': 'o7', 'ư': 'u7', 'đ': 'd9' })[c] || (c === '\u0306' || c === '\u0302' || c === '\u031b' ? '' : c);
  return (k + (t ? t : '')).replace('u7o7', 'uo7'); };
void TONE;
const telex = w => loi.keys(w);
// chữ ngoài tiếng Việt, có chữ cần hai đơn vị UTF-16
const LA = ['😀', '👍🏽', '👨‍👩‍👧', '中文', '日本', '𝓧', '𝄞', '→', '©', '€', 'ñ', 'Ω', '한국', '🇻🇳'];
// chữ cái của thứ tiếng khác dính liền thì thành một từ với chữ Việt: ban5日本 có hai cách hiểu, đếm riêng
const LETTER = /\p{L}/u;
// max hay mã, own hay ơn: chỉ từ bên cạnh mới phân biệt được, mà ở đây từ bên cạnh lấy ngẫu nhiên nên "đã ơn" cũng có thể là "đã own"
// (xem HINTS ở core/src/engine.rs và english_words_inside_vietnamese ở core/tests/typing.rs)
const TWIN = new Set(['max', 'air', 'best', 'bots', 'docs', 'last', 'low', 'mix', 'ops', 'own', 'row', 'see', 'six', 'trust']);
const VAGUE = '(Nhập nhằng, không tính)';

let seed = 6000; const next = n => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed % n; };
const pick = a => a[next(a.length)];
const sum = {}; const log = []; let n = 0;
const check = (g, ok, info, vague = false) => { if (vague) g = VAGUE; sum[g] ??= [0, 0]; sum[g][1]++; n++; if (!ok) { sum[g][0]++; if (log.filter(x => x.startsWith(g)).length < 6) log.push(g + ': ' + info); } };
const go = (g, s) => { for (const c of s) { if (c === '\b') g.xoa(); else g.phim(c); } };
const fresh = () => { loi.reset(); return new BoGo(loi); };

for (let i = 0; i < 6000; i++) {
  const w1 = pick(words), w2 = pick(words), la = pick(LA), k = i % 2 ? vni : telex; loi.opts(i % 2 ? 2 << 2 : 0);
  const g = fresh();
  if (i % 4 === 0) { // chữ lạ đứng trước, giữa hoặc sau hai từ
    const [keys, want] = [[`${la} ${k(w1)} ${k(w2)} `, `${la} ${w1} ${w2} `], [`${k(w1)} ${la} ${k(w2)} `, `${w1} ${la} ${w2} `], [`${k(w1)} ${k(w2)} ${la} `, `${w1} ${w2} ${la} `]][i % 3];
    go(g, keys); check('F1. Chữ lạ trước, giữa, sau', g.text === want && g.pos === want.length, `${JSON.stringify(keys)} ra ${JSON.stringify(g.text)} pos ${g.pos}, cần ${JSON.stringify(want)} pos ${want.length}`, TWIN.has(k(w1)) || TWIN.has(k(w2)));
  } else if (i % 4 === 1) { // chữ lạ dính liền sau từ
    const keys = `${k(w1)}${la} ${k(w2)}${la} `, want = `${w1}${la} ${w2}${la} `;
    go(g, keys); check('F2. Chữ lạ dính liền sau từ', g.text === want && g.pos === want.length, `${JSON.stringify(keys)} ra ${JSON.stringify(g.text)} pos ${g.pos}`, LETTER.test(la) || TWIN.has(k(w1)) || TWIN.has(k(w2)));
  } else if (i % 4 === 2) { // đặt con trỏ về cuối từ đầu, sau chữ lạ, rồi xoá lùi một chữ
    const keys = `${la} ${k(w1)} ${k(w2)} `; go(g, keys); const before = g.text; const at = la.length + 1 + w1.length;
    g.dat(before, at); g.xoa(); const want = before.slice(0, at - 1) + before.slice(at);
    check('F3. Dời con trỏ sau chữ lạ rồi xoá', g.text === want && g.pos === at - 1, `${JSON.stringify(keys)} xoá ở ${at}: ra ${JSON.stringify(g.text)} pos ${g.pos}, cần ${JSON.stringify(want)} pos ${at - 1}`);
  } else { // chạm Đổi đủ một vòng sau chữ lạ thì về chữ cũ
    const keys = `${la} ${k(w1)} `; go(g, keys); const before = g.text; const c = g.cachKhac(); const m = c ? c.ds.length : 0;
    for (let j = 0; j < (m >= 2 ? m : 0); j++) g.doi();
    check('F4. Chạm Đổi đủ một vòng sau chữ lạ', g.text === before && g.text.startsWith(la) && g.pos <= g.text.length, `${JSON.stringify(keys)} vòng ${m}: ra ${JSON.stringify(g.text)}, cần ${JSON.stringify(before)}`);
  }
}
for (const [g, [b, t]] of Object.entries(sum).sort()) console.log(`${g}: sai ${b} trên ${t}`);
console.log(log.join('\n')); const bad = Object.entries(sum).filter(x => x[0] !== VAGUE).reduce((a, x) => a + x[1][0], 0);
console.log(`tổng trang web: ${n} ca, ${words.length} từ, sai ${bad}`);
if (n < 6000 || bad > 0) process.exit(1);
