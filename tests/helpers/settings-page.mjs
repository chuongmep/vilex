// Ghép cửa sổ cài đặt thành một tệp HTML, giống cách desktop/src/ui/server.rs làm lúc chạy thật.
import fs from 'node:fs';
import { root } from './core.mjs';

const folder = new URL('desktop/ui/', root);
const read = name => fs.readFileSync(new URL(name, folder), 'utf8');

export function buildSettingsPage() {
  return read('settings.html')
    .replace(
      /<link rel="stylesheet" href="([\w.-]+)" \/>/g,
      (_, file) => `<style>\n${read(file)}</style>`,
    )
    .replace(/<script src="([\w.-]+)"><\/script>/g, (_, file) => `<script>\n${read(file)}</script>`)
    .replace(/url\(\/([\w-]+\.woff2)\)/g, (_, file) => `url(${new URL(file, folder).href})`);
}
