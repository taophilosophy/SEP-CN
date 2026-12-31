// 073-I-c 切片合并与写库计划生成（入库版；本地草稿在 script/ 不入库）
//
// 用法：node specs/073-residual-consolidation/bin/i_c_writeplan.js <round> <sq1> ...
//   例：node specs/073-residual-consolidation/bin/i_c_writeplan.js b7 sq1 ... sq7
//
// 职责：
//   1) 合并各片 adjudication → results/az/c/adjudication-<round>-<date>.tsv（8 列＋slice 附列）
//   2) 合并 concepts → concepts-<round>-<date>.tsv（6 列＋slice 附列）
//   3) 由 registered 行生成 writeplan（12 列），按当前 TBX 去重
//   4) 输出 merge_request／person_line／work_line 分项台账
//
// 硬校验（2026-12-29 b7 返工教训，任何一项不过即拒绝生成）：
//   H1 跨片 cap —— 按 slug 汇总 registered 数 > CAP(4) 即拦（原只校验单片，漏跨片超限）
//       语义见 ADR-0145：cap 是**每轮每件**的 registered 名额，超限顺延（deferred），
//       不是撤回；已入库者按 ADR-0144 置 isolate，禁用 withdraw／deprecated。
//   H2 译法同形 —— 新键译法与既有键同形即拦（中文不辨单复数，同译法必撞）
//   H3 单复数孪生 —— 新键的单数/复数形已在库即拦（即使译法不同也须显式判定）；
//      若孪生键与新键**首见 slug 不同**，另标 H4 待人工（b7 教训：primary substance
//      与 primary substances 译法同为「第一实体」，但前者是坎帕内拉的空间义、首见 campanella，
//      后者是亚里士多德义、首见 categories——只看键形与译法都会误判）
//
// 只读；不写 baseline，不调 sep 写命令。
const fs = require('fs');
const path = require('path');

// 仓库根：从本文件向上找含 .git 的目录（兼容 script/ 与 specs/<NNN>/bin/ 两种位置）
function findRoot(start) {
  let p = start;
  for (let i = 0; i < 8; i++) {
    if (fs.existsSync(path.join(p, '.git')) || fs.existsSync(path.join(p, 'baseline'))) return p;
    const up = path.resolve(p, '..');
    if (up === p) break;
    p = up;
  }
  return path.resolve(start, '..');
}
const ROOT = findRoot(__dirname);
const ADIR = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c');
const TBX = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
// 禁硬编码日期（P2-3）：取 `--date YYYY-MM-DD` 或环境变量 SEP_WP_DATE，两者皆缺则拒绝运行。
// 原写死 '2026-12-29' 导致 b8 在 12-30 写库时日期错记一天（审计 §5.6 已列）。
const DATE = (() => {
  const argv = process.argv.slice(2);
  const i = argv.indexOf('--date');
  const eq = argv.find((a) => a.startsWith('--date='));
  const fromArg = i >= 0 ? argv[i + 1] : (eq ? eq.slice('--date='.length) : null);
  const d = fromArg || process.env.SEP_WP_DATE || '';
  if (!/^\d{4}-\d{2}-\d{2}$/.test(d)) {
    console.error('须显式指定日期：`--date YYYY-MM-DD` 或环境变量 SEP_WP_DATE');
    process.exit(2);
  }
  return d;
})();
const CAP = 4;

const fold = (s) => s.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/\s+/g, ' ').trim().toLowerCase();
// H2／H3 的比较口径（P2-2）：剥掉全角／半角括注后再折叠。
// 原整串比较把 `自尊（amour-propre）` 与 `自尊` 判为不同译法而漏检撞形（b8 实测漏两组）。
const stripParen = (s) => s.replace(/（[^（）]*）|\([^()]*\)/g, '').trim();
const foldTrans = (s) => fold(stripParen(s || ''));

