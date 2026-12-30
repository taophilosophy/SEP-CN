// P1-4 判例表重构：加「状态」「撞形源键」「撞形源数」三列，`成员数` 改名 `登记键数`。
//
// 依据（用户 2026-12-30 逐条裁定）：
//   ① 加「状态」列：`现行`（该形仍在 relations --all ① 内）／`历史`（已并键或不再撞形）；
//      判例表作判例档案保留历史组，但 d7_closure 与任务书只校验 `现行` 行。
//   ② 加「撞形源键」列：该组最初的撞形全部键（含已并键／已分离的旧键）；
//   ③ 加「撞形源数」列：撞形源键的实数；
//   ④ `成员数` 改名 `登记键数`：该形目前的登记键数，允许 1（单一形）。
//
// 数据来源（不臆造）：
//   · 状态：与 `state/relations-all.tsv`（relations --all ① 的 269 个形）比对；
//   · 撞形源键：优先取该形在 TBX 中的全部同形键（按 zh 译法比对）；若库内只剩 1 键，
//     回落到「成员键」原值，并在备注标「单一形（已分离）」，不臆补已消失的键名；
//   · 登记键数：成员键分号计数。
//
// 幂等：已含「状态」列则按新表头重算（本脚本始终以「旧 8 列」源数据为输入，
// 故对已重构的表只读不写，避免二次插入）。
//
// 用法：node specs/073-residual-consolidation/bin/p14_remake_table.js [write]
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
const D3 = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'd3-collisions.tsv');
const REL = path.join(ROOT, 'state', 'relations-all.tsv');
const TERMS = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
const PERSONS = path.join(ROOT, 'baseline', 'termbase', 'persons.tbx');
const OUT = path.join(ROOT, 'state', 'p14-remake-preview.tsv');
const WRITE = process.argv.includes('write');

for (const p of [D3, REL, TERMS, PERSONS]) {
  if (!path.resolve(p).startsWith(ROOT + path.sep)) throw new Error(`路径越界：${p}`);
}

// 现行形集合（relations --all ①）
const cur = new Set();
if (fs.existsSync(REL)) {
  const rel = fs.readFileSync(REL, 'utf8').split('\n');
  for (let i = 1; i < rel.length; i += 1) {
    if (!rel[i].trim()) continue;
    const c = rel[i].split('\t');
    if ((c[0] || '').trim() === 'collision' && c[1]) cur.add(c[1].trim());
  }
} else {
  throw new Error(`缺 ${path.relative(ROOT, REL)}：先跑 sep termbase relations --all 并导形列`);
}

// 库内「中文译法 → 键列表」
const byZh = new Map();
for (const file of [TERMS, PERSONS]) {
  const text = fs.readFileSync(file, 'utf8');
  for (const chunk of text.split('<conceptEntry').slice(1)) {
    const key = (chunk.match(/<descrip type="key">([^<]+)</) || [])[1];
    const zh = (chunk.match(/<langSec xml:lang="zh-Hans">[\s\S]*?<term>([^<]+)</) || [])[1];
    if (!key || !zh) continue;
    const t = zh.trim();
    if (!byZh.has(t)) byZh.set(t, []);
    byZh.get(t).push(key.trim());
  }
}

const lines = fs.readFileSync(D3, 'utf8').split('\n');
const oldHead = lines[0].split('\t');
if (oldHead.includes('状态')) {
  throw new Error('判例表已重构（含「状态」列）；本脚本须以旧 8 列源数据为输入，请勿重跑');
}
const idx = (name) => {
  const i = oldHead.indexOf(name);
  if (i < 0) throw new Error(`判例表缺「${name}」列`);
  return i;
};
const I = {
  组: idx('组'), 撞形: idx('撞形'), 成员键: idx('成员键'), 成员数: idx('成员数'),
  出口: idx('出口'), 规范句: idx('规范句'), 落地: idx('落地'), 备注: idx('备注'),
};

const newHead = ['组', '撞形', '状态', '成员键', '登记键数', '撞形源键', '撞形源数', '出口', '规范句', '落地', '备注'];
const stats = { 现行: 0, 历史: 0, src_expanded: 0, src_fallback: 0, rows: 0 };
const rows = [];
for (let i = 1; i < lines.length; i += 1) {
  if (!lines[i].trim()) continue;
  const c = lines[i].split('\t');
  const form = (c[I.撞形] || '').trim();
  const members = (c[I.成员键] || '').split(/[；;]/).map((x) => x.trim()).filter(Boolean);
  const status = cur.has(form) ? '现行' : '历史';

  const inLib = (byZh.get(form) || []).slice();
  let srcKeys = inLib;
  let note = (c[I.备注] || '').trim();
  if (srcKeys.length > members.length && srcKeys.length > 1) {
    stats.src_expanded += 1;
  } else {
    srcKeys = members;
    if (members.length <= 1) {
      stats.src_fallback += 1;
      note = note ? `${note}；单一形（已分离）` : '单一形（已分离）';
    }
  }
  stats[status] += 1;
  stats.rows += 1;

  const cells = [
    c[I.组], form, status, c[I.成员键], String(members.length),
    srcKeys.join('；'), String(srcKeys.length),
    c[I.出口], c[I.规范句] ?? '', c[I.落地] ?? '', note,
  ];
  rows.push(cells.join('\t'));
}

const out = [newHead.join('\t'), ...rows].join('\n') + '\n';
fs.writeFileSync(OUT, out, 'utf8');
console.log(JSON.stringify(stats, null, 1));
console.log(`预览写入 ${path.relative(ROOT, OUT)}`);
if (WRITE) {
  fs.writeFileSync(D3, out, 'utf8');
  console.log('已写入判例表');
} else {
  console.log('(dry run；加 write 参数才回写判例表)');
}
