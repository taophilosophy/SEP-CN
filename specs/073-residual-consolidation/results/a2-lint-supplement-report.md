# A2.2b／A2.3b／A2.5b 补遗增量报告（2026-12-12）

- 任务：073-A2.2b／A2.3b／A2.5b 的补遗（MD060、锚点解析、已知缺失基线）；用户 2026-12-11 批准多子代理，锚点模块由子代理新建、主代理接线。
- 状态：**补遗完成（首增量）**。MD060 与锚点解析落地；已知缺失基线使 `--strict` 只对新增缺失变红；硬红开关与三条命令 e2e 仍留下一增量。

## 1 本增量改动

| 项 | 内容 |
| ---- | ---- |
| MD060 | `checks/en_lint.rs` 按官方 `md060.mjs` 语义实现：compact（管道两侧恰一个空格，空单元格 `| \|` 一个空格）＋`aligned_delimiter`（分隔行管道列与表头按显示宽度对齐，CJK 记 2）；跳过含 HTML 标签的特殊表格与围栏 |
| 锚点解析 | 新增 `checks/en_lint_anchor.rs`（子代理按壳仓 `anchor_key`／`upstream_anchors` 移植）：`anchor_key`、`upstream_heading_keys`、`resolve_cross_page`、`notes_anchor_defined`；`en_lint` 对 `](../L/slug.md#anchor)` 与 `href` 调用解析，`notes.html#note-N` 按 §6.1 折叠校验；上游自身死锚 `recursive-functions#1.6` 豁免 |
| 已知缺失基线 | `results/a2-5b-known-missing.tsv`（30 处／19 目标）；`run`／`lint_md` 拆 `known_missing`／`new_missing`，`--strict` 只对 `new_missing` 判红；`lint_slugs` 的 `status` 同口径 |
| 报告形状 | `data` 增 `known_missing`、`new_missing`、`anchors_missing`；锚点缺失只报告不判红 |

## 2 验证

- `cargo test --locked --lib`：**493 passed**（`en_lint` 14＋`en_lint_anchor` 10）。
- `clippy -D warnings -D unsafe_code`：0；`fmt --check`：0。
- MD060 向量：compact 通过；分隔行错位报行 2；中文宽 4 对齐；管道多余空格报错。
- 锚点向量：上游 `id="KolmCompRand"` 与旧式 `<a name="2">` 均解析；缺上游件降级 Unverified；notes 锚点在主词条有定义返回 true。

## 3 全库扫描（2026-12-12，`bin/a2_lint_scan.py`）

`sep check en-lint` 扫 `en/` 全库 2,424 件，结果落 `results/a2-lint-supplement-scan.json`：

| 项 | 值 |
| ---- | ----: |
| 问题总数 | 421 |
| MD060 表格 compact／对齐 | 255 |
| html-purity（CommonMark 会吞的标签） | 113 |
| MD049 下划线强调 | 53 |
| 有问题件数 | 145 |
| 本地链接缺失 | 30（全部命中已知基线，新增 0） |
| 锚点确认缺失 | 5（见 §3.1） |

### 3.1 锚点口径

- 跨页标题锚点：按上游 `id`／`<a name>` 解析（壳仓 `anchor_key` 同口径），上游自带断锚 `recursive-functions#1.6` 已豁免。
- `notes.html#note-N`：主词条 Notes 节须有 `[^note-N]:` 定义；绝对 URL（`/entries/<slug>/notes.html#note-N`）按 URL 里的 slug 归属，不按所在文件。
- 确认缺失 5 处：`evil#note-alternate`、`logic-normative#note-origref13`、`natural-deduction#note-note24figa`／`note-note25figa`、`possibilism-actualism#note-ProofOfCBFBox`。均只报告不判红；处置待裁（勘误表／白名单／转换器修复）。绝对 URL 的 `argument#note-25` 已按 URL 归属 `mohist-canons`（该处有定义），不再误报。

### 3.2 421 处的定性

- **MD060 255 处**：12-10／12-11 Python 回写件未过归一（盘面表格分隔行按旧宽度），属可修数据缺陷；转换器归一输出已合规。
- **html-purity 113 处**：上游实体编码的可见文字（`&lt;gold&gt;`→`<gold>`）在 `inline.rs` 解码后未回转义；按 CommonMark 标签口径只计会被吞的 113 处（审计宽口径是 216 处／52 件）。
- **MD049 53 处**：真实下划线强调（须改星号）；URL／链接目标内的下划线已掩码，不再误报。
- MD022：`en/SUMMARY.md`／`en/SUMMARY-en.md` 为转换侧生成索引，按 `.markdownlint-cli2.jsonc` 的 ignores 豁免，故为 0；词条件现无此问题。
- 以上除纯度修复需写 en 外，MD060／MD049／MD022 均可由转换器归一或格式补丁解决，待批准后批量处理。

## 4 验证

- `cargo test --locked --lib`：**495 passed**（`en_lint` 16＋`en_lint_anchor` 10）。
- `clippy -D warnings -D unsafe_code`：0；`fmt --check`：0。
- MD060 向量：compact 通过；分隔行错位报行 2；中文宽 4 对齐；管道多余空格报错。
- 锚点向量：上游 `id="KolmCompRand"` 与旧式 `<a name="2">` 均解析；缺上游件降级 Unverified；notes 锚点在主词条有定义返回 true。
- 真数据：`action` issues 0／missing 0；`evil.alternate` 仅 1 条锚点缺失；全库缺失 30 全在基线、`new_missing` 0。

## 5 未做

- `--en-lint-gate` 硬红开关与退出码映射（compare 3／detect-updates 1／reopen 3）。
- 三条命令的可红可绿 e2e（临时树夹具）。
- 421 处的批量修复（纯度 113 需写 en，须批准）。
- golden 案例（MD004／MD022／MD049／MD060、相对／绝对／归档链接）。
- 6 处锚点缺失的处置裁定。
