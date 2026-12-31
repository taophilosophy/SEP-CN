// P1-3 polysemy 归类器（用户 2026-12-30 裁定：polysemy 是发现器，非 D1 的等集）。
//
// 口径：polysemy 每一行须归入三类之一——
//   ① `in_d1`    已在 D1（现行多义 49 条）清单内；
//   ② `collision` 已有撞形留痕（该中文主形的多个义在 `d3-collisions.tsv` 里有规范句）；
//   ③ `pending`   待裁：既不在 D1、也无撞形留痕——须逐条列出，交人审。
//
// 说明：polysemy 检的是「同一**英文键**对应 ≥2 个中文译法」（trans 列有分号）；
// D1 检的是「已审定的**一词多义**条目」（键 → 多义，带语境证）。两者视角不同：
// polysemy 是机器发现（可能是同形异义、也可能是译法未统一），D1 是人审结论册。
// 故 128 条不等于「128 个错误」，而是「128 条待分类线索」。本器只做归类，不做裁定。
//
// 输出：state/p13-classification.tsv（key／target／forms／class／reason③）
//
// 用法：node specs/073-residual-consolidation/bin/p13_classify_polysemy.js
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
const ROOT = path.resolve(repoRoot(__dirname));
const REL = path.join(ROOT, 'state', 'relations-full.tsv');
const D1 = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'pool-d1.tsv');
const D3 = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'd3-collisions.tsv');
const ADJ = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c', 'p13-adjudication-2026-12-31.tsv');
const OUT = path.join(ROOT, 'state', 'p13-classification.tsv');

for (const p of [REL, D1, D3, ADJ]) {
  if (!path.resolve(p).startsWith(ROOT + path.sep)) throw new Error(`路径越界：${p}`);
}

const readTsv = (file) => {
  const text = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  const head = text[0].split('\t');
  const rows = [];
  for (let i = 1; i < text.length; i += 1) {
    if (!text[i].trim()) continue;
    const cells = text[i].split('\t');
    const row = { _line: i + 1 };
    head.forEach((h, k) => { row[h] = cells[k] ?? ''; });
    rows.push(row);
  }
  return { head, rows };
};

// ① D1 键（含按 / 、 拆分）
const d1 = readTsv(D1);
const d1keys = new Set();
for (const r of d1.rows) {
  const k = (r['键'] || '').trim();
  if (!k) continue;
  d1keys.add(k.toLowerCase());
  for (const part of k.split(/[\/／、]/)) if (part.trim()) d1keys.add(part.trim().toLowerCase());
}

// ② 撞形留痕：判例表所有「现行」组的形
const d3 = readTsv(D3);
const collided = new Set();
for (const r of d3.rows) {
  if ((r['状态'] || '').trim() !== '现行') continue;
  const form = (r['撞形'] || '').trim();
  if (form) collided.add(form);
}

// ③ polysemy 各行归类
const rel = readTsv(REL);
const poly = rel.rows.filter((r) => (r['section'] || '').trim() === 'polysemy');
const adj = new Map();
for (const r of readTsv(ADJ).rows) {
  const k = (r['key'] || '').trim();
  if (k) adj.set(k, { cls: (r['proposed_class'] || '').trim(), reason: (r['reason'] || '').trim() });
}
const stats = { total: poly.length, in_d1: 0, collision: 0, adjudicated: 0, pending: 0 };
const out = [['key', 'target', 'class', 'note'].join('\t')];
const pending = [];
for (const r of poly) {
  const key = (r['key'] || '').trim();
  const target = (r['target'] || '').trim();
  const forms = (r['forms'] || '').trim();
  let cls;
  let note;
  if (d1keys.has(key.toLowerCase())) {
    cls = 'in_d1';
    note = '已在 D1 现行多义清单';
    stats.in_d1 += 1;
  } else if (adj.has(key)) {
    const a = adj.get(key);
    cls = a.cls;
    note = `已裁（2026-12-31）：${a.reason}`;
    stats.adjudicated += 1;
  } else {
    // 撞形留痕判据：polysemy 的 `forms`（主形集合）里任一形出现在判例表现行组的「撞形」列。
    // 注：`target` 是「译法1；译法2」组合串，不是主形；`forms` 才是与判例表同口径的主形集合
    //（2026-12-30 修正：原误用 target 比对，得 collision=0 的假结果）。
    const hit = forms
      .split(/[／\/、；;]/)
      .map((x) => x.trim())
      .filter(Boolean)
      .find((f) => collided.has(f));
    if (hit) {
      cls = 'collision';
      note = `主形「${hit}」在判例表有撞形规范句`;
      stats.collision += 1;
    } else {
      cls = 'pending';
      note = '既不在 D1 也无撞形留痕——须人审（可能为译法未统一或同形异义）';
      stats.pending += 1;
      pending.push({ key, target, forms });
    }
  }
  out.push([key, target, cls, note].join('\t'));
}
fs.writeFileSync(OUT, out.join('\n') + '\n', 'utf8');

console.log(JSON.stringify(stats, null, 1));
console.log(`分类表写入 ${path.relative(ROOT, OUT)}`);
console.log('\n=== pending 前 20（须人审）===');
for (const p of pending.slice(0, 20)) console.log(`  ${p.key} → ${p.target}`);
if (pending.length > 20) console.log(`  …共 ${pending.length} 条`);
