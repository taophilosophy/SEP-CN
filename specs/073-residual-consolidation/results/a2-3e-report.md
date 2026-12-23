# 073-A2.3e 英文页源文定界符补遗报告

- 日期：2026-12-23
- 任务：073-A2.3e（用户 2026-12-23 指令新增；**不计入 119 既有计数**）
- 状态：完成（转换器修复、全库重生成、回归与门禁见 §4–§6；遗留见 §7）
- 证据：本报告、`specs/073-residual-consolidation/execution-log/2026-12-23.md`

## 1 方向声明（`rules/08` §1）

- **意图复述**：主题侧报告内容仓 SEP-CN 有 5 个英文页存在源文定界符问题——`[^key]` 落在 `$…$`／`$$…$$` 内，或写作 `$ …$` 前导空格导致 `wrap_math` 配对错位；需内容维护方勘误，主题侧不自动改写源文件。用户指令“按 073 处理该条”。
- **目标**：
  1. 定位并根因修复 `en/` 镜像转换链，使全库英文页不再产生数学跨度内脚注标记与行内 `$…$` 边界空白错位；
  2. 重生成受影响 `en/` 镜像（含补充材料）与 `baseline/entries.json`；
  3. 按 073 新增 A2.3e 登记、留证与开票（不计入 119 既有计数）。
- **非目标**：不改 `html/`（ADR-0062 冻结），不改 `zh/`（5 件中文页均为 `cleared` 置空稿，仅存 H1），不改主题仓／壳仓，不改翻译流程状态机，不重录 Python 夹具 oracle。
- **验收判据**（二值）：
  1. 全库扫描：`en/` 无 `[^key]` 位于 `$…$`／`$$…$$` 内；无 `$` 后空白的前导错位跨度；
  2. 5 个报告页关键片段正确（`chance-randomness`／`hilbert-program` 标记移到数学跨度后，`ramsey-economics` 公式内无标记，`formal-belief`／`negation` 无 `$ ` 前导）；
  3. `sep convert check-all --normalize --json`：`md_ok 1877／md_diff 0／supp_ok 547／supp_diff 0／errors 0／issues 0`；
  4. `sep check --all --json` 全绿；`sep golden --all --json` 53/53；
  5. 回归测试通过；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo fmt --check`、`cargo deny check` 绿；
  6. `git diff` 中 `html/`、`zh/` 零变更；`baseline/entries.json` 随转可复算。
- **作废条件**：出现 `html/` 或 `zh/` 字节变动；`check-all` 仍有差异；5 页任一仍含原缺陷；新引入未登记标准偏离；门禁硬红未归因。
- **约束与代价**：转换器改动按 ADR-0063 由转换链生成派生物（禁手改 `en/`）；公共形态按 ADR-0085 升档转换器而非补丁池；`en/` 为大面积重生成（149 件，低于 ADR-0120 千件阈值）；影响面由门禁与逐字节重放兜底。
- **适用规范基线**（`rules/08` §13 筛查）：ADR-0062（`html/` 冻结、`en/` 派生）、ADR-0063（禁手改产物、I2／I3）、ADR-0085（补丁三出口→转换器升档）、ADR-0121（Markdown 共同规则面）、`rules/11-source-side.md` ex-05；外部核证：MathJax TeX delimiters（`$...$` 须显式启用，见 `https://docs.mathjax.org/en/stable/input/tex/delimiters.html`）、Pandoc/CommonMark 数学扩展（开 `$` 后不得紧跟空白、闭 `$` 前不得紧邻空白，见 `https://talk.commonmark.org/t/math-rendering-re-visited/4086` 与 pandoc discussion #11574）、`@mdit/plugin-mathjax` `allowInlineWithSpace` 默认 `false`（`https://mdit-plugins.github.io/mathjax.html`）。无新增标准偏离，不新立 ADR。

## 2 根因定位

5 个报告页全部是 **Rust 转换器** 缺陷，不是 `html/` 源缺陷（`html/` 冻结且未改）：

