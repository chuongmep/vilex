// Cầu nối từ trang tới lõi Rust. Toàn bộ logic gõ nằm ở core/src/typer, tệp này chỉ chuyển chữ qua lại.

// Lệnh của gt_type, khớp với core/src/api.rs
const Op = { KEY: 0, BACKSPACE: 1, UNDO: 2, SAVE_UNDO: 3, DISMISS: 4, END_WORD: 5 };
const KINDS = ['vilex', 'telex', 'vni'];

// Bọc các hàm wasm (nhận con trỏ và độ dài) thành hàm nhận chuỗi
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
    // nhớ một từ người dùng đã đổi
    learn: (keys, word) => void call(exports.gt_fix, `${keys}\t${word}`),
    // quên mọi từ đã nhớ
    reset: () => exports.gt_reset(),
    setOptions({ modernTone = false, guessMarks = false, method = 0 } = {}) {
      exports.gt_opts((modernTone ? 1 : 0) | (guessMarks ? 2 : 0) | (method << 2));
    },
    // chữ về phím Telex: việt thành vieetj
    toKeys: text => call(exports.gt_keys, text),
    // một từ gõ theo luật Telex cũ. flags 2 là có kiểm tra âm tiết
    classic: (keys, flags = 0) => call(exports.gt_classic, keys, flags),
  };
}

// Một ô đang gõ. Sau mỗi lệnh, lõi trả về trạng thái mới và được chép thẳng vào đây:
//   text, pos   chữ trong ô và vị trí con trỏ, đếm theo UTF-16
//   cur, last   từ đang gõ và từ vừa gõ, hoặc null. Mỗi từ gồm:
//               a vị trí đầu, out chữ hiện ra, se chữ sẽ ra khi hết từ
//               raw và r là phím trước và sau con trỏ
//               noi: chỉ cách từ kế tiếp đúng một dấu cách, nên máy còn sửa lùi được
// kind: 'vilex' là kiểu mới, 'telex' và 'vni' là luật cũ, dùng để so.
export class Typer {
  text = '';
  pos = 0;
  cur = null;
  last = null;
  counts = { keys: 0, backspaces: 0, switches: 0 };
  // hàm đổi romaji ra các cách viết tiếng Nhật, đặt vào khi người dùng bật tiếng Nhật
  japanese = null;

  constructor(core, kind = 'vilex') {
    this.core = core;
    this.id = core.exports.gt_typer(KINDS.indexOf(kind));
  }

  #run(op, arg = 0) {
    const length = this.core.exports.gt_type(this.id, op, arg);
    Object.assign(this, JSON.parse(this.core.read(length)));
  }

  // từ điển Nhật nằm ở một wasm khác, nên hỏi trước rồi đưa kết quả cho lõi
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

  // giữ chữ hiện tại để lần undo sau quay về được
  saveUndo() {
    this.#run(Op.SAVE_UNDO);
  }

  // quên từ đang gõ, gọi khi đổi tuỳ chọn
  dismiss() {
    this.#run(Op.DISMISS);
  }

  endWord(separator) {
    this.#askJapanese();
    this.#run(Op.END_WORD, separator.codePointAt(0));
  }

  // từ có thể đổi và các cách hiểu của nó, hoặc null
  choices() {
    this.#askJapanese();
    const json = this.core.read(this.core.exports.gt_choices(this.id));
    if (!json) return null;
    const { w: word, ds: words, o: source } = JSON.parse(json);
    return { word, words, typing: source === 0 };
  }

  // đổi cả từ sang cách hiểu kế tiếp, hoặc cách thứ index. Trả về từ sau khi đổi, hoặc null
  switchWord(index = -1) {
    this.#askJapanese();
    const json = this.core.read(this.core.exports.gt_switch(this.id, index));
    if (!json) return null;
    const { w: word, s: state } = JSON.parse(json);
    this.counts.switches++;
    Object.assign(this, state);
    return word;
  }

  // ô nhập bỏ đi: trả bộ nhớ của nó cho lõi
  dispose() {
    this.core.exports.gt_drop?.(this.id);
  }
}
