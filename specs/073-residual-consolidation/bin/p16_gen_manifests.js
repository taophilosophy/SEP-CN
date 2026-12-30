// P1-6 补 6 批 manifest（b3–b8 大轮回扫，12-29/30）。
//
// 依据：审计发现 12-29／12-30 写库批的契约 manifest 0 件（tasks/manifests/ 无匹配），
// 而 checkpoint 引用了它们。本脚本由既有产物**重放生成**，不重新裁定：
//   输入：results/az/c/adjudication-b<N>-*.tsv（裁定台账）
//   输出：tasks/manifests/<日期>-azc-b<N>-rescan.json
//
// 安全：目标文件名由本脚本的批次常量拼出（不接受外部输入），写前做边界自检与
// basename 白名单校验（`^\d{4}-\d{2}-\d{2}-azc-b\d+-rescan\.json$`）。
//
// 幂等：目标文件已存在则跳过（不覆盖人工修正）。dry run 只报数。
//
// 用法：node specs/073-residual-consolidation/bin/p16_gen_manifests.js [write]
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
const ADIR = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c');
const MDIR = path.join(ROOT, 'tasks', 'manifests');
const WRITE = process.argv.includes('write');

// 边界自检：所有读写路径必须落在仓库根内。
for (const p of [ADIR, MDIR]) {
  const abs = path.resolve(p);
  if (!abs.startsWith(ROOT + path.sep)) throw new Error(`路径越界：${abs}`);
}
// 目标文件名白名单（由批次常量拼出，仍显式校验一次）。
const NAME_OK = /^\d{4}-\d{2}-\d{2}-azc-b\d+-rescan\.json$/;

// 各批的台账文件名与生成日期（台账为准；b7/b8 跨日到 12-30）
// 台账名同为常量字面量，不接受外部输入。
const BATCHES = [
  { n: 3, adj: 'adjudication-b3.tsv', date: '2026-12-29' },
  { n: 4, adj: 'adjudication-b4-2026-12-29.tsv', date: '2026-12-29' },
  { n: 5, adj: 'adjudication-b5-2026-12-29.tsv', date: '2026-12-29' },
  { n: 6, adj: 'adjudication-b6-2026-12-29.tsv', date: '2026-12-29' },
  { n: 7, adj: 'adjudication-b7-2026-12-29.tsv', date: '2026-12-30' },
  { n: 8, adj: 'adjudication-b8-2026-12-29.tsv', date: '2026-12-30' },
];

const readTsv = (file) => {
  const text = fs.readFileSync(file, 'utf8').split(/\r?\n/).filter((x) => x.trim());
  const head = text[0].split('\t');
  return text.slice(1).map((line) => {
    const cells = line.split('\t');
    const row = {};
    head.forEach((h, i) => { row[h] = cells[i] ?? ''; });
    return row;
  });
};

const summary = [];
for (const b of BATCHES) {
  const adjPath = path.join(ADIR, b.adj);
  const outName = `${b.date}-azc-b${b.n}-rescan.json`;
  if (!NAME_OK.test(outName)) throw new Error(`目标文件名不合白名单：${outName}`);
  if (!fs.existsSync(adjPath)) { summary.push({ batch: b.n, skipped: '台账缺失' }); continue; }
  const rows = readTsv(adjPath);

  const newTerms = [];
  const mappedExisting = [];
  const person = [];
  const work = [];
  for (const r of rows) {
    const exit = (r.exit || '').trim();
    const key = (r.key || '').trim();
    if (!key) continue;
    if (exit === 'registered') {
      newTerms.push({
        key,
        source: '—',
        source_lang: '',
        target: (r.translation || '').trim(),
        basis: (r.basis || '').trim(),
        first: (r.slug || '').trim(),
        grade: (r.grade || '').trim(),
        pool_key: key,
      });
    } else if (exit === 'merge_request') {
      mappedExisting.push({ key, note: (r.basis || '').trim(), first: (r.slug || '').trim() });
    } else if (exit === 'person_line') {
      person.push({ name: key, first: (r.slug || '').trim(), note: (r.basis || '').trim() });
    } else if (exit === 'work_line') {
      work.push({ title: key, first: (r.slug || '').trim(), note: (r.basis || '').trim() });
    }
  }

  const exits = {};
  for (const r of rows) {
    const e = (r.exit || '').trim();
    exits[e] = (exits[e] || 0) + 1;
  }

  const doc = {
    wave: 'I-c',
    batch: `b${b.n}`,
    date: b.date,
    owner: '术语员',
    kind: `073-I-c AZ 遍历 b${b.n} 轮回扫裁定 → TBX 写库（rescan）`,
    regenerated: '2026-12-30',
    regenerated_by: 'specs/073-residual-consolidation/bin/p16_gen_manifests.js',
    note: '本 manifest 由裁定台账重放生成（P1-6 补登），非写库当时原件；出口分布见 exits。',
    adjudicated: rows.length,
    exits,
    new_terms: newTerms,
    mapped_existing: mappedExisting,
    person,
    work,
    pool: [],
  };

  const outPath = path.join(MDIR, outName);
  if (!path.resolve(outPath).startsWith(path.resolve(MDIR) + path.sep)) throw new Error('目标越界');
  const exists = fs.existsSync(outPath);
  summary.push({
    batch: b.n, file: outName, exists,
    adjudicated: rows.length, new_terms: newTerms.length,
    mapped_existing: mappedExisting.length, person: person.length, work: work.length,
  });
  if (WRITE && !exists) fs.writeFileSync(outPath, JSON.stringify(doc, null, 2) + '\n', 'utf8');
}

console.log(JSON.stringify(summary, null, 1));
console.log(WRITE ? 'written（已存在的文件跳过）' : '(dry run；加 write 参数才写盘)');
