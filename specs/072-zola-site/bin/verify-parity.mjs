// CDP 实测脚本：按视口量测版面、核对交互，并截视口图。
// 用法：bun verify-parity.mjs <baseUrl> <outDir> [页面…]
// 说明（踩过的坑）：headless Chrome 需绝对 Windows 路径；每个视口独立 tab，
// navigate 后重发 Emulation.setDeviceMetricsOverride；mobile 必须 false（词条页公式会被钳宽）；
// 收尾 ws.close() + process.exit(0)。

import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';

const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const CDP_HOST = '127.0.0.1'; // 只连本机调试端口，拒绝其他主机
const PORT = 9223;
const baseUrl = process.argv[2] || 'http://127.0.0.1:8091/';
const outDir = process.argv[3] || '.';
const pages = process.argv.slice(4);
const viewports = [
  { name: '390', width: 390, height: 844 },
  { name: '768', width: 768, height: 1024 },
  { name: '1024', width: 1024, height: 768 },
  { name: '1280', width: 1280, height: 800 },
  { name: '1366', width: 1366, height: 768 },
  { name: '1440', width: 1440, height: 900 },
  { name: '1920', width: 1920, height: 1080 },
  { name: '2560', width: 2560, height: 1440 }
];

mkdirSync(outDir, { recursive: true });
const userDataDir = resolve(tmpdir(), 'sep-cdp-' + PORT);
const chrome = spawn(CHROME, [
  '--headless=new',
  `--remote-debugging-port=${PORT}`,
  `--user-data-dir=${userDataDir}`,
  '--no-first-run',
  '--no-default-browser-check',
  '--disable-gpu',
  '--window-size=1280,900',
  'about:blank'
], { stdio: 'ignore', detached: false });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function browserWs() {
  if (CDP_HOST !== '127.0.0.1' && CDP_HOST !== 'localhost') throw new Error('CDP 主机必须是环回地址');
  for (let i = 0; i < 60; i++) {
    try {
      const res = await fetch(`http://${CDP_HOST}:${PORT}/json/version`);
      const data = await res.json();
      if (data.webSocketDebuggerUrl) return data.webSocketDebuggerUrl;
    } catch (e) {
      /* 还没起来 */
    }
    await sleep(250);
  }
  throw new Error('Chrome CDP 未就绪');
}

