// Loads the wasm core and the model in Node, shared by the tests.
// WASM and MODEL point to other files when trying another core or model.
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
  if (!core.load(fs.readFileSync(model))) throw new Error('Could not read the model');
  core.setOptions(options);
  return core;
}

// Types a key sequence from the start and returns the box. In it, < is backspace and ^ is a tap on Shift if commands is on.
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

// The test text is not in the repo. GO_TEST is the folder that holds it.
export function readHeldOut(name) {
  const folder = process.env.GO_TEST || '../van-ban-do/';
  return fs.readFileSync(folder + name, 'utf8');
}

export const percent = (part, total, digits) => `${((100 * part) / total).toFixed(digits)}%`;
