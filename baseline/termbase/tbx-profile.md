# SEP-CN TBX profile（v1）

- 版本：`profileVersion=1`；排序 profile：`sortProfile=v1`
- 日期：2026-12-01；依据：ADR-0106、ADR-0086、ADR-0094、`specs/069-tbx-standardization`
- 适用：`baseline/termbase/terms.tbx`（`sep-cn/term`）与 `baseline/termbase/persons.tbx`（`sep-cn/person`）
- 状态：WP-01 冻结。字段、序、id 或序列化有变即 bump 版本并记迁移；不得静默改。

## 1 文件与根

| 项 | 约束 |
| ---- | ---- |
| 声明 | `<?xml version="1.0" encoding="UTF-8"?>`，无 BOM |
| 根 | `tbx`，命名空间 `urn:iso:std:iso:30042:ed-2`，`style="dct"`，`type="TBX-Core"`，`xml:lang="en"` |
| 编码 | UTF-8；LF；末换行 |
| 缩进 | 两空格；每层递增 |
| 禁止 | 注释、时间戳、生成器版本串、空白行 |

## 2 头

```xml
<tbxHeader>
  <fileDesc><sourceDesc><p>SEP-CN 术语表（baseline/termbase/terms.tbx）</p></sourceDesc></fileDesc>
  <encodingDesc><p>entries=N; keys_unique=N; owner_missing=N; basis_missing=N; und_lang=N</p></encodingDesc>
  <descrip type="profile">sep-cn/term</descrip>
  <descrip type="profileVersion">1</descrip>
  <descrip type="sortProfile">v1</descrip>
</tbxHeader>
```

- `sourceDesc` 文本：术语表固定为 `SEP-CN 术语表（baseline/termbase/terms.tbx）`；人名表固定为 `SEP-CN 人名表（baseline/termbase/persons.tbx）`（2026-12-31 复核 SEP-028：事实源语句统一指向 TBX 本体，渲染 MD 视图不再作为源描述）。
- `encodingDesc/p` 为单行计数摘要；五项均以十进制整数写入，`; ` 分隔，末项无分号。
- `profile`：术语 `sep-cn/term`，人名 `sep-cn/person`；`profileVersion`／`sortProfile` 与本节版本一致。

## 3 条目与字段序

`conceptEntry[@id]` 下：`descrip*` 在前，`langSec*` 在后；`descrip` 严格按下列序，空值省略。

| 序 | `descrip@type` | 来源 | 术语 | 人名 | 说明 |
| ----: | ---- | ---- | ---- | ---- | ---- |
| 1 | `key` | 键（人名=原文） | 必填 | 必填 | 键原文；id 的派生输入 |
| 2 | `formerId` | 改键记录 | 可选 | 可选 | 仅 `rename` 写入；可多值逗号分隔 |
| 3 | `subjectField` | 学科域 | 可选 | 固定 `人名` | 概念层字段 |
| 4 | `definition` | 定义 | 可选 | 固定 `人名条目` | 无定义不写，禁空壳 |
| 5 | `relatedConcept` | 概念关系 | 可选 | 不写 | 概念层字段 |
| 6 | `source` | 依据 | 必填 | 必填 | 逐字节照录 |
| 7 | `context` | 语境 | 可选 | 可选 | 本轮抽取为空 |
| 8 | `grammar` | 语法 | 可选 | 可选 | 本轮抽取为空 |
| 9 | `crossReference` | 交叉引用 | 可选 | 可选 | 本轮抽取为空 |
| 10 | `status` | 状态 | 必填 | 必填 | `candidate`／`current`／`deprecated` |
| 11 | `date` | 裁定日期 | 必填 | 必填 | `YYYY-MM-DD` |
| 12 | `owner` | 负责人 | 必填 | 必填 | 默认 `术语员` |
| 13 | `view` | 视图 | 必填 | 必填 | `shu-yu`／`ren-ming` |
| 14 | `section` | 首列 `##` 节 | 必填 | 必填 | 如 `A`；无节为空串则省略 |
| 15 | `order` | 表内全局行序 | 必填 | 必填 | 从 0 起；显式写入，含 0 |
| 16 | `firstOccurrence` | 首现 | 可选 | 可选 | slug 或书目 |
| 17 | `alias` | 别名 | 不写 | 可选 | 人名多值用 `；` 保留原样 |
| 18 | `nationality` | 籍属 | 不写 | 可选 | 空值纪律同源 |
| 19 | `life` | 生卒 | 不写 | 可选 | 空值纪律同源 |

