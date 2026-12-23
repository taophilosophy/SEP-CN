# markdownlint 3 件试金石（2026-12-06）

- 依据：ADR-0121（Markdown lint 中英共用规则面与 1.1／1.2／1.3 集成）
- 批准范围：用户 2026-12-06 只批 3 件试金石；**未写任何 `en/` 文件**，全部在临时副本上验证
- 原型：Python 原型仅验证算法；最终实现已端口到 `sep-core/src/yuanwen/normalize.rs`（`--normalize`，默认关闭）
- 配置：根 `.markdownlint-cli2.jsonc`（`MD026` 等内容层规则按用户裁定关闭）

## 1 选件与覆盖

| # | 文件 | 选它的理由 |
| ---: | ---- | ---- |
| 1 | `en/l/logic-dialogical.md` | 1,504 条，表格为主（MD060 1,423）；覆盖 MD004／MD022／MD058 |
| 2 | `en/n/nonwellfounded-set-theory.md` | 527 条，嵌套 HTML 表＋MD049／MD028；覆盖特殊表格与强调 |
| 3 | `en/a/aristotle-commentators.md` | 字面尖括号（`<the Academy>`、`<Aristotle>`）与转义样本 |

## 2 结果（Rust `sep convert entry --normalize`，默认关闭）

| 文件 | 归一前 | 归一后 | 残余 |
| ---- | ----: | ----: | ---- |
| `l/logic-dialogical.md` | 1,504 | **0** | — |
| `n/nonwellfounded-set-theory.md` | 527 | **0** | — |
| `a/aristotle-commentators.md` | 18 | **0** | — |

说明：
- 空表头／colspan／嵌套 HTML 走特殊表格 HTML 分支（MD033 关闭允许），不再压成无法对齐的 pipe 表。
- 无法用 Unicode 下标/上标表示的 `<sub>`／`<sup>` 保留为 HTML（如 `<sub>α</sub>`），MD049 不再把 `_{...}` 误判为强调；可用 Unicode 的 `H₂O`／`x²` 仍走原生字符。
- 普通 pipe 表按原始单元格宽度重算分隔行（MD060 `aligned_delimiter`）并 compact；`β<λ` 这类数学小于号不再被误判为 HTML 标签。
- 检查：3 件 dry-run 输出在根 `.markdownlint-cli2.jsonc` 下均为 **0 issue**；`cargo test --locked` 全绿、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 绿。
- 文本核验：`southwest arrow` 等 alt、`α/β/ω`、`<sub>` 内容仍在原始输出中；pandoc plain 的词差来自下标/alt 提取方式，不是文本丢失。正式 I3 以写盘后的转换链复核为准。

## 2.1 扩大到所有已译条目（2026-12-07）

范围：11 个已译主条目＋10 个补充材料，共 **21 个 en 输出**（对应 zh 已译 17 件及其 en 点号文件）。仍为 dry-run，未写 `en/`。

| 轮次 | 结果 |
| ---- | ---- |
| 首轮 | 54 issues／11 files：MD004 20、MD001 10、MD012 10、MD029 9、MD060 3、MD040 1、MD028 1 |
| 补充分节归一后 | 10 issues／10 files，全部 MD012（测试脚本对已带末换行的补充分节又加了一个换行） |
| 修正测试写盘后 | **0 issues／0 files** |

新增归一能力：补充分节同样过 `normalize_markdown`；标题层级按“不得跳级”clamp；`- 1.` 这类文本序号转义为 `- 1\.`（保留可见文字，避免被当成嵌套有序列表）；无语言围栏补 `text`。

## 3 关键事实

1. **MD060 宽度算法**：官方 `lib/md060.mjs` 用 `string-width` 对**原始行前缀**计量，不是剥离 Markdown 后的渲染宽度；强调标记（`*`）、数学 `$`、反斜杠都计入。对齐分隔行时须按原始单元格宽度算 dash 数；正文行只需 compact（单元格两侧恰一个空格，空单元格 `| |`）。
2. **普通表格可全绿**：`logic-dialogical` 的普通 pipe 表在按原始宽度重算分隔行并 compact 后，MD060 全消；空表头／colspan／嵌套 HTML 已改走特殊表格 HTML 分支。
3. **空表头无法满足 `aligned_delimiter`**：表头单元格宽度 0，而分隔行至少需一个 dash，管道不可能与表头对齐。此类表作为**特殊表格**保留 HTML（MD033 关闭允许），不再硬凑。
4. **MD049 已由 inline 层解决**：无法用 Unicode 下标/上标表示的 `<sub>`／`<sup>` 保留 HTML（如 `<sub>α</sub>`），不再产出 `_{...}` 被 MD049 误判；可用 Unicode 的仍走 `H₂O`／`x²`。
5. **MD058**：普通表格前后空行由归一后的块输出满足；3 件均无 MD058 残余。

