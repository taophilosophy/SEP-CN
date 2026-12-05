// 真实站点交互与搜索验收（CDP）：
// 外链图标、右栏大纲跟随（含 content-visibility 影响）、侧栏折叠与再进入、导航屏、侧栏抽屉、
// 本地导航大纲与回到顶部、Pagefind 搜索（语言过滤、面包屑、详细列表、键盘选择与回车导航）。
// 用法：bun verify-site.mjs <baseUrl> <outDir>

import { spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';

const CHROME = 'C:/Program Files/Google/Chrome/Application/chrome.exe';
const CDP_HOST = '127.0.0.1';
const PORT = 9225;
const baseUrl = process.argv[2] || 'http://127.0.0.1:8092/';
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
  ws.addEventListener('error', () => rej(new Error('WebSocket 连接失败')));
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
    await sleep(300);
    // 主题脚本执行完毕（theme.js 末尾加 html.sep-js）；冷启动/字体加载都不必靠猜时长
    for (let i = 0; i < 80; i++) {
      if (await cdp.eval(`document.documentElement.classList.contains('sep-js')`)) return;
      await sleep(200);
    }
  };
  const waitResults = async () => {
    for (let i = 0; i < 120; i++) {
      const count = await cdp.eval(`document.querySelectorAll('#sep-search .sep-search-result').length`);
      if (count > 0) return count;
      await sleep(250);
    }
    return 0;
  };

  /* ——— 桌面：外链图标、大纲跟随、侧栏折叠 ——— */
  await viewport(1440, 900);
  await goto('/h/habermas/');

  const icon = await cdp.eval(`(() => {
    const a = document.querySelector('.sep-entry-body a.external-link');
    if (!a) return null;
    const cs = getComputedStyle(a, '::after');
    return { mask: cs.maskImage || cs.webkitMaskImage, width: cs.paddingInlineStart, display: cs.display };
  })()`);
  check('正文外链带图标（mask-image）', icon && icon.mask && icon.mask !== 'none' && icon.display !== 'none', JSON.stringify(icon));

  const deep = await cdp.eval(`(async () => {
    const hs = [...document.querySelectorAll('.sep-entry-body h2[id]')];
    const target = hs[Math.min(6, hs.length - 1)];
    if (!target) return null;
    window.scrollTo({ top: target.getBoundingClientRect().top + window.scrollY - 90, behavior: 'instant' });
    await new Promise((r) => setTimeout(r, 600));
    const a = document.querySelector('.sep-toc a.is-active');
    return { heading: target.id, active: a ? decodeURIComponent(a.hash.slice(1)) : null, scrollY: Math.round(scrollY) };
  })()`);
  check('深度滚动后大纲高亮对应小节', deep && deep.active === deep.heading, JSON.stringify(deep));

  const collapse = await cdp.eval(`(() => {
    const g = document.querySelector('.sep-nav-group[data-key="/h"]');
    const c = g && g.querySelector('[data-nav-caret]');
    if (!c) return null;
    c.click();
    return { collapsed: g.classList.contains('collapsed'), expanded: c.getAttribute('aria-expanded'), stored: sessionStorage.getItem('sep:sidebar') };
  })()`);
  check('当前卷分组可折叠', collapse && collapse.collapsed === true && collapse.expanded === 'false', JSON.stringify(collapse));

  await goto('/h/hare/');
  const reenter = await cdp.eval(`(() => {
    const g = document.querySelector('.sep-nav-group[data-key="/h"]');
    return g ? { collapsed: g.classList.contains('collapsed'), expanded: g.querySelector('[data-nav-caret]').getAttribute('aria-expanded'), active: g.classList.contains('has-active') } : null;
  })()`);
  check('进入同卷另一页时该卷自动展开（VitePress 语义）', reenter && reenter.collapsed === false && reenter.expanded === 'true', JSON.stringify(reenter));

  /* ——— 搜索：中文页按语言过滤、面包屑、详细列表、键盘导航 ——— */
  await goto('/h/habermas/');
  await cdp.eval(`document.querySelector('[data-search-open]').click()`);
  await sleep(300);
  await cdp.send('Input.insertText', { text: '哈贝马斯' });
  await waitResults();
  const search = await cdp.eval(`(() => {
    const d = document.getElementById('sep-search');
    const items = [...d.querySelectorAll('.sep-search-result')];
    return {
      open: d.open,
      count: items.length,
      firstHref: items[0] ? items[0].getAttribute('href') : null,
      zhOnly: items.every((a) => !(a.getAttribute('href') || '').includes('/en/')),
      breadcrumbs: items[0] ? items[0].querySelectorAll('.sep-search-title:not(.main)').length : 0,
      selected: items[0] ? items[0].closest('li').getAttribute('aria-selected') : null
    };
  })()`);
  check('搜索有结果且按语言过滤', search.open && search.count > 0 && search.zhOnly, JSON.stringify(search));
  check('结果带层级面包屑', search.breadcrumbs >= 1, String(search.breadcrumbs));

  const detailed = await cdp.eval(`(() => {
    const d = document.getElementById('sep-search');
    const btn = d.querySelector('[data-search-detailed]');
    const items = [...d.querySelectorAll('.sep-search-result')];
    const before = {
      count: items.length,
      selectedIndex: items.findIndex((a) => a.closest('li').getAttribute('aria-selected') === 'true'),
      disabled: btn.disabled
    };
    const startPressed = btn.getAttribute('aria-pressed');
    btn.click();
    const endPressed = btn.getAttribute('aria-pressed');
    return {
      before,
      startPressed,
      // 详细列表开关记在 localStorage，可能带着上次的取值；断言“点击后翻面”
      flipped: endPressed !== startPressed,
      pressed: endPressed,
      cls: d.classList.contains('is-detailed'),
      excerptVisible: [...d.querySelectorAll('.sep-search-result')].some((a) => {
        const e = a.querySelector('.sep-search-excerpt');
        return e && getComputedStyle(e).display !== 'none';
      }) === (endPressed === 'true')
    };
  })()`);
  check('详细列表显示摘录', detailed.flipped && detailed.cls === (detailed.pressed === 'true') && detailed.excerptVisible === true, JSON.stringify(detailed));

  await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'ArrowDown', windowsVirtualKeyCode: 40, nativeVirtualKeyCode: 40 });
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'ArrowDown', windowsVirtualKeyCode: 40, nativeVirtualKeyCode: 40 });
  await sleep(120);
  const moved = await cdp.eval(`(() => {
    const items = [...document.querySelectorAll('#sep-search .sep-search-result')];
    const idx = items.findIndex((a) => a.closest('li').getAttribute('aria-selected') === 'true');
    return { idx, href: items[idx] && items[idx].getAttribute('href') };
  })()`);
  check('方向键切换选中项', moved.idx === 1, JSON.stringify(moved));

  await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13 });
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', windowsVirtualKeyCode: 13, nativeVirtualKeyCode: 13 });
  await sleep(1200);
  const navigated = await cdp.eval(`({ path: location.pathname, hash: location.hash, dialogOpen: document.getElementById('sep-search').open })`);
  // 选中的可能是本页的某个小节（同 path、带锚点），因此看“路径或锚点变化且弹窗关闭”
  check('回车打开选中结果', (navigated.path !== '/h/habermas/' || navigated.hash !== '') && navigated.dialogOpen === false, JSON.stringify(navigated));

  /* ——— 英文页搜索：结果全在 /en/ ——— */
  await goto('/en/a/abduction/');
  await cdp.eval(`document.querySelector('[data-search-open]').click()`);
  await sleep(300);
  await cdp.send('Input.insertText', { text: 'abduction' });
  await waitResults();
  const enSearch = await cdp.eval(`(() => {
    const items = [...document.querySelectorAll('#sep-search .sep-search-result')];
    return { count: items.length, enOnly: items.every((a) => (a.getAttribute('href') || '').includes('/en/')) };
  })()`);
  check('英文页搜索结果全在 /en/', enSearch.count > 0 && enSearch.enOnly, JSON.stringify(enSearch));
  await cdp.eval(`document.getElementById('sep-search').close()`);

  /* ——— 窄屏：导航屏、抽屉、本地导航大纲与回到顶部 ——— */
  await viewport(390, 844);
  await goto('/h/habermas/');

  const screenOpen = await cdp.eval(`(() => {
    document.querySelector('[data-nav-screen-toggle]').click();
    return {
      hidden: document.getElementById('sep-nav-screen').hidden,
      inert: document.querySelectorAll('[inert]').length,
      overflow: getComputedStyle(document.documentElement).overflow
    };
  })()`);
  check('窄屏导航屏打开并锁滚动', screenOpen.hidden === false && screenOpen.inert >= 3 && screenOpen.overflow === 'hidden', JSON.stringify(screenOpen));
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Escape', windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 });
  await cdp.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Escape', windowsVirtualKeyCode: 27, nativeVirtualKeyCode: 27 });
  await sleep(200);
  check('Esc 关闭导航屏', await cdp.eval(`document.getElementById('sep-nav-screen').hidden && document.querySelectorAll('[inert]').length === 0`));

  await cdp.eval(`document.querySelector('[data-sidebar-toggle]').click()`);
  await sleep(400);
  const drawer = await cdp.eval(`(() => {
    const cs = getComputedStyle(document.querySelector('.sep-sidebar'));
    return { open: document.documentElement.classList.contains('sep-nav-open'), visibility: cs.visibility };
  })()`);
  check('窄屏抽屉打开', drawer.open && drawer.visibility === 'visible', JSON.stringify(drawer));
  await cdp.eval(`document.querySelector('[data-sidebar-close]').click()`);

  const outline = await cdp.eval(`(() => {
    const d = document.querySelector('.sep-local-nav details.sep-outline');
    if (!d) return null;
    d.querySelector('summary').click();
    const top = d.querySelector('.sep-outline-top');
    return { open: d.open, top: top && top.getAttribute('href'), label: top && top.textContent.trim(), items: d.querySelectorAll('.sep-outline-list a').length };
  })()`);
  check('本地导航大纲含回到顶部与条目', outline && outline.open && outline.top === '#' && outline.items > 0, JSON.stringify(outline));

  await cdp.eval(`location.hash = ''; document.querySelector('.sep-outline-top')?.click()`);
  await sleep(300);

  writeFileSync(resolve(outDir, 'site-interactions.json'), JSON.stringify(results, null, 2));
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
