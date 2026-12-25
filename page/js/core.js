// The bridge from the page to the Rust core. All typing logic is in core/src/typer, this file only passes text back and forth.

// Commands of gt_type, matching core/src/api.rs
const Op = { KEY: 0, BACKSPACE: 1, UNDO: 2, SAVE_UNDO: 3, DISMISS: 4, END_WORD: 5 };
const KINDS = ['vilex', 'telex', 'vni'];

// Wraps the wasm functions (which take a pointer and a length) as functions that take strings
export function createCore(exports) {
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  const write = bytes => {
    const pointer = exports.gt_alloc(bytes.length);
    new Uint8Array(exports.memory.buffer).set(bytes, pointer);
    return pointer;
  };
  const read = length => {
    if (typeof length !== 'number' || length <= 0) return '';
    const start = exports.gt_out();
    return decoder.decode(new Uint8Array(exports.memory.buffer).slice(start, start + length));
  };
  const call = (fn, text, ...args) => {
    const bytes = encoder.encode(text);
    const pointer = write(bytes);
    const length = fn(pointer, bytes.length, ...args);
    exports.gt_free(pointer, bytes.length);
    return read(length);
  };

  return {
    exports,
    read,
    call,
    load(model) {
      const pointer = write(model);
      const ok = exports.gt_load(pointer, model.length) === 1;
      exports.gt_free(pointer, model.length);
      return ok;
    },
    // remembers a word the user changed
    learn: (keys, word) => void call(exports.gt_fix, `${keys}\t${word}`),
    // forgets every remembered word
    reset: () => exports.gt_reset(),
    setOptions({ modernTone = false, guessMarks = false, method = 0 } = {}) {
      exports.gt_opts((modernTone ? 1 : 0) | (guessMarks ? 2 : 0) | (method << 2));
    },
    // text back to Telex keys: việt becomes vieetj
    toKeys: text => call(exports.gt_keys, text),
    // one word typed with the classic Telex rules. flags 2 means with syllable check
    classic: (keys, flags = 0) => call(exports.gt_classic, keys, flags),
  };
}

// A box being typed in. After each command the core returns the new state, copied straight into here:
//   text, pos   text of the box and the cursor position, counted in UTF-16
//   cur, last   the word being typed and the word just typed, or null. Each word has:
//               a start position, out text shown, se text once the word ends
//               raw and r are the keys before and after the cursor
//               noi: exactly one space from the next word, so it can still be revised
// kind: 'vilex' is the new method, 'telex' and 'vni' are the classic rules, for comparison.
export class Typer {
  text = '';
  pos = 0;
  cur = null;
  last = null;
  counts = { keys: 0, backspaces: 0, switches: 0 };
  // function that turns romaji into Japanese spellings, set when the user turns on Japanese
  japanese = null;

  constructor(core, kind = 'vilex') {
    this.core = core;
    this.id = core.exports.gt_typer(KINDS.indexOf(kind));
  }

  #run(op, arg = 0) {
    const length = this.core.exports.gt_type(this.id, op, arg);
    Object.assign(this, JSON.parse(this.core.read(length)));
  }

  // the Japanese dictionary is in another wasm, so ask it first and pass the result to the core
  #askJapanese() {
    if (!this.japanese) return;
    const { exports, read, call } = this.core;
    const keys = read(exports.gt_target(this.id));
    const words = (keys && this.japanese(keys)) || [];
    call((pointer, length) => exports.gt_ja(this.id, pointer, length), words.join('\t'));
  }

  setText(text, pos) {
    const { exports, call } = this.core;
    const state = call((pointer, length) => exports.gt_set(this.id, pointer, length, pos), text);
    Object.assign(this, JSON.parse(state));
  }

  pressKey(char) {
    this.counts.keys++;
    this.#askJapanese();
    this.#run(Op.KEY, char.codePointAt(0));
  }

  backspace() {
    this.counts.keys++;
    this.counts.backspaces++;
    this.#run(Op.BACKSPACE);
  }

  undo() {
    this.#run(Op.UNDO);
  }

  // keeps the current text so that the next undo can return to it
  saveUndo() {
    this.#run(Op.SAVE_UNDO);
  }

  // forgets the word being typed, called when options change
  dismiss() {
    this.#run(Op.DISMISS);
  }

  endWord(separator) {
    this.#askJapanese();
    this.#run(Op.END_WORD, separator.codePointAt(0));
  }

  // the word that can be changed and its readings, or null
  choices() {
    this.#askJapanese();
    const json = this.core.read(this.core.exports.gt_choices(this.id));
    if (!json) return null;
    const { w: word, ds: words, o: source } = JSON.parse(json);
    return { word, words, typing: source === 0 };
  }

  // changes the whole word to its next reading, or to number index. Returns the new word, or null
  switchWord(index = -1) {
    this.#askJapanese();
    const json = this.core.read(this.core.exports.gt_switch(this.id, index));
    if (!json) return null;
    const { w: word, s: state } = JSON.parse(json);
    this.counts.switches++;
    Object.assign(this, state);
    return word;
  }

  // the box is discarded: gives its memory back to the core
  dispose() {
    this.core.exports.gt_drop?.(this.id);
  }
}
