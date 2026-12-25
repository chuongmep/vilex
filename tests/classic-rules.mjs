// Luật Telex cũ đổi bao nhiêu từ tiếng Anh: Telex thuần, rồi Telex có kiểm tra âm tiết.
// Chạy: GO_TEST=/duong/dan/van-ban-do/ node tests/classic-rules.mjs
import { loadCore, percent, readHeldOut } from './helpers/core.mjs';

const RULES = [
  { name: 'Telex thuần', flags: 0 },
  { name: 'Telex có kiểm tra âm tiết', flags: 2 },
];
const MAX_SHOWN = 40;

const core = await loadCore();
const words = readHeldOut('tat_en.test').split(/\s+/).filter(Boolean);

for (const { name, flags } of RULES) {
  const changes = new Map(); // "từ>chữ ra" -> số lần
  let changed = 0;
  for (const word of words) {
    const result = core.classic(word, flags);
    if (result === word) continue;
    changed++;
    const change = `${word}>${result}`;
    changes.set(change, (changes.get(change) ?? 0) + 1);
  }
  const share = percent(changed, words.length, 1);
  console.log(`${name}: ${changed} trên ${words.length} từ bị đổi, ${share}`);
  const common = [...changes].sort((a, b) => b[1] - a[1]).slice(0, MAX_SHOWN);
  console.log(common.map(([change, count]) => `${change} ${count}`).join(', '));
}
