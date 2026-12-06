// 量测首页与分类目录的版面起点（本地 CDP，只读）。
// 用法：bun measure-layout.mjs <baseUrl>
import { spawn } from 'node:child_process';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';

const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const PORT = 9231;
const baseUrl = process.argv[2] || 'http://127.0.0.1:8092/';

const chrome = spawn(CHROME, [
  '--headless=new', `--remote-debugging-port=${PORT}`,
  `--user-data-dir=${resolve(tmpdir(), 'sep-measure-' + PORT)}`,
  '--no-first-run', '--no-default-browser-check', '--disable-gpu', 'about:blank'
], { stdio: 'ignore' });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function browserWs() {
  for (let i = 0; i < 60; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/version`);
      const data = await res.json();
      if (data.webSocketDebuggerUrl) return data.webSocketDebuggerUrl;
    } catch { /* wait */ }
    await sleep(250);
  }
  throw new Error('Chrome CDP 未就绪');
}

class Cdp {
  constructor(ws, sessionId = null) {
    this.ws = ws; this.sessionId = sessionId; this.id = 0; this.pending = new Map();
    ws.addEventListener('message', (event) => {
      const msg = JSON.parse(event.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result);
      }
    });
  }
  send(method, params = {}, sessionId = this.sessionId) {
    const id = ++this.id;
    const payload = { id, method, params };
    if (sessionId) payload.sessionId = sessionId;
    this.ws.send(JSON.stringify(payload));
    return new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
  }
  async eval(expression) {
    const { result } = await this.send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    return result.value;
  }
}

const wsUrl = await browserWs();
const ws = await new Promise((res, rej) => {
  const s = new WebSocket(wsUrl);
  s.addEventListener('open', () => res(s));
  s.addEventListener('error', () => rej(new Error('WS 失败')));
});

const browser = new Cdp(ws);
const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
const cdp = new Cdp(ws, sessionId);
await cdp.send('Page.enable');
await cdp.send('Runtime.enable');

const viewport = (w, h = 900) => cdp.send('Emulation.setDeviceMetricsOverride', {
  width: w, height: h, deviceScaleFactor: 1, mobile: w < 600
});

const goto = async (path) => {
  await cdp.send('Page.navigate', { url: new URL(path, baseUrl).href });
  for (let i = 0; i < 60; i++) {
    const ready = await cdp.eval("document.readyState === 'complete' && !!document.querySelector('.sep-entry')");
    if (ready) break;
    await sleep(150);
  }
  await cdp.eval('scrollTo(0, 0)');
  await sleep(250);
};

const probe = `(() => {
  const r = (sel) => {
    const el = document.querySelector(sel);
    if (!el) return null;
    const b = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    return { top: +(b.top + scrollY).toFixed(2), h: +b.height.toFixed(2), display: cs.display };
  };
  return {
    lang: document.documentElement.lang,
    localNav: r('.sep-local-nav'),
    doc: r('.sep-doc'),
    entry: r('.sep-entry'),
    h1: r('.sep-entry-title') || r('.sep-entry-body h1'),
    sidebar: r('.sep-sidebar'),
    main: r('.sep-main'),
    scrollY,
    bodyClass: document.body.className
  };
})()`;

console.log('viewport\tpath\tlang\tlocalNav\tdoc.top\tentry.top\th1.top\tbodyClass');
for (const w of [390, 768, 1024, 1280, 1920]) {
  await viewport(w);
  for (const path of ['/', '/mu-lu-s/']) {
    await goto(path);
    const v = await cdp.eval(probe);
    const ln = v.localNav ? `${v.localNav.display}/${v.localNav.h}` : 'none';
    console.log(`${w}\t${path}\t${v.lang}\t${ln}\t${v.doc?.top}\t${v.entry?.top}\t${v.h1?.top}\t${v.bodyClass}`);
  }
}
chrome.kill();
