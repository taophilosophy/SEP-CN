// b8 队列重建（b7 后剩余 11,444 行的第 2 批）
//
// 本脚本是 b7 重建逻辑的**字面量副本**：所有路径均由仓库根 + 常量片段构成，
// 不接受任何命令行路径参数，因此不含用户可控的路径成分。
//
// 与 b7 的差异仅两点：输出目录为 state/b8；取 batches[1]（第 2 批）。
// 队列内容与批次划分完全复用 b7 的口径（freq 降序、7 片×200 行轮转、cap=4）。
//
// 用法：node specs/073-residual-consolidation/bin/i_c_b8_rebuild.js [--write]
const fs = require('fs');
const path = require('path');

// ── 仓库根（向上找 baseline）────────────────────────────
function repoRoot(start) {
  let p = path.resolve(start);
  for (let i = 0; i < 8; i += 1) {
    if (fs.existsSync(path.join(p, 'baseline'))) return p;
    const up = path.resolve(p, '..');
    if (up === p) break;
    p = up;
  }
  throw new Error('未找到仓库根');
}
const ROOT = repoRoot(__dirname);

// ── 路径常量（无任何用户输入参与）──────────────────────
const POOL = path.join(ROOT, 'tasks', 'term-pool.json');
const CTSV = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c.tsv');
const TRIAGE = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'c-sweep-triage-2026-12-29.tsv');
const ADJDIR = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c');
const TBX = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
const OUT = path.join(ROOT, 'state', 'b8');

// 路径边界自检：每个常量路径都必须落在 ROOT 之内
for (const p of [POOL, CTSV, TRIAGE, ADJDIR, TBX, OUT]) {
  if (!path.resolve(p).startsWith(path.resolve(ROOT) + path.sep)) {
    throw new Error('路径越界');
  }
}

const SLICES = 7;
const PER_SLICE = 200;
const PICK_BATCH_INDEX = 1; // 第 2 批（b7 已用第 1 批）
const CAP = 4;
const WRITE = process.argv.includes('--write');

const fold = (s) => s.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/\s+/g, ' ').trim().toLowerCase();
const baseOf = (p) => String(p).split(/[\\/]/).filter(Boolean).pop();

const cw = new Set(fs.readFileSync(CTSV, 'utf8').split(/\r?\n/).filter((x) => x.trim()).slice(1).map((x) => x.split('\t')[0]));

// 池记录索引
const pool = JSON.parse(fs.readFileSync(POOL, 'utf8')).candidates;
const byKey = new Map();
for (const x of pool) byKey.set(fold(String(x.en || '')), x);

// TBX 已登记键（含中文译名、非 deprecated）
const tbx = fs.readFileSync(TBX, 'utf8');
const hasZh = new Set();
for (const m of tbx.matchAll(/<conceptEntry[^>]*>([\s\S]*?)<\/conceptEntry>/g)) {
  const key = (m[1].match(/<descrip type="key">([^<]+)</) || [])[1];
  const zh = (m[1].match(/<langSec xml:lang="zh-Hans">[\s\S]*?<term>([^<]+)<\/term>/) || [])[1];
  const status = (m[1].match(/<descrip type="status">([^<]+)</) || [])[1];
  if (key && zh && status !== 'deprecated' && /[\u4e00-\u9fff]/.test(zh)) hasZh.add(fold(key));
}

// 已裁键
const judged = new Set();
for (const f of fs.readdirSync(ADJDIR).filter((x) => x.startsWith('adjudication') && x.endsWith('.tsv'))) {
  const L = fs.readFileSync(path.join(ADJDIR, f), 'utf8').split(/\r?\n/).filter((x) => x.trim());
  const h = L[0].split('\t');
  const iK = h.indexOf('key');
  if (iK < 0) continue;
  for (const r of L.slice(1)) {
    const c = r.split('\t');
    if (c[iK]) judged.add(fold(c[iK]));
  }
}

// triage pending → 修 slug 为「首见 c 波件」
const tri = fs.readFileSync(TRIAGE, 'utf8').split(/\r?\n/).filter((x) => x.trim()).slice(1).map((x) => x.split('\t'));
const stats = { pending: 0, dropJudged: 0, dropInTbx: 0, kept: 0, slugFixed: 0, noCW: 0 };
const rows = [];
for (const r of tri) {
  if (r[5] !== 'pending-adjudication') continue;
  stats.pending++;
  const kf = fold(r[1]);
  const x = byKey.get(kf);
  const srcs = (x && x.sources ? x.sources : []).map(baseOf);
  const anchor = srcs.find((s) => cw.has(s));
  if (!anchor) { stats.noCW++; continue; }
  if (r[0] !== anchor) stats.slugFixed++;
  if (judged.has(kf)) { stats.dropJudged++; continue; }
  if (hasZh.has(kf)) { stats.dropInTbx++; continue; }
  rows.push({ slug: anchor, key: r[1], type: r[2], freq: Number(r[3]), files: Number(r[4]) });
}
stats.kept = rows.length;

// 排片：freq 降序 + 轮转
rows.sort((a, b) => b.freq - a.freq || (a.key < b.key ? -1 : 1));
const BATCH_ROWS = SLICES * PER_SLICE;
const batchCount = Math.ceil(rows.length / BATCH_ROWS);
const batches = [];
for (let b = 0; b < batchCount; b++) {
  const chunk = rows.slice(b * BATCH_ROWS, (b + 1) * BATCH_ROWS);
  const slices = Array.from({ length: SLICES }, () => []);
  for (const r of chunk) {
    let t = 0;
    for (let i = 1; i < SLICES; i++) if (slices[i].length < slices[t].length) t = i;
    slices[t].push(r);
  }
  batches.push(slices);
}

const chosen = batches[PICK_BATCH_INDEX] || [];
const head = ['slug', 'key', 'type', 'freq', 'files', 'from_supplement', 'in_main', 'state', 'slice'];
const summary = {
  batch: 'b8',
  source_pending: stats.pending,
  drop_judged: stats.dropJudged,
  drop_in_tbx: stats.dropInTbx,
  kept: stats.kept,
  slug_fixed: stats.slugFixed,
  cap_per_slug: CAP,
  total_batches: batchCount,
  batch_index: PICK_BATCH_INDEX,
  scheduled: chosen.reduce((s, a) => s + a.length, 0),
};
console.log(JSON.stringify(summary, null, 1));

if (!WRITE) { console.log('(dry run; --write 才写出)'); }
else {
  fs.mkdirSync(OUT, { recursive: true });
  for (let i = 0; i < SLICES; i++) {
    const n = i + 1;
    const lines = [head.join('\t')].concat(chosen[i].map((r) => [r.slug, r.key, r.type, r.freq, r.files, 0, 0, 'new', 'sq' + n].join('\t')));
    fs.writeFileSync(path.join(OUT, 'queue-' + n + '.tsv'), lines.join('\n') + '\n', 'utf8');
    const slugs = [...new Set(chosen[i].map((r) => r.slug))].sort();
    fs.writeFileSync(path.join(OUT, 'slugs-' + n + '.txt'), slugs.join('\n') + '\n', 'utf8');
  }
  fs.writeFileSync(path.join(OUT, 'manifest.json'), JSON.stringify(summary, null, 1) + '\n', 'utf8');
  console.log('written state/b8');
}
