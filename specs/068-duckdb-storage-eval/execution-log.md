# 068 执行记录

## 0 概要

- 日期：2026-11-30
- 范围：全项目 DuckDB 2.0.1 存储适用性评估；只读清点＋只读试点；不改任何事实源。
- 结论入口：`spec.md`。
- 证据入口：`results/inventory.json`、`results/pilot-summary.json`、`results/analytics.json`、`bin/sep-db-eval/`。

## 1 开工核对

| 步骤 | 结果 |
| ---- | ---- |
| `git log --oneline -5` | HEAD `aab505641`（064 头注复算） |
| `git status` | 开工时干净 |
| `python tools/sync_guard.py pull` | 本地与远端一致，已是最新 |
| `python tools/check_all.py --list-gates` | 24 项门禁清单已读（以 `--list-gates` 为准） |

## 2 清点

1. 先用 Python 脚本做过一次初步清点（`script/duckdb_eval_inventory.py`，本地未入库）；该脚本只用于探索，不作为报告证据。
2. 正式清点改由 Rust `sep-db-inventory` 完成，输出 `results/inventory.json`：
   - 工作树 1,040,929 文件／19.7 GB（含 `state/` 中本次试点新增的库、导出、构建缓存）。
   - 入库 48,039 文件／2.5 GB。
   - 未入库大头：`.mimosa/` 7.4 GB、`state/` 5.8 GB、`script/` 2.0 GB、`.vitepress/` 796 MB、`sep-core/target/` 745 MB。
3. 正式报告只使用 Rust 清点与试点结果；Python 初步清点的数字不进入结论。

## 3 标准检索

- 已登记条目：`rules/standards.json`（65 cited／23 adopted；检索日 2026-11-25）。
- 新增检索（检索日 2026-11-30）：ISO 13008:2022、ISO/TR 8344:2024、ISO 14721:2025、ISO 16363:2025、ISO 30301:2019、ISO/TS 7538:2024、ISO 16175-1:2020、ISO 8000-1/-61、ISO/IEC 25012/25024/25010、GB/T 36344-2018、GB/T 36073-2025、ISO/IEC 11179-1:2023、GB/T 13725-2019、GB/T 16786-2007、GB/T 15237-2025、ISO 12620-1/-2:2022、ISO 24613-1:2024、ISO/IEC 9075-1/-2/-14:2023、ISO/IEC/IEEE 42010:2022、GB/T 22239-2019、GB/T 37988-2019、ISO 19011:2026 等。
- 付费标准正文未取得者，只引范围/摘要/官方预览可见条款；未臆造条款号。
- 未改 `rules/standards.json`；新增登记建议见 `spec.md` §13，待治理会话批准。

## 4 试点

### 4.1 工程

- 位置：`specs/068-duckdb-storage-eval/bin/sep-db-eval/`。
- 语言：Rust 2024，Rust 1.100。
- 安全：`#![forbid(unsafe_code)]`；`[lints.rust] unsafe_code = "forbid"`；外部值走 `params!`/`Appender`。
- 依赖：`duckdb = { version = "=1.20001.0", default-features = false }`；链接本机固定版 DuckDB 2.0.1。
- 构建目录：`state/duckdb-eval/cargo-target`（`.cargo/config.toml` 指定，不入库）。

### 4.2 运行

```sh
export DUCKDB_LIB_DIR='C:/Users/ykla/Documents/SEP-CN/state/duckdb-eval/probe/target/duckdb-download/x86_64-pc-windows-msvc/v2.0.1'
export DUCKDB_INCLUDE_DIR="$DUCKDB_LIB_DIR"

cargo run --release --bin sep-db-inventory
cargo run --release --bin sep-db-eval
cargo run --release --bin sep-db-analytics
```

### 4.3 结果

