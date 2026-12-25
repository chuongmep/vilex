// Mở trang gõ thử trong jsdom. jsdom chưa chạy được module, nên gộp các module của trang thành một script.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { JSDOM, VirtualConsole } from 'jsdom';
import { root } from './core.mjs';

const pageFolder = fileURLToPath(new URL('page/', root));

// Mỗi module thành một hàm chạy đúng một lần, trả về những gì nó export.
// Chỉ hiểu các kiểu import và export mà trang đang dùng: import { a, b }, import * as a, export const, function, class.
function bundle(entry) {
  const names = new Map(); // tệp -> tên biến giữ các export
  const parts = [];

  const add = file => {
    if (names.has(file)) return names.get(file);
    const name = `module_${path.basename(file, '.js').replace(/-/g, '_')}`;
    names.set(file, name);
    const exported = [];
    const code = fs
      .readFileSync(file, 'utf8')
      .replace(/^import ([^;]+?) from '(.+?)';$/gm, (_, what, from) => {
        const dependency = add(path.join(path.dirname(file), from));
        return `const ${what.replace(/^\* as /, '')} = ${dependency};`;
      })
      .replace(/^export ((?:async )?function|const|class) (\w+)/gm, (_, kind, id) => {
        exported.push(id);
        return `${kind} ${id}`;
      });
    if (/^(import|export) /m.test(code)) throw new Error(`Chưa gộp được ${file}`);
    parts.push(`const ${name} = (() => {\n${code}\nreturn { ${exported.join(', ')} };\n})();`);
    return name;
  };

  add(entry);
  return parts.join('\n');
}

export async function openPage({ coarsePointer = false, search = '' } = {}) {
  const html = fs
    .readFileSync(path.join(pageFolder, 'index.html'), 'utf8')
    .replace(/<link\s+rel="stylesheet"[^>]*>/g, '')
    .replace(
      /<script type="module" src="(.*?)"><\/script>/,
      (_, src) => `<script>{${bundle(path.join(pageFolder, src))}}</script>`,
    );

  const errors = [];
  const virtualConsole = new VirtualConsole();
  virtualConsole.on('jsdomError', error => errors.push(error.stack));
  virtualConsole.on('error', error => errors.push(String(error)));

  const { window } = new JSDOM(html, {
    runScripts: 'dangerously',
    pretendToBeVisual: true,
    url: `https://x.test/${search}`,
    virtualConsole,
    beforeParse(window) {
      Object.assign(window, { WebAssembly, TextEncoder, TextDecoder, Uint8Array });
      window.matchMedia = query => ({
        matches: /reduced-motion/.test(query) || (/coarse/.test(query) && coarsePointer),
      });
      window.fetch = async url => ({
        ok: true,
        body: null,
        text: async () => fs.readFileSync(path.join(pageFolder, url), 'utf8'),
      });
      window.Element.prototype.scrollIntoView = () => {};
    },
  });
  return { window, errors };
}
