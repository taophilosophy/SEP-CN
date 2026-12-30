// P0-2 存量补齐：把判例表 344 组的规范句写进各成员键（宿主键）的 TBX basis。
//
// 判据（用户 2026-12-30 裁定）：
//   - 「宿主键带即算」：成员是别名时，留痕写在宿主键的 basis 上，不回写别名；
//   - 已带同组留痕者跳过（幂等），不改写既有文字，只在末尾**追加**本组规范句；
//   - 术语（terms.tbx）与人名（persons.tbx）两表都处理；
//   - 追加前先核对：宿主 basis 不得已含另一条与之冲突的撞形句式（同组同出口）；
//     若已有不同日期的同出口留痕则跳过并报告，交人工判。
//
// 安全：路径常量化＋边界自检；不写盘时只出报告；写盘用 `sep termbase set --field source_ref`？
// 不——那会整串覆盖。此处直接改 TBX 文本：只在该记录的 <descrip type="source"> 内容尾部追加，
// 其余字节不变（保持 serialize 幂等，写后跑 termbase check --idempotent 验证）。
//
// 用法：node specs/073-residual-consolidation/bin/p02_backfill_notes.js [write]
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
const TERMS = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
const PERSONS = path.join(ROOT, 'baseline', 'termbase', 'persons.tbx');
const D3 = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'd3-collisions.tsv');
const OUT = path.join(ROOT, 'state', 'p02-backfill-report.tsv');
const WRITE = process.argv.includes('write');

for (const p of [TERMS, PERSONS, D3]) {
  if (!path.resolve(p).startsWith(path.resolve(ROOT) + path.sep)) throw new Error('路径越界');
}

const cleanMember = (s) => s.replace(/\[\s*(?:术语|人名)\s*L\d+\s*\]/g, '').trim();

// 1) 读判例表：组 → {exit, sentence, members[]}
const d3 = fs.readFileSync(D3, 'utf8').split('\n');
const h = d3[0].split('\t');
const iG = h.indexOf('组'), iM = h.indexOf('成员键'), iX = h.indexOf('出口'), iN = h.indexOf('规范句');
if ([iG, iM, iX, iN].some((i) => i < 0)) throw new Error('判例表缺列');
const groups = [];
for (let i = 1; i < d3.length; i += 1) {
  if (!d3[i].trim()) continue;
  const c = d3[i].split('\t');
  const members = (c[iM] || '').split(/[；;]/).map(cleanMember).filter(Boolean);
  if (!members.length) continue;
  groups.push({ group: c[iG], exit: c[iX], sentence: (c[iN] || '').trim(), members });
}

// 2) 建键→宿主键映射（别名归宿主；两表）
const hostOf = new Map(); // lower(member) -> {hostKey, file}
for (const [file, text] of [[TERMS, fs.readFileSync(TERMS, 'utf8')], [PERSONS, fs.readFileSync(PERSONS, 'utf8')]]) {
  for (const chunk of text.split(/<conceptEntry/).slice(1)) {
    const key = (chunk.match(/<descrip type="key">([^<]+)</) || [])[1];
    if (!key) continue;
    const k = key.trim().toLowerCase();
    if (!hostOf.has(k)) hostOf.set(k, { hostKey: key.trim(), file });
    for (const a of chunk.matchAll(/<descrip type="alias">([^<]+)<\/descrip>/g)) {
      for (const one of a[1].split('；').map((x) => x.trim())) {
        const al = one.toLowerCase();
        if (al && !hostOf.has(al)) hostOf.set(al, { hostKey: key.trim(), file, viaAlias: true });
      }
    }
  }
}

// 3) 逐组逐成员判定：宿主 basis 是否已带本组留痕
//    已有判据：basis 含「撞形<exit>」且（含规范句前 12 字 或 含同出口词）
const reads = new Map(); // file -> text
reads.set(TERMS, fs.readFileSync(TERMS, 'utf8'));
reads.set(PERSONS, fs.readFileSync(PERSONS, 'utf8'));