- DuckDB `v2.0.1`；存储标签 `storage_version=v2.0.0+`（版本 69）。
- 数据库 845.0 MB（886,059,008 字节）；Parquet 导出 224.0 MB（234,877,097 字节，32 文件，含 `schema.sql`、`load.sql`）。
- 总耗时 75,953 ms；最重两段：装配补丁 32,766 ms、术语查询 36,713 ms。
- 30 表；关键行数：entry 1,873；entry_author 2,671；archive_event 13,414；entry_file 4,960；catalog 1,873/652/187；mulu 1,883；task 1,875（翻译 1,873）；task_step 905；journal_event 281（84 个非空词条）；term 9,244；person 4,978；article_section 41,584；article_link 23,297；assembly_patch 332,483；term_query 25,750；term_hit 1,165,664；divergence_tombstone 113；rule_doc 16；pipeline_node 22；standard_cited 65；standard_adopted 23。
- 完整性：entry/task 双向 0 孤儿；journal 词条 0 孤儿；术语/人名依据与日期 0 缺失；装配补丁声明＝实际；解析异常 0。
- 两次独立重建：行数、库字节数、导出字节数完全一致。

### 4.4 独立复算

- 术语表：9,298 总行−27 表头−27 分隔＝9,244。
- 人名表：5,030−26−26＝4,978。
- journal：281 行；84 个非空文件；1,873 个文件。
- 任务：1,981 JSON−104 manifest−2 非任务＝1,875；其中 1,873 翻译任务＋2 例行。
- 强制集饱和 11；done 12（11 有 journal＋1 例行）。

### 4.5 供应链

- 首次尝试默认特性：`libduckdb-sys` 构建脚本下载预编译库超时；改用探针已下载的本地库。
- 默认特性 `cargo deny`：因 `webpki-roots` 的 `CDLA-Permissive-2.0`（经 `ureq`）拒绝。
- 改 `default-features=false`＋`DUCKDB_LIB_DIR` 后：`cargo deny` 的 advisories/bans/licenses/sources 全过。
- 预编译包 SHA-256：`d51f23831423b82418ee1d5bae324484f9fbe4a2c2424fa5b6be3392453c62ce`；`duckdb.dll` SHA-256：`b20c708edfa245f313701d2a97be5c04d4c8fa1a12ae685d0db5f354fcff665d`。

## 5 偏差与限制

1. 本卡为评估，不是生产迁移；数据库与导出只在 `state/duckdb-eval/`，未提交。
2. 未做逐文件 SHA-256 对比（两次重建只比行数与总字节）；逐文件哈希列为 P1 验收门。
3. 新增 `specs/068` 已用 `tools/spec_index.py` 入 `specs/README.md`；`check_all.py` 已复跑 24 项全绿。
4. `page-layout.json`、`catalog-skeleton/residual`、`specs/009`、`specs/007`、`harvest-cache`、`specs/**/*.jsonl|tsv` 未纳入本轮试点；报告列为 T1 候选。
5. 术语库概念层（concept/designation/equivalent）只是模式建议，未实施。
6. 2026-11-30 用户裁定：“全局禁 unsafe”＝我们写的 Rust crate 零 unsafe；`duckdb-rs` 内部 FFI 属第三方组件，按 SBOM/许可证/漏洞审计与版本钉管理，不自写 FFI。若日后改判为依赖树零 unsafe，改走 CLI 子进程边界，见 `spec.md` §0.6、§11。
7. 迁移路线中的 P0–P5 均未执行；本卡不含实施授权。

## 6 产物

| 路径 | 说明 |
| ---- | ---- |
| `spec.md` | 评估报告（结论、标准、矩阵、架构、路线、改判表） |
| `results/inventory.json` | Rust 全量清点 |
| `results/pilot-summary.json` | 试点行数/完整性/耗时/体量 |
| `results/analytics.json` | 饱和、done、Top 补丁/节/查询、空查询分布 |
| `bin/sep-db-eval/` | Rust 试点工程（ETL、分析、清点） |

## 7 收工检查（已完成）

1. `python tools/spec_index.py`：已重建 `specs/README.md`，068 入索引。
2. `check_layout.py`、`check_doc_size.py`、`check_junk.py`、`check_quotes.py`：全绿/0 违规。
3. `python tools/check_all.py`：24 项，失败 0，全绿。
4. 提交 `504ff8429`（“068：全项目 DuckDB 存储评估（标准矩阵＋Rust 试点）”），已推送；`git log origin/main..main` 为空。
5. 遗留：`sep-core/` 有并行会话改动（`Cargo.toml`、`Cargo.lock`、`src/checks/` 等），未纳入本卡提交，本卡未触碰。
