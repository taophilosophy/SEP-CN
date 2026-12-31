// P0-2 存量补齐执行器（180 条真无痕宿主）。
//
// 纪律（rules/05 批量改写）：
//   ① 写回前置门：待补清单必须由 p02-blank 判据现算（不读陈旧文件），且每条宿主在 TBX 唯一命中；
//   ② 幂等：宿主 basis 已含该组规范句者跳过；重跑第二次应为 0 变更；
//   ③ 逐行身份追踪：每条改动记 文件／宿主键／追加前 basis 的 SHA-1 前 8 位／追加后长度增量；
//   ④ 只追加不改写：在 basis 文本尾部加「；<规范句>」，其余字节零改动（保持序列化幂等）；
//   ⑤ 写后自检：termbase check --idempotent、render --check、sep check terms。
//
// 已停用归档（089 SEP-036 / 2026-12-31）：禁止执行写入或复制到别处运行。
// 写库请走 Rust `sep termbase`（校验、转义、锁与原子写由内核负责）；原用法仅作历史记录。
// 用法（已停用）：node specs/073-residual-consolidation/bin/p02_apply_blank.js [write]
if (require.main === module) {
  console.error('p02_apply_blank.js 已停用归档（SEP-036）：禁止执行；请改用 Rust `sep termbase`。');
  process.exit(2);
}
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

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
const FILES = [
  path.join(ROOT, 'baseline', 'termbase', 'terms.tbx'),
  path.join(ROOT, 'baseline', 'termbase', 'persons.tbx'),
];
const D3 = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'd3-collisions.tsv');
const LOG = path.join(ROOT, 'state', 'p02-apply-log.tsv');
const WRITE = process.argv.includes('write');

for (const p of [...FILES, D3]) {
  if (!path.resolve(p).startsWith(path.resolve(ROOT) + path.sep)) throw new Error('路径越界');
}

const REC_NEW = /撞形(?:豁免|改定|处置|残余并键)/;
const REC_OLD = /(?:（|，|,)\s*\d{4}-\d{2}-\d{2}\)?\s*撞形处置|撞形(?:批\s*B\d\s*已[并与]|[^，。；|]{0,6}已并)/;
const SEM = /同形异|同名异|同概念异|同语异|异人|同人异键|同人异|同著作异|见同键行|按条目语境|不合并|保留原文|保留英文|保留拉丁|保留梵文|保留希伯来|异书|异域|异角色|异源/;
const SRC_TAG = '<descrip type="source">';
const cleanMember = (s) => s.replace(/\[\s*(?:术语|人名)\s*L\d+\s*\]/g, '').trim();
const sha8 = (s) => crypto.createHash('sha1').update(s, 'utf8').digest('hex').slice(0, 8);

// 现算待补清单（不读旧文件）
const d3 = fs.readFileSync(D3, 'utf8').split('\n');
const h = d3[0].split('\t');
const iG = h.indexOf('组'), iM = h.indexOf('成员键'), iX = h.indexOf('出口'), iN = h.indexOf('规范句');
if ([iG, iM, iX, iN].some((i) => i < 0)) throw new Error('判例表缺列');

const hostIndex = new Map(); // lower(member) -> {file, key}
const texts = new Map();
for (const f of FILES) {
  const text = fs.readFileSync(f, 'utf8');
  texts.set(f, text);
  for (const chunk of text.split(/<conceptEntry/).slice(1)) {
    const key = (chunk.match(/<descrip type="key">([^<]+)</) || [])[1];
    if (!key) continue;
    const k = key.trim().toLowerCase();
    if (!hostIndex.has(k)) hostIndex.set(k, { file: f, key: key.trim() });
    for (const a of chunk.matchAll(/<descrip type="alias">([^<]+)<\/descrip>/g)) {
      for (const one of a[1].split('；').map((x) => x.trim())) {
        const al = one.toLowerCase();
        if (al && !hostIndex.has(al)) hostIndex.set(al, { file: f, key: key.trim(), viaAlias: true });
      }
    }
  }
}

