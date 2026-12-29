// P0-4 池状态回写（ADR-0144 决策 2 的落地）。
//
// 依据：`i-az-sweep.md` §5 第 2 步「三源对账」与 §10.1「入队者 0 未判」——
// 已登记键若池仍标 new／rejected，会被 triage 反复算作待裁，四本账脱钩。
//
// 三种回写形态（按原 status 分流）：
//   new                → published@<date>
//   rejected:<理由>    → superseded:rejected ＋ prior_status（原判全文）＋ superseded_by（裁定标识）
//   published@<date>   → 跳过（幂等）
//   superseded:*       → 跳过（幂等）
//   held:*             → 跳过并报告（held 是「待核」，不属本步范围）
//
// 身份判据（只在真为同一候选时才动）：
//   ① 折叠同形（NFD 去组合符＋空白归一＋casefold，与 Rust `norm_key` 等价）；
//   ② 键或别名实存于 TBX 现行条目（并键后旧键以别名存活）；
//   ③ **来源条目重叠**：台账 slug 与池 sources 的 basename（去 `.supplement` 等后缀）有交集。
//      ③ 是防误匹配的守卫——仅凭①会把来源完全不同的同形候选一并改写。
//
// 安全：不接受路径参数；全部路径由仓库根 + 常量构成，含边界自检；写盘前先出差异表。
// 池文件为单行紧凑 JSON（25.9 MB），必须 `JSON.stringify(pool)` 无缩进回写。
//
// 用法：node specs/073-residual-consolidation/bin/i_c_pool_writeback.js [write]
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
const POOL = path.join(ROOT, 'tasks', 'term-pool.json');
const TBX = path.join(ROOT, 'baseline', 'termbase', 'terms.tbx');
const ADIR = path.join(ROOT, 'specs', '073-residual-consolidation', 'results', 'az', 'c');
const OUTDIR = path.join(ROOT, 'state');
const WRITE = process.argv.includes('write');
// 禁硬编码日期（P2-3）：取 `--date YYYY-MM-DD` 或 `SEP_WRITEBACK_DATE`，两者皆缺则拒绝运行。
const argDate = (() => {
  const i = process.argv.indexOf('--date');
  return i >= 0 ? process.argv[i + 1] : null;
})();
const DATE = argDate || process.env.SEP_WRITEBACK_DATE || '';
if (!/^\d{4}-\d{2}-\d{2}$/.test(DATE)) {
  throw new Error('须显式指定回写日期：`--date YYYY-MM-DD` 或环境变量 SEP_WRITEBACK_DATE');
}
const BY = `published@${DATE}（073-I registered 回写）`;

for (const p of [POOL, TBX, ADIR]) {
  if (!path.resolve(p).startsWith(path.resolve(ROOT) + path.sep)) throw new Error('路径越界');
}

const fold = (s) => s.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/\s+/g, ' ').trim().toLowerCase();
// 来源条目 basename：去目录前缀与 `.supplement`／`.s1` 等子件后缀，与台账 slug 同粒度。
const basename = (s) => {
  const t = String(s).split(/[\\/]/);
  return t[t.length - 1].toLowerCase().replace(/\..*$/, '');
};

// 1) TBX 现存键与别名
const tbx = fs.readFileSync(TBX, 'utf8');
const live = new Set();
const alias = new Set();
for (const c of tbx.split('<conceptEntry').slice(1)) {
  const status = (c.match(/<descrip type="status">([^<]+)</) || [])[1] || '';
  if (status === 'deprecated') continue;
  const k = (c.match(/<descrip type="key">([^<]+)</) || [])[1];
  if (k) live.add(fold(k));
  for (const a of c.matchAll(/<descrip type="alias">([^<]+)<\/descrip>/g)) {
    for (const one of a[1].split('；').map((x) => x.trim())) if (one) alias.add(fold(one));
  }
}

