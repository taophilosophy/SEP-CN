// b8 概念行补写：从 b8 概念台账取出缺失项，追加到 baseline/term-concepts.md
//
// 安全：不接受路径参数；三条路径全部为仓库根 + 常量片段，含边界自检。
// 用法：node specs/073-residual-consolidation/bin/i_c_concepts_backfill_b8.js [--write]
const fs = require('fs');
const path = require('path');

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
const LEDGER = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'concepts-b8-2026-12-29.tsv');
const TARGET = path.join(ROOT, 'baseline', 'term-concepts.md');
const MISSING = path.join(ROOT, 'state', 'b8', 'concept-missing.txt');
const WRITE = process.argv.includes('--write');

for (const p of [LEDGER, TARGET, MISSING]) {
  if (!path.resolve(p).startsWith(path.resolve(ROOT) + path.sep)) throw new Error('路径越界');
}

// 台账：key / definition / subjectField / relatedConcept / D_grade / anchor
const ledger = fs.readFileSync(LEDGER, 'utf8').split(/\r?\n/).filter((x) => x.trim()).slice(1).map((x) => x.split('\t'));
const byKey = {};
for (const r of ledger) byKey[r[0].trim().toLowerCase()] = r;

const target = fs.readFileSync(TARGET, 'utf8');
const existing = new Set();
for (const line of target.split('\n')) {
  if (!line.startsWith('|')) continue;
  const cells = line.replace(/^\|/, '').replace(/\|$/, '').split('|').map((c) => c.trim());
  if (cells.length >= 2) existing.add(cells[0].toLowerCase());
}

const missing = fs.readFileSync(MISSING, 'utf8').split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
const rows = [];
const unresolved = [];
for (const m of missing) {
  if (existing.has(m.toLowerCase())) continue;
  const r = byKey[m.toLowerCase()];
  if (!r) { unresolved.push(m); continue; }
  rows.push([m, r[1], r[2], r[3], r[4], r[5]]);
}

console.log(JSON.stringify({ missing: missing.length, to_add: rows.length, unresolved }, null, 1));

if (WRITE && rows.length) {
  fs.writeFileSync(TARGET, target.replace(/\n+$/, '\n') + rows.map((r) => '| ' + r.join(' | ') + ' |').join('\n') + '\n', 'utf8');
  console.log('appended', rows.length);
}
