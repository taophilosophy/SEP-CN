# 数学公式修复的阶段补丁登记（2026-12-07）

用户指令：“对观察项复核后提出建议；数学公式修复 1.1、1.2、1.3 补丁，在阶段 1.1、1.2、1.3
的补丁修复数学公式。”

本文件把 2026-12-07 的公式修复按 `specs/063` 阶段总表落到对应节点，并说明为何**不进**
`baseline/en-patches/` 的 HTML 补丁池。

## 1.1 — mirror.catalog-recheck（目录抓取与四方互转）

- **结论：不适用。** 本阶段只处理 `contents.html` 四方互转与目录账，不触碰词条正文与公式。
- 无补丁、无代码改动。

## 1.2 — mirror.refetch-recheck（HTML 重抓·基线·转换）

### 1.2.2 extract.convert：转换层补丁三件（壳仓 `builder`）

| 补丁 | 缺陷 | 修法 | 证据 |
| ---- | ---- | ---- | ---- |
| A | `transform_segment` 不识数学区，把公式里的 `^{}`／`_{}` 转成 `<sup>`／`<sub>`，MathJax 收到坏公式 | 识别 `$…$`、`$$…$$`、`\(…\)`、`\[…\]` 四种数学区并原样透传 | `math_mode_tests` 3 项 |
| B | pulldown-cmark 仍把公式里的 `_`、`*`、`[` 当强调／链接，拆坏公式 | `wrap_math`：仅对含敏感字符的公式插 `sep-math` 容器，并把敏感字符转数字实体（浏览器解码后 MathJax 读到原字符） | `wrap_math_*` 2 项 |
| C | `\unicode{xNNNN}` 依赖 MathJax unicode 扩展，单文件 `tex-svg.js` 未带该扩展 | `replace_unicode_macros` 在暂存层把码位直接换成字符（U+2040／U+2044，4 处、3 文件） | 单测 1 项 |

同批附带的题区修复：中文首发行裸斜体 `*首次发表于…*`（habermas 形态）此前漏剥，正文与
题区重复；`strip_leading_meta` 放宽到同时接受 `> *…*` 与 `*…*`，测试 `strips_zh_pubinfo_bare_italic`。

- 证据：builder `cargo test` 15 项绿；`zola build` 4,329 页 0 错误。
- 提交：壳仓 `1cdba98`（A/B/C）；本题区修复随本卡提交。

### 1.2.3 extract.fidelity：保真不变量

- 公式属“文字层”还是“格式层”：本次修复只改**暂存层的数学区识别与转义**，不改 `en/` 文字与
  `html/` 字节（ADR-0062）；I2 重放等值、I3 词元流等值不受影响（公式文本保留）。
- 无需新增补丁；公式破坏由 1.3.4 的格式闭合兜底。

### 1.2.6 mirror.patch-recheck：为何不新增 `baseline/en-patches/P-xxx`

- 补丁池定义：对**冻结 HTML** 的格式层 find/replace，一补丁一文件、命中计数硬校验（ADR-0062/0063、ADR-0085）。
- 本次三类问题均属**转换/渲染层**，不是 HTML 文本错误：
  - A、B 是转换器/构建器的识别缺陷；
  - C 是 MathJax 扩展缺失，内容本身是 SEP 的合法写法。
- 因此不生成 HTML 补丁；若强行做成 `html/` 补丁，会把“转换器缺陷”伪装成“上游笔误”，
  混淆 ADR-0085 的 origin 二分类。

## 1.3 — mirror.change-settle（上游同步与建账交割）

### 1.3.4 extract.format：格式闭合补丁（`sep-core/src/checks/format_closure.rs`）

在 ex-05 的“定界符配对”项下补三项检查：

| 规则 | 判据 | 作用 |
| ---- | ---- | ---- |
| `math-html` | 行内 `$…$` 内含 `<sup>`／`<sub>`／`<em>`／`<strong>` | 拦住“Markdown 拆坏公式”的产物 |
| `math-paren` | 全文 `\(` 与 `\)` 数量不等 | 捕获未配对的行内公式 |
| `math-bracket` | 全文 `\[` 与 `\]` 数量不等 | 捕获未配对的 display 公式 |

- 级别：与 ex-05 现有 issue 一致（error），`pass` 需三项全过。
- 现状：2026-12-07 抽样 `en/a/artificial-intelligence.aixi.md`、`en/b/belief-merging.md`、
  `en/h/habermas.md`，`math-*` 均 0 命中（并行重转已清公式内 HTML）；`html-entity` 旧问题
  仍在（32 条，与本卡无关）。
- 测试：`math_html_and_delimiters`、`clean_math_passes`；`checks::format_closure` 11 项绿。

## 上游遗留（不改渲染层）

`en/l/logic-dynamic.md` 的 `\(V(\Delta\alpha) = \{x: \) … \}` 是**跨公式**的大括号构造
（`\{` 在第一个公式、`\}` 在最后一个公式），单个公式内未闭合，MathJax 无法解析。属 SEP
原文写法；修它需合并公式或改写数学语义，归内容层勘误（`baseline/en-errata`），不在本卡。
