# 070-5 T040 黄金案例 → `sep` 映射（2026-12-02 刷新）

- 用途：Rust 黄金回放的输入契约与比对口径。
- 机器契约：每个案例 `meta.json` 的 `sep_command`（`sep` 子命令 argv，不含 `--json`）＋`expected.json` 的 `stdout_json`；`sep golden --check-map` 把缺 `sep_command` 的案例报红。下表为人工对照。
- 路径：以下命令均在仓库根执行；`sep` 为 `sep-core/target/{debug,release}/sep`。
- 现状：**Rust 回放 31/31 全绿**（2026-12-02，debug 构建约 90 s；证据 `t040-golden-runner.md`）。

## 1 映射表

| 案例 | `sep` 命令 | 备注 |
| ---- | ---- | ---- |
| `catalog_drift` | `sep fetch drift --latest --json` | Python 用 `--json-only`；Rust 统一 envelope |
| `check_academic` | `sep check academic --json` | — |
| `check_academic_strict` | `sep check academic --strict --json` | — |
| `check_catalog` | `sep check catalog --json` | Rust 子命令无 `--gate`，默认即门禁口径；`gates[].detail` 为动态字段 |
| `check_doc_size` | `sep check doc-size --json` | `scanned` 为动态字段 |
| `check_fidelity` | `sep check fidelity --json` | — |
| `check_fidelity_deep` | `sep check fidelity --deep --letter a --limit 10 --json` | — |
| `check_junk` | `sep check junk --json` | `tracked` 为动态字段 |
| `check_math_zh` | `sep check math-zh --json` | — |
| `check_math_zh_en` | `sep check math-zh --json en/a` | — |
| `check_pairs` | `sep check pairs --gate --all --json` | — |
| `check_quotes` | `sep check quotes --json` | `files` 为动态字段 |
| `check_stages` | `sep check stages --json` | `results.[].detail` 为动态字段（064 T060 口径） |
| `check_style` | `sep check style <4 个 path> --connector-scan --json` | path 取 meta 原样 |
| `check_summary` | `sep check summary --json` | 五个统计字段为动态字段 |
| `check_taskfile` | `sep check taskfile --strict --json` | — |
| `check_terms` | `sep check terms --json` | — |
| `check_terms_fixture` | `sep check terms --json --registry tools/golden/fixtures/registry-errors.md` | — |
| `cite_audit` | `sep audit cite --all --json` | — |
| `clean_check` | `sep clean --check --strict --json` | `targets` 为动态字段 |
| `en_integrity` | `sep check en-integrity action habermas digital-art --json` | `ran_at` 为动态字段 |
| `en_source_audit` | `sep check en-source action habermas digital-art --json` | `reports.[].checked_at` 为动态字段 |
| `fetch_all_dryrun` | `sep fetch --all --dry-run --json` | 只计数不抓取 |
| `fetch_audit` | `sep fetch audit --all --no-fix --json` | `ran_at` 为动态字段 |
| `fetch_catalog_parse` | `sep fetch catalog --parse-only html/_catalog/20261128T014744Z-contents.html --json` | — |
| `fetch_entry_parse` | `sep fetch entry --parse-only html/action/index.html --json` | — |
| `grammar_audit` | `sep audit grammar --all --json` | — |
| `logic_audit` | `sep audit logic --all --json` | — |
| `measure_audit` | `sep audit measure --all --json` | — |
| `punct_audit` | `sep audit punct --all --json` | — |
| `register_audit` | `sep audit register --all --json` | — |

## 2 比对口径

1. `sep golden <case>` 以与 CLI 相同的 clap 解析和 `run` 调度执行 `sep_command`（进程内），取 envelope 的 `data` 与 `exit_code`。
2. 进程内调度没有独立进程退出码；`main` 直接以 `envelope.exit_code` 作为进程退出码（clamp 0–255），故比对 `expected.exit_code` ↔ `envelope.exit_code`。
3. 取 `data` 与 `expected.stdout_json`；按 meta `dynamic_fields` 同时剔除（点路径；`a[].b` 表示数组逐项）。
4. `canonical-json`：键序归一后深度相等；浮点按 `float_tolerance`（默认 0）。
5. **不比对 stderr**：Python 工具的进度行属展示层；Rust 的结构化告警进 envelope `warnings`，数据契约由 `data` 承担。`expected.stderr_text` 保留为 Python 录制证据。
6. `timeout` 只能事后判定（超过即红），进程内回放不能中断；正常案例耗时远低于录入值。
7. `compare_mode` 非 `canonical-json` 的案例在 Rust 回放器显式报“未实现”，不静默跳过；`sep_command` 缺项报“未映射”。

## 3 动态字段的既有裁定

| 案例 | 动态字段 | 依据 |
| ---- | ---- | ---- |
| `check_stages` | `results.[].detail` | 064 T060：“`code／name／ok` 与 `total/passed/failed` 相等；新增点号细节文本不逐字对齐” |
| `check_catalog` | `gates[].detail` | 064 T061：“`detail` 文本不逐字对齐；`ok` 与数值／列表字段为契约” |

其余 `dynamic_fields` 为时间戳、扫描计数等录制时易变字段，逐案见 `meta.json`。

## 4 运行方式

```bash
cd sep-core && cargo build
./target/debug/sep golden --list --json        # 列案例与映射状态
./target/debug/sep golden --check-map --json   # 缺 sep_command 即红
./target/debug/sep golden fetch_entry_parse --json
./target/debug/sep golden --all --json         # 31 例全量回放（T060）
```

`cargo test` 覆盖回放器的比较语义与 `--list`／`--check-map`／单案例冒烟；全量 31 例依赖工作区内容，作为 T060 的显式门运行，不进每次 `cargo test`。
