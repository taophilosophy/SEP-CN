# 070-5 T040 黄金案例 → `sep` 映射（2026-12-01）

- 用途：Rust 黄金 runner 的输入契约；每条给出 `sep` 等价命令与比对口径。
- 现状：31 件案例全部 `canonical-json`；Python 期望在 `expected.json.stdout_json`，Rust `--json` 输出为 envelope，**比对取 envelope 的 `data` 字段**，退出码取 envelope 的 `exit_code`（与进程退出码一并核对）。
- 路径：以下命令均在仓库根执行；`sep` 为 `sep-core/target/{debug,release}/sep`。

## 1 映射表

| 案例 | `sep` 命令 | 备注 |
| ---- | ---- | ---- |
| `catalog_drift` | `sep fetch drift --latest --json` | Python 用 `--json-only`；Rust 统一 envelope |
| `check_academic` | `sep check academic --json` | — |
| `check_academic_strict` | `sep check academic --strict --json` | — |
| `check_catalog` | `sep check catalog --json` | Rust 子命令无 `--gate`，默认即门禁口径 |
| `check_doc_size` | `sep check doc-size --json` | 当前期望已过期（见 §3） |
| `check_fidelity` | `sep check fidelity --json` | — |
| `check_fidelity_deep` | `sep check fidelity --deep --letter a --limit 10 --json` | — |
| `check_junk` | `sep check junk --json` | — |
| `check_math_zh` | `sep check math-zh --json` | — |
| `check_math_zh_en` | `sep check math-zh --json en/a` | — |
| `check_pairs` | `sep check pairs --gate --all --json` | — |
| `check_quotes` | `sep check quotes --json` | — |
| `check_stages` | `sep check stages --json` | 当前因工作区脏而红（见 §3） |
| `check_style` | `sep check style <4 个 path> --connector-scan --json` | path 取 meta 原样 |
| `check_summary` | `sep check summary --json` | — |
| `check_taskfile` | `sep check taskfile --strict --json` | — |
| `check_terms` | `sep check terms --json` | — |
| `check_terms_fixture` | `sep check terms --json --registry tools/golden/fixtures/registry-errors.md` | — |
| `cite_audit` | `sep audit cite --all --json` | — |
| `clean_check` | `sep clean --check --strict --json` | — |
| `en_integrity` | `sep check en-integrity action habermas digital-art --json` | — |
| `en_source_audit` | `sep check en-source --json action habermas digital-art` | — |
| `fetch_all_dryrun` | `sep fetch --all --dry-run --json` | 只计数不抓取 |
| `fetch_audit` | `sep fetch audit --all --no-fix --json` | — |
| `fetch_catalog_parse` | `sep fetch catalog --parse-only html/_catalog/20261128T014744Z-contents.html --json` | — |
| `fetch_entry_parse` | `sep fetch entry --parse-only html/action/index.html --json` | — |
| `grammar_audit` | `sep audit grammar --all --json` | — |
| `logic_audit` | `sep audit logic --all --json` | — |
| `measure_audit` | `sep audit measure --all --json` | — |
| `punct_audit` | `sep audit punct --all --json` | — |
| `register_audit` | `sep audit register --all --json` | — |

## 2 比对口径

1. 运行 `sep`，记录进程退出码与 stdout。
2. 解析 stdout 为 JSON；缺 `data`／`exit_code` 即判 runner 契约错误。
3. 取 `data` 与 `expected.stdout_json`；按 meta `dynamic_fields` 同时剔除（点路径；`a[].b` 表示数组逐项）。
4. `canonical-json`：键序归一后深度相等；浮点按 `float_tolerance`（默认 0）。
5. `expected.stderr_text` 非空时才比对 stderr；Rust 的告警走 envelope `warnings`，不混入 stderr。
6. 退出码：进程退出码＝`expected.exit_code`，且 envelope `exit_code` 与之一致。

## 3 当前已知红

| 案例 | 原因 | 处置 |
| ---- | ---- | ---- |
| `check_doc_size` | `rules/04-translation-workflow.md` 30,789 字节 > 30,720（070-1 未提交改动）；期望录制于旧树（scanned 964） | 等 070-1 压回限内并提交后重录 |
| `check_stages` | ST5 按 `git status` 判“源文件零改写”，当前工作区有多组未提交改动 | 各组提交后应自愈；不重录 |

## 4 迁移顺序

1. 先接 `sep check` 15 例（已全部有 Rust 实现）。
2. 再接 `sep audit` 6 例、`clean` 1 例。
3. 最后接 `sep fetch` 5 例；`fetch_catalog_parse`／`fetch_entry_parse` 依赖 `--parse-only` 输出与 Python 完全同形，须逐件对照。
4. runner 以 `cargo test` 集成或独立 `sep-golden` 均可；未映射案例必须显式列“未迁移”，不得静默跳过。
