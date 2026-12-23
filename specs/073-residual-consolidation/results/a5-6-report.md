# A5.6 任务账 `zh_docs`／`scope_files` 报告（2026-12-06）

> **2026-12-18 复核整改**：Rust `sep task backfill-fields --go --drop-legacy` 已执行（原 `a5_6_backfill.py` 按冻结政策不再作活跃命令）：1,876 个 `retranslate` 任务全部保留 `zh_docs` 并补齐/校正 `scope_files`（新件 `art-ethical-value`／`taxation`／`pseudo-scotus` 与 `perception-contents` 漏列 `supplement`），旧字段 `zh_doc` 已从全部任务移除（0 残留）；幂等复跑 `changed=0`，`sep check taskfile --strict` 绿，任务创建与读取面统一到 `zh_docs`／`scope_files`；新增测试 `a_group_evidence.rs` 与 `task::tests::backfill_fields_populates_scope_and_drops_legacy` 守护。

- 任务：073-A5.6（源 071-T068）任务账扩 `zh_docs`／`scope_files`：兼容层先行，全量回填 1,873 件，验证后移除 `zh_doc`。
- 结论：完成兼容层＋全量回填＋回归验证。`zh_doc` 移除提供 `--drop-legacy` 开关，**待 A3.2 删除 Python 消费方后执行**（Python `task_ops` 仍读旧字段，提前移除会断链）。

## 1 字段契约

| 字段 | 形态 | 说明 |
| ---- | ---- | ---- |
| `zh_docs` | `[zh/...]` | 中文文档列表，主文在首；兼容期与 `zh_doc` 并存 |
| `scope_files` | `[en/...]` | 原子内 en 清单：`index.html → en/<letter>/<slug>.md`，`<base>.html → en/<letter>/<slug>.<base>.md`，主文在首 |
| `zh_doc` | `zh/...` | 旧字段，保留至兼容期结束 |

- `notes.html` 不产生独立 en 文件（脚注承载并入主文，073-G1 判例），`scope_files` 跳过。
- 数据源：`baseline/bundles.json`（catalog `bundle` 投影，1,873 项）。

## 2 兼容层（Rust）

| 读点 | 改动 |
| ---- | ---- |
| `task::zh_doc()` | 优先 `zh_docs[0]`，回落 `zh_doc` |
| `task::clear` | 改用 `zh_doc()` |
| `progress` | 进度读面兼容 `zh_docs[0]`→`zh_doc` |
| `compare` | 变更映射兼容两字段 |
| `backfill` | 回补目标面兼容两字段 |
| `task::create` | 兼容期双写 `zh_doc`＋`zh_docs` |

## 3 回填

| 项 | 结果 |
| ---- | ---- |
| 干跑 | tasks 1873／skipped 0／missing 0／no_bundle 0 |
| `--go` | written 1873；`tasks/**` +13,654／−1,871 行 |
| 完整性 | 1,873 件 `zh_docs == [zh_doc]` 且 `scope_files` 齐；bad 0 |
| 幂等 | 二次运行 skipped 1873、written 0 |
| 账实门 | `sep check taskfile --strict`：violations 0 |

## 4 回归与回退

- `cargo test --locked --lib task::`：6 passed（含 create 双写路径）。
- 回退：`git revert` 本批（字段纯增量，旧字段未动，读路径两向兼容）。
- `--drop-legacy`：移除 `zh_doc` 的脚本开关已备；触发条件＝A3.2 删 `tools/task_ops.py` 且全库 `python tools/` 清零后，跑 `python .../a5_6_backfill.py --go --drop-legacy` 并复跑 `sep check taskfile --strict`。

## 5 未做

- 未执行 `--drop-legacy`（见上）。
- 未改 `specs/001` CLI 契约文本：字段语义已由本报告与本卡记录，契约更新归 Z2 文档同步。
