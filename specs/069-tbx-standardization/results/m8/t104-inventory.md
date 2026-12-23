# T104 TBX 数量控制（`check --inventory`／`--limits`）

- 日期：2026-12-06（073-B4 代码批）
- 实现：`sep-core/src/termbase/inventory.rs`；`termbase check` 增 `--inventory`、`--limits` 两开关（`--kind` 被忽略，检查整个 `baseline/termbase/`）。
- 规则（FR-36／V27）：
  * 必有两件：`terms.tbx`、`persons.tbx`；profile v2 允许 `quotations.tbx`（ADR-0118），缺失不红。
  * `--inventory`：目录内 TBX 集合＝声明集合；多出未声明文件即红（退出 1）。存在 `baseline/termbase/manifest.json` 时，声明集合取 `volumes[].file`，且全部分卷须在位。
  * `--limits`：单文件 ≤20 MB 且 ≤50,000 条；越限时须存在批准的 `manifest.json`，否则红。
  * 条目数按 `<conceptEntry ` 出现次数计；字节取文件元数据。

## 实跑（2026-12-06）

正例：

| 文件 | 字节 | 条目 | 越限 |
| ---- | ----: | ----: | ---- |
| persons.tbx | 5,356,086 | 4,935 | 否 |
| quotations.tbx | 636 | 1 | 否 |
| terms.tbx | 6,924,238 | 9,242 | 否 |

`declared=[persons.tbx, terms.tbx]`；`actual` 含 quotations.tbx（allowed）；`extra=[]`、`missing=[]`、`manifest=false`；`--inventory` 与 `--limits` 均退出 0。

反例：临时根放 `terms.tbx`＋`persons.tbx`＋`rogue.tbx`，`--inventory` 退出 **1**（集合不符）。清理后不留残件。

## 边界

- 本次未实现分卷生成（T105 未触发，6.6 MiB／5.1 MiB ≪ 20 MB）；`manifest.json` 读取分支已按 §13.6 的 `volumes[].file` 实现，分卷时直接可用。
- 计数随并行写库变动（terms 由 9,244 变为 9,242），报告数字为本次实跑快照，引用前现查。
