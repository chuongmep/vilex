// Nạp lõi wasm và mô hình trong Node, dùng chung cho các bài kiểm thử.
// WASM và MODEL trỏ tới tệp khác khi muốn thử một bản lõi hay mô hình khác.
import fs from 'node:fs';
import { createCore, Typer } from '../../page/js/core.js';

export const root = new URL('../../', import.meta.url);

export async function loadWasm(file) {
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(file), {});
  return instance.exports;
}

export async function loadCore(options = {}) {
  const wasm = process.env.WASM || new URL('model/vilex_core.wasm', root);
  const model = process.env.MODEL || new URL('model/ship.bin', root);
  const core = createCore(await loadWasm(wasm));
  if (!core.load(fs.readFileSync(model))) throw new Error('Không đọc được mô hình');
  core.setOptions(options);
  return core;
}

// Gõ một chuỗi phím từ đầu và trả về ô đang gõ. Trong chuỗi, < là xoá lùi và ^ là chạm Shift nếu commands bật.
export function typeKeys(core, keys, { kind = 'vilex', commands = false, japanese = null } = {}) {
  core.reset();
  const typer = new Typer(core, kind);
  typer.japanese = japanese;
  for (const char of keys) {
    if (commands && char === '<') typer.backspace();
    else if (commands && char === '^') typer.switchWord();
    else typer.pressKey(char);
  }
  return typer;
}

// Văn bản đo không nằm trong kho mã. GO_TEST là thư mục chứa chúng.
export function readHeldOut(name) {
  const folder = process.env.GO_TEST || '../van-ban-do/';
  return fs.readFileSync(folder + name, 'utf8');
}

export const percent = (part, total, digits) => `${((100 * part) / total).toFixed(digits)}%`;
