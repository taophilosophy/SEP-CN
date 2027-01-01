# sep-core：Rust 稳态判据内核

064 R2（T040–T043）。二进制名 `sep`；Python 工具链已清零（ADR-0126），未迁移／数据缺失命令显式返回非零退出码。T064 C1 起 `sep-core` 是根 workspace 成员。

## 构建

```bash
cargo build --release --locked   # 产物在 sep-core/target/release/sep（Windows: sep.exe）
cargo test --locked
cargo deny --locked --config ../deny.toml check
```

工具链由根 `rust-toolchain.toml` 声明为滚动 stable（Q5 裁 C；不承诺 MSRV，release 记录 `rustc -V`）；锁文件在根 `Cargo.lock`；**禁止 unsafe**：crate 级 `#![forbid(unsafe_code)]`＋根 `Cargo.toml [workspace.lints.rust] unsafe_code = "forbid"`＋CI `cargo clippy -- -D warnings -D unsafe_code`，任何 unsafe 即编译／CI 失败。

**Windows 工具链（ADR-0134，2026-12-26）**：一律 **LLVM 原生**——目标 `x86_64-pc-windows-gnullvm`，rustup 默认 host `x86_64-pc-windows-gnullvm`（`rustup set default-host x86_64-pc-windows-gnullvm`），链接器与 C／C++ 编译用 [llvm-mingw](https://github.com/mstorsjo/llvm-mingw) 的 `x86_64-w64-mingw32-clang`（clang 驱动 + lld），其 `bin` 需在 `PATH` 中。**不使用 MSVC 工具链，不引入 GNU 工具**（不装 gcc／binutils／MSYS2；llvm-mingw 的 gcc／ar 等名字均为 LLVM 工具别名）。`.cargo/config.toml` 已固定 linker、`-Wl,/Brepro` 与 `CC/CXX/AR_x86_64_pc_windows_gnullvm`；`deny.toml` targets 为 gnullvm。

**并发默认（用户 2026-11-30 全局要求）**：能并发的并发、能多线程的多线程。独立工作单元（文件、词条、闸门、检查轴）用 rayon 索引并行并保持原序；网络 I/O 用 tokio multi-thread；固定正则与只读登记表用 `LazyLock` 预编译／预加载，热循环禁止 `Regex::new`。并行化不得改变输出集合与顺序（Python parity 为准）。性能数字见 `specs/064-flow-spec-audit/results/t065-bench.json`。

## 输出契约（T041）

```json
{
  "tool": "sep",
  "command": "check.doc-size",
  "ok": true,
  "exit_code": 0,
  "warnings": [{"level": "warn", "code": "W_X", "message": "…"}],
  "errors": [],
  "data": {}
}
```

| 退出码 | 语义 |
| ---- | ---- |
| 0 | 成功 |
| 1 | 判据违例（硬失败） |
| 2 | 输入缺失（A12 禁静默兜底） |
| 3 | 数据／实现错误（含未迁移命令） |

告警只进 `warnings`，不改变退出码；`errors` 非空即 `ok=false`。

## Python ↔ sep 映射（逐项迁移后更新）

| sep 命令 | Python 基线 | 迁移批次 | 黄金案例 |
| ---- | ---- | ---- | ---- |
| `sep check doc-size` | `tools/check_doc_size.py` | R3（T050） | `tools/golden/cases/check_doc_size` |
| `sep check junk` | `tools/check_junk.py` | R3（T051） | `tools/golden/cases/check_junk` |
| `sep check quotes` | `tools/check_quotes.py` | R3（T052） | `tools/golden/cases/check_quotes` |
| `sep clean` | `tools/clean.py` | R3（T053） | `tools/golden/cases/clean_check` |
| `sep check stages` | `tools/check_stages.py` | R4（T060） | `tools/golden/cases/check_stages` |
| `sep check catalog` | `tools/check_catalog_network.py` | R4（T061） | `tools/golden/cases/check_catalog` |
| `sep check pairs` | `tools/check_pairs.py` | R4（T062） | `tools/golden/cases/check_pairs` |
| `sep check summary` | `tools/check_summary.py` | R4（T063） | `tools/golden/cases/check_summary` |
| `sep check taskfile` | `tools/check_taskfile_invariant.py` | R4（T064） | `tools/golden/cases/check_taskfile` |
| `sep check --all` | 上述八门并行编排 | R4（T065） | `specs/064-flow-spec-audit/results/t065-bench.json` |
| `sep check termbase-parity` | 本地可选 TBX parity（073-B3 T048；不入 `--list-gates`／CI 矩阵） | 069 WP-05 | 现行实跑 6 项 ok；缺 TBX 显式 skipped |
| `sep check fidelity` | `tools/check_yuanwen_fidelity.py` | R6（T081） | `tools/golden/cases/check_fidelity` |
| `sep check style` | `tools/check_style.py` | R6（T082） | `tools/golden/cases/check_style` |
| `sep check academic` | `tools/check_academic.py` | R6（T083） | `tools/golden/cases/check_academic` |
| `sep audit cite` | `tools/cite_audit.py` | R7（T090） | `tools/golden/cases/cite_audit` |
| `sep audit grammar` | `tools/grammar_audit.py` | R7（T090） | `tools/golden/cases/grammar_audit` |
| `sep audit measure` | `tools/measure_audit.py` | R7（T090） | `tools/golden/cases/measure_audit` |
| `sep audit punct` | `tools/punct_audit.py` | R7（T090） | `tools/golden/cases/punct_audit` |
| `sep audit logic` | `tools/logic_audit.py` | R7（T093） | `tools/golden/cases/logic_audit` |
| `sep audit register` | `tools/register_audit.py` | R7（T093） | `tools/golden/cases/register_audit` |
| `sep audit --axis all` | q1–q6 链编排 | R7（T093） | `specs/064-flow-spec-audit/results/t093-q-chain.md` |
| `sep check terms` | `tools/check_terms.py` | R7（T091） | `tools/golden/cases/check_terms` |
| `sep check math-zh` | `tools/check_math_zh.py` | R7（T091） | `tools/golden/cases/check_math_zh` |
| `sep check en-source` | `tools/en_source_audit.py` | R7（T092） | `tools/golden/cases/en_source_audit` |
| `sep check en-integrity` | `tools/en_integrity.py` | R7（T092） | `tools/golden/cases/en_integrity` |
| `sep fetch`（含 `--only`／`--dry-run`） | `tools/fetch_all.py`／`fetch_entry.py` | R5（T070/T074） | `tools/golden/cases/fetch_all_dryrun` |
| `sep fetch entry`／`fetch catalog` | `tools/fetch_entry.py`／`fetch_catalog.py` | R5（T072） | `fetch_entry_parse`／`fetch_catalog_parse` |
| `sep fetch audit`／`fetch drift` | `tools/fetch_audit.py`／`catalog_drift.py` | R5（T072/T073） | `fetch_audit`／`catalog_drift` |
| `sep audit --axis qN` | 六轴 `*_audit.py` | R7（T090–T093） | 待录 |
| `sep assemble roundtrip`／`assemble page` | `specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py` | T056（070 W6） | 无黄金案例；parity 夹具 `state/t056-ra-fixtures`（本地）＋`cargo test assembly::reassemble` |
| `sep golden` | `tools/golden/run_golden.py`（Rust 回放半） | 070-5（T040） | 全部 53 例（49 活跃＋4 显式退役） |
| `sep termbase add`／`set`／`deprecate`／`rename`／`query`／`check`／`render`／`check-md`／`extract` | 两 MD 装配（Python 版已于 T028，2026-12-05 删除） | 069 WP-01—03 | `cargo test termbase`；`sep termbase render --check` |
| `sep termbase coverage`／`relations`／`anchors`／`domains`／`harvest`／`prescreen`／`grade`／`audit`／`flow`／`tbx` | 同名 Python 工具（逐项已迁；Python 留档至 A3.2） | T068／073-A2.7 | `tools/golden/cases/*` |

### 黄金回放（070-5 T040）

```bash
cargo build
./target/debug/sep golden --list --json        # 案例与映射状态
./target/debug/sep golden --check-map --json   # 缺 meta.sep_command 即红
./target/debug/sep golden fetch_entry_parse --json
./target/debug/sep golden --all --json         # 全量 53 例（49 活跃＋4 显式退役；T060 显式门）
```

映射写在每个案例 `meta.json` 的 `sep_command`；回放进程内走同一 clap 解析与
`run` 调度，比对 `data` 与 `envelope.exit_code`，剔除 `dynamic_fields`。
stderr 不比对（Python 进度行属展示层）。口径与已知差异见
`specs/070-full-rust-migration/results/070-5/golden-map.md`。

## 并发设计说明模板（每个迁移项动手前填写）

| 项 | 填写要求 |
| ---- | ---- |
| 线程模型 | tokio multi-thread／rayon／单线程；为何 |
| 并行粒度 | 文件级／词条级／请求级；最小单位 |
| 上界 | worker 数上限、内存上限、文件句柄上限 |
| 背压 | 队列上限、超限阻塞还是丢弃、是否可恢复 |
| 失败语义 | 首个错误即停／收集全部；退出码映射 |
| 确定性 | 输出排序键、并发写盘隔离、非确定性字段剔除 |
| 回退 | 一键切回 Python 的开关与判据 |

`check`／`fetch`／`audit`／`termbase` 子命令均已实现；`golden` 可回放 53 例（49 活跃＋4 显式退役）；未迁移命令显式返回 exit 3。
