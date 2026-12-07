# 0122. en Related Entries 本地交叉引用

accepted | 2026-12-07（用户 2026-12-07 裁定）

## 背景

用户 2026-12-07 指出：`en/` 的 Related Entries 没有有效的交叉引用到本地英语原文 markdown。

实测（2026-12-07，源 `html/*/index.html` 的 Related Entries 节）：

* 1,875 个条目有 Related Entries；
* 共 **21,169 条条目链接**，指向 1,938 个不同 slug；
* 绝大多数是相对链接 `../<slug>/`（约 21,122 条），另有 47 条绝对链接 `https://plato.stanford.edu/entries/<slug>/`（含 1 条归档版 `/archives/.../entries/`）；
* 转换器 `link_replace` 只处理锚点、脚注、图片、相对 `.html` 补充材料和 `http(s)`；**对 `../<slug>/` 没有分支，直接返回纯文本**，所以约 2.1 万条交叉引用被静默降级为无链接文字；少数绝对链接落进 `http(s)` 分支被保留成外链，造成同一节“有的外链、有的裸文字”的不一致。
* 本地目标核查：**262 处链接指向 132 个 `en/` 中不存在的 slug，分布在 190 个源词条**。清单见 `specs/070-full-rust-migration/results/en-related-links-missing-2026-12-07.tsv`（`atonement&page=index.html` 误报已剔除）。

用户裁定：

1. **绝对链接也必须链接到本地**；
2. 无法指向的失效链接**先统计告知，不得自行回退外链或删除**；
3. 本地 `en` 的 Related Entries 必须指向本地自己，作为最佳策略；
4. 本条同时作为 1.1／1.2／1.3 阶段的要求之一。

## 决策

1. **本地化范围**：
   * 相对 `../<slug>/`（可带锚点）→ `../<letter>/<slug>.md`；
   * 绝对 `http(s)://plato.stanford.edu/entries/<slug>/` 与 `http(s)://plato.stanford.edu/archives/<edition>/entries/<slug>/` → 同一本地目标；
   * 非 SEP 条目的外链（Wikipedia、出版社、存档库等）保持外链，不改。
2. **路径**：从当前 `en/<letter>/<slug>.md` 出发，目标写作 `../<target_letter>/<target_slug>.md`；`target_letter` 取目标 slug 首字符（字母小写；非字母记 `1`），与 `en/` 目录布局一致。
3. **链接文字**：保留原文；文字内的 `[`／`]` 按 `rules/01` 转义为 `\[`／`\]`，避免在第一个 `]` 处断链。实现用内部占位符避开 `esc_lit` 的反斜杠加倍，末尾还原。
4. **失效链接**：本地目标不存在时，链接**仍保持本地 `.md` 形态**，不改为外链、不降级为纯文本、不静默删除；转换结果 JSON 增 `missing_entry_links`，全量报告落 `specs/070-full-rust-migration/results/en-related-links-missing-<date>.tsv`。缺口的处置（补抓、别名、还是显式外链例外）由用户另行裁定。
5. **阶段要求**：
   * 1.1 目录链：`apply-add`／`rebuild_catalog`／`summary_sync` 触发 `en/` 重建后，受影响件的 Related Entries 必须为本地链接；新增缺失目标入报告。
   * 1.2 转换器链：`link_replace` 单测覆盖相对／绝对／归档／内层方括号；转换输出逐件检查本地链接；缺失清单随转换 JSON 返回。
   * 1.3 交割链：`compare`／`detect_updates`／`reopen`／`retranslate` 触发 `en/` 变更后复跑本地链接检查；上游新增缺失目标须显式报告，不得静默带入。
6. **非条目文件**：`en/README.md`、`en/SUMMARY.md`、`en/SUMMARY-en.md` 不属词条转换面，另行处理；不改其链接策略。

## 后果

* **正面**：Related Entries 从 2.1 万条裸文字变为可导航的本地 markdown 链接；相对／绝对／归档三种上游形态统一；断链不再被外链或纯文本掩盖，全部可计数、可复核。
* **代价**：262 处本地目标缺失会暂时成为本地死链，等待用户裁定补抓或别名；全量重转后需跑链接审计。
* **不改变**：`html/` 绝对冻结、`en/` 文字忠实、I2／I3、补丁准入、提交即推。
* **已验证**：23 件已译条目写盘后 markdownlint 0 issue；11 个主条目 I2 gate 与 I3 deep 均 0；`action` 的 Related Entries 已输出 `../s/shared-agency.md` 等本地链接。

## 补记（2026-12-07 上游状态 triage）

对 132 个缺失 slug 做 SEP 官方 HEAD／GET 只读核查：

| 分类 | 数量 | 说明 |
| ---- | ----: | ---- |
| 404 | 75 | 旧 slug，上游无页面 |
| HTTP 200 但 `Not Yet Available` | 54 | SEP 占位页，尚无正文 |
| HTTP 200 但 `Document Not Found` | 3 | 软 404 |
| 实际可补抓的已发布词条 | **0** | 无 |

因此“先补抓”实际不可行。按用户 2026-12-07 复核口径：**以旧链接 URL 的实际标题判断**——57 个 HTTP 200 中 **54 个 “Not Yet Available”、3 个 “Document Not Found”**，75 个 404；**没有任何可确认的别名**。此前 17 个安全别名／8 个语义近似全部撤回，不建别名表；**132 个目标（262 处链接）全部保持本地死链**，作为已知缺口登记，不回退外链、不降级纯文本、不删链。清单：

* `specs/070-full-rust-migration/results/en-related-links-upstream-2026-12-07.tsv`
* `specs/070-full-rust-migration/results/en-related-links-canonical-2026-12-07.tsv`
* `specs/070-full-rust-migration/results/en-related-links-resolution-2026-12-07.tsv`

## 落点

* `sep-core/src/yuanwen/inline.rs`：相对／绝对／归档链接本地化；内层方括号占位转义；单测。
* `sep-core/src/yuanwen.rs`：`missing_entry_links` 收集与转换 JSON 字段；不写外链回退。
* `specs/070-full-rust-migration/spec.md` §2.1、`tasks.md` T031／T032／T034。
* `specs/073-residual-consolidation/tasks.md` A2.2b／A2.3b／A2.5b。
* `rules/11-source-side.md` ex-02：交叉引用本地化与缺失报告。
* `rules/adr/README.md`：索引增 0122。
* `specs/070-full-rust-migration/results/en-related-links-missing-2026-12-07.tsv`：缺失清单。
