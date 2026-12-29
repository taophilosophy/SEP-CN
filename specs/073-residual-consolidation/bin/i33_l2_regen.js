// 重生 pool-l2.tsv（派生视图，随当前池与 persons.tbx 重算）。
// 口径见 specs/073-residual-consolidation/results/pool-l2-report.md：
//   取 tasks/term-pool.json 中 status=new 且 type=person 的候选；
//   列 key／freq／first_source（sources[0]）／recorded（persons.tbx 折叠键命中）；
//   排序 freq 降序、key 升序；折叠键用与 Rust termbase::fold::norm_key 等价的口径。
const fs = require('fs');
const OUT = 'specs/073-residual-consolidation/results/pool-l2.tsv';
const WRITE = process.argv.includes('write');

// norm_key 等价（剥 *、NFD 去组合符、空白归一、casefold）
const normKey = (s) =>
  [...s.replace(/\*/g, '').normalize('NFD').replace(/[\u0300-\u036f]/g, '')]
    .join('')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();

// 折叠特例（与 Rust fold_char 同集）
const FOLD_CHARS = { Ł: 'L', ł: 'l', Ø: 'O', ø: 'o', Đ: 'D', đ: 'd', Æ: 'A', æ: 'a', Œ: 'O', œ: 'o', ß: 'S', Þ: 'T', þ: 't', Ð: 'D', ð: 'd', ı: 'i' };
const foldChars = (s) => [...s].map((c) => FOLD_CHARS[c] ?? c).join('');

const persons = fs.readFileSync('baseline/termbase/persons.tbx', 'utf8');
const pkeys = new Set();
for (const chunk of persons.split(/<conceptEntry/).slice(1)) {
  const key = (chunk.match(/<descrip type="key">([^<]+)</) || [])[1];
  if (key) pkeys.add(normKey(foldChars(key)));
}

const pool = JSON.parse(fs.readFileSync('tasks/term-pool.json', 'utf8'));
// 排序须与 Rust 测试逐字节等价：freq 降序，同 freq 按键的字节序升序（非 localeCompare）。
// localeCompare 会做区域感知排序（"time machine" 早于 "Wed Oct"），与 Rust 的 Ord 不同。
const byBytes = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
const rows = pool.candidates
  .filter((c) => c.status === 'new' && c.type === 'person')
  .map((c) => ({
    key: String(c.en || ''),
    freq: Number(c.freq || 0),
    first: (Array.isArray(c.sources) && c.sources.length ? String(c.sources[0]) : ''),
  }))
  .sort((a, b) => b.freq - a.freq || byBytes(a.key, b.key));

const lines = ['key\tfreq\tfirst_source\trecorded'];
let recorded = 0;
for (const r of rows) {
  const yes = pkeys.has(normKey(foldChars(r.key)));
  if (yes) recorded += 1;
  lines.push(`${r.key}\t${r.freq}\t${r.first}\t${yes ? 'yes' : 'no'}`);
}
console.log(JSON.stringify({ rows: rows.length, recorded, persons_keys: pkeys.size }, null, 1));
if (WRITE) {
  fs.writeFileSync(OUT, lines.join('\n') + '\n', 'utf8');
  console.log('written ' + OUT);
} else {
  console.log('(dry run；加 write 参数才写盘)');
}