class Cdp {
  constructor(ws) {
    this.ws = ws;
    this.id = 0;
    this.pending = new Map();
    this.sessionId = null;
    ws.addEventListener('message', (event) => {
      const msg = JSON.parse(event.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(JSON.stringify(msg.error)));
        else resolve(msg.result);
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
}

const MEASURE = `(() => {
  const el = (s) => document.querySelector(s);
  const rect = (node) => {
    if (!node) return null;
    const b = node.getBoundingClientRect();
    return { x: Math.round(b.x), y: Math.round(b.y), w: Math.round(b.width), h: Math.round(b.height) };
  };
  const css = (node, prop) => (node ? getComputedStyle(node).getPropertyValue(prop).trim() : null);
  const root = getComputedStyle(document.documentElement);
  const entry = el('.sep-entry');
  return {
    path: location.pathname,
    lang: document.documentElement.lang,
    bodyClass: document.body.className,
    vw: document.documentElement.clientWidth,
    overflowX: document.documentElement.scrollWidth - document.documentElement.clientWidth,
    header: rect(el('.sep-header')),
    titleBox: rect(el('.sep-header-title')),
    brand: rect(el('.sep-brand')),
    search: rect(el('.sep-search-btn')),
    topnav: rect(el('.sep-topnav')),
    actions: rect(el('.sep-actions')),
    localNav: rect(el('.sep-local-nav')),
    localNavDisplay: css(el('.sep-local-nav'), 'display'),
    sidebar: rect(el('.sep-sidebar')),
    sidebarVisibility: css(el('.sep-sidebar'), 'visibility'),
    main: rect(el('.sep-main')),
    doc: rect(el('.sep-doc')),
    entry: rect(entry),
    toc: rect(el('.sep-toc')),
    tocDisplay: css(el('.sep-toc'), 'display'),
    tocInner: rect(el('.sep-toc-inner')),
    footer: rect(el('.sep-footer')),
    tokens: {
      sidebar: root.getPropertyValue('--sep-sidebar-w').trim(),
      layoutMax: root.getPropertyValue('--sep-layout-max').trim(),
      docMax: root.getPropertyValue('--sep-doc-max').trim(),
      headerH: root.getPropertyValue('--sep-header-h').trim()
    },
    navActive: [...document.querySelectorAll('.sep-topnav-link.is-active')].map((a) => a.textContent.trim()),
    entryBodyH1: (() => { const h = document.querySelector('.sep-entry-body h1'); return h ? getComputedStyle(h).display : 'absent'; })(),
    inertCount: document.querySelectorAll('[inert]').length,
    og: {
      title: document.querySelector('meta[property="og:title"]')?.content || null,
      type: document.querySelector('meta[property="og:type"]')?.content || null,
      url: document.querySelector('meta[property="og:url"]')?.content || null,
      image: document.querySelector('meta[property="og:image"]')?.content || null,
      locale: document.querySelector('meta[property="og:locale"]')?.content || null,
      twitterCard: document.querySelector('meta[name="twitter:card"]')?.content || null
    }
  };
})()`;

const openSocket = (url) => new Promise((res, rej) => {
  const ws = new WebSocket(url);
  ws.addEventListener('open', () => res(ws));
  ws.addEventListener('error', (e) => rej(new Error('WebSocket 连接失败: ' + e.message)));
});

const main = async () => {
  const browser = new Cdp(await openSocket(await browserWs()));
  await browser.send('Target.setDiscoverTargets', { discover: true });
  const report = [];

  for (const vp of viewports) {
    for (const page of pages) {
      const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
      const cdp = new Cdp(browser.ws);
      cdp.sessionId = sessionId;
      await cdp.send('Page.enable');
      await cdp.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }] });
      await cdp.send('Emulation.setDeviceMetricsOverride', { width: vp.width, height: vp.height, deviceScaleFactor: 1, mobile: false });
      await cdp.send('Page.navigate', { url: new URL(page, baseUrl).href });
      // 等样式表真正生效（令牌读得到 68rem 再量），否则慢网下会量到浏览器默认样式
      for (let i = 0; i < 50; i++) {
        const ready = await cdp.send('Runtime.evaluate', {
          expression: `getComputedStyle(document.documentElement).getPropertyValue('--sep-doc-max').trim() === '68rem' && document.documentElement.classList.contains('sep-js')`,
          returnByValue: true
        });
        if (ready.result.value) break;
        await sleep(200);
      }
      await sleep(250);
      await cdp.send('Emulation.setDeviceMetricsOverride', { width: vp.width, height: vp.height, deviceScaleFactor: 1, mobile: false });
      const { result } = await cdp.send('Runtime.evaluate', { expression: MEASURE, returnByValue: true });
      const shot = await cdp.send('Page.captureScreenshot', { format: 'png' });
      const name = `${vp.name}-${page.replace(/[^\w]+/g, '_').replace(/^_+|_+$/g, '') || 'home'}.png`;
      writeFileSync(resolve(outDir, name), Buffer.from(shot.data, 'base64'));
      report.push({ viewport: vp.name, page, shot: name, measure: result.value });
      await browser.send('Target.closeTarget', { targetId });
    }
  }

  writeFileSync(resolve(outDir, 'measure.json'), JSON.stringify(report, null, 2));
  console.log(JSON.stringify(report.map((r) => ({
    vp: r.viewport, page: r.page, overflowX: r.measure.overflowX,
    sidebar: r.measure.tokens.sidebar, entry: r.measure.entry && r.measure.entry.w,
    toc: r.measure.tocDisplay, localNav: r.measure.localNavDisplay
  })), null, 2));
  browser.ws.close();
  chrome.kill();
  process.exit(0);
};

main().catch((error) => {
  console.error(error);
  chrome.kill();
  process.exit(1);
});
