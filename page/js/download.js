// Tải các tệp nặng. Mô hình và wasm được để ở dạng base64 trong tệp .txt.
import { formatDecimal } from './i18n.js';

// onProgress nhận số byte đã tải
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

// Tải một lõi wasm cùng dữ liệu của nó. wrap nhận các hàm wasm và trả về đối tượng có load(bytes).
export async function loadModule({ wasmUrl, dataUrl, wrap, onProgress }) {
  const [wasm, data] = await Promise.all([fetchText(wasmUrl), fetchText(dataUrl, onProgress)]);
  const { instance } = await WebAssembly.instantiate(decodeBase64(wasm), {});
  const module = wrap(instance.exports);
  if (!module.load(decodeBase64(data))) throw new Error(`Không đọc được ${dataUrl}`);
  return module;
}

export const formatMegabytes = bytes => `${formatDecimal((bytes / 1048576).toFixed(1))} MB`;