- `langSec` 序：先源语 `langSec`，后 `zh-Hans`；各一。源语为空或 `—` 时不写源语 `langSec`。
- 属性序：`conceptEntry` 只有 `id`；`langSec` 只有 `xml:lang`；`descrip` 只有 `type`。
- `section` 与 `order` 决定条目序：按 `section` 的 UTF-8 字节序、再按 `order` 升序；同名节内保持源行序。
- `formerId` 与 `key` 的 id 规则：`@id`＝`t-`／`p-`＋`sha256(key)` 前 16 位小写十六进制；键改后旧 id 入 `formerId`，不删旧记录。

## 4 源语言判定（`xml:lang`）

按源词书写系统判定，优先序如下（与 `tools/register_lib` 折叠口径无关，仅用于语言标签）：

| 条件 | 标签 |
| ---- | ---- |
| 含平假名／片假名（U+3040–U+30FF） | `ja` |
| 含汉字（U+3400–U+9FFF），且首现以 `japanese-aesthetics`／`kokugaku-school` 起首 | `ja` |
| 含汉字，其余 | `zh-Hant` |
| 阿拉伯字母（U+0600–U+06FF） | `ar` |
| 天城文（U+0900–U+097F） | `sa` |
| 希腊字母（U+0370–U+03FF） | `el` |
| 西里尔字母（U+0400–U+04FF） | `ru` |
| 希伯来字母（U+0590–U+05FF） | `he` |
| 全 ASCII | `en` |
| 其余 | `und` |

`und` 不阻断抽取，但计入 `und_lang`；不得把非英语源词一律标 `en`。

## 5 空值与计数

- 空值集合：`""`、`—`、`-`、`－`（前后空白先剥）。空值省略 `descrip`，不写占位。
- `owner_missing`：抽取无法给出负责人的条目数；本轮两表无 owner 列，统一默认 `术语员`，故为 0，报告中注明口径。
- `basis_missing`：依据列为空的行数。
- `und_lang`：源语言判定为 `und` 的条目数。
- `keys_unique`：按 key 去重后的条目数；与 `entries` 不等即数据错误。
- `encodingDesc` 的五项必须与正文复算一致；`check` 复算不符即失败。

## 6 变更程序

1. 字段、序、id、语言标签或空值纪律变更 → 改本文件并 bump `profileVersion`／`sortProfile`。
2. 同步 Rust 实现、金样本与 `check` 复算；未同步不得合入。
3. 历史 TBX 不手改；需要迁移时另写 `termbase` 迁移命令并在 `results/` 留报告。

## 7 profile v2：Q-T 准术语层（`quotations.tbx`，ADR-0118，2026-12-05）

- 适用：`baseline/termbase/quotations.tbx`（`sep-cn/quotation`，`profileVersion=2`）。`terms.tbx`／`persons.tbx` 字段序未变，继续 `profileVersion=1`。
- 定位：学界当作概念单位反复引用的非英文短句／套语；上限 **200** 条；`status` 只可 `candidate`（审定后转 `current`）。
- 条目仍为 `conceptEntry`，`@id`＝`q-`＋`sha256(key)` 前 16 位，`view`=`quotation`；`descrip type="quotation">true` 为类型标记。
- 字段序：`key` → `quotation` → `formerId` → `subjectField` → `definition` → `relatedConcept` → `source` → `context` → `status` → `date` → `owner` → `view` → `section` → `order`（空值省略）。
- 必填：key／source（原句）／target（中文译法）／source（依据）／definition（概念内涵，禁句义直译）／subjectField（只取受控表）／context（原句全文与出处）／date／owner；status=`candidate`。
- 不入正文首现括注（`check terms` 不扫本文件）；`render` 拒绝 quotations，`zh/shu-yu-biao.md` 不出现 Q-T 条目。
- 与 Q 层分离：Q 台账在 `baseline/citations/citations.json`；同一片段同一 hash 不得双登记（`citation-overlap` 门）。

