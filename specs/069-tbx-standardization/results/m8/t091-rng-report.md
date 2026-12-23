# T091 RELAX NG 与 Rust 校验器对账（V22）

- 日期：2026-12-06（073-B4 补完）
- 工具：`lxml 6.2.1`，**仅本机一次性验证**；不入库、不进 CI、不写 `pyproject.toml`（不新增项目依赖）。
- 脚本：一次性 heredoc（不落仓库 `.py`）；反例文件在 `%TEMP%`，用完清理。

## 1 schema 修正（首轮实跑暴露）

| 问题 | 修正 |
| ---- | ---- |
| 子元素无命名空间（RNG `ns` 不随子元素继承） | `<grammar ns="urn:iso:std:iso:30042:ed-2">` 设默认命名空间，去掉各 `element` 的重复 `ns` |
| 漏 TBX `<text><body>` 层 | 根下补 `text/body`，`conceptEntry` 收进 `body` |
| 漏 `langSec/termSec/term` 层 | `langSec` 下补 `termSec`，`term` 允许 `oneOrMore` |
| `terms.tbx` 实有 2 条 `descrip type="alias"` | terms 枚举补 `alias`（以数据事实为准；`tbx-profile.md` 的“术语不写 alias”是抽取期口径，不覆盖现存数据） |

## 2 对账结果（同一组正反例）

| 用例 | RELAX NG | Rust `termbase check` | 一致 |
| ---- | ---- | ---- | ---- |
| 正例 terms（实表） | true | true | ✅ |
| 正例 persons（实表） | true | true | ✅ |
| 反例 A：根 `style="foo"` | false | false | ✅ |
| 反例 B：删 `tbxHeader` | false | false | ✅ |
| 反例 C：`conceptEntry` id 前缀 `x-` | false | false | ✅ |

`consistent_all=true`。

## 3 边界

- RNG 只描述结构（元素、属性、id 模式、descrip 类型枚举）；**不替代** `sep termbase check` 的必填、计数摘要复算与幂等校验。
- 反例只覆盖结构面；必填缺失类（如缺 `key` descrip）RNG 因 descrip 可多可少而不拒，属“schema 与校验器职责不同”，未纳入 V22 的“结论一致”集合，已在表外说明。
- 文件：`baseline/termbase/schema/terms.rng`、`persons.rng`。

## 4 2026-12-19 现行表复跑

- 范围：按 2026-12-19 现行 `baseline/termbase/terms.tbx`（10,030 个 `conceptEntry`）与 `persons.tbx`（4,935 个）重跑；仍为一次性 `lxml 6.2.1` 验证（脚本在 `%TEMP%`，不入库、不进 CI、不写 `pyproject.toml`）。
- 正例：terms `true`；persons `true`。
- 反例（同一组三项）：根 `style="foo"` → lxml `false`／Rust `termbase check` exit 1；删 `<tbxHeader>` → `false`／exit 1；`conceptEntry` id 前缀 `x-` → `false`／exit 1；三项 `consistent=true`。
- 结论：`consistent_all=true`。§2 的 2026-12-06 历史对账记录保留；本轮仅补现行快照复跑证据。
