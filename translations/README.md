# translations：多语种外部参考译文

外部参考译文正文的目录（**不是**本项目产出，**不是** SEP 官方英文）。2026-12-26 由
`baseline/xref/texts/` 迁入（ADR-0133 §2.3c）。多语种译本对照归档的来源账、条目账、
派生数据与门禁仍归 `baseline/xref/`（`catalog.jsonl`、`sources.json`、`eval/`、`diff/`、
`align/`、`src/`），本目录只放**译文正文**。

## 结构

```text
translations/
  <lang>/<slug>--<source_id>.md
```

* `<lang>`：ISO 639-1 短名（`zh`／`pt`／`ja`；未来语言同此约定，新增于 `KNOWN_LANGS`）。
* `<slug>`：SEP 词条的规范 slug；`<source_id>`：`sources.json` 的源标识。
* 每条 admitted 译文的首行为机器可读元数据头：

```text
<!-- sep-xref: {"schema": "sep-cn-xref-text/1", "id": "...", "source_id": "...", "lang": "zh", "slug": "...", "sep_edition": "...", "retrieved": "YYYY-MM-DD"} -->
```

## 两个哈希

| 字段（`baseline/xref/catalog.jsonl`） | 语义 |
| ------------------------------------- | ---- |
| `raw_sha256` | **原始**抓取物字节的 SHA-256，冻结不改——证明源侧未被改动 |
| `norm_sha256` | **语义归一哈希**：正文经 `sep-core` 的 `norm_text` 归一后取 SHA-256——证明正文文字未被篡改 |

`norm_sha256` 的归一链（ADR-0133 §2.3c 宽组）把格式层差异归到规范形：
换行统一 LF → Unicode NFC → 行尾空白剔除（MD009） → 围栏内只做前两步 →
无序列表符 `-`／`+` → `*`（MD004） → `_` 强调定界 → `*`（MD049／MD050） →
`<https://…>`／`<www.…>`／`<a@b.c>` 自动链接去角括号（MD034 的归一方向） → 表格行管道空白与分隔行归一（MD060） →
ATX 标题去闭尾 `#`（MD003）并前后补空行（MD022） → 连续空行折一（MD012） → 文末单换行（MD047）。
因此 lint 合法化（这些规则）**不改变** `norm_sha256`；**文字层面**的改动仍会使其失配。

## 分语言 lint 口径

`markdownlint` 规则面继承根 `.markdownlint-cli2.jsonc` 的共同规则面（ADR‑0121）；
各语言目录各放一份 `.markdownlint-cli2.jsonc`，**关闭与源文记号冲突的 7 条规则**（ADR‑0133 §2.3e，2026-12-26 用户裁定）：
MD029（节编号当有序列表）／MD037（数学乘号）／MD011（数学括号记号）／MD049（图灵机带 `_` 记号）／MD018（数学 `#(…)`）／MD028（引块空行）／MD035（`***` 水平线）。
其余规则照常。语言差异体现在**附加工具**（非 markdownlint）：

| 目录 | markdownlint | CJK 附加工具 |
| ---- | ------------ | ------------ |
| `translations/zh/` | 共同规则面 − 上述 7 条 | `md-padding`（CJK↔拉丁空格）＋`autocorrect`（根 `.autocorrectrc`） |
| `translations/ja/` | 共同规则面 − 上述 7 条 | `md-padding`＋`autocorrect` |
| `translations/pt/` | 共同规则面 − 上述 7 条 | 不过 CJK 工具 |

基线状态：257 件（zh 35／pt 221／ja 1）**0 issue**（2026-12-26；修前 2,909 issue／254 文件，按用户裁定全修＋关 7 条规则）。

## 与相邻目录的分工

| 目录 | 是什么 | 是否过 lint |
| ---- | ------ | ----------- |
| `zh/` | 本项目自己的中文译文 | 是（中文规则面） |
| `en/` | SEP 英文原文的 Markdown 转换镜像（ADR‑0062 派生保真） | 只读复核（ADR‑0121） |
| `translations/<lang>/` | **外部**参考译文（参考语料），本目录 | 是（共同规则面＋分语言附加工具） |

## 门禁与保真

* `sep check xref`：字段完整性、外键闭合、`archive_path` 在 `translations/` 下、`norm_sha256` 相符、
  首行元数据头合法、无孤立文件；`sep check --all` 29 门之一。
* 参考译文只作术语／歧义／漏译疑点探测，**不得**据以直接改中文或替代术语查证（ADR‑0132 §6）。
* 引用第三方的原语种用字（含日文凭据的直角引号 U+300C／U+300D）属原样保留，`sep check quotes` 对 `translations/` 作豁免
  （`sep-core/src/checks/quotes.rs` 的 `EXCLUDE_PREFIX`）。

## 迁移记录

* 2026-12-26：`baseline/xref/texts/{ja,pt,zh-Hans}/` → `translations/{ja,pt,zh}/`（ADR-0133 §2.3c）；
  `catalog.jsonl` 的 257 条 `archive_path` 同步改；`lang` 由 `zh-Hans` 统一为 ISO 639-1 短名 `zh`
  （全 `baseline/xref` 数据同改，27,210 处＋35 份正文头）；`norm_sha256` 由字节哈希改为语义归一哈希并重算 257 条。
