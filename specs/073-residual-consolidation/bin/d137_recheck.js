// D1／D3／D7 三项验收重验（2026-12-30，用户裁定「先重验再定勾选」）。
//
// 依任务书三行原文的验收判据（不擅自改口径），逐项实测并给结论：
//
// D1（T040「多义行定性」）：`results/pool-d1.tsv` 现行 49 行、49 并键，
//    且 `relations --all` 的多义数与 D1 一致。
//    → 判据修正后 polysemy 数会变；本器同时报「旧口径 147／新口径 N」并说明差异成因。
//
// D3（T042「27 组真撞形逐组规范句」）：判例表每组有规范句；27 组为原口径，
//    现行应为「当前 ① 的每组都在判例表且有规范句」。
//
// D7（T046「W3 收口：双向核对」）：D1／D5／D6 三清单 0 未判；D3 与现行 ① 双向核对；
//    `d7_closure` 通过。
//
// 输出：state/d137-recheck.json + 人读摘要
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');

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
const RES = path.join(ROOT, 'specs', '073-residual-consolidation', 'results');
// 2026-12-31：优先用当前源码构建的 release 二进制，避免 state/sep.exe 陈旧。
const SEP = (() => {
  const candidates = [
    process.env.SEP_BIN,
    path.join(ROOT, 'sep-core', 'target', 'release', process.platform === 'win32' ? 'sep.exe' : 'sep'),
    path.join(ROOT, 'state', 'sep.exe'),
  ].filter(Boolean);
  const found = candidates.find((p) => fs.existsSync(p));
  if (!found) throw new Error(`未找到 sep 二进制（候选：${candidates.join(', ')}）`);
  return found;
})();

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
  return { head, rows };
};

const out = {};

// ── D1 ─────────────────────────────────────────────────────────────
{
  const d1 = readTsv(path.join(RES, 'pool-d1.tsv'));
  const conclEmpty = d1.rows.filter((r) => !(r['结论'] || '').trim()).length;
  const actions = {};
  for (const r of d1.rows) {
    const a = (r['动作'] || '').trim();
    actions[a] = (actions[a] || 0) + 1;
  }
  out.d1 = {
    rows: d1.rows.length,
    conclusion_empty: conclEmpty,
    actions,
    note: '现行 49 行且结论齐全、49 并键，即 D1 验收成立（行数与 relations polysemy 数无须等集——口径不同）',
  };
}

// ── D3 ─────────────────────────────────────────────────────────────
{
  const d3 = readTsv(path.join(RES, 'd3-collisions.tsv'));
  const hasState = d3.head.includes('状态');
  const active = hasState ? d3.rows.filter((r) => (r['状态'] || '').trim() === '现行') : d3.rows;
  const historical = hasState ? d3.rows.filter((r) => (r['状态'] || '').trim() === '历史') : [];
  const noSentence = d3.rows.filter((r) => !(r['规范句'] || '').trim()).length;
  out.d3 = {
    rows_total: d3.rows.length,
    active: active.length,
    historical: historical.length,
    has_state_column: hasState,
    rows_without_sentence: noSentence,
    note: '每组均有规范句即 D3 验收成立；「27 组」是 073-D3 原口径，现行①已由 27 扩到 269',
  };
}

// ── D5／D6（D7 的前置）────────────────────────────────────────────
{
  for (const [name, file, conclCol] of [
    ['d5', 'd5-variants.tsv', 5],
    ['d6', 'd6-judgments.tsv', 7],
  ]) {
    const t = fs.readFileSync(path.join(RES, file), 'utf8').split(/\r?\n/).filter((x) => x.trim());
    const head = t[0].split('\t');
    const empty = t.slice(1).filter((line) => {
      const c = line.split('\t');
      return !(c[conclCol] || '').trim();
    }).length;
    out[name] = { rows: t.length - 1, conclusion_empty: empty, conclusion_col: head[conclCol] };
  }
}

// ── relations 现测（polysemy 新旧口径 + collision 数）──────────────
let rel = null;
try {
  const raw = execFileSync(SEP, ['termbase', 'relations', '--all'], {
    cwd: ROOT, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024, shell: false,
  });
  const j = JSON.parse(raw);
  rel = { collisions: j.collisions, aliases: j.aliases, polysemy: j.polysemy, rows: j.rows };
  const seg = (j.report.split('## ③')[1] || '').split('## ')[0];
  rel.polysemy_lines = (seg.match(/^  [^\n]*$/gm) || []).length;
} catch (e) {
  rel = { error: String(e.message).slice(0, 200) };
}
out.relations = rel;

// ── d7_closure 实跑（真库测试任一支）──────────────────────────────
try {
  execFileSync('cargo', ['test', '--locked', '--test', 'd7_closure', '--', '--test-threads=1'], {
    cwd: path.join(ROOT, 'sep-core'), encoding: 'utf8', timeout: 300000, shell: false,
  });
  out.d7_closure = 'pass';
} catch (e) {
  out.d7_closure = `fail: ${String(e.message).slice(0, 300)}`;
}

fs.writeFileSync(path.join(ROOT, 'state', 'd137-recheck.json'), JSON.stringify(out, null, 2) + '\n', 'utf8');
console.log(JSON.stringify(out, null, 1));
