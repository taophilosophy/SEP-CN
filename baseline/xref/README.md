# baseline/xref — 多语种 SEP 译本对照归档

> 用途：本项目翻译／校对的**平行参照**。外译本不是底本，也不是正确性判据；冲突一律以 `en/` 为准。
> 依据：`specs/083-multilingual-xref-archive/spec.md`（rev 1）、ADR-0132。

## 1 准入线（Q2 裁定）

`admitted` 须同时满足：

1. **人证**：译者／编者实名，且可核其学术或机构单位（论文未印时，机构主页／researchmap 等外部证据可作单位证据，但须记入 `notes` 与 `evidence`）；SEP 原文作者与单位不替代译者署名。
2. **非机翻**：无 ChatGPT／DeepL／Google Translate／“机器翻译”“AI 翻译”标注；“机翻＋人工校对”仍判机翻。
3. **非本项目**：排除 `taophilosophy/SEP-CN`、`Rivensa/SEP-CN` 及其镜像／分叉／衍生。
4. **来源可溯**：学术期刊、学术出版社、大学机构库、获 SEP 许可的学术项目、有署名单位的公开译文；记录 URL、抓取日、所据 SEP 版次（无则 `edition_unknown`）、原始与规范化 SHA-256、许可／权利说明（可为 `not_stated`）。
5. `pending` 不入参照集；`rejected` 必填 `reason_code`（`self_project`、`machine_translation`、`ai_translation`、`no_author`、`no_affiliation`、`anonymous`、`nonacademic`、`unreachable`、`copyright`、`duplicate`、`other`）。

> 2026-12-22 Q2 补充口径：项目级主编单位不代单篇译者单位。`philosophy.ru` 因条目标题页仅署编辑团队（«под ред. …»）而无逐篇译者，本轮记 `pending`。

## 2 目录与 schema

```
baseline/xref/
  README.md
  sources.json                     # sep-cn-xref-sources/1
  catalog.jsonl                    # sep-cn-xref-item/1（一行一条）
  evidence/<source_id>/…           # 署名、许可、来源页文本快照
```

外译本正文在根级 `translations/<lang>/<slug>--<source_id>.md`（`<lang>` 为 ISO 639-1 短名 `zh`／`pt`／`ja`…；
2026-12-26 由 `baseline/xref/texts/` 迁入，ADR-0133 §2.3c）；`catalog.jsonl` 的 `archive_path` 指向那儿。

正文文件首行为机器可读注释（渲染不可见）：

```
<!-- sep-xref: {"schema":"sep-cn-xref-text/1","id":"…","source_id":"…","lang":"pt","slug":"cognitive-science","sep_edition":"Winter 2018","retrieved":"2026-12-22"} -->
```

正文规范化：UTF-8 无 BOM＋LF；保留原语种、标题层级、段落与脚注编号；不翻译、不改写、不删节；去页眉页码与导航；
`norm_sha256` 为**语义归一哈希**（`sep-core` `norm_text` 归一格式层后取 SHA-256，见 ADR-0133 §2.3d；记于 `catalog.jsonl`，不写回文件头以免自指）。

## 3 校对使用规则（Q7 裁定：先只写入审校记录，不改 `rules/04`）

- 查询：`sep xref lookup <slug>`；只展示 `admitted` 为可用，`pending`／`rejected` 仅作来源账。
- 定位：按节标题对应，不假设段落对齐；记录 `xref:<item_id>@<section>` 于审校记录。
- 用途：术语译法佐证（仍须按 `rules/03` 查证）、长难句歧义探测、疑似漏译／错译提示、版本差异提示。
- 冲突：以 `en/` 为准；疑 `en/`／`html/` 有误走 `baseline/en-errata/` 勘误流程。
- 禁项：不得整段抄入 `zh/`；不得以“某外译本如此”替代术语查证；不得在正文引用外译本。

## 4 公开归档与撤回（Q4 裁定）

用户 2026-12-22 明示“所有的都公开”：`translations/` 全文入库公开仓。各条目 `rights_note` 记权利状态（葡 SIF：CC BY 4.0；日 早稻田：机构库 open access；中 澎湃：公开转载）。

权利人异议时：删除对应 `translations/…md`、`catalog.jsonl` 行与 `evidence` 证据，并在 `sources.json` 该源 `notes` 记撤回日期；`sep check xref` 不要求已撤回条目存在。

## 5 校验

`sep check xref`（只读，纳入 `sep check --all`）：字段完整性、admitted 必有人名＋单位、外键闭合、`translations/` 与 `catalog` 双向闭合、`norm_sha256` 相符、无孤立文件、语言码合法、无本项目来源、pending／rejected 不得有正文文件。

`sep check quotes` 豁免 `baseline/xref/` 与 `translations/`：外译本与证据归档须保留原语种用字（如日文直角引号 U+300C／U+300D），不改写、不删节，故不按中文正文引号规范检查。
