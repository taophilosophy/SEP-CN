# A2.3 全量归一差异逐 hunk 判定报告（2026-12-17）

- 目的：对 073-A2.3 的“全量归一决策”逐差异判断（用户 2026-12-16：“逐个判断差异”）：不整批盲目重生成；先为每个差异 hunk 定性，修转换器缺陷，再决定是否重生成。
- 基线：当前 `en/`（旧盘面，含 12-07 归一＋12-11 Python 回写混合态） vs 当前 Rust `sep convert entry --normalize` 全库输出（release，基提交 `6c6a1be47`＋本报告转换器修复）。
- 范围：`baseline/entries.json` 全量 1,876 条目主件＋547 补充件；Python 当前 oracle 959 件（`a2_3_python_oracle.py`，覆盖全部含差异 slug 及新增差异 slug）。

## 1 数量（口径：文件／hunk）

| 项 | 主件（1,876） | 补充件（547） |
| ---- | ----: | ----: |
| 与旧盘面逐字节相同 | 39 | 443 |
| 仅 `<table …>` 属性不同（其余全等） | 920 | 23 |
| 其他差异 | 917 | 81 |
| 转换错误（exit≠0） | 0 | 0 |

- 差异文件合计 **1,941 件**（主件 1,837＋补充件 104）；差异 hunk **5,451 个**（`a2-3-diff-dispositions.tsv`，每行给 file／line／category／disposition）。
- 逐 hunk 判定账 **0 条未归类**（最后一轮 `a2_3_dispositions.py`：`leftover content-sync hunks: 0`）。

## 2 本轮发现并修复的转换器缺陷（先修后判）

| 编号 | 缺陷 | 证据（修复前） | 修法（文件） | 修复后 |
| ---- | ---- | ---- | ---- | ---- |
| B1 | 特殊表格保留 HTML 分支（`--normalize`）不展开 `local.js` 宏 | 18 文件 877 处宏名残留（`\bfrac`／`\state`／`\nicefrac`／`\s` 等）；其中 9 文件为旧盘面已展开的回归 | `yuanwen/table.rs::sanitize_table_math`：在 `\(...\)`／`\[...\]`／`$...$`／`$$...$$` 数学跨度内 `macros::expand_active` | 全库残留宏 **0**（`residual macros total 0 files []`） |
| B2 | 特殊表格内字面 `$` 不清洗：`$100,000` 直出、`$\(5\)` 合并成 `$$5$` | `decision-theory-descriptive` 表 `$\(5\)`→`$$5$`、`taxation` 表 `$100,000`；MathJax 会把 `$$` 当定界符 | 同文件：独立字面 `$`→`&#36;`；紧邻 `\(...\)` 的 `$\(…\)` → 单个数学跨度 `$…\$…$`（旧盘面 `$\$5$` 形态） | `$100,000`→`&#36;100,000`、`$\(5\)`→`$\$5$`；单测 `special_table_expands_macros_and_escapes_literal_dollar` |
| B3 | 归一化文字规则不识别数学跨度：`escape_undefined_refs` 在 `$(a)[b]$` 内插 `\[`；`escape_quote_backticks` 在 `$R`y$` 内插 `\``；`escape_stray_at` 在 `$w_@$`/`$\mathtt{@_a p}$` 内插 `\@`；规则还改写原始 HTML 表格块行 | 跨库审计：数学内新插入反斜杠 166 处（如 `boole` `$$...[(a+b)^2...]...$$`、`disjunction` `[\phi]`）；`@` 19 文件 | `yuanwen/normalize.rs`：`math_ranges()`＋`stash_math_spans()`（`$$…$$`／`$…$`／`\(…\)`／`\[…\]`，`\$` 转义不闭合），在 `stash_protected_spans`、`escape_quote_backticks` 暂存；`is_html_table_line()` 跳过原始 HTML 表格行（含 `> ` 前缀）。`escape_undefined_refs` 暂存数学/HTML 标签后不再命中；`normalize_bare_urls` 的括号跨度改为**重叠即跳过** | 复审计：数学内新增反斜杠 **0**；`normalize_keeps_math_and_html_table_untouched`／`url_label_in_footnote_line_untouched`／`footnote_definition_leading_math_keeps_brackets` 单测 |
| B4 | 裸 URL 自动链接误包链接文字：旧归一器把 `[https://…](../x.md)` 包成 `[<https://…](../x.md)>`，破坏链接（旧盘面实存 71 处 hunk 于 `analysis.bib1`／`benjamin`／`buber` 等） | 旧盘面 `[<http://www.ditext.com/…](http://…)>` | `normalize_bare_urls`：URL 起点与 `[` 跨度重叠即跳过（不再要求整段被 `[…]` 包含）；新输出 `[https://…](…)` 合法 | 71 个 `url-autolink-fix` hunk 全部为修复；仍保留源文本自身字面 `\<url>` 语义（`genotype-phenotype` 源 HTML 文字层 `&lt;…&gt;` 不改） |
| B5 | `REF_DEST_RE` 与数学暂存顺序：脚注定义行首为数学（`[^note-21]: $\textrm{Trans}(\varphi )[u]$ …`）时 URL 正则先截断数学跨度，残留 `\[`；以及暂存值内含早先占位导致 `\x18/\x19` 漏出 | 17 文件 `md 哨兵泄漏` exit 3；`logic-many-sorted` 1 处 `\_[u]` | `stash_protected_spans` 恢复“先数学后引用定义 URL”；`restore_spans` 循环替换到不动点（嵌套占位）；单测 `footnote_definition_leading_math_keeps_brackets` | 收 0 错误；数学内转义 0 |

