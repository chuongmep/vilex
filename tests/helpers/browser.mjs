// Mở Edge hoặc Chrome không giao diện qua DevTools Protocol, không cần cài thư viện nào.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { pathToFileURL } from 'node:url';

const { env } = process;
const WINDOWS_FOLDERS = [env['ProgramFiles(x86)'], env.ProgramFiles, env.LOCALAPPDATA];
const PATHS = {
  win32: WINDOWS_FOLDERS.flatMap(folder => [
    `${folder}\\Microsoft\\Edge\\Application\\msedge.exe`,
    `${folder}\\Google\\Chrome\\Application\\chrome.exe`,
  ]),
  darwin: [
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
    '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
  ],
  linux: [
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser',
    '/usr/bin/microsoft-edge',
  ],
};

function findBrowser() {
  if (env.BROWSER) return env.BROWSER;
  const found = PATHS[process.platform]?.find(file => fs.existsSync(file));
  if (!found) throw new Error('Không tìm thấy Edge hay Chrome. Đặt BROWSER=...');
  return found;
}

async function waitForPort(profile) {
  const file = path.join(profile, 'DevToolsActivePort');
  for (let i = 0; i < 100; i++) {
    await sleep(100);
    if (fs.existsSync(file)) return fs.readFileSync(file, 'utf8').split('\n')[0];
  }
  throw new Error('Trình duyệt không mở được cổng gỡ lỗi');
}

// Nối tới tab đang mở. Trả về hàm gửi một lệnh và chờ trả lời.
async function connect(port) {
  const tabs = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const socket = new WebSocket(tabs.find(tab => tab.type === 'page').webSocketDebuggerUrl);
  await new Promise(resolve => (socket.onopen = resolve));

  const waiting = new Map();
  let lastId = 0;
  socket.onmessage = message => {
    const reply = JSON.parse(message.data);
    waiting.get(reply.id)?.(reply);
    waiting.delete(reply.id);
  };
  return (method, params = {}) =>
    new Promise(resolve => {
      waiting.set(++lastId, resolve);
      socket.send(JSON.stringify({ id: lastId, method, params }));
    });
}

// Mở một trang trống có sẵn script, rồi chạy expression trong đó và trả về kết quả.
export async function evaluateInBrowser(script, expression) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'vilex-ui-'));
  const profile = path.join(folder, 'profile');
  const page = path.join(folder, 'page.html');
  fs.writeFileSync(
    page,
    `<!DOCTYPE html><meta charset="utf-8"><body style="margin:0"></body><script>${script}</script>`,
  );
  const browser = spawn(
    findBrowser(),
    [
      '--headless=new',
      '--remote-debugging-port=0',
      `--user-data-dir=${profile}`,
      '--no-first-run',
      '--disable-gpu',
      '--allow-file-access-from-files',
      '--force-device-scale-factor=1',
      '--window-size=600,600',
      'about:blank',
    ],
    { stdio: 'ignore' },
  );
  try {
    const send = await connect(await waitForPort(profile));
    await send('Page.enable');
    await send('Page.navigate', { url: pathToFileURL(page).href });
    await sleep(800);
    const { result } = await send('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
      timeout: 600_000,
    });
    if (!result?.result?.value) {
      const reason = JSON.stringify(result?.exceptionDetails ?? result, null, 1);
      throw new Error(`Lỗi khi chạy trong trình duyệt: ${reason?.slice(0, 2000)}`);
    }
    return result.result.value;
  } finally {
    browser.kill();
    await sleep(300); // chờ trình duyệt nhả các tệp
    fs.rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  }
}
