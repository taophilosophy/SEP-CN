# SEP-CN 人名 TBX profile（`sep-cn/person`）

- 版本：`profileVersion=1`；排序 `sortProfile=v1`（与人名表同步；字段序未变不 bump）
- 日期：2026-12-05（T088）；依据：ADR-0106、ADR-0117、069 spec §11 TBD-02、073-DC（T050 记例外）
- 载体：`baseline/termbase/persons.tbx`；渲染产物 `zh/ren-ming-biao.md`（禁手改）
- 基础规范：`tbx-profile.md`（v1）§1–§6 共同约束；本文件只列人名论域扩展与字段语义

## 1 论域与根

| 项 | 约束 |
| ---- | ---- |
| 根 | `tbx`，`urn:iso:std:iso:30042:ed-2`，`style="dct"`，`type="TBX-Core"`，`xml:lang="en"` |
| 头 | `descrip type="profile">sep-cn/person`；`profileVersion=1`；`sortProfile=v1` |
| 条目 | `conceptEntry[@id]`，`@id`＝`p-`＋`sha256(key)[:16]` |
| 视图 | `descrip type="view">ren-ming`（必填） |

## 2 字段与枚举（全列）

序同 `tbx-profile.md` §3；下表只列人名取值语义。

| `descrip@type` | 必填 | 取值／枚举 | 说明 |
| ---- | ---- | ---- | ---- |
| `key` | 是 | 原文人名（照录） | id 派生输入；改键走 `rename` |
| `formerId` | 否 | `p-…`，多值逗号分隔 | 仅改键写入 |
| `subjectField` | 是（固定） | `人名` | 人名条目无学科域概念层，固定值即 profile 扩展 |
| `definition` | 是（固定） | `人名条目` | **T050 裁定 B 的例外登记**：人名条目无概念层，不造伪定义；4,935 条占位串保持不改 |
| `relatedConcept` | 否 | 不写 | 人名不建概念关系 |
| `source` | 是 | 依据列原文 | 逐字节照录 |
| `context` / `grammar` / `crossReference` | 否 | 空则省略 | 本轮抽取为空 |
| `status` | 是 | `candidate`／`current`／`deprecated` | 三条目态，禁其他值 |
| `date` | 是 | `YYYY-MM-DD` | 裁定日期 |
| `owner` | 是 | 默认 `术语员` | 缺失计数入 `owner_missing` |
| `view` | 是 | `ren-ming` | 固定 |
| `section` | 是 | A–Z 或 `#` | 首列 `##` 节 |
| `order` | 是 | 0 起整数，含 0 | 表内全局行序 |
| `firstOccurrence` | 否 | slug | 首现词条 |
| `alias` | 否 | 多值以 `；` 分隔，原样保留 | 别名链；不拆不并 |
| `nationality` | 否 | 文本；空值集合见 §3 | 籍属 |
| `life` | 否 | 文本；空值集合见 §3 | 生卒 |

## 3 空值纪律

- 空值集合：`""`、`—`、`-`、`－`（先剥前后空白）；空值省略字段，不写占位。
- `alias` 多值内的 `；` 不转义、不拆分；`check` 只验良构与必填。
- 人名条目不得写 `relatedConcept`；`definition` 只允许固定值 `人名条目`（T050 例外），新增其他定义须先改本 profile 并 bump。

## 4 与人名登记册的对应

`zh/ren-ming-biao.md` 八列与字段对应：键←`key`、原文←源语 `langSec/term`、译法←`zh-Hans langSec/term`、首现←`firstOccurrence`、依据←`source`、裁定日期←`date`、籍属←`nationality`、生卒←`life`。渲染顺序按 `(section, order)`；`render --check` 字节比对为漂移硬门。

## 5 版本与迁移

1. 字段、枚举、空值纪律或语言标签变更 → 改本文件并 bump `profileVersion`，同步 `tbx.rs`、金样本与 `check` 复算；未同步不得合入。
2. 历史 persons.tbx 不手改；迁移走 `termbase` 迁移命令并留 `results/` 报告。
3. 与 `tbx-profile.md` 冲突时，本文件对人名论域的专门规定优先；公共约束（§1–§6）仍以 `tbx-profile.md` 为准。
