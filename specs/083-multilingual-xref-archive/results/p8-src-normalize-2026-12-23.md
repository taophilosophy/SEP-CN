# P8 原文标准化全量落地（2026-12-23）

- 依据：用户裁定「原文标准化与句子差异 全部 260 条」「准确性全量核、禁止抽查」「版次按发布时间＋文内信息分析」
- 产物：`baseline/xref/src/<edition>/<slug>.jsonl`（段级）、`baseline/xref/src/manifest.jsonl`
- 门禁：`sep check xref` → admitted 257／pending 50／rejected 13，violations=0

## 1 版次三态（catalog）

| `edition_basis` | 条数 | 可信度 | 说明 |
| ---- | ----: | ---- | ---- |
| `explicit` | 123 | 高 | 条目字段明确标注 |
| `text-url` | 65 | 高 | 译文题注直接引用 `archives/<edition>/entries/<slug>/` |
| `pub-date-upper-bound` | 69 | 低 | 仅按译文发布时点取最近归档，属**上限推定**，标 `edition_confidence=low` |
| 未知 | 2 | — | `moral-dilemmas` 无日期；`concepts-god` 非 SEP 条目 |

- 推定口径写死：SEP 每季为全部条目生成归档，故「取 ≤ 发布时点的最近归档」只能给出**上限**，不等于译者实际所据版次；评价的「底本可核性」按三态给分（explicit／text-url 满分，upper-bound 折扣）。

## 2 全量抓取与标准化

| 指标 | 数值 |
| ---- | ----: |
| 目标条目 | 257 |
| 成功 | **255** |
| 段落总数 | **65,943** |
| 正文字符 | **23,986,888** |
| 体积 | 42 MB |
| `raw_sha256` 覆盖 | 255/255（raw HTML 未落盘） |

- 清洗：只取正文容器（`#article` → `#aueditable` → `#content` 回退），剔除导航、页眉页脚、版权行、归档横幅。
- 分类：`role=body|note|bib|related`，按最近 `h2` 标题判定（Bibliography／Notes／Academic Tools／Other Internet Resources／Related Entries）。
- 归一化：`&nbsp;` 转空格、软连字符删除、连续空白折叠、去零宽字符；引号与破折号保留原字符（不做直弯转换，避免篡改引文）。
- 结构：段级一行，`p_id=<edition>/<slug>#<role>.pNNN`，含 `heading`／`order`／`sha256`。

## 3 未完成 2 条

| 条目 | 状态 | 处置 |
| ---- | ---- | ---- |
| `pt-sif-ufpel-15616889__sin-christian` | 归档 404（Winter 2010 无该 slug） | 记 `slug_not_found`，不参与句子差异；评价扣「底本可核」 |
| `pt-sif-ufpel-15616939__concepts-god` | 页面过短（非 SEP 条目） | 同上；另需核该册译文是否实为别条 |

## 4 准确性口径（用户裁定：全量、禁止抽查）

不采用「每条抽 2 段」的人工抽检，改为**全量机械代理**，逐条计算、可复算：

1. **段落覆盖**：每个中文段必须有英文跨度（对齐表 `en_span ≥ 1`），覆盖率 <100% 即扣分；
2. **数字与年份**：抽取中英段落中的数字串（含年份、卷期、页码），全量集合比对，缺失／新增逐条记账；
3. **术语与人名**：`lex` 的 `clean` 切片与 `terms.tbx`／`persons.tbx` 全量比对，冲突率入分；
4. **未译长串**：段内 ≥25 字母连续串全量检测；
5. **比例异常**：段级 `zh/en` 比全量统计，偏离区间即标。

以上均输出 `eval/accuracy-proxy.jsonl`（逐条＋逐段依据），不写「人工抽检」。

## 5 下一步（同批指令内）

1. `diff/sentence-diff.jsonl`：`src/<edition>` ↔ `en/` 逐句比对（相似度 ≥0.92 判同），差异句写 `align/scope.jsonl` 并标 `proofread_scope=excluded`；同时产 `included` 清单。
2. `align/toc-crosswalk.jsonl`：节标题译文 ↔ `en` 标题 ↔ `zh/SUMMARY.md`。
3. `eval/`：七维评分（中文榜 35、非中文榜 222），`accuracy-proxy` 全量，`评价书.pdf`。
4. 2 条未完成条目的替代版次探测与册内复核。

## 6 边界

- `src/` 只存**已清洗归一化**文本；raw HTML 未落盘，只有 manifest 的 `raw_sha256`／`url`／`bytes`／`fetched_at`。
- 非中文条目不翻译、不参与三表（§16）；本轮 221 条 pt ＋ 1 条 ja 已完成原文标准化，供差异标记与评价使用。
