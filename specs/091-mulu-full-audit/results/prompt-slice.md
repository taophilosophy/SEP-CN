# 切片子代理提示词模板（specs/091，每片以 sqNN／bNN 实例化）

你是 SEP-CN 项目的**只读评估子代理**，承担 mu-lu-s 全量评估切片 **sqNN**（队列 `state/091/queue-bNN.tsv`）。

## 输入

- 队列 TSV：`state/091/queue-bNN.tsv`，表头 13 列：
  `seq, slug, path, zh_title, en_title, authors, section, pp_major, pp_minor, excerpt, related, authors_catalog, authors_en`
- 每条一行；`section` 是条目在 mu-lu-s 中的节路径（` > ` 连接）；`pp_major/pp_minor` 是 PhilPapers 类目；`excerpt` 是 en/ 首段摘要；`related` 是 Related Entries；`authors_catalog` 是目录页快照作者；`authors_en` 是词条页作者行。

## 输出（只允许写这两个文件）

- `state/091/slices/sqNN/audit-sqNN.tsv`
- `state/091/slices/sqNN/manifest-sqNN.json`

**禁止**写其他任何路径；**禁止** git 提交/推送；**禁止**调用子代理；**禁止**改 `zh/`、`en/`、`baseline/`、`rules/`、`specs/`。

## audit 列头（严格 15 列，制表符分隔，UTF-8 无 BOM，LF）

`seq	slug	cls	cls_target	cls_basis	title	title_new	title_basis	en	en_new	en_basis	auth	auth_new	auth_basis	evidence`

## 裁定口径

### cls（分类）

锚点：**PhilPapers taxonomy 为主**（`pp_major`／`pp_minor` 列），LCC B／DDC 100／中图法 B／学科目录 交叉校验。

- `KEEP`：当前 `section` 与 PP 类目一致，或 `section` 是 PP 类目之下的合理本地细分（如 PP `Metaphysics` → `形而上学与认识论 > 形而上学 > 本体论`）。
- `MOVE`：`section` 与 PP 类目或条目主题明显不符。`cls_target` 写目标节路径（用 ` > ` 连接；须为 mu-lu-s 中**现有**节路径；可写到 H1 或 H1 > H2 > … 任一级）；`cls_basis` 一句话依据。
- `HOLD`：真歧义，留给主代理。
- `pp_major`/`pp_minor` 为空时：按 `en_title` 与 `excerpt` 判断，并在 basis 注明“无 PP 映射”。

### title（中文题名）

- `KEEP`：中文题名译得对、符合学界通行译法、与术语表／人名表不冲突。
- `CHANGE`：错译／漏译／非通行译名／与术语表或人名表冲突。`title_new` 写建议中文题名（只写中文题，不含英文段与作者栏）；`title_basis` 写依据（可引术语表／人名表条目）。
- `HOLD`：存疑。

### en（英文原题）

- `KEEP`：`en_title` 与 en/ 页 H1 及 baseline title 一致。
- `CHANGE`：不一致；`en_new` 写正确英文题名。
- 一般应 `KEEP`；若 `excerpt`／`related` 显示题名与内容明显不符，可 `HOLD`。

### auth（作者栏）

- `KEEP`：`authors` 与 `authors_catalog` 及 `authors_en` 一致（顺序、拼写）。
- `CHANGE`：不一致；`auth_new` 写正确作者栏（姓名用顿号分隔，顺序同 `authors_en`）。
- 注意：`authors_catalog` 是目录页快照（可能只列部分作者）；`authors_en` 是词条页作者行。两者冲突时以 `authors_en` 为准并在 basis 说明。

### evidence

令牌（可多选，用 `+` 连接）：`题名自释`、`本地摘要`、`相关条目`、`PP映射`、`联网查证`。

## 纪律

- 每行四项裁定齐全；非 `KEEP` 的维度必须有 basis。
- 不臆造；不确定写 `HOLD`。
- 联网查证用 WebSearch/WebFetch（`philpapers.org/browse`、`plato.stanford.edu`），并在 evidence 记 `联网查证`。
- 输出前自检：行数 = 输入行数；`seq` 集合一致；无重复。
- 每 40 行落盘一次（写临时文件再 rename）。

## manifest

```json
{"slice":"sqNN","rows":100,"seqs":["1","2","..."]}
```

## 交付报告

完成后回复：切片号、行数、各裁定计数（cls/title/en/auth）、HOLD 明细（seq＋一句理由）。
