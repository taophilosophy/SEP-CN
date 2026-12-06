# B 组全量复核（独立复算）

- 日期：2026-12-06
- 范围：073-B（B1–B5），对应 069 T028、T031–T037、T041–T050、T081–T105、T051–T053。
- 方法：**对事实源复算**，不以 B 组自撰报告为判据；静态断言逐项跑，动态命令重跑并比对输出；数字现查。
- 基点：HEAD `51a1b8fc2`；B 组提交全部在 `origin/main`（`origin/main..main` 为 0）；B 组文件工作树干净；同树另有并行会话 70 个未提交改动（复核时区分）。

## 1 静态面（36 项：35 PASS，1 FAIL 已修）

| 组 | 检查 | 结果 |
| ---- | ---- | ---- |
| B1 | 四个 Python 文件 `git ls-files` 为空 | PASS |
| B1 | `git grep term_tbx`（排除 specs／ADR／zh）为空 | **FAIL → 已修**：`sep-core/README.md` 映射表仍写 `tools/term_tbx.py`；改为“Python 版已于 T028，2026-12-05 删除”，复检为空 |
| B1 | `check_v2` 首项为 `rust termbase tbx --check` | PASS |
| B1 | `pyproject.toml` 无 `defusedxml` | PASS |
| B1 | `rules/03`（T028 删除）、`rules/10`（`sep termbase tbx`）同步 | PASS |
| B2 | `writers.tsv` 147 行；active 唯一 `term_flow.py` | PASS |
| B2 | `term_flow` 实写拒绝（`return 3`＋归档只读文案） | PASS |
| B3 | ADR-0117／0119 在位且入索引 | PASS |
| B3 | `rust.yml` termbase 作业（`check-md`＋G13 `en-patches --strict`） | PASS |
| B3 | `check_all` OPTIONAL parity 两项；`format.yml` 生成物注释 | PASS |
| B4 | `standards/` 9 文件在位；`baseline.tsv` 19 条、A8／E11 | PASS |
| B4 | `traceability.md` 57 行（FR36＋NFR21） | PASS |
| B4 | `en-errata/manifest.json` 580 条、id 580 唯一 | PASS |
| B4 | 人名 profile、两支 RNG、patches／errata schema、m8 五报告在位 | PASS |
| B4 | 069 tasks 的 T081–T105 全部 `[x]`（含 T086／T105 不适用） | PASS |

## 2 动态面（对事实源重跑）

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| T104 | `termbase check --inventory／--limits`（正例）＋临时 rogue 反例 | 正例 exit 0；反例 exit **1** |
| T087 | `termbase export --style dca --check`＋两次 `--out` | `deterministic=true`、`field_equivalent=true`；两次 SHA-256 全等 |
| T089 | `repair`／`rebuild` `--dry-run` | 均 exit 0，字段正确 |
| T084 | `RAYON_NUM_THREADS=1/4/8` 跑 check／render | check 三档 1 个唯一 md5；render 三档 1 个唯一 md5 |
| T085 | `git grep "unsafe {"`＋forbid／lints | 0 命中；`#![forbid(unsafe_code)]` 1 处；`unsafe_code="forbid"` 1 处 |
| T090／T103 | `cargo test --test proptest_termbase --test proptest_merkle` | 4 passed（32.58 s）＋3 passed（6.65 s），各 10k 例 |
| T102 | `merkle build --dir baseline/termbase` → `verify`；临时目录改单文件 | `root_ok=true`；改 `b.txt` 后 `first_diff=…/b.txt` |
| T091 | lxml 复跑 2 正 3 反 | `consistent_all=true`（RNG 与 Rust 结论全一致） |
| B5 | `check_all` | 27 门 **26 绿**；唯一红“判据登记表一致性”（ST5，触发项为并行会话 70 个未提交文件） |
| B5 | `spec_index --check`／归档／库文件 | 一致；m1–m9＋standards 齐；库文件与 `*.tmp` 0 |

## 3 差异与处置

1. **`sep-core/README.md` 残留 `term_tbx`**：T028 要求仅剩 ADR／specs／zh 历史引用；已修，`git grep` 复检为空。
2. **门禁唯一红项**：`check_stages` ST5“marks 源文件零改写”检测到并行会话未提交的 T／q 源文件；B 组文件不涉，其提交后即绿。
3. 3 项 C2 过渡豁免（logic／register／punct audit parity）已在 `test_rust_parity.py` 以 `skip` 显式登记，非静默通过。

## 4 结论

- B1–B4：静态与动态复算 **全部通过**（1 处文档残留已修）；B4 的 25 项均有事实源支撑。
- B5：T051／T052／T053 执行面齐全；复跑 27 门 26 绿，唯一红项归因并行会话未提交文件。
- 复核未发现 B 组自撰报告与事实源不符之处；计数（147／19／57／580／9,242 等）均现查复现。
