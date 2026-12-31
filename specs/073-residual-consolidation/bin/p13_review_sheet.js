// P1-3 待审清单明细：为逐条人审准备材料（只读，不裁定）。
//
// 每条给出：键、全部译法、首现、库内该键的记录（译法与首现）、以及「结构提示」：
//   · compound   键名含 `/`／`&`／`;` 或括号并列 → 多为并列型假阳（一个键多并列译名）
//   · one_key    库内该键只有 1 条记录且译法串含分号 → 该记录自身写了多译法
//   · multi_row  库内该键有 ≥2 条记录 → 真可能是分行多义
// 输出 TSV 供人读；不写判例表、不改 TBX。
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
const CLS = path.join(ROOT, 'state', 'p13-classification.tsv');
const TERMS = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
const PERSONS = path.join(ROOT, 'baseline', 'termbase', 'persons.tbx');
const OUT = path.join(ROOT, 'state', 'p13-review-sheet.tsv');

for (const p of [REL, CLS, TERMS, PERSONS]) {
  if (!path.resolve(p).startsWith(ROOT + path.sep)) throw new Error(`路径越界：${p}`);
}

const readTsv = (file) => {
  const text = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  const head = text[0].split('\t');
  const rows = [];
  for (let i = 1; i < text.length; i += 1) {
    if (!text[i].trim()) continue;
    const cells = text[i].split('\t');
    const row = {};
    head.forEach((h, k) => { row[h] = cells[k] ?? ''; });
    rows.push(row);
  }
  return rows;
};

// 库内「键 → [{译法, 首现, 状态}]」
const lib = new Map();
for (const file of [TERMS, PERSONS]) {
  const text = fs.readFileSync(file, 'utf8');
  for (const chunk of text.split('<conceptEntry').slice(1)) {
    const key = (chunk.match(/<descrip type="key">([^<]+)</) || [])[1];
    const zh = (chunk.match(/<langSec xml:lang="zh-Hans">[\s\S]*?<term>([^<]+)</) || [])[1];
    const st = (chunk.match(/<descrip type="status">([^<]+)</) || [])[1] || '';
    const first = (chunk.match(/<descrip type="firstOccurrence">([^<]+)</) || [])[1] || '';
    if (!key) continue;
    const k = key.trim().toLowerCase();
    if (!lib.has(k)) lib.set(k, []);
    lib.get(k).push({ zh: (zh || '').trim(), status: st.trim(), first: first.trim() });
  }
}

const rel = readTsv(REL);
const cls = new Map(readTsv(CLS).map((r) => [r.key, r]));
const out = [['key', 'target', 'forms', 'struct_hint', 'lib_rows', 'lib_zh', 'lib_first'].join('\t')];
let compound = 0;
let oneKey = 0;
let multiRow = 0;
let noLib = 0;
for (const r of rel) {
  if ((r.section || '').trim() !== 'polysemy') continue;
  const c = cls.get(r.key);
  if (!c || (c.class || '').trim() !== 'pending') continue;
  const key = (r.key || '').trim();
  const target = (r.target || '').trim();
  const forms = (r.forms || '').trim();

  const isCompound = /[\/／&;；]/.test(key) || /\([^)]*\/[^)]*\)/.test(key);
  const rows = lib.get(key.toLowerCase()) || [];
  let hint;
  if (isCompound) { hint = 'compound'; compound += 1; }
  else if (rows.length >= 2) { hint = 'multi_row'; multiRow += 1; }
  else if (rows.length === 1) { hint = 'one_key'; oneKey += 1; }
  else { hint = 'no_lib'; noLib += 1; }

  out.push([
    key, target, forms, hint,
    String(rows.length),
    rows.map((x) => x.zh).join('｜'),
    rows.map((x) => x.first || '—').join('｜'),
  ].join('\t'));
}
fs.writeFileSync(OUT, out.join('\n') + '\n', 'utf8');
console.log(JSON.stringify({ pending: out.length - 1, compound, one_key: oneKey, multi_row: multiRow, no_lib: noLib }, null, 1));
console.log(`审阅表写入 ${path.relative(ROOT, OUT)}`);

// 分类抽样
for (const hint of ['compound', 'multi_row', 'one_key', 'no_lib']) {
  const lines = out.slice(1).filter((l) => l.split('\t')[3] === hint);
  if (!lines.length) continue;
  console.log(`\n=== ${hint}（${lines.length} 条）前 6 ===`);
  for (const l of lines.slice(0, 6)) {
    const c = l.split('\t');
    console.log(`  ${c[0]} → ${c[1].slice(0, 45)}  [lib ${c[4]} 行: ${c[5].slice(0, 40)}]`);
  }
}
