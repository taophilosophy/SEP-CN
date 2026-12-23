# A2.3c HTML 纯度修复（反斜杠转义）报告（2026-12-13）

> **历史快照（2026-12-13）**：本报告主体为 2026-12-13 修复记录，旧数字（113→0、189／43 件、notes 残留 62 条／27 件等）保持当时口径；2026-12-19 复核与整改见文末“2026-12-19 复核整改”节。

- 任务：073-A2.3c。用户 2026-12-13 裁定：弃行内代码方案，改**反斜杠转义**。
- 结论：**完成**。113 处→0；真实 markdownlint 全库 0 issue；顺带修复 2 处重生成回归与 3 类判据分叉。

## 1 缺陷与方案

上游以 HTML 实体 `&lt;life&gt;`、`&lt;dicendum&gt;` 写的**字面尖括号**，解码后成 CommonMark 标签形态。Zola 0.23.6 实测输出 `<p>… <life is good> …</p>`——未知元素被浏览器丢弃，**正文文字真丢失**。

四方案实测（I3 字母多重集、markdownlint 0.42.2、Zola 渲染、pandoc 两方言）：

| 表示 | I3 | 渲染 | 含强调样本 |
| ---- | ---- | ---- | ---- |
| 裸 `<…>`（修复前） | 基准 | **丢字** | 斜体保留 |
| 命名实体 `&lt;` | **+lt/gt 字母，破坏** | 普通文本 | 保留 |
| 数字实体 `&#60;` | 不变 | 普通文本 | 保留 |
| 行内代码 | 不变 | 等宽，`*b*` 变字面星号 | **回归** |
| **反斜杠 `\<…\>`（采用）** | **不变**（反斜杠非字母） | 普通文本 | **保留** |

用户裁定行内代码后改提“只给 < 和 > 加转义”，实测反斜杠方案在三项上均优于行内代码，且 `en_lint` 天然放行（`\>` 破坏标签语法）。**必须两端成对**：只转 `<` 仍被判纯度红（实测），恰好当“成对”守卫。

另核实：`{ancient-political}` 类 4 处含强调样本**本不在 113 内**（不匹配 CommonMark 标签语法，渲染也不丢字），故转义方案**无需任何例外清单**。

## 2 实现