## 4 下一步

1. 三件试金石已全绿（dry-run，未写 `en/`）。下一步经用户批准后，仅对这三件 `--write` 并更新对应 baseline，跑 I2／I3 与 `check_all` 定点复核。
2. 三件写盘复核通过后，再按 ADR-0120 单独报批全量重转（2,423 件）。
3. 全量前把 `--normalize` 从“试金石开关”评估为默认路径；保留回退开关与 baseline 备份。

## 5 复现

- 原始副本：`<TEMP>/md-purity-audit/trials/`
- 转换器：`sep convert entry <slug> --normalize --json --root .`（默认 dry-run；`--write` 才写盘）
- lint 命令：`markdownlint-cli2 --config .markdownlint-cli2.jsonc --no-globs <输出.md>`

## 6 全量落地与清零（2026-12-08）

全量 `en/` 2,421 件按 `--normalize --write` 重转后，`.markdownlint-cli2.jsonc` 严格规则面（MD049/MD060 等全开，仅保留裁定关闭项）结果：

| 轮次 | 结果 |
| ---- | ---- |
| 首轮 | 1,408 issues／320 files（MD004 587、MD029 222、MD034 196、MD039 170、MD049 122、MD060 63 等） |
| 二轮（列表／链接标签／裸 URL 归一后） | 2,175 issues／295 files（归一器 `](url)` 多留 `]` 回归，已定位修复） |
| 三轮（回归修复、下划线／表格／脚注归一） | 120 issues／48 files |
| 四轮 | 38 issues／4 files |
| 五轮 | **0 issues／0 files（2,421 件）** |

本轮新增归一能力（`sep-core/src/yuanwen/normalize.rs`）：

1. 链接目标暂存只取 `(url)`、保留前导 `]`；HTML 标签／属性内 URL 与自动链接不再被裸 URL 规则二次包裹。
2. 行内代码、数学段、HTML 标签、链接目标保护后，按 CommonMark 定界符规则转义字面 `_`（`_p_`、`_{E}`、`( _ )`），词内 `foo_bar` 不转义。
3. 未知引用式／反向链接记法（`[a][b]`、`(文字)[标签]`）只转义未定义的第二个 `[`；脚注序列 `[^a][^b]`、内联链接、已定义引用不动。
4. 脚注定义首行数字序号（`[^note-65]: 65. …`、`[^de-nd-23]: 30. …`）在下一行不是列表项时转义句点；真正脚注内列表下沉为四空格缩进块并补空行。
5. 特殊表格：首行短于最大列数的 ragged 表也归入 HTML 分支（空表头无法满足 `aligned_delimiter`）。
6. 带缩进的 pipe 表参与对齐；`display_width` 对软连字符、组合符、零宽字符计 0，与 `string-width` 一致。
7. 上游反引号当引号（`` `If’and `Imply’ ``）转义为字面；嵌套强调尾空格移到定界符外；`www.`／邮箱补自动链接，非邮箱 `@` 转义；畸形 `< href=“URL”>URL>` 还原为 `<URL>`。

保真与门禁：

- `sep check fidelity --gate`：checked 2,420，issues 0。
- `sep check fidelity --deep`：deep_checked 2,420，硬门通过；647 条审计档（363 公式不对称＋37 文字流软信号，均标注“判据不适用/软信号”）。
- `python tools/check_all.py`：27 项全绿。
- `cargo test --locked`：456＋集成测试全绿；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 绿；`cargo deny check` 绿（`serde_json` 升至 1.0.157 消除 RUSTSEC 通告）。
- 顺手收口 073 尾巴：`link_citations` 先暂存引用组内的行内链接，避免链接目标的 `(` 破坏括号分组；`feminist-science` reassemble parity 转绿。

### 6.1 中文已译条目复核（同日）

17 件（11 主条＋6 日本美学补充材料）复跑三件套：

| 工具 | 结果 | 处置 |
| ---- | ---- | ---- |
| markdownlint | **0 issues / 0 files** | — |
| autocorrect | 4 处全角括号前空格 | 已人工修（habermas 标题、newton 三处引证） |
| md-padding | 采纳 `2013a, b`／`2008a, b`／`$R-$ 等价类`／`(W, R, V)`／`quam proxime` 前空格；3 处源侧星号错位（`P*hilosophy`、`Principia*:`）为假阳性 | 已加两条字面 ignore-pattern，不掩盖真空格修正 |

### 6.2 CI 硬门补遗（同日）

`format.yml` 的 `lint-en` 已由 `workflow_dispatch` 告警级升为 **main push／手动触发硬门**；全量 2,421 件、0 issues 为升门依据。`pre-commit` 的 Mimosa 告警仍为存量 `tools/`／`state/` 路径穿越，不在本轮改动面。
