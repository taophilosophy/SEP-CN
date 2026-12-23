# A4.1 `cli/*` 域拆分报告（2026-12-16）

- 任务：073-A4.1（源 070-T064）`cli/*` 域拆分：`sep-core/src/cli/{check,fetch,term,catalog,journal,ops}.rs`；`lib.rs` 只留库入口；命令语义不变。
- 结论：完成。`lib.rs` 由 1911 行降至 63 行（-1848，-96.7%），CLI 结构与分发按六域迁入 `src/cli/`；命令树、参数名、退出码与 JSON 信封结构不变。

## 1 拆分前后行数

| 文件 | 行数 | 说明 |
| ---- | ----: | ---- |
| `sep-core/src/lib.rs`（前） | 1911 | 模块声明＋公共输出层＋Cli/Command＋全部分发＋单测 |
| `sep-core/src/lib.rs`（后） | 63 | 模块声明、公共导出、`run` 转发 `cli::dispatch` |
| `sep-core/src/cli/mod.rs` | 481 | `Cli`、顶层 `Command`、`Diagnostic`／`Envelope`、退出码常量、按域路由、`print_envelope`、CLI 公共单测 |
| `sep-core/src/cli/check.rs` | 668 | `CheckCommand`／`DivergenceCommand`／`AuditCommand` 与 `check`／`audit` 分发 |
| `sep-core/src/cli/fetch.rs` | 160 | `FetchCommand`／`SyncCommand` 与 `fetch`／`sync`／`drift-scan`／`compare`／`detect-updates` 分发 |
| `sep-core/src/cli/term.rs` | 52 | `RegistryCommand` 与 `termbase`／`merkle`／`registry` 分发 |
| `sep-core/src/cli/catalog.rs` | 219 | `CatalogCommand`／`SpecsCommand`／`ConvertCommand` 与 `catalog`／`specs`／`convert` 分发 |
| `sep-core/src/cli/journal.rs` | 36 | `JournalCommand` 与 `journal` 分发 |
| `sep-core/src/cli/ops.rs` | 424 | `TaskCommand`／`AssembleCommand`、`selftest` 与其余运维域分发 |
| `sep-core/src/bin/sep.rs` | 23 | 未改（只调用公开 `Cli`／`run`／`print_envelope`） |

- `cli/` 合计 2040 行（含模块文档与导入）。
- 原 `lib.rs` 内 7 个单测迁至 `cli/mod.rs`（6）与 `cli/ops.rs`（1），测试总数不变。

## 2 命令清单映射

顶层 `Command` 25 个变体全部保持原顺序、字段名、clap 属性与文档注释；`cli::dispatch` 对顶层 `Command` 做无通配穷尽匹配。各域分发函数仅匹配本域变体，`wrong_domain` 兜底返回内部数据错误（正常路由不可达）。

| 域 | 顶层命令 | 子命令枚举 |
| ---- | ---- | ---- |
| check | `check`、`audit` | `CheckCommand`、`DivergenceCommand`、`AuditCommand` |
| fetch | `fetch`、`sync`、`drift-scan`、`compare`、`detect-updates` | `FetchCommand`、`SyncCommand` |
| term | `termbase`、`merkle`、`registry` | `RegistryCommand`（`TermbaseCommand`／`MerkleCommand` 仍在原模块） |
| catalog | `catalog`、`specs`、`convert` | `CatalogCommand`、`SpecsCommand`、`ConvertCommand` |
| journal | `journal` | `JournalCommand` |
| ops | `clean`、`selftest`、`assemble`、`task`、`stage`、`progress`、`campaign`、`qa-sample`、`qchain`、`mech-audit`、`golden` | `TaskCommand`、`AssembleCommand` |

- 公共 API 兼容：`Cli`、`Command`、各 `*Command`、`Envelope`、`Diagnostic`、`EXIT_*`、`print_envelope`、`run` 均经 `lib.rs` 原路径重导出；`bin/sep.rs`、`golden.rs` 与集成测试无需修改。
- 其他模块未改业务逻辑；仅新增 `mod cli;` 与 `pub use`。

## 3 验证

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| 编译检查 | `cargo check --locked` | 通过 |
| 格式 | `cargo fmt --check` | 通过（仅对本次 8 个文件执行 rustfmt） |
| Lint | `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | 通过 |
| 单测／集成 | `cargo test --locked` | lib **1066 passed / 0 failed**；`golden` 5/5、`proptest_merkle` 3/3、`proptest_termbase` 4/4；合计 1078 passed / 0 failed |
| 帮助形状 | debug 二进制抓取 `--help`／`--version` 与 `check`／`fetch`／`termbase`／`merkle`／`registry`／`catalog`／`specs`／`convert`／`journal`／`task`／`sync`／`assemble`／`audit`／`golden`／`clean` 的 `--help`，拆分前后 `diff -ru` | 全部逐字节一致 |
| 冒烟 | `sep selftest --json`；`sep check`（无子命令） | 信封同原样；退出码 2＋`E_NO_COMMAND` |
| Release 构建 | `cargo build --release --locked` | 通过（`target/release/sep.exe` 12,046,336 字节） |
| 全门禁 | `sep-core/target/release/sep.exe check --all --json` | **26/27**，退出 1；唯一失败 `stages`（见下） |
| 黄金回放 | `sep-core/target/release/sep.exe golden --all` | **52/53**，退出 1；唯一失败 `check_stages`（见下） |

说明：拆分前基线 `cargo test --locked` 为 1065 passed / 1 failed，失败项为并发的 `checks::doc_size::tests::repo_gate_clean`（当时工作树中其他会话修改的 `rules/04-translation-workflow.md` 超限），与本次 `lib.rs`／`cli/` 改动无关；拆分后同一测试已随外部改动恢复，整套 1066/1066 全绿。总测试数（1066 lib＋12 集成）与基线一致。

`check --all` 的唯一红项 `stages` 与 `golden --all` 的唯一红项 `check_stages` 同源：ST5“marks 源文件零改写”检测到其 D 号源文件 `rules/03-terminology.md` 在工作树有未提交改动（其他会话的并发编辑）。`sep check stages --json` 明细为 `ST5 / marks 源文件零改写 / 不符=["D 源文件有未提交改动"]`；其余 26 门与 52 个 golden 案例均通过。本次改动仅涉及 `sep-core/src/lib.rs` 与新增 `sep-core/src/cli/`，不在 marks 源文件集合内；主会话提交并发改动后复跑这两项即可清零（未在本次执行任何 git 写操作）。

## 4 风险与回退

- 风险：命令结构漂移——已用 16 份 `--help` 与版本输出逐字节对拍，且 `Command` 变体顺序／字段／属性原样迁移。
- 风险：分发漏项——`cli::dispatch` 无默认分支，新增顶层变体会编译报错；各域仅处理本域变体，误路由有显式 `E_DOMAIN` 错误而非 panic。
- 风险：公共 API 断裂——`lib.rs` 重导出原全部公共项，`golden.rs` 与集成测试编译通过。
- 回退：恢复拆分前 `sep-core/src/lib.rs` 并删除 `sep-core/src/cli/` 即可（无 Cargo/lock、依赖、持久化或 CI 变更）。