// 2) 全部裁定文件里的 registered 键（附带台账 slug，供来源重叠判据）
const registered = new Map(); // foldkey -> Set(slug basename)
for (const f of fs.readdirSync(ADIR).filter((x) => x.startsWith('adjudication') && x.endsWith('.tsv'))) {
  const lines = fs.readFileSync(path.join(ADIR, f), 'utf8').split(/\r?\n/).filter((x) => x.trim());
  const head = lines[0].split('\t');
  const iExit = head.indexOf('exit');
  const iKey = head.indexOf('key');
  const iSlug = head.indexOf('slug');
  if (iExit < 0 || iKey < 0) continue;
  for (const r of lines.slice(1)) {
    const c = r.split('\t');
    if (c[iExit] !== 'registered' || !c[iKey]) continue;
    const fk = fold(c[iKey]);
    if (!registered.has(fk)) registered.set(fk, new Set());
    if (iSlug >= 0 && c[iSlug]) registered.get(fk).add(basename(c[iSlug]));
  }
}

// 3) 分类池中待回写者
const pool = JSON.parse(fs.readFileSync(POOL, 'utf8'));
const plan = { publish: [], supersede: [], already: [], held: [], noOverlap: [], unreachable: [] };
for (const rec of pool.candidates) {
  const fk = fold(String(rec.en || ''));
  if (!registered.has(fk)) continue;
  if (!(live.has(fk) || alias.has(fk))) { plan.unreachable.push(rec.en); continue; }
  const srcSlugs = new Set((rec.sources || []).map(basename));
  if (![...registered.get(fk)].some((s) => srcSlugs.has(s))) { plan.noOverlap.push(rec.en); continue; }
  const st = String(rec.status || '');
  if (st.startsWith('published@') || st.startsWith('superseded')) { plan.already.push(rec.en); continue; }
  if (st.startsWith('held')) { plan.held.push(rec.en); continue; }
  if (st === 'new') { plan.publish.push(rec.en); continue; }
  if (st.startsWith('rejected')) { plan.supersede.push([rec.en, st]); continue; }
  plan.held.push(`${rec.en}（未知 status：${st}）`);
}

const summary = {
  registered_keys: registered.size,
  pool_candidates: pool.candidates.length,
  publish: plan.publish.length,
  supersede: plan.supersede.length,
  already: plan.already.length,
  held: plan.held.length,
  no_overlap_skipped: plan.noOverlap.length,
  unreachable_in_tbx: plan.unreachable.length,
  date: DATE,
};
console.log(JSON.stringify(summary, null, 1));
if (plan.noOverlap.length) console.log('来源不重叠（跳过，防误匹配）：' + plan.noOverlap.join('、'));
if (plan.unreachable.length) console.log('TBX 不可达（仅 deprecated 或缺失）：' + plan.unreachable.join('、'));
if (plan.held.length) console.log('未处置：' + plan.held.join('、'));

// 差异表：先写盘供人工复核
fs.mkdirSync(OUTDIR, { recursive: true });
const diffPath = path.join(OUTDIR, 'pool-writeback-diff.tsv');
const rows = [['en', 'status_before', 'action', 'status_after', 'prior_status', 'superseded_by'].join('\t')];
for (const en of plan.publish) rows.push([en, 'new', 'publish', `published@${DATE}`, '—', '—'].join('\t'));
for (const [en, st] of plan.supersede) {
  rows.push([en, st, 'supersede', 'superseded:rejected', st, BY].join('\t'));
}
fs.writeFileSync(diffPath, rows.join('\n') + '\n', 'utf8');
console.log(`diff written ${path.relative(ROOT, diffPath)}`);

if (!WRITE) {
  console.log('(dry run；加 write 参数才回写)');
} else {
  let n = 0;
  for (const rec of pool.candidates) {
    const fk = fold(String(rec.en || ''));
    if (!registered.has(fk)) continue;
    if (!(live.has(fk) || alias.has(fk))) continue;
    const srcSlugs = new Set((rec.sources || []).map(basename));
    if (![...registered.get(fk)].some((s) => srcSlugs.has(s))) continue;
    const st = String(rec.status || '');
    if (st.startsWith('published@') || st.startsWith('superseded') || st.startsWith('held')) continue;
    if (st === 'new') {
      rec.status = `published@${DATE}（073-I registered 回写）`;
      n += 1;
    } else if (st.startsWith('rejected')) {
      rec.prior_status = st;
      rec.superseded_by = BY;
      rec.status = 'superseded:rejected';
      n += 1;
    }
  }
  // 池文件为单行紧凑 JSON。必须按紧凑格式回写，否则缩进会炸成百万行 diff；
  // 与 `termbase flow` 的 py_compact 序列化风格一致。
  fs.writeFileSync(POOL, JSON.stringify(pool), 'utf8');
  console.log('writeback done:', n);
}
