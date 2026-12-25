// Japanese, loaded only when turned on. Reuses the core and Mozc dictionary of the project's earlier prototype.

const JAPANESE = 3; // code for Japanese in the core's results
const MAX_WORDS = 5;
const MAX_CACHED = 2000;

export function createJapanese(exports) {
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const cache = new Map();

  const write = bytes => {
    const pointer = exports.fz_alloc(bytes.length);
    new Uint8Array(exports.memory.buffer).set(bytes, pointer);
    return pointer;
  };

  // t text, l language, c other readings, each one is [language, text]
  const lookUp = romaji => {
    const bytes = encoder.encode(romaji);
    const pointer = write(bytes);
    const length = exports.fz_ja(pointer, bytes.length);
    exports.fz_free(pointer, bytes.length);
    if (!length) return null;

    const start = exports.fz_out();
    const memory = new Uint8Array(exports.memory.buffer);
    const [best] = JSON.parse(decoder.decode(memory.slice(start, start + length)));
    if (best?.l !== JAPANESE) return null;
    const others = best.c.filter(([lang]) => lang === JAPANESE).map(([, text]) => text);
    return [...new Set([best.t, ...others])].slice(0, MAX_WORDS);
  };

  return {
    load(dictionary) {
      const pointer = write(dictionary);
      const ok = exports.fz_load(pointer, dictionary.length) === 1;
      exports.fz_free(pointer, dictionary.length);
      return ok;
    },
    // the Japanese spellings, or null if this is not complete romaji
    convert(romaji) {
      if (!/^[a-z][a-z'-]{2,}$/.test(romaji)) return null;
      if (!cache.has(romaji)) {
        const words = lookUp(romaji);
        if (cache.size > MAX_CACHED) cache.clear();
        cache.set(romaji, words);
      }
      return cache.get(romaji);
    },
  };
}
