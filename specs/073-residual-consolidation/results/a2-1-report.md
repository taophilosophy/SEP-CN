# A2.1 共享库四 partial 收口报告（2026-12-05）

- 任务：073-A2.1（源 070-T039）共享库四 partial：`axis_lib`／`common`／`naming_lib`／`register_lib`；调用方全切 Rust；仅测试消费的 API 列清单。
- 基线：HEAD `9878365bd`＋A2.6 提交；`rustc 1.100.1`。
- 结论：完成。四库由 `partial` 转 `ported`；Rust 生产路径（`sep check --all` 26 门）不加载任何 Python 共享库；剩余 Python 消费方全部是已 ported 的待删工具与 Python 测试；无 Rust 等价且仅测试消费的符号 8 个，列入清单随 A3.1／A3.2 退役。

## 1 判定口径

- “调用方全切 Rust”按生产路径判定：`sep check --all` 26 门与 `sep` 其余命令不 import Python；Python 工具虽仍在树中，但均已标记 ported，属 A3.2 删除对象，不再承载门禁判据。
- “仅测试消费”指该符号的消费方只剩 `tools/tests/test_*.py`（及测试夹具），生产工具不再调用。
- 本次只做审计与状态收口，不改任何判据、不删 Python；删除动作按任务书归 A3.2。

## 2 逐库对照

### 2.1 `axis_lib.py`（309 行，14 个导出）

| Python 符号 | Rust 承接 | 生产消费方 | 处置 |
| ---- | ---- | ---- | ---- |
| `target_paths` | `axis::target_paths`（axis.rs:122） | 六轴审计（已 ported，待删） | 已覆盖 |
| `slug_of`／`read_doc` | `axis::slug_of`／`axis::read_doc`（116／110） | 同上 | 已覆盖 |
| `protect` | `axis::protect`（195） | `punct_audit.py`（已 ported，待删） | 已覆盖 |
| `prose_lines`／`prose_blocks`／`sentences`／`h2_sections`／`quotes` | `axis::*`（257／319／271／301／350） | 六轴审计（待删） | 已覆盖 |
| `lang_of`／`bcp47`／`snippet` | `axis::*`（364／406／426） | 六轴审计（待删） | 已覆盖 |
| `blank_from` | 无导出；Python 文件内 `protect` 私有辅助 | 仅 `axis_lib.py` 内部 | 随库删除 |
| `emit` | Rust `Envelope`＋`print_envelope` | 六轴 CLI（待删） | 已覆盖（形态不同） |

### 2.2 `common.py`（265 行，14 个导出）

| Python 符号 | Rust 承接 | 处置 |
| ---- | ---- | ---- |
| `repo_path`／`contained_path` | 各命令显式 `root` 参数＋路径钳制（`clean::under`、Sonar S8707 后的常量根钳制） | 能力覆盖，无同名 API |
| `utcnow_iso` | `std::time` 时间戳（各报告 `ran_at` 取 UTC） | 能力覆盖 |
| `sha256_bytes`／`sha256_file` | `sha2` crate | 能力覆盖 |
| `read_text`／`write_text`／`write_text_verified` | `std::fs`＋写后读回校验（`journal::append_event`、`termbase::write`） | 能力覆盖 |
| `write_json_verified`／`load_json` | `serde_json`＋读回 | 能力覆盖 |
| `ensure_dirs` | `std::fs::create_dir_all` | 能力覆盖 |
| `http_log_path` | R5 抓取日志路径 | 能力覆盖 |
| `zh_doc_from_lines`／`find_zh_doc` | **尚未迁**：`find_zh_doc` 三级解析属 A2.5 task_ops 残项 | 挂 A2.5 |

### 2.3 `naming_lib.py`（240 行，14 个导出）

| Python 符号 | Rust 承接 | 生产消费方 | 处置 |
| ---- | ---- | ---- | ---- |
| `load` | `journal::Registry::load` | `check_stages.py` 等（待删） | 已覆盖 |
| `identifier`／`try_identifier` | `Registry::try_identifier`（58） | `check_stages`／`journal_view`／`progress`／`replay_state`（待删） | 已覆盖 |
| `normalize_state` | `Registry::normalize_state`（62） | `check_pairs`／`replay_state`／`task_ops`（待删） | 已覆盖 |
| `node_of_state` | `Registry::node_of_state`（69） | `journal_lib`（待删） | 已覆盖 |
| `validate` | `checks::stages::validate_naming`（stages.rs:487） | `check_stages.py`＋`test_naming.py` | 已覆盖（Rust 内部） |
| `identifiers`／`record`／`name_of`／`label_of`／`state_of`／`all_states`／`step_matches`／`steps_table` | 无同名导出（`by_alias`／`node_to_state` 可推；生产路径不需要） | 仅 Python 测试与待删工具 | 仅测试 API，随库删除 |

### 2.4 `register_lib.py`（252 行，11 个导出）

| Python 符号 | Rust 承接 | 处置 |
| ---- | ---- | ---- |
| `norm_key_quote`／`norm_key`／`fold_nfd` | `termbase::fold`（37／42／47） | 已覆盖 |
| `bucket_of` | `termbase::fold::bucket_of`（116） | 已覆盖 |
| `split_row`／`is_data_row` | `registry_azsort::split_row`／`is_data_row`（67／75）、`termbase::flow::split_row`（22） | 已覆盖 |
| `parse_registry2_full`／`parse_registry_full`／`parse_registry` | `termbase::md`／`tbx_export` 解析链 | 已覆盖（形态不同） |
| `term_path`／`person_path` | 各命令 `root.join("zh/shu-yu-biao.md")`／`ren-ming-biao.md` | 能力覆盖 |

## 3 仅测试消费 API 清单（8＋1）

| 库 | 符号 | 消费者 |
| ---- | ---- | ---- |
| `naming_lib` | `identifiers`、`record`、`name_of`、`label_of`、`state_of`、`all_states`、`step_matches`、`steps_table` | `tools/tests/test_naming.py`、`test_check_stages.py` |
| `axis_lib` | `blank_from`（私有辅助） | `axis_lib.py` 内部（随库删除） |

`common.py` 的 `find_zh_doc`／`zh_doc_from_lines` 不属此列，挂 A2.5 承接；其余符号为“能力覆盖、无同名 API”，不计缺口。

## 4 验证

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| Rust 全量测试 | `cargo test --locked` | 339 passed／0 failed（70.08 s）＋ golden 4 passed |
| 全门编排 | `sep check --all --json` | 26/26 绿（A2.6，177.1 s） |
| Python 生产引用面 | `sep check --all` 不含任何 `python tools/*.py`（`unittest` 门除外，A3.4 移除） | 通过 |

## 5 状态变更

- `tool-inventory.json`：`tools/axis_lib.py`、`tools/common.py`、`tools/naming_lib.py`、`tools/register_lib.py` 由 `partial` 改 `ported`，notes 注明“2026-12-05 A2.1 收口；仅测试 API 待删（A3.1／A3.2）”。
- `rules/05/tools.md` 对应行加迁移注记，正文判据不改。

## 6 未做

- 未删任何 Python 文件（A3.2）。
- 未迁移 `find_zh_doc`／`zh_doc_from_lines`（A2.5）。
- 未新增 Rust 同名查询 API：`naming_lib` 的 8 个查询符号只服务 Python 测试，补 Rust 等价物属“为删而补”，违 §8.3 的“以调用方为准”原则，故不补。