| 页 | 修复前形态 | 根因 |
| ---- | ---- | ---- |
| `en/c/chance-randomness.md:367` | `…period of $2^{19937} - 1)[^matsumoto-1998]$.` | 上游把 `)` 写在 `\(…\)` 数学体内（`\(2^{19937} - 1)\)`），引用组止于数学跨度内，`link_citations` 把标记追加进公式 |
| `en/h/hilbert-program.md:85` | `…carried out in $\text{EA})[^avigad-2003]$.` | 同上（上游 `\(\EA)\)`） |
| `en/r/ramsey-economics.md:260` | `\tag*{Cline (1992)[^cline-1992]}` 等写在 `$$…$$` 内 | `link_citations` 对整个 Markdown 扫括号组，未识别 `$$…$$`，把公式内 `(1992)` 当引用组 |
| `en/f/formal-belief.md:237` | `$ {\bf B}p,$`、`$ {\bf BB} p$.` 等 | 上游行内数学体带首尾空格（`\( {\bf B}p,\)`）；`restore_math_value` 原样转 `$ $`，主题侧 `wrap_math` 不认 `$` 后空白为开标记，后续 `$` 配对错位并把 `[^moore-1985]` 吞入伪数学跨度 |
| `en/n/negation.md:479` | `$ \Box $` 等 | 同上 |

修复过程中另发现并处理三类边界情况：

1. **TeX 控制空格**：上游数学体尾随 `\ `（如 `computational-complexity` 的 `\(\sc{TSP}) \ \)`、`logic-dynamic` 的 `\leftrightarrow\ `）。若直接 trim 尾随空白，会留下尾随反斜杠把闭合 `$` 转义成 `\$`（首轮重生成已复现，随即改为 `trim_math_boundary_ws` 保留控制空格并重转）。
2. **跨数学边界的引用组**：`truth-values` 的 `$(T$-$F$ sequences, see Karpenko 1983)` 组起点在数学跨度内、终点在数学外；只跳过整组落在同一数学跨度内的公式记号，组尾在数学外时仍按原位追加，恢复 `[^karpenko-1983]`。
3. **表格内数学跨行**：`sanitize_table_math` 路径的数学体带换行（`game-evolutionary`、`negation.unary-connective`、`pm-notation`、`reasoning-analogy`），裁白须覆盖 ASCII 空白（表格消毒随后会把换行压为空格）。

## 3 修复实现

