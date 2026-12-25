// How many English words the classic Telex rules change: plain Telex, then Telex with syllable check.
// Run: GO_TEST=/path/to/test-text/ node tests/classic-rules.mjs
import { loadCore, percent, readHeldOut } from './helpers/core.mjs';

const RULES = [
  { name: 'Plain Telex', flags: 0 },
  { name: 'Telex with syllable check', flags: 2 },
];
const MAX_SHOWN = 40;

const core = await loadCore();
const words = readHeldOut('tat_en.test').split(/\s+/).filter(Boolean);

for (const { name, flags } of RULES) {
  const changes = new Map(); // "word>output" -> count
  let changed = 0;
  for (const word of words) {
    const result = core.classic(word, flags);
    if (result === word) continue;
    changed++;
    const change = `${word}>${result}`;
    changes.set(change, (changes.get(change) ?? 0) + 1);
  }
  const share = percent(changed, words.length, 1);
  console.log(`${name}: ${changed} of ${words.length} words changed, ${share}`);
  const common = [...changes].sort((a, b) => b[1] - a[1]).slice(0, MAX_SHOWN);
  console.log(common.map(([change, count]) => `${change} ${count}`).join(', '));
}
