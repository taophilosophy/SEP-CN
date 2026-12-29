// 片段/术语提示器（供 I 组后续批次预筛参考；只出建议，不出裁定）
//
// 用法：node specs/073-residual-consolidation/bin/i_c_fragment_hint.js
//       （批次固定 b8；如需别的批次请改下面的 BATCH 常量并提交）
//
// 安全说明：本脚本不接受任何命令行路径/目录参数，所有读写路径均由字面量常量拼接，
// 且在使用前经 assertWithin() 校验必须落在 <repo>/state/ 之内。
const fs = require('fs');
const path = require('path');

// ── 路径安全 ──────────────────────────────────────────────
function assertWithin(base, candidate) {
  const b = path.resolve(base);
  const c = path.resolve(candidate);
  if (!(c === b || c.startsWith(b + path.sep))) {
    throw new Error('路径越界被拒绝');
  }
  return c;
}

// 仓库根：向上找含 baseline 的目录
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
const STATE = path.join(ROOT, 'state');
const BATCH = 'b8';
const DIR = assertWithin(STATE, path.join(STATE, BATCH));
const TRAIN = assertWithin(path.join(ROOT, 'specs'), path.join(
  ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'adjudication-b7-2026-12-29.tsv',
));

// ── 词法 ──────────────────────────────────────────────────
const STOP = new Set(['the', 'a', 'an', 'of', 'on', 'in', 'to', 'for', 'with', 'by', 'from', 'as', 'at', 'and', 'or', 'but', 'that', 'this', 'these', 'those', 'is', 'are', 'was', 'were', 'be', 'been', 'its', 'it']);

function tokenize(s) {
  return s.toLowerCase().replace(/[.,;:!?()"'’‘`]/g, ' ').split(/\s+/)
    .filter((w) => w && w.length >= 3 && !STOP.has(w));
}

// ── 训练：从 b7 已裁台账取两类特征词 ─────────────────────
function train() {
  const lines = fs.readFileSync(TRAIN, 'utf8').split(/\r?\n/).filter((x) => x.trim()).slice(1);
  const frag = new Map();
  const term = new Map();
  for (const l of lines) {
    const c = l.split('\t');
    const key = c[1];
    const exit = c[7];
    if (!key || !exit) continue;
    if (!['reject_fragment', 'reject_trunc', 'registered'].includes(exit)) continue;
    const bag = exit === 'registered' ? term : frag;
    for (const w of tokenize(key)) bag.set(w, (bag.get(w) || 0) + 1);
  }
  const fragOnly = new Set();
  for (const [w, n] of frag) if ((term.get(w) || 0) === 0 && n >= 2) fragOnly.add(w);
  const termOnly = new Set();
  for (const [w, n] of term) if ((frag.get(w) || 0) === 0 && n >= 2) termOnly.add(w);
  return { fragOnly, termOnly, fragWords: frag.size, termWords: term.size };
}

function hint(key, model) {
  const words = tokenize(key);
  const f = words.filter((w) => model.fragOnly.has(w));
  const t = words.filter((w) => model.termOnly.has(w));
  if (t.length && !f.length) return ['term', `含术语特征词 ${t.join('/')}`];
  if (f.length && !t.length) return ['fragment', `含片段特征词 ${f.join('/')}`];
  if (f.length && t.length) return ['mixed', `片段词 ${f.join('/')}＋术语词 ${t.join('/')}`];
  return ['unknown', '无特征命中，须人判'];
}

// ── 主流程 ───────────────────────────────────────────────
if (!fs.existsSync(DIR)) {
  console.error(`批次目录不存在：state/${BATCH}`);
  process.exit(2);
}

const model = train();
console.log(JSON.stringify({ batch: BATCH, model: { fragWords: model.fragWords, termWords: model.termWords, fragOnly: model.fragOnly.size, termOnly: model.termOnly.size } }, null, 1));

const queueFiles = fs.readdirSync(DIR).filter((f) => /^queue-\d+\.tsv$/.test(f));
const rows = [];
for (const f of queueFiles) {
  const p = assertWithin(DIR, path.join(DIR, f));
  const lines = fs.readFileSync(p, 'utf8').split(/\r?\n/).filter((x) => x.trim()).slice(1);
  for (const l of lines) {
    const c = l.split('\t');
    const [suggest, why] = hint(c[1] || '', model);
    rows.push([c[0] || '', c[1] || '', c[2] || '', c[3] || '', suggest, why]);
  }
}

const dist = {};
for (const r of rows) dist[r[4]] = (dist[r[4]] || 0) + 1;
console.log(JSON.stringify({ rows: rows.length, suggest_dist: dist }, null, 1));

const OUT = assertWithin(DIR, path.join(DIR, 'fragment-hint.tsv'));
fs.writeFileSync(OUT,
  ['slug', 'key', 'type', 'freq', 'suggest', 'why'].concat(rows.map((r) => r.join('\t'))).join('\n') + '\n', 'utf8');
console.log('written state/' + BATCH + '/fragment-hint.tsv');