- 说明：B3/B4 的 `escape`／`url-autolink-fix` hunk 在旧盘面已存在缺陷形态，修复后新输出与旧盘面不同，属于本轮的“修 Rust 后接受新值”，不是降判据。

## 3 逐 hunk 判定汇总（`a2-3-diff-dispositions.tsv`）

| 组 | hunk 数 | 判定 | 依据 |
| ---- | ----: | ---- | ---- |
| 表格属性保真 `table-attr-preserve` | 2,315 | **接受（新值）** | B3.1 并发提交 `6cbfdb498` 修复 `render.rs` 丢 `<table class/id>` 属性（往返测试 `raw_special_table_keeps_attributes`）；旧盘面丢属性 → 新盘面按源属性写回。 |
| 格式归一 `ordered-list-normalize` | 1,696 | **接受（新值）** | MD029 `one_or_ordered` 归一到 `1.`（含 `> ` 块引用内列表；Python 当前 oracle 同）。 |
| `blockquote-blank-normalize` | 62 | 接受 | MD028 块引用段落／列表空行归一。 |
| `escape-*`（underscore 44／at 27／backtick 16／literal-tag 5／bracket 2／period 1＋组合） | 105 | 接受 | normalize 对文字层字面 `_ @ ` < > . [ ]` 的最小转义（ADR-0121/rules 11；数学、HTML 表格、代码跨度已跳过）；`\@` 仅余正文电邮样式（`AI@50`、Twitter handle 等）。 |
| `table-shape-normalize`／`table-format-normalize` | 58 | 接受 | 规则 11：普通表→pipe 表、特殊表（`rowspan/colspan`、空表头、ragged、嵌套）留 HTML；pipe 表分隔行 MD060 compact 对齐；`computational-linguistics` 表内 `\_` 转义＋对齐。 |
| `link-label-trim` | 19 | 接受 | 链接文字／图片 alt 首尾空白清理（MD 语法保护；与 Python oracle 一致）。 |
| `supsub-html`／`greek-letter-text` | 17／6 | 接受 | PDF 保真：`<sup>/<sub>` 保留 HTML 形态（rules 11）；孤立希腊字母文字化（ADR-0049）。 |
| `notes-link-normalize`／`notes-crosspage-link` | 45／1 | 接受 | `[footnote N](notes.html#note-N)`→`[^note-N]`；补充件跨页 `../e/evil.md#fn-note-alternate`（ADR-0075 跨页脚注）。 |
| `footnote-ref-sync`／`link-anchor-sync` | 584／357 | 接受 | 新增 `[^key]` 引用 1,427 处 **全部**出现在当前 Python oracle；本行新增锚点 447/449 在 Python oracle（余 2 条同前缀目标存在）。 |
| `math-python-oracle-sync`／`python-oracle-sync` | 40／29 | 接受 | 新输出片段与当前 Python oracle 一致（如 `epistemic-game` 数学定界符平衡修复、`decision-theory` `\$$1$M`、表内宏内容、`notes` 链接）；oracle 确认脚本见 §4。 |
| `math-python-oracle-sync`（含组合） | 40＋13 | 接受 | 宏展开（含 B1 修复）、`\lt/\gt`、`\begin{align}` 规范化、`\nicefrac` 展开、`\mathbin{\&}` 等，均有 `math-python-oracle-sync` 或转换器单测依据。 |
| 表格形状转换（`inheritance-systems` 等） | 含上方 37／21 | 接受 | `inheritance-systems` 的 `colspan` 表从旧 pipe 表转 HTML 特殊表（保留 colspan／版式属性）；`possible-worlds` 普通表转 pipe 表（Python oracle 同）。 |

- **未归类：0**。所有 5,451 hunk 的 `disposition` 均为 `accept`；旧盘面中由 B3/B4/B5 造成的缺陷形态改写为新值，其余为归一规则／转换器与 Python 当前同步／B3.1 属性保真。

## 4 复算命令

```sh
# 1) 采集当前 Rust 归一输出（需 release 二进制）
cargo build --release --locked -p sep-core
python specs/073-residual-consolidation/bin/a2_3_collect_norm.py        # → state/a2-3-norm-outputs.jsonl
# 2) 当前 Python oracle（内存捕获，不写盘）
python specs/073-residual-consolidation/bin/a2_3_python_oracle.py       # → state/a2-3-python-outputs.jsonl
# 3) 逐 hunk 判定账（本报告 §3）
python specs/073-residual-consolidation/bin/a2_3_dispositions.py        # → results/a2-3-diff-dispositions.tsv（5451 行）
# 4) 门禁/回归
cd sep-core && cargo fmt --check && cargo test --locked && cargo clippy --all-targets --locked -- -D warnings -D unsafe_code
sep check --all; sep golden --all
```

## 5 待批（ADR-0120）

- 当前差异覆盖 **1,941 个 `en/**` md 文件**（主件 1,837＋补充件 104），**≥1,000 件**，触发 ADR-0120（en 千文件变动前置批准）。
- 建议指令（获批后）：`sep convert all --write --normalize`（写 `en/`＋`baseline/entries.json`），随后全量复跑 `sep check --all`、`sep golden --all`、`cargo test/clippy/deny`，`sep convert check-all --normalize` 应达到全库逐字节一致（当前 39 主件＋443 补充已一致，其余差全是本报告 §3 已判项）。
- 获批并复验后：按 A2.3／A2.4 删 `yuanwen.py`／`parser.py`／`en_patch_lib.py`（A0.0 同批记录），关闭 A2.3／A2.4。
- 若否决：保留混合态（`convert check-all --normalize` 仍非全等），A2.3 不得标完成；B1–B5 修复仍应保留（独立缺陷）。

## 6 验证留档（本轮实跑）

- `cargo fmt --check` 0；`cargo test --locked` **1113 passed**（lib）＋集成 golden 5／merkle 3／termbase 4 全绿；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 0；`sep golden --all` **53/53**（修 ADR-0126 直角引号后）；`sep check quotes` 0；`sep check --all` 27/27（本轮复验记录见执行日志）。
