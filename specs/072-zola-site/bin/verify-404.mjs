// 404 验收：静态服务器把缺失路径落到根 404.html；检查中英文区块与首页链接。
// 用法：bun verify-404.mjs <publicDir> <port>
import { stat } from 'node:fs/promises';
import { extname, join, normalize, resolve } from 'node:path';

const root = resolve(process.argv[2] || 'public');
const port = Number(process.argv[3] || 8093);

const types = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.woff2': 'font/woff2'
};

const server = Bun.serve({
  hostname: '127.0.0.1',
  port,
  async fetch(request) {
    const url = new URL(request.url);
    if (url.hostname !== '127.0.0.1') return new Response('forbidden', { status: 403 });
    let path = normalize(decodeURIComponent(url.pathname));
    if (path.includes('..')) return new Response('forbidden', { status: 403 });
    let file = join(root, path);
    try {
      let info = await stat(file);
      if (info.isDirectory()) {
        file = join(file, 'index.html');
        info = await stat(file);
      }
      return new Response(await Bun.file(file).arrayBuffer(), {
        headers: { 'content-type': types[extname(file).toLowerCase()] || 'application/octet-stream' }
      });
    } catch {
      return new Response(await Bun.file(join(root, '404.html')).arrayBuffer(), {
        status: 404,
        headers: { 'content-type': 'text/html; charset=utf-8' }
      });
    }
  }
});

const checks = [];
const check = (name, ok, detail = '') => checks.push({ name, ok: !!ok, detail });

for (const path of ['/no-such-page/', '/en/no-such-page/', '/zh/no-such-page/']) {
  const res = await fetch(`http://127.0.0.1:${port}${path}`);
  const html = await res.text();
  check(`${path} status 404`, res.status === 404, String(res.status));
  check(`${path} 中文区块`, html.includes('页面不存在') && html.includes('回到首页'));
  check(`${path} 英文区块`, html.includes('Page not found') && html.includes('Back to home'));
  check(`${path} 双语言 section`, (html.match(/class=sep-404-lang/g) || []).length === 2);
  check(`${path} 首页链接`, html.includes('href=https://taophilosophy.github.io/') && html.includes('href=https://taophilosophy.github.io/en/'));
}

for (const result of checks) {
  console.log(`${result.ok ? 'PASS' : 'FAIL'}  ${result.name}${result.detail ? '  ' + result.detail : ''}`);
}
server.stop(true);
if (checks.some((result) => !result.ok)) process.exit(1);