// 收集待补：宿主 + 组规范句（同宿主同组只补一次）
const todo = [];
const seen = new Set();
for (let i = 1; i < d3.length; i += 1) {
  if (!d3[i].trim()) continue;
  const c = d3[i].split('\t');
  if (!(c[iN] || '').trim()) continue;
  const perGroup = new Set();
  for (const m of (c[iM] || '').split(/[；;]/).map(cleanMember).filter(Boolean)) {
    const hit = hostIndex.get(m.toLowerCase());
    if (!hit) continue;
    const id = hit.file + '::' + hit.key;
    if (perGroup.has(id)) continue;
    perGroup.add(id);
    const src = recordBasis(texts.get(hit.file), hit.key);
    if (src === null) throw new Error(`宿主未唯一命中：${hit.key}`);
    if (REC_NEW.test(src) || REC_OLD.test(src) || SEM.test(src)) continue; // 已表达
    const key2 = id + '::' + c[iG];
    if (seen.has(key2)) continue;
    seen.add(key2);
    todo.push({ file: hit.file, key: hit.key, group: c[iG], exit: c[iX], sentence: c[iN].trim(), before: src });
  }
}

console.log(JSON.stringify({ to_apply: todo.length }, null, 1));

// 逐文件替换：对每条待补，定位 <descrip type="key">KEY</descrip> 后的第一条 source 标签，尾部追加。
const log = [['file', 'host_key', 'group', 'exit', 'basis_sha8_before', 'added_chars'].join('\t')];
let applied = 0;
for (const f of FILES) {
  let text = texts.get(f);
  const mine = todo.filter((t) => t.file === f);
  if (!mine.length) continue;
  // 从后往前改，避免偏移错位
  const positions = [];
  for (const t of mine) {
    const anchor = `<descrip type="key">${t.key}</descrip>`;
    const at = text.indexOf(anchor);
    if (at < 0) throw new Error(`锚点缺失：${t.key}`);
    if (text.indexOf(anchor, at + 1) >= 0) throw new Error(`锚点重复（宿主非唯一）：${t.key}`);
    const s = text.indexOf(SRC_TAG, at);
    const e = text.indexOf('</descrip>', s);
    if (s < 0 || e < 0) throw new Error(`source 定位失败：${t.key}`);
    positions.push({ ...t, s, e });
  }
  positions.sort((a, b) => b.e - a.e);
  for (const p of positions) {
    const body = text.slice(p.s + SRC_TAG.length, p.e);
    if (body.includes(p.sentence)) continue; // 幂等
    if (REC_NEW.test(body) || REC_OLD.test(body) || SEM.test(body)) continue; // 双保险
    const addition = '；' + p.sentence;
    text = text.slice(0, p.e) + addition + text.slice(p.e);
    log.push([path.basename(f), p.key, p.group, p.exit, sha8(p.before), addition.length].join('\t'));
    applied += 1;
  }
  texts.set(f, text);
}

console.log(JSON.stringify({ applied }, null, 1));
if (WRITE) {
  for (const f of FILES) fs.writeFileSync(f, texts.get(f), 'utf8');
  fs.writeFileSync(LOG, log.join('\n') + '\n', 'utf8');
  console.log('written; 日志 state/p02-apply-log.tsv');
} else {
  console.log('(dry run；加 write 参数才写盘)');
}

/// 取某键记录的 source（basis）文本；键非唯一则报错交上层。
function recordBasis(text, key) {
  const anchor = `<descrip type="key">${key}</descrip>`;
  const at = text.indexOf(anchor);
  if (at < 0) return null;
  const srcTag = '<descrip type="source">';
  const s = text.indexOf(srcTag, at);
  const e = text.indexOf('</descrip>', s);
  if (s < 0 || e < 0) return null;
  return text.slice(s + srcTag.length, e);
}