- `en_lint::literal_tag_spans`：新 `pub(crate)` 判据函数（TAG_RE ＋ INLINE_OK 白名单），转换器与判据共用——**转换器所修的正是判据所判的对象**。
- `inline::escape_literal_tags`：`unescape` 与空白折叠之后、数学占位恢复之前调用；非白名单标签形态两端加 `\`，前导反斜杠奇偶判定（`\<` 已转义不重复）。
- Python `tools/yuanwen.py` 同步：`LITERAL_TAG_RE` ＋ `_escape_literal_tags`，同规则同位置。
- 单测：`literal_angle_brackets_escaped`（含“不匹配语法不处理”与白名单反例）。

## 3 重生成与两处回归修复

写前前置门（`bin/a2_3c_precheck.py`）：42 主 slug＋补充件逐件 dry-run，归一后与盘面比较——差异仅限本次规则＋转换器既有修正（引用标记补齐、有序编号），全过后 45 件 `--normalize --write` 重生成（`bin/a2_3c_regen.py`）。

重生成暴露两处真实回归，均在转换器层修复（禁手改 en）：

| 回归 | 定性 | 修法 |
| ---- | ---- | ---- |
| MD029 有序列表（`ibn-rushd-natural` 6 处） | 列表被段落打断时递增编号违规（配置 `one_or_ordered`） | `normalize_list_markers` 恢复全 `1.` 归一；Python `list_to_md` 同步 |
| MD051 脚注回指（`fundamentality` 1 处） | `[note N](notes.html#note-N)` 被转 `#fn-note-N`，markdownlint 判无效片段 | `fix_crossrefs` 改为转脚注引用 `[^note-N]`（渲染器自生成回链）；Python `_fix_notes_links` 同步 |

## 4 判据分叉修复（既有缺陷，本轮暴露）

复扫发现 `en_lint` 与真实 markdownlint 分叉 310 处假红（上轮 `a2-lint-supplement-scan` 报 0，属分批扫描漏报）。三类根因：

1. **MD060 尾管道**（257 处）：`row_cells` 把行首行尾管道都放进位置表，尾管道恒等于行宽，表头与分隔行必然不等。官方 `md060.mjs` 的 `aligned_delimiter` **只比列间管道**（`tableCellDivider` 不含首尾）。
2. **MD060 反斜杠宽度**（190 处）：`row_cells` 转义分支漏计 `\` 自身显示宽度，含 LaTeX 的表头整体低估。
3. **MD049 误报**（53 处）：转义下划线（`\_\_\_\_` 书名占位）、`\(…\)`／`\[…\]` 数学、裸上下标 `2^{ℵ_{α}}`、URL 内转义、管道表格内 `_` 均非强调。

修法：位置比较收窄为中间管道；`\` 计宽；掩码补 `ESCAPED_RE`、数学两定界、`SUPSUB_BRACE_RE`；MD049 跳过 HTML 表格与管道表格行。新增回归测试 `md049_ignores_escaped_underscores_math_and_pipe_tables`。

## 5 验证

- `html-purity`：113→**0**（全库 2,424 件分批复扫）。
- 真实 markdownlint 0.42.2：en 全库 2,422 件 **0 issue**。
- `en_lint` 全库：**0 issue**（2,424 件分批；判据与 markdownlint 完全一致）。
- `cargo test --locked --lib`：**499 passed, 0 failed**（`en_lint` 27、`yuanwen` 76、`reassemble` parity ok）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：0；`cargo fmt --all -- --check`：0。
- `sep check fidelity --gate`：exit 0、issues 0。
- `sep golden --all`：33/37（4 红为既有登记缺口：logic／punct／register audit、check_terms；本轮未新增）。
- `reassemble` parity：判据收窄（夹具为 Python 历史输出、oracle 不可写；两侧把奇数反斜杠后的 `<`／`>` 归一后严格比，其余差异照判）。

## 6 余项

1. `rules/pipeline.json` 的 markdownlint 登记仍 `warn`（与 12-08 硬门裁定不一致），待 ADR。
2. `check_terms` parity 既有缺口（`dangling` 未实现 15 条、审定配对告警多 11 条），未重录快照。
3. 上轮 A2.3b 的三项判据修复（尾管道、反斜杠宽度、MD049 掩码）当时未落进提交，本轮补落——说明“提交后复扫全库”应作为门面类改动的收工硬步骤。

## 7 提交后复核（2026-12-13，独立复算）

对 `8098a9f23` 复核，不采信自报数据：

| 复核项 | 方法 | 结果 |
| ---- | ---- | ---- |
| 落盘转义 | 全库 `en/**/*.md` 带 lookbehind 计数（排除 `\\<` LaTeX 双反斜杠） | `\<` 189／`\>` 189，**配对差 0**，覆盖 43 件（与修复前清单一致） |
| 误转真标签 | 按被转义的标签名统计（189 处） | 前 20 全为字面语词（`space`／`socrates`／`god`…）；4 处“标签名”命中 `a`／`p` 经查是字面语词首词（`<a claim>`、命题变量 `<p>`、书名 `<A Vindication …>`），**无误转** |
| 幂等 | `presentism`／`kant-spacetime` 重跑 `--normalize --write` | 两件 md5 不变、`git status` 无新增 |
| 渲染 | 三处真实转义行（`<life>`／`<a claim>`／`<p>`）Zola 构建 | 输出 `&lt;life&gt;`／`&lt;a claim`／`&lt;p&gt;`，全部正确 |
| diff 类别 | `8098a9f23` 的 en diff 逐行分类 | + 行 303：转义 115／引用 73／列表 `1.` 158／脚注定义 8／空引用行 13，**无未分类实质内容** |
| 残留判红 | 全库 `check en-lint` 复扫 | `html-purity` 0 件 |

## 8 补遗（2026-12-13）

1. **`rules/pipeline.json` 登记同步**：`criteria_carrier.markdownlint.level` `warn`→`hard`。依据 ADR-0121 §121——`format.yml` 的 `lint-en` 作业 2026-12-08 全量清零后已升 main push 硬门（只读 `--no-globs "en/**/*.md"`）；`advisory_note` 同处订正为“en 面硬门／中文面 lint 作业仍告警级（ADR-0061 行文限于此面）”。`check stages` 门复跑绿。
2. **双实现边界对拍**：`_escape_literal_tags` 对 `<x>`／已转义 `\<x>`（奇，不重复加）／`\\<x>`（偶，补一个）／`<x/>`／白名单 `<sub>`／不匹配语法 `<the x won’t>` 六例输出与 Rust 逻辑一致。
3. **既有遗留登记（非本轮范围）**：`en/` 内 HTML 表格 `href="notes.html#note-N"` 残留 1 处（`ibn-sina-logic`，定义存在性未判）、md 链接形态 `[note N](notes.html#note-N)` 残留 40 处（所在件未重生成或定义缺失，`fix_crossrefs` 按“定义存在才改”保留）。markdownlint 全库 0 不判此项；属 A2.3b en 残留治理的既有面，不在 A2.3c 转义范围。

## 9 全部既有补丁逐条复核（2026-12-13，回 HTML／en 双侧）

### 9.1 补丁池 4 条（`baseline/en-patches/`）

| 补丁 | HTML 侧 | en 侧 | 判定 |
| ---- | ---- | ---- | ---- |
| P-001 incommensurability | find `Einstein1949b` 命中 1 = expect | `Einstein 1949b` 存在、find 残留 0 | 通过 |
| P-002 lakatos | find `Lakatos1978a` 命中 1 = expect | `Lakatos 1978a` 存在、find 残留 0 | 通过 |
| P-003 yorck | find `pp.23` 命中 1 = expect | `pp. 23` 存在、find 残留 0 | 通过 |
| P-005 augustine | find `<h4>Spanish</h4> </li>` 命中 1 = expect | en `#### Spanish` 独立成节（结构错位已修） | 通过 |

补丁命中门 `sep check en-integrity --all`：exit 0，1,875 clean、hard_findings 0。

### 9.2 本轮转换规则（逐条对拍）

| 规则 | 对拍方法 | 结果 |
| ---- | ---- | ---- |
| 字面尖括号转义 | en 每处 `\<…\>` 回 `html/<slug>/{index,notes}.html` 找 `&lt;…&gt;`（空白归一，上游实体常跨行） | **189/189 精确命中**（`results/a2-3c-patch-audit-esc.tsv` 逐条） |
| notes 链接转脚注引用 | HTML 本件 `notes.html#note-N` 逐条查对应 en 件（index／notes 归主件、`<base>.html` 归补充件；绝对 URL 跨条目外链不参与） | 11,470 条转脚注引用；**62 条残留（27 件）**；**0 条未体现** |
| 有序列表全 `1.` | 4 件重生成件 en 无递增编号残留 | 全部通过 |

### 9.3 复核发现的既有缺口（登记，不局部修）

1. **notes 残留 62 条／27 件**（`kant-hume-causality` 10、`mathphil-indis` 8、`berlin` 5…）：
   - 其中 **61 条对应 `[^note-N]:` 定义存在**（件未重生成）——属 **en 树混合态**（A2.2b 已登记的 680 主件差异面），待全量归一决策后统一重生成。
   - **1 条跨件脚注**：`levinas.supplements` 引用**主件** `note-12`（上游 `supplements.html` 指向 `notes.html#note-12`，定义在主件 notes）。`fix_crossrefs` 的 `has_note` 只查本件 md 故不转；正确形态（同页脚注引用还是跨页锚点链接）需跨页脚注口径，登记待裁。
2. **原“argument 跨条目锚点丢失”经复核为方法误报**：`en/a/argument.supplement.md` 实为 `[Mohist canons (note 25)](https://plato.stanford.edu/entries/mohist-canons/notes.html#note-25)`——文字与锚点完整，绝对 URL 外链保留正确。复核脚本已修正（绝对 URL 先从 HTML 剔除、补充件按 `<base>.html` 归属）。

### 9.4 25 件差异评估（若重生成会带入的既有修正）

前置门逐件比较：4 件完全一致、25 件有差异，类别为 notes 引用化、列表全 `1.`、被引锚点补全（`../f/frege.md#AnaStaNum`）、引用标记补齐（`[^dawkins-1976]`）、孤立希腊字母转文字（`$\varphi$`→`*φ*`）、特殊表格转 md 表（`ibn-sina-logic`），另有段落换行等未归一残留。**结论：不局部重生成**，与 9.3 同因。

## 2026-12-19 复核整改

- **历史口径**：§7 的 189／189、43 件与 §9 的 notes 残留 62 条／27 件均为 2026-12-13 快照，旧文不改写；本节为 2026-12-19 复核结论。
- **全 en 单反斜杠转义**：`\<` **197**／`\>` **197**，覆盖 **47 件**（2026-12-18 实测；配对差 0；旧 189／43 为 12-13 快照，增量来自 12-14～12-18 重生成件）。`results/a2-3c-patch-audit-esc.tsv` 仍为 189 条历史快照（190 行含表头），当前无现成 Rust 重生成工具，不手改、不伪造 TSV；当前 197 可按下方 `rg` 与全库审计记录复算：

  ```sh
  rg --pcre2 -o -g '*.md' '(?<!\\)\\<' en | wc -l   # 197
  rg --pcre2 -o -g '*.md' '(?<!\\)\\>' en | wc -l   # 197
  rg --pcre2 -l -g '*.md' '(?<!\\)\\<' en | wc -l   # 47
  ```

- **notes.html 残留**：HEAD 基线（SEP notes 口径）**19 处／9 件** = 13 处旧相对链接（4 件：cognitive-disability／logic-normative／mathphil-indis／possibilism-actualism）＋ 6 处 SEP 绝对外链（6 件：argument.supplement／inheritance-systems／numenius／possibilism-actualism／possibilism-actualism.lewis／secession；possibilism-actualism 两属，去重后 9 件）。
  - **13 处旧相对链接已由转换器修复重生成**（2026-12-19 工作树 A2.5c 重生成派生的 en）；当前工作树相对 `notes.html` 残留 **0**。
  - **剩余外部绝对链接 6 处**（SEP 站内跨条目／同条绝对 URL，按绝对外链保留；另有第三方站点 fitelson.org／web.mit.edu 的 `notes.html` 5 处不在本口径）。
  - **转换器修复**（`sep-core/src/yuanwen/` 层，未手改 en）：① **归档 URL 按 ADR-0128 本地化并丢弃旧 fragment**：`/archives/<edition>/entries/<slug>/` 本地目标存在时本地化到当前词条、缺失时按引用标题决定改指或回退纯文字（`archived_entry_slug`）；本地化时不携带归档 fragment，防归档锚点变当前页死锚；② **notes 任意子锚点映射**：`notes.rs::anchor_footnote_map` 把 `notes.html` 内任意 `id`／`name` 锚点归到所在 `<div id="note-N">`（如 `alternate`→note-2、`note24figa`→note-24；旧式无 div 按文档序落到后随 `note-N`），避免生成不存在的 `#fn-note-*`；③ **嵌套方括号脚注链接**：`fix_crossrefs` 的 notes 链接正则允许一层嵌套方括号（如 `[<sup>[3]</sup>](notes.html#note-3)`），转脚注引用或子锚点映射时不再漏匹配。
- **壳站 linkcheck／G29 现状**（只读复核壳仓工作树与 run 记录，未改壳仓）：12-16 schedule run `49855217287` 成功——zh（默认语言）**0 残留**、en 镜像 **129 页**有残留仅报告（`pages_with_artifacts=129`）；12-16 23:59 起连续 **6 次** schedule 运行失败（`49936973745`／`49986278194`／`50057958873`／`50167801348`／`50230572802`／`50296656380`），失败步为 build 的 `sep-site-tools linkcheck public`：`pages=7392 links=869040 broken=36 ignored=3`，A1 修复中（壳仓 builder 工作树补 TeX／References 宽松标题键与块锚继承；`tools/linkcheck-ignore.txt` 增补 25 条上游死锚逐条留证 `results/linkcheck-ignore-audit-2026-12-19.tsv`，待提交与运行验证）。
- **G29 根目录扫描（2026-12-19 修复）**：壳仓 `deploy.yml` 中文硬门改为对 `public` 根一次扫描 `check render-artifacts --dir "$GITHUB_WORKSPACE/public" --exclude en --exclude zh`（覆盖根级 `index.html`、`404.html` 与各字母目录，此前逐目录循环漏根级页）；en 镜像仍 `continue-on-error: true` 仅报告。主仓 `rules/05/site.md` 已同步该两步口径（当前工作树改动，待统一提交）。
- **收尾验证（2026-12-19）**：主仓 `cfbede400` 与壳仓 `f428721` 已推送；壳仓部署 run `50439295205` 与 quality run `50439295170` success（linkcheck `broken=0 ignored=29`、G29 根级 2471 页 0 残留）；上述转换器与 builder／G29 修复随 `cfbede400` 入库，`rules/05/site.md` 同步已提交，不再是“待提交”。
