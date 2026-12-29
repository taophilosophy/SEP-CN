// P1-1 清理孤儿概念行（2026-12-30）
//
// 两类：
//   A. 键名指向已不存在于 TBX 的旧键（并键后被并入者）：若存续键已有概念行则删除旧行，
//      否则把旧行键名改为存续键（内容不变）。
//   B. 非数据行（markdown 分隔行等）被误当概念行写入：直接删除。
//
// 存续键映射由 TBX 的 `<descrip type="alias">` 现取，不硬编码。
// 安全：不接受路径参数，路径全为仓库根 + 常量，含边界自检。
//
// 用法：node specs/073-residual-consolidation/bin/i_c_concepts_orphan_clean.js [--write]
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
const TBX = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
const CONCEPTS = path.join(ROOT, 'baseline', 'term-concepts.md');
const WRITE = process.argv.includes('--write');

for (const p of [TBX, CONCEPTS]) {
  if (!path.resolve(p).startsWith(path.resolve(ROOT) + path.sep)) throw new Error('路径越界');
}

// TBX：现存键 + 别名 → 存续键
const tbx = fs.readFileSync(TBX, 'utf8');
const chunks = tbx.split('<conceptEntry').slice(1);
const liveKeys = new Set();
const aliasTo = new Map();
for (const c of chunks) {
  const status = (c.match(/<descrip type="status">([^<]+)</) || [])[1] || '';
  if (status === 'deprecated') continue;
  const key = (c.match(/<descrip type="key">([^<]+)</) || [])[1];
  if (!key) continue;
  liveKeys.add(key.trim().toLowerCase());
  for (const a of c.matchAll(/<descrip type="alias">([^<]+)<\/descrip>/g)) {
    for (const one of a[1].split('；').map((x) => x.trim())) {
      if (one) aliasTo.set(one.toLowerCase(), key.trim());
    }
  }
}

const lines = fs.readFileSync(CONCEPTS, 'utf8').split('\n');

// 第一遍：找出存活（TBX 现存）键的概念行，供「已有则删除旧行」判定
const existingLive = new Set();
for (const l of lines) {
  if (!l.startsWith('|')) continue;
  const cells = l.replace(/^\|/, '').replace(/\|$/, '').split('|').map((c) => c.trim());
  if (cells.length < 2 || !cells[0] || cells[0] === '键') continue;
  if (liveKeys.has(cells[0].toLowerCase())) existingLive.add(cells[0].toLowerCase());
}

const out = [];
const actions = { deletedNonData: 0, renamed: 0, deletedDup: 0, keptOk: 0 };
const details = [];

for (const l of lines) {
  if (!l.startsWith('|')) { out.push(l); continue; }
  const cells = l.replace(/^\|/, '').replace(/\|$/, '').split('|').map((c) => c.trim());
  if (cells.length < 2 || !cells[0]) { out.push(l); continue; }

  // B 类：非数据行（首格全为 - : 或空格）
  if ([...cells[0]].every((ch) => '-: '.includes(ch))) {
    actions.deletedNonData++;
    details.push(['non-data', cells[0]]);
    continue;
  }
  if (cells[0] === '键') { out.push(l); continue; }

  const k = cells[0].toLowerCase();
  if (liveKeys.has(k)) { actions.keptOk++; out.push(l); continue; }

  // A 类：孤儿
  const target = aliasTo.get(k);
  if (!target) { out.push(l); continue; } // 无映射，保留待人工判
  if (existingLive.has(target.toLowerCase())) {
    actions.deletedDup++;
    details.push(['dup-deleted', cells[0], target]);
    continue; // 存续键已有概念行，删旧行
  }
  cells[0] = target;
  actions.renamed++;
  details.push(['renamed', cells[0] === target ? target : target, target]);
  out.push('| ' + cells.join(' | ') + ' |');
}

console.log(JSON.stringify({ actions, renamed_or_deleted: details.length }, null, 1));
for (const d of details) console.log('  ' + d.join(' → '));

if (WRITE) {
  fs.writeFileSync(CONCEPTS, out.join('\n'), 'utf8');
  console.log('written');
}
