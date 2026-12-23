# A2.7 证据：term_harvest 五路／多语种提取引擎迁 Rust＋parity

- 日期：2026-12-05
- 范围：`term_harvest` 提取引擎、缓存、`termhood_ok` 守卫、`check terms --docs` 定点
- 状态：完成（A2.7）；全库 parity 0 差异

## 实现

- `sep-core/src/termbase/harvest.rs`：多语种提取主实现；命令 `sep termbase harvest`。
- 路线与 Python 版一致：斜体／引语／-ism／高频短语／人名序列／阿位专名／主题词／非拉丁文字（阿拉伯／希腊／希伯来／西里尔／天城体／汉字）／罗马化外语重分类。
- 守卫：`crate::term_hood::termhood_ok`（280 例夹具 `tests/fixtures/termhood-cases.json` 全等）。
- 缓存：`specs/008-terminology-campaign/results/harvest-cache/<letter>.<slug>[.<base>].json`；键为 `counts／forms／types`。
- 写回：默认干跑（不写候选池）；`--write` 才写 `tasks/term-pool.json`。`--refresh` 重算缓存，`--docs` 定向抽取，`--letter` 字母批。

## 全库 parity

```bash
# Python oracle（temp cache/pool，不写主树）
python tools/term_harvest.py --corpus en --cache <tmp>/pycache --pool <tmp>/py-pool.json
# Rust
./sep-core/target/debug/sep.exe termbase harvest --refresh --corpus en \
  --cache <tmp>/rscache-final2 --pool <tmp>/rs-pool-final2.json
```

对比结果（2026-12-05）：

```text
files py=2420  rs=2420  only_py=0  only_rs=0  deep_diff=0
counts／forms／types 逐文件深度相等
```

- 差异收敛过程：短语滑窗 3-gram 拼接、Python `\b` 词字符（组合符不算、Nd/No/Nl 算）、点号文件主 slug、阿拉伯语尾部连字符回溯等；最终 0 差异。
- 试金石 4 件：`a/abduction`、`a/abduction.peirce`（点号）、`p/presocratics`、`g/goedel-incompleteness.sup1`（点号）均深度相等。

## `check terms --docs` 定点

```bash
./sep-core/target/debug/sep.exe check terms --docs zh/a/abduction.md --json
python tools/check_terms.py --docs zh/a/abduction.md
```

- Rust：`misses=13 ripples=0`，退出 0（仅告警）。
- Python：`定点核销：1 个文档，13 处疑似缺译法（仅告警）`，13 条同文。
- `--ledger <path>` 可选写 JSON 判读台账；A3.2／A2.9 可据此把 `mandatory_backfill` 改指 Rust。

## 对 I 组的意义

- `sep termbase harvest` 可被 I 组直接调用；输入为 `en/` 全量（含点号 545 件）。
- 缓存完整（2,420 件，2026-12-05）；`relations --all` 匿名段由此获得 1,889 件覆盖。
- 默认不写池，避免并行会话误写；写库批次须显式 `--write`。

## 单测／静态检查

- `cargo test --locked --lib`：328 passed。
- `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`：绿。