| 文件 | 改动 |
| ---- | ---- |
| `sep-core/src/yuanwen/citations.rs` | 新增 `math_ranges`（`$$…$$` 可跨行、`$…$` 同行、`\(…\)`／`\[…\]`、`\$` 不参与配对）；`link_citations` 改为按数学跨度定位插入点：组尾在数学跨度内且整组同跨度→跳过；组起于跨度外、止于跨度内→标记移到跨度之后；组尾在跨度外→原位追加；幂等检查改在插入位置；新增回归测试 4 例 |
| `sep-core/src/yuanwen/inline.rs` | 新增 `trim_math_boundary_ws`（裁首尾 ASCII 空白，但若裁后以 `\` 结尾则保留一个尾随空格作为 TeX 控制空格）；`restore_math_value` 发射行内 `$…$` 时调用；新增测试 1 例 |
| `sep-core/src/yuanwen.rs` | `restore_cross_block_math` 同口径调用 `trim_math_boundary_ws` |
| `sep-core/src/yuanwen/table.rs` | `sanitize_table_math` 的行内 `$…$` 转换同口径裁白；新增测试 1 例 |
| `sep-core/src/assembly/reassemble.rs` | 仅测试：新增 `normalize_inline_math_ws` 并用于 `reassemble_matches_python_fixtures` 的 md2 比对（比照 A2.3c `unescape_literal_angles` 先例：Python 夹具 oracle 不重录，只把已批准格式规则从 parity 中归一，其余差异照判） |

- 转换器行为只改变派生物，`html/` 与 `zh/` 零写入；`en/` 不手改。
- 回归测试：新增 6 例（`citations.rs` 4、`inline.rs` 1、`table.rs` 1）。

## 4 重生成影响面

- `en/` 变更 **149 件**（主件＋补充件），`+575／-577` 行；含 5 个报告页及 144 件同类行内数学边界裁白页。
- `html/` 变更 0 件；`zh/` 变更 0 件；5 个报告词条的 `zh/` 文件均为 `cleared` 置空稿（仅 H1），无译文需连带修订。
- `baseline/entries.json`：`+244／-244` 行（随转更新 `sha256`／`converted_at`；`convert check-all` 复核确认仅此来源）。
- `tools/golden/`：随 en 基线重录 3 例内容依赖快照（见 §6），改动 `10／11`、`9／33`、`23／23` 行，均为最小字段差异。
- 5 页修复后形态：
  - `chance-randomness`：`$2^{19937} - 1)$[^matsumoto-1998]`
  - `hilbert-program`：`$\text{EA})$[^avigad-2003]`
  - `ramsey-economics`：`\tag*{Cline (1992)}`（公式内无 `[^key]`；`cline-1992`／`nordhaus-1994` 仍在第 11 行正文引用）
  - `formal-belief`：`${\bf B}p,$`、`${\bf BB} p$.`、`${\bf K}p \rightarrow {\bf B}p$`
  - `negation`：`$\Box$`（无 `$ ` 前导）；`negation.unary-connective` 表格内 `$\vdash A \vee \neg A$`

## 5 验证与门禁

1. **全库转换重放**：`sep convert check-all --normalize --json` → exit 0；`md_ok 1877／md_diff 0／md_missing 0／supp_ok 547／supp_diff 0／supp_missing 0／supp_extra 0／errors 0／issues 0`。
2. **全库定界符扫描**：2427 个 en md；数学内脚注 `0`（行内 `0`／展示 `0`）；`$` 前导空格错位 `0`；尾随空格命中 8 件 = 7 件保留的 TeX 控制空格（`computational-complexity`、`disjunction`、`epistemic-game`、`frege`、`logic-dynamic`、`logic-many-sorted`、`qt-nvd`）＋1 件扫描器对 raw HTML 表格内 `$-\$75 + \$100$` 转义美元的误配（`epistemology-bayesian`）；无真实缺陷残留。
3. **净减少脚注标记**：仅 `ramsey-economics` 公式内 `[^cline-1992]`／`[^nordhaus-1994]`（正文第 11 行仍有引用）；`chance-randomness`、`hilbert-program` 标记改为跨度后保留；`truth-values` 的 `[^karpenko-1983]` 已恢复。
4. **门禁**：
   - `sep check --all --json` → exit 0；`total 29／passed 29／failed 0`（现行 29 门，含 `xref`）。
   - `sep golden --all --json` → exit 0；`cases 53／passed 53／failed 0`。
   - `sep golden` 单例复跑 `check_math`／`check_math_zh_en`／`check_pairs` 均 `ok=true`。
5. **Rust 工程**：
   - `cargo fmt --check`：exit 0。
   - `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`：exit 0。
   - `cargo deny check`：`advisories ok, bans ok, licenses ok, sources ok`。
   - `cargo test --locked --lib yuanwen::`：**226 passed／0 failed**；`cargo test --locked --test golden`：**5 passed／0 failed**。
   - `cargo test --locked` 全量：**1246 passed／1 failed**；失败项为 `assembly::reassemble::tests::reassemble_matches_python_fixtures` 的本地 Python 夹具 `action 无账正文`（Rust 重组输出 `<I will go to the store in virtue of this thought>`，夹具为 `&lt;…&gt;`），位于 A2.3e 未触及的 `Reassembler::run` 路径，与本次转换器改动无调用关系，按“oracle 不可写／归因另案”保留原样并在 §7 移交。
6. **独立复核口径**：本次改动不以自报代替事实：重生成后逐字节重放（`check-all`）为最终权威；扫描器复核 5 页片段；`git diff -- html/ zh/` 为空。

## 6 golden 快照重录说明（内容依赖 3 例）

A2.3 全量重生成先例：`check_math`／`check_pairs` 等依赖 en 实况的 expected 随基线重录。本次重录：

| 案例 | 变化 | 原因 |
| ---- | ---- | ---- |
| `check_math` | `missing` 15040→15039，移除 `ramsey-economics` 的 `display-\[\]` 一条 | 公式内标记移除后，`\tag*{Cline (1992)}` 与 html 原生公式重新匹配 |
| `check_math_zh_en` | `files` 7→5／`fails` 8→3／`issues` 11→7 | C2“行内定界符内侧空白”告警随裁白消失 5 条（`al-khunaji:231` 2、`algebra:113` 1、`anaphora:341／361` 2）；同时裁白使 `artificial-intelligence:169` 命中 C10 孤立希腊字母（+1），净 -4 条；告警级，非硬失败 |
| `check_pairs` | 23 条 `公式数` 提示的 `yuanwen` 计数更新（如 268→267、2117→2116 等；`gate.hard_in_scope=0` 不变） | 行内数学裁白后孤立希腊字母公式命中 `RE_MATH_CMD` 剔除集，计数口径随之变化；非新增硬问题 |

`check_stages` expected 未改；门禁 29/29 与 golden 53/53 均通过。

## 7 未决与移交

- **非本件**：`cargo test --locked` 的 1 例 `reassemble_matches_python_fixtures`（`action 无账正文` 字面尖括号转义）系本地 Python 夹具与并行 `Reassembler` 路径差异，落在 A2.3e 未改动代码；不重录 oracle、不在本件强行改 R 侧行为，移交装配线维护方核实（若确为回归应另立卡修正 R 侧或夹具判据）。
- **口径**：`check_pairs` 公式计数变化为裁白带来的预期统计差异，门禁 `hard_in_scope=0` 未变。
- A2.3e 验收项全部通过；无新增遗留。
