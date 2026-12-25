// Shows how the core guesses each word of a sentence, where a later word may revise the one before. For tuning the model, reports no failures.
// Run: node tests/decode.mjs "hom nay troi mua"      without a sentence it runs the samples
// Add T="context|word|word" to print the core's raw answer. MODEL points to another model.
import { loadCore } from './helpers/core.mjs';

const SAMPLES = [
  'vietj nam laf ddats nuowcs tooi yeeu',
  'vietj nam laf dats nuocs toi yeu',
  'viet65 nam la2 dat91 nuoc75 toi6 yeu6',
  'toi dang hoc cach go tieng viet',
  'hom nay minh co meeting voi team luc 9h',
  'hom nay minhf cos meeting voiws team luc 9h',
  'mix ddoof uoongs',
  'box nayf ddeepj quas',
  'six pack cuar anh aays',
  'this is a test of the new system',
  'toi dw suwcs lamf vieejc nayf',
  'nhw vaayj laf tots',
  'toi push code leen server rooif fix bug',
  'Ddawks Lawks vaf Krong Buks',
  'Bawcs Kanj Hoongf Koong Pleiku',
  'useEffect mp3 covid19 A4 x86 arm64 win11 base64',
  'email cuar anh laf gif',
  'of course I was there for you',
  'pass coffee messi office torr',
  'ko dc r mng oi di choi',
  'anh ay da den cong ty chua',
  'chij owr nhaf hay ddi lamf',
  'tw nhieen thuws tw',
  'sex vaf cos',
  'loongf ngwcj',
  'queen dda',
  'xin chaof casc banj',
];
const CONTEXT_WORDS = 2;

const started = performance.now();
const core = await loadCore();
console.log('loaded in', (performance.now() - started).toFixed(0), 'ms');

// context: the words before, each one is [text, language]. words: the keys of the words to guess
const decode = (context, words) => {
  const lines = [context.flat().join('\t'), ...words.map(word => `${word}\t`)];
  return JSON.parse(core.call(core.exports.gt_decode, lines.join('\n')));
};

function decodeSentence(sentence) {
  core.reset();
  let context = [];
  let previous = null;
  let slowest = 0;
  const result = [];
  for (const word of sentence.split(' ')) {
    const start = performance.now();
    const tokens = decode(context, previous === null ? [word] : [previous, word]);
    slowest = Math.max(slowest, performance.now() - start);
    if (previous !== null) {
      // the previous word now has one more word on its right to rely on, so make it final
      const [{ t: text, l: language }] = tokens;
      result[result.length - 1] = text;
      core.exports.gt_learn(0);
      context = [...context, [text, language]].slice(-CONTEXT_WORDS);
    }
    result.push(tokens.at(-1).t);
    previous = word;
  }
  return `${result.join(' ')}   (${slowest.toFixed(1)} ms)`;
}

if (process.env.T) {
  const [context, ...words] = process.env.T.split('|');
  for (const token of decode([context.replaceAll('_', '\t')], words)) {
    console.log(JSON.stringify(token));
  }
} else {
  const sentences = process.argv.slice(2);
  for (const sentence of sentences.length ? sentences : SAMPLES) {
    console.log(`${sentence}\n     ${decodeSentence(sentence)}`);
  }
}