function readTsv(p) {
  const text = fs.readFileSync(p, 'utf8');
  const lines = text.split('\n').filter((x) => x.length > 0);
  return { head: lines[0].split('\t'), rows: lines.slice(1).map((l) => l.split('\t')) };
}

function main(round, slices) {
  const adj = [];
  const con = [];
  const per = [];
  const problems = [];
  for (const sq of slices) {
    const d = path.join(ROOT, 'state', round, sq);
    const a = path.join(d, `adjudication-${sq}.tsv`);
    if (!fs.existsSync(a)) { problems.push(`缺 ${a}`); continue; }
    for (const r of readTsv(a).rows) adj.push(r.slice(0, 8).concat([sq]));
    const c = path.join(d, `concepts-${sq}.tsv`);
    if (fs.existsSync(c)) for (const r of readTsv(c).rows) con.push(r.slice(0, 6).concat([sq]));
    const p = path.join(d, `persons-${sq}.tsv`);
    if (fs.existsSync(p)) for (const r of readTsv(p).rows) per.push(r.concat([sq]));
  }
  if (problems.length) { problems.forEach((x) => console.error(x)); process.exit(1); }

  // ── 硬校验 ─────────────────────────────────────────────────────
  const tbx = fs.readFileSync(TBX, 'utf8');
  const tbxKeys = new Set([...tbx.matchAll(/<descrip type="key">([^<]+)<\/descrip>/g)].map((m) => fold(m[1])));
  const ents = [...tbx.matchAll(/<conceptEntry[^>]*>([\s\S]*?)<\/conceptEntry>/g)].map((m) => ({
    key: (m[1].match(/<descrip type="key">([^<]+)</) || [])[1],
    zh: (m[1].match(/<langSec xml:lang="zh-Hans">[\s\S]*?<term>([^<]+)</) || [])[1],
    status: (m[1].match(/<descrip type="status">([^<]+)</) || [])[1],
    first: (m[1].match(/<descrip type="firstOccurrence">([^<]+)</) || [])[1],
  })).filter((e) => e.key && e.zh && e.status !== 'deprecated');

  // H2 索引口径（P2-2）：按「剥括注后折叠」索引已有的中文译法，
  // 使 `自尊（amour-propre）` 与库内 `自尊` 归入同一桶（原整串比较漏检，b8 实测漏两组）。
  const byZh = new Map();
  for (const e of ents) {
    const z = foldTrans(e.zh);
    const arr = byZh.get(z) || [];
    arr.push(e.key);
    byZh.set(z, arr);
  }

  const perSlug = new Map();
  for (const r of adj) if (r[7] === 'registered') perSlug.set(r[0], (perSlug.get(r[0]) || 0) + 1);
  const capViolations = [...perSlug].filter(([, n]) => n > CAP).map(([s, n]) => `${s}: ${n}`);

  const sameZh = [];
  const pluralTwin = [];
  const diffFirst = [];
  const firstOf = new Map(ents.map((e) => [fold(e.key), (e.first || '').trim()]));
  // 已带撞形留痕者豁免（073-D 允许同形异义并存，前提是依据列写明处置说明）。
  // 判据与 term_collision_notes 同源：依据列含「撞形豁免/改定/处置/残余并键」之一。
  const noted = new Set();
  for (const m of tbx.matchAll(/<conceptEntry[^>]*>([\s\S]*?)<\/conceptEntry>/g)) {
    const key = (m[1].match(/<descrip type="key">([^<]+)</) || [])[1];
    const src = (m[1].match(/<descrip type="source">([^<]+)</) || [])[1] || '';
    if (key && /撞形(?:豁免|改定|处置|残余并键)/.test(src)) noted.add(fold(key));
  }
  for (const r of adj) {
    if (r[7] !== 'registered') continue;
    const key = r[1];
    const trans = (r[5] || '').trim();
    const hasNote = /撞形(?:豁免|改定|处置|残余并键)/.test(r[6] || '');
    // H2：译法按「剥括注后折叠」比对（P2-2）。原实现用原串查 byZh 且原串比较，
    // 使 `自尊（amour-propre）` 与库内 `自尊` 既不命中桶、也不被判同形（b8 实测漏两组）。
    const existing = byZh.get(foldTrans(trans)) || [];
    if (
      !hasNote
      && !noted.has(fold(key))
      && existing.length
      && !existing.some((k) => fold(k) === fold(key))
    ) {
      sameZh.push(`${key} → ${trans}（既有：${existing.join(' / ')}）`);
    }
    const fk = fold(key);
    if (fk.endsWith('s') && tbxKeys.has(fk.slice(0, -1))) {
      pluralTwin.push(`${key}（单数形在库）`);
      const mine = r[0].trim();
      const theirs = firstOf.get(fk.slice(0, -1)) || '';
      if (theirs && theirs !== mine) diffFirst.push(`${key}（本片首见 ${mine}）↔ ${fk.slice(0, -1)}（库内首见 ${theirs}）`);
    }
    if (tbxKeys.has(fk + 's')) {
      pluralTwin.push(`${key}（复数形在库）`);
      const mine = r[0].trim();
      const theirs = firstOf.get(fk + 's') || '';
      if (theirs && theirs !== mine) diffFirst.push(`${key}（本片首见 ${mine}）↔ ${fk + 's'}（库内首见 ${theirs}）`);
    }
    // H3 补轴（P2-2）：剥括注后的键形同形（如 `自尊(amour-propre)` 与 `自尊`）。
    // 原实现只比单／复数形，括注变体漏检；此轴只报「剥括注后同形」，仍交人工判语义。
    // 用 `ents`（带原键）而非 `tbxKeys`（已折叠），否则 stripParen 会作用在折叠后的串上。
    const keyBare = fold(stripParen(key));
    if (keyBare.length > 3) {
      const twin = ents.find((e) => fold(e.key) !== fk && fold(stripParen(e.key)) === keyBare);
      if (twin) pluralTwin.push(`${key}（剥括注后与库内 ${twin.key} 同形）`);
    }
  }

  if (capViolations.length || sameZh.length || pluralTwin.length || diffFirst.length) {
    console.error(JSON.stringify({
      BLOCKED: true,
      H1_cap_violations: capViolations,
      H2_same_translation: sameZh.slice(0, 30),
      H3_plural_twin: pluralTwin.slice(0, 30),
      H4_plural_with_different_first: diffFirst.slice(0, 30),
    }, null, 1));
    console.error('writeplan 拒绝生成：先处置上述四项（H1 超限行改判 deferred 顺延下一批（ADR-0145），不得 withdraw／deprecated；H2／H3 并键或改译；H4 须回源看语义，不可按形态直接并）');
    process.exit(1);
  }

  // ── 1) 合并 adjudication ───────────────────────────────────────
  const adjOut = ['slug', 'key', 'type', 'freq', 'grade', 'translation', 'basis', 'exit', 'slice'];
  const adjFile = path.join(ADIR, `adjudication-${round}-${DATE}.tsv`);
  fs.writeFileSync(adjFile, [adjOut.join('\t')].concat(adj.map((r) => r.join('\t'))).join('\n') + '\n', 'utf8');

  // ── 2) 合并 concepts ───────────────────────────────────────────
  const conOut = ['key', 'definition', 'subjectField', 'relatedConcept', 'D_grade', 'anchor', 'slice'];
  const conFile = path.join(ADIR, `concepts-${round}-${DATE}.tsv`);
  fs.writeFileSync(conFile, [conOut.join('\t')].concat(con.map((r) => r.join('\t'))).join('\n') + '\n', 'utf8');

  // ── 3) writeplan ───────────────────────────────────────────────
  const conByKey = new Map();
  for (const r of con) conByKey.set(fold(r[0]), r);
  const wp = ['key', 'source', 'target', 'source_ref', 'date', 'owner', 'section', 'first', 'definition', 'subject_field', 'relation', 'slug'];
  const wpRows = [];
  const rejects = [];
  for (const r of adj) {
    const [slug, key, , , , trans, basis, ex] = r;
    if (ex !== 'registered') continue;
    if (tbxKeys.has(fold(key))) { rejects.push([key, 'already_in_tbx', slug]); continue; }
    const c = conByKey.get(fold(key));
    if (!c) { rejects.push([key, 'missing_concept', slug]); continue; }
    wpRows.push([key, '—', trans, basis, DATE, '术语员', key.trim().charAt(0).toUpperCase(), c[5], c[1], c[2], c[3], slug]);
  }
  const wpFile = path.join(ADIR, `writeplan-${round}-${DATE}.tsv`);
  fs.writeFileSync(wpFile, [wp.join('\t')].concat(wpRows.map((r) => r.join('\t'))).join('\n') + '\n', 'utf8');
  const rejFile = path.join(ADIR, `writeplan-rejects-${round}-${DATE}.tsv`);
  fs.writeFileSync(rejFile, ['key', 'reason', 'slug'].concat(rejects.map((r) => r.join('\t'))).join('\n') + '\n', 'utf8');

  // ── 4) 分项台账 ────────────────────────────────────────────────
  const merges = adj.filter((r) => r[7] === 'merge_request');
  const persons = adj.filter((r) => r[7] === 'person_line');
  const works = adj.filter((r) => r[7] === 'work_line');
  const pick = (r) => [r[0], r[1], r[2], r[3], r[6], r[8]];
  const writes = [
    [`merge-requests-${round}-${DATE}.tsv`, ['slug', 'key', 'type', 'freq', 'basis', 'slice'], merges],
    [`person-line-${round}-${DATE}.tsv`, ['slug', 'key', 'type', 'freq', 'basis', 'slice'], persons],
    [`work-line-${round}-${DATE}.tsv`, ['slug', 'key', 'type', 'freq', 'basis', 'slice'], works],
  ];
  for (const [name, head, rows] of writes) {
    fs.writeFileSync(path.join(ADIR, name), [head.join('\t')].concat(rows.map(pick)).join('\n') + '\n', 'utf8');
  }
  if (per.length) {
    fs.writeFileSync(path.join(ADIR, `persons-${round}-${DATE}.tsv`),
      [['name', 'translation', 'nationality', 'life', 'basis', 'status', 'slice'].join('\t')]
        .concat(per.map((r) => r.join('\t'))).join('\n') + '\n', 'utf8');
  }

  const exits = {};
  for (const r of adj) exits[r[7]] = (exits[r[7]] || 0) + 1;
  console.log(JSON.stringify({
    round, date: DATE,
    adjudicated: adj.length,
    registered: exits.registered || 0,
    writeplan_rows: wpRows.length,
    rejects: rejects.length,
    concepts: con.length,
    persons_rows: per.length,
    exits,
    files: {
      adjudication: path.relative(ROOT, adjFile),
      concepts: path.relative(ROOT, conFile),
      writeplan: path.relative(ROOT, wpFile),
      rejects: path.relative(ROOT, rejFile),
    },
  }, null, 1));
}

// 位置参数：`<round> <sq1> ...`；`--date YYYY-MM-DD` 是选项，须先剔除，
// 否则会被当成 round 后缀进切片目录路径（P2-3 改造引入的坑，2026-12-30 实测）。
const positional = (() => {
  const raw = process.argv.slice(2);
  const out = [];
  for (let i = 0; i < raw.length; i += 1) {
    if (raw[i] === '--date') { i += 1; continue; }
    if (raw[i].startsWith('--date=')) continue;
    out.push(raw[i]);
  }
  return out;
})();
const [round, ...slices] = positional;
if (!round || !slices.length) {
  console.error('usage: node specs/073-residual-consolidation/bin/i_c_writeplan.js <round> <sq1> ... [--date YYYY-MM-DD]');
  process.exit(2);
}
main(round, slices);
