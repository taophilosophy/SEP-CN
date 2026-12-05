// CDP 交互实测：导航下拉悬停/外点关闭、侧栏折叠与跨页记忆、导航屏（inert/滚动锁）、
// 本地导航大纲下拉与回到顶部、右栏大纲跟随滚动。
// 用法：bun verify-interactions.mjs <baseUrl> <outDir>

import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';

const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const CDP_HOST = '127.0.0.1';
const PORT = 9224;
const baseUrl = process.argv[2] || 'http://127.0.0.1:8091/';
const outDir = process.argv[3] || '.';
mkdirSync(outDir, { recursive: true });

const chrome = spawn(CHROME, [
  '--headless=new', `--remote-debugging-port=${PORT}`, `--user-data-dir=${resolve(tmpdir(), 'sep-cdp-' + PORT)}`,
  '--no-first-run', '--no-default-browser-check', '--disable-gpu', 'about:blank'
], { stdio: 'ignore' });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function browserWs() {
  for (let i = 0; i < 60; i++) {
    try {
      const res = await fetch(`http://${CDP_HOST}:${PORT}/json/version`);
      const data = await res.json();
      if (data.webSocketDebuggerUrl) return data.webSocketDebuggerUrl;
    } catch (e) { /* wait */ }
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

const openSocket = (url) => new Promise((res, rej) => {
  const ws = new WebSocket(url);
  ws.addEventListener('open', () => res(ws));
  ws.addEventListener('error', (e) => rej(new Error('WebSocket 连接失败')));
});

const results = [];
const check = (name, ok, detail = '') => results.push({ name, ok: !!ok, detail });

const main = async () => {
  const ws = await openSocket(await browserWs());
  const browser = new Cdp(ws);
  const { targetId } = await browser.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.send('Target.attachToTarget', { targetId, flatten: true });
  const cdp = new Cdp(ws, sessionId);
  await cdp.send('Page.enable');
  await cdp.send('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-color-scheme', value: 'light' }] });
  const viewport = (w, h) => cdp.send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  const goto = async (path) => {
    await cdp.send('Page.navigate', { url: new URL(path, baseUrl).href });
    await sleep(700);
  };

  /* ——— 桌面 1440 ——— */
  await viewport(1440, 900);
  await goto('/demo/entry/');

  // 1. 顶栏下拉：鼠标悬停展开，点击外部关闭
  const summary = await cdp.eval(`(() => {
    const s = document.querySelector('.sep-topnav .sep-flyout summary');
    if (!s) return null;
    const b = s.getBoundingClientRect();
    return { x: Math.round(b.x + b.width / 2), y: Math.round(b.y + b.height / 2) };
  })()`);
  check('页面存在下拉分组', !!summary, JSON.stringify(summary));
  if (summary) {
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: summary.x, y: summary.y });
    await sleep(150);
    check('悬停展开下拉', await cdp.eval(`document.querySelector('.sep-topnav .sep-flyout').open`));
    await cdp.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 720, y: 400 });
    await sleep(150);
    check('鼠标移出收起下拉', await cdp.eval(`!document.querySelector('.sep-topnav .sep-flyout').open`));
    await cdp.eval(`document.querySelector('.sep-topnav .sep-flyout summary').click()`);
    await sleep(100);
    check('点击展开下拉', await cdp.eval(`document.querySelector('.sep-topnav .sep-flyout').open`));
    await cdp.eval(`document.querySelector('.sep-main').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }))`);
    await sleep(100);
    check('点击外部收起下拉', await cdp.eval(`!document.querySelector('.sep-topnav .sep-flyout').open`));
  }

  // 2. 侧栏折叠：点击折叠按钮 → collapsed；状态进 sessionStorage
  const caret = await cdp.eval(`(() => {
    const g = document.querySelector('.sep-nav-group[data-key="/demo/extra"]');
    const c = g && g.querySelector('[data-nav-caret]');
    if (!c) return null;
    c.click();
    return { collapsed: g.classList.contains('collapsed'), expanded: c.getAttribute('aria-expanded'), stored: sessionStorage.getItem('sep:sidebar') };
  })()`);
  check('资料夹分组默认折叠', caret && caret.collapsed === false && caret.expanded === 'true', JSON.stringify(caret));
  await cdp.eval(`document.querySelector('.sep-nav-group[data-key="/demo/extra"] [data-nav-caret]').click()`);
  const collapsedState = await cdp.eval(`(() => {
    const g = document.querySelector('.sep-nav-group[data-key="/demo/extra"]');
    return { collapsed: g.classList.contains('collapsed'), expanded: g.querySelector('[data-nav-caret]').getAttribute('aria-expanded'), stored: sessionStorage.getItem('sep:sidebar') };
  })()`);
  check('点击折叠并写入 sessionStorage', collapsedState.collapsed === true && collapsedState.expanded === 'false' && /demo\/extra/.test(collapsedState.stored), JSON.stringify(collapsedState));

  // 3. 跨页记忆：同一分区内翻页后该分组按记忆保持折叠
  await goto('/demo/about/');
  const memory = await cdp.eval(`(() => {
    const g = document.querySelector('.sep-nav-group[data-key="/demo/extra"]');
    if (!g) return null;
    return { collapsed: g.classList.contains('collapsed'), collapsible: g.classList.contains('collapsible') };
  })()`);
  check('翻页后保持折叠状态', memory && memory.collapsed === true, JSON.stringify(memory));

  // 3b. 英文分区页的子分区卡片必须指向 /en/（section.html 的 get_section 要带 lang）
  await goto('/en/demo/');
  const enCards = await cdp.eval(`(() => {
    const links = [...document.querySelectorAll('.sep-card-list a')].map((a) => a.getAttribute('href'));
    return { count: links.length, allEn: links.length > 0 && links.every((h) => (h || '').includes('/en/')), links: links.slice(0, 4) };
  })()`);
  check('英文分区页子分区卡片全在 /en/', enCards.count > 0 && enCards.allEn, JSON.stringify(enCards));

  // 4. 右栏大纲跟随滚动
  await goto('/demo/entry/');
  await cdp.eval(`(() => { const hs = [...document.querySelectorAll('.sep-entry-body h2[id]')]; const t = hs[1]; window.scrollTo(0, t.offsetTop + t.offsetParent.offsetTop + 10); return t.id; })()`);
  await sleep(400);
  const tocActive = await cdp.eval(`(() => {
    const a = document.querySelector('.sep-toc a.is-active');
    return a ? a.getAttribute('href') : null;
  })()`);
  check('右栏大纲高亮当前小节', tocActive && tocActive.startsWith('#'), tocActive);

  /* ——— 窄屏 390 ——— */
  await viewport(390, 844);
  await goto('/demo/entry/');

  // 5. 导航屏：打开后页面其余部分 inert、html 锁滚动；Esc 关闭
  const screenOpen = await cdp.eval(`(() => {
    document.querySelector('[data-nav-screen-toggle]').click();
    return {
      hidden: document.getElementById('sep-nav-screen').hidden,
      inert: document.querySelectorAll('[inert]').length,
      overflow: getComputedStyle(document.documentElement).overflow,
      expanded: document.querySelector('[data-nav-screen-toggle]').getAttribute('aria-expanded')
    };
  })()`);
  check('汉堡打开导航屏并锁滚动', screenOpen.hidden === false && screenOpen.inert >= 3 && screenOpen.expanded === 'true', JSON.stringify(screenOpen));
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 });
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 });
  await sleep(150);
  const screenClosed = await cdp.eval(`({ hidden: document.getElementById('sep-nav-screen').hidden, inert: document.querySelectorAll('[inert]').length })`);
  check('Esc 关闭导航屏并解除 inert', screenClosed.hidden === true && screenClosed.inert === 0, JSON.stringify(screenClosed));

  // 6. 侧栏抽屉：本地导航“目录”按钮打开
  await cdp.eval(`document.querySelector('[data-sidebar-toggle]').click()`);
  await sleep(400);
  const drawer = await cdp.eval(`(() => {
    const aside = document.querySelector('.sep-sidebar');
    const cs = getComputedStyle(aside);
    return { open: document.documentElement.classList.contains('sep-nav-open'), visibility: cs.visibility, transform: cs.transform };
  })()`);
  check('目录按钮打开侧栏抽屉', drawer.open === true && drawer.visibility === 'visible', JSON.stringify(drawer));
  await cdp.eval(`document.querySelector('[data-sidebar-close]').click()`);
  check('点遮罩关闭抽屉', await cdp.eval(`!document.documentElement.classList.contains('sep-nav-open')`));

  // 7. 本地导航大纲下拉：展开、含回到顶部、导航后关闭
  const outline = await cdp.eval(`(() => {
    const d = document.querySelector('.sep-local-nav details.sep-outline');
    if (!d) return null;
    d.querySelector('summary').click();
    const top = d.querySelector('.sep-outline-top');
    const first = d.querySelector('.sep-outline-list a');
    return { open: d.open, top: top && top.getAttribute('href'), firstHref: first && first.getAttribute('href'), linked: top && top.textContent.trim() };
  })()`);
  check('本地导航大纲可展开且带回到顶部', outline && outline.open === true && outline.top === '#' && outline.linked && outline.linked.length > 0, JSON.stringify(outline));
  await cdp.eval(`document.querySelector('.sep-local-nav details.sep-outline summary').click()`);
  check('再次点击收起大纲', await cdp.eval(`!document.querySelector('.sep-local-nav details.sep-outline').open`));

  writeFileSync(resolve(outDir, 'interactions.json'), JSON.stringify(results, null, 2));
  const failed = results.filter((r) => !r.ok);
  console.log(JSON.stringify(results, null, 2));
  console.log(`\n${results.length - failed.length}/${results.length} 通过`);
  ws.close();
  chrome.kill();
  process.exit(failed.length ? 2 : 0);
};

main().catch((error) => {
  console.error(error);
  chrome.kill();
  process.exit(1);
});
