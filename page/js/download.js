// Downloads the large files. The model and the wasm are stored as base64 in .txt files.
import { formatDecimal } from './i18n.js';

// onProgress receives the number of bytes loaded
export async function fetchText(url, onProgress) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(url);
  if (!response.body?.getReader) return await response.text();

  const reader = response.body.getReader();
  const chunks = [];
  let received = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    received += value.length;
    onProgress?.(received);
  }
  return new TextDecoder().decode(await new Blob(chunks).arrayBuffer());
}

export function decodeBase64(text) {
  const binary = atob(text.trim());
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

// Loads a wasm core with its data. wrap takes the wasm functions and returns an object with load(bytes).
export async function loadModule({ wasmUrl, dataUrl, wrap, onProgress }) {
  const [wasm, data] = await Promise.all([fetchText(wasmUrl), fetchText(dataUrl, onProgress)]);
  const { instance } = await WebAssembly.instantiate(decodeBase64(wasm), {});
  const module = wrap(instance.exports);
  if (!module.load(decodeBase64(data))) throw new Error(`Không đọc được ${dataUrl}`);
  return module;
}

export const formatMegabytes = bytes => `${formatDecimal((bytes / 1048576).toFixed(1))} MB`;