function recordOf(file, hostKey) {
  const text = reads.get(file);
  for (const chunk of text.split(/<conceptEntry/).slice(1)) {
    const key = (chunk.match(/<descrip type="key">([^<]+)</) || [])[1];
    if (!key || key.trim() !== hostKey) continue;
    return chunk;
  }
  return null;
}

const plan = []; // {file, hostKey, group, exit, action, sentence}
let alreadyOk = 0;
let unresolved = 0;
for (const g of groups) {
  const core = g.sentence.replace(/^撞形[^ ]*\s*\d{4}-\d{2}-\d{2}\s*[：:]\s*/, '').slice(0, 12);
  const seenHosts = new Set();
  for (const m of g.members) {
    const rec = hostOf.get(m.toLowerCase());
    if (!rec) { unresolved += 1; console.log(`  ！成员无宿主：${m}（组 ${g.group}）`); continue; }
    const hostId = rec.file + '::' + rec.hostKey;
    if (seenHosts.has(hostId)) continue; // 同组多别名归于同一宿主，只算一次
    seenHosts.add(hostId);
    const chunk = recordOf(rec.file, rec.hostKey);
    if (!chunk) { unresolved += 1; console.log(`  ！宿主记录缺失：${rec.hostKey}`); continue; }
    const src = (chunk.match(/<descrip type="source">([^<]+)</) || [])[1] || '';
    const hasSameExit = new RegExp(`撞形${g.exit}`).test(src);
    const hasThis = hasSameExit && (core ? src.includes(core) : true);
    if (hasThis) { alreadyOk += 1; continue; }
    // 同出口但不同规范句 → 可能冲突，交人工
    if (hasSameExit) {
      unresolved += 1;
      console.log(`  ？同出口异句：${rec.hostKey}（组 ${g.group} ${g.exit}）现有：${src.match(/撞形[^；]{0,50}/)?.[0]}`);
      continue;
    }
    plan.push({ file: rec.file, hostKey: rec.hostKey, group: g.group, exit: g.exit, sentence: g.sentence, viaAlias: !!rec.viaAlias });
  }
}

console.log(JSON.stringify({
  groups: groups.length,
  already_ok: alreadyOk,
  to_append: plan.length,
  unresolved,
}, null, 1));

const report = [['file', 'host_key', 'group', 'exit', 'via_alias', 'sentence'].join('\t')];
for (const p of plan) report.push([path.basename(p.file), p.hostKey, p.group, p.exit, p.viaAlias ? 'alias' : 'key', p.sentence].join('\t'));
fs.writeFileSync(OUT, report.join('\n') + '\n', 'utf8');
console.log(`报告写入 ${path.relative(ROOT, OUT)}`);

if (!WRITE) {
  console.log('(dry run；加 write 参数才回写 TBX)');
} else {
  // 按 file 分组，逐记录在 source 内容尾部追加「；<规范句>」，其余字节不变。
  for (const file of [TERMS, PERSONS]) {
    const todo = plan.filter((p) => p.file === file);
    if (!todo.length) continue;
    let text = reads.get(file);
    for (const p of todo) {
      // 精确定位该记录的 source 标签：以 key 为该记录锚点，取其后第一条 <descrip type="source">…</descrip>
      const anchor = `<descrip type="key">${p.hostKey}</descrip>`;
      const at = text.indexOf(anchor);
      if (at < 0) throw new Error(`未找到锚点 ${p.hostKey}`);
      const srcTag = '<descrip type="source">';
      const s = text.indexOf(srcTag, at);
      if (s < 0) throw new Error(`锚点后无 source：${p.hostKey}`);
      const e = text.indexOf('</descrip>', s);
      if (e < 0) throw new Error(`source 未闭合：${p.hostKey}`);
      const body = text.slice(s + srcTag.length, e);
      if (body.includes(p.sentence)) continue;
      text = text.slice(0, e) + '；' + p.sentence + text.slice(e);
    }
    fs.writeFileSync(file, text, 'utf8');
    console.log(`  ${path.basename(file)}：追加 ${todo.length} 处`);
  }
  console.log('written');
}
