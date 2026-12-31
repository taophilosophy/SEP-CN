# 变更记录

本方法论采用语义化版本：主版本表示不兼容的结构或要求变更；次版本表示向后兼容的新增；修订号表示文字澄清、链接修复与判例补充。

## [Unreleased]

### 计划

* 年度标准复核；根据项目反馈校准默认阈值与指标权重。

## 3.0.0 - 2026-12-31

### 新增

* **交换格式与翻译记忆专章**：`references/04-standards/09-exchange-formats.md`，覆盖 TBX（ISO 30042:2019／GB/T 44227-2024）、XLIFF（ISO 21720:2024／XLIFF 2.1）、TMX（ETSI GS LIS 002）的导出、校验、回写与 round-trip；新增模板 `assets/templates/12-exchange-export.md`。
* **LLM 工程治理专章**：`references/07-tooling/03-llm-engineering.md`，内容寻址账本、失败语义、重试与幂等、令牌／成本预算、上下文注入预算；账本模板升级为 `llm-ledger/v2`。
* **统计与 MQM 对齐专章**：`references/06-quality/06-statistics-and-mqm.md`，抽样置信区间、样本量、Krippendorff α／Cohen κ、MQM 的 ETPT／APT／PWPT／NPT／OQF／OQS 公式与 ISO 5060 对齐。
* **许可证矩阵与威胁模型**：`references/09-appendix/04-license-matrix.md`、`references/07-tooling/04-threat-model.md`（不含按出版方的 AI 披露模板）。
* **开工询问记录模板**：`assets/templates/11-inquiry-record.md`。
* **校验脚本加固**：`validate_skill.py` 新增链接越界防护、锚点检查、Markdown 卫生、脚本导入白名单、`--strict`／`--quiet`／`--format`；`check_output.py` 新增直引号与全角引号检查、表格分隔行列数、脚注重复定义、引用式链接、缩进与围栏长度处理、`--strict`／`--exclude`。
* **测试与 CI**：新增 `tests/` unittest 回归测试与夹具；CI 覆盖 Python 3.8／3.12／3.13、`--strict --audit`、`check_output` 样例与官方 `skills-ref`。
* **仓库治理**：`CODEOWNERS`、`dependabot.yml`、issue／PR 模板、`CITATION.cff`、`CODE_OF_CONDUCT.md`、`REUSE.toml`、`LICENSES/BSD-2-Clause.txt`、`AUDIT-2026-12-31.md`、发布清单。

### 变更

* **单一事实源修复**：核心 6 项、状态机（12 态＋blocked／cancelled 标志）、翻译简报与任务书关系、`.work/` 目录布局、七维分类、指标编号（M-01…M-33）与责任人、根因 R1–R8、去欧化 D-1…D-16 所有权、CommonMark 0.31.2、代码围栏 `text` 规则、Unicode 规范化（默认 NFC，禁止整体 NFKC）、PO 复数示例、GB/T 15835 小数点、模板数量与索引。
* **标准登记册更新**：补 ISO 21720:2024、ISO 639:2023、ISO 15836、ISO 8601、GB/T 7408.1-2023、GB/T 40035-2021、GB/T 42092-2022、GB/T 30539-2025、CY/T 118-125、CY/T 170-174、T/TAC 10-2024、SemVer、Keep a Changelog、REUSE、SPDX、SLSA、WCAG 等；更正 ISO 17100 条款映射、ISO 18587 修订方向、ISO 5060 归属与 ISO 25964 表述；注明 GB/T 35364 与翻译无关。
* **安全边界**：校验脚本不再探测 skill 根以外路径；`SECURITY.md` 补 `check_output.py`、审计记录与 CI 说明；检查器明确“硬门与证据，不是质量裁判”。
* **版本号 2.1.0 → 3.0.0**：目录、脚本行为、账本 schema 与文档要求发生不兼容变更；四处副本同源升级。

### 迁移

* 旧账本 `source_en` 读取时映射为 `source`；新账本只用 `source`＋`source.lang`。
* 旧项目状态 `in_progress`／`review`／`done` 映射到 00-workflow.md 的 12 态；`blocked`／`cancelled` 改为独立标志。
* 代码围栏空标注改为 `text`；检查器对空标注发警告。

## 2.1.0 - 2026-12-28

### 新增

* **去欧化汉语十六轴专章**：`references/04-standards/07-deeuropeanization-axis.md`，把 D-1…D-16（语序、被动、名词化、定语链、介词框架、代词、量词、连词、时态、伪术语、破折号、AI 腔、语体、和制汉语、术语专名、类型学）操作化为判据、例证、边界与结构化核对单；明确三条总原则（不改命题、目标语优先、回源为证）与机检只标旗不判错的边界。
* **目标语言参数化与多语互译专章**：`references/04-standards/08-target-language-and-chinglish.md`，覆盖中译英去中式英语清单（冗余、冠词数与指称、介词搭配、流水句与悬垂修饰、主题—评论直译、语域）、日／德／法／俄／阿／古典语言对要点、转写标准选择、多语混排与拼写检查、目标语非汉语时的质量门补充。
* **模板两件**：`assets/templates/09-deeuropeanization-checklist.md`（逐轴 verdict／reviewer／evidence、不可改清单、试金石记录）与 `assets/templates/10-llm-jsonl-ledger.md`（段落对象字段、step1／step2／review 三段、守恒校验、提示词装配要求）。
* `SKILL.md` 任务路由新增去欧化核对、多语互译与混语拼写检查、LLM 初译账本三行；描述扩展去欧化与多语关键词；元数据补 ISO 18587:2017 与 ISO 30042:2019。

### 变更

* 版本号 2.0.0 → 2.1.0；`SKILL.md`、`README.md`、`references/README.md` 版本与日期同步为 2026-12-28。
* 方法论定位由“中文翻译方法论”扩展为“源语 X → 目标语 Y 可参数化”，默认目标语仍为现代汉语学术书面语，外译中条款不变。

## 2.0.0 - 2026-12-11

### 新增

* **开工询问成为硬步骤**：`SKILL.md` 新增“第 0 步：开工前必须询问”，要求先快速通读、给出具体建议，再逐项询问读者、用途、范围、质量等级、语域、术语与专名政策、引文与译注政策、交付格式、审校配置、验收判据、许可、保密、AI、署名；未答项阻塞，不得默认。同步写入 P0 流程、接稿十问、项目规格、原则一、开工前清单、翻译简报与任务书模板。
* **安全与数据边界**：`SKILL.md` 新增安全章节；工具链、检查器章节补充只读、无网络、不执行源文、安装目录只读、数据边界与提示注入防护。
* **可执行校验工具链**：新增 `scripts/validate_skill.py`（只读、无网络、标准库），校验 frontmatter、命名、链接闭包、孤儿文件、版本一致性、文件预算、秘密模式、绝对路径、脚本导入／调用、危险命令示例与运行态残留。
* 新增 `scripts/check_output.py`（只读、无网络），检查交付物的编码、标题层级、脚注配对、表格列数、代码围栏、相对链接与直角引号。
* 新增 `SECURITY.md`、`CONTRIBUTING.md` 与 `.github/workflows/validate.yml`。
* 新增 skill 内 `LICENSE`（BSD-2-Clause）。
* 新增“译后对照与差异定性”规则（`06-quality/03-consistency-control.md` §10），区分本次错误、既有错误、术语／风格／资源／结构差异。
* 新增“图仅以文字占位”处理规则（`05-source-formats/01-pdf.md` §6.6）与交付签收的“质量等级声明”字段。

### 变更

* 目录重构为符合 [Agent Skills](https://agentskills.io/specification) 开放规范的 skill 包：`SKILL.md` 入口，方法论分册移入 `references/`，模板移入 `assets/templates/`。
* 方法论总览完整保留于 `references/README.md`；原 51 个文档（41 个分册＋1 个总览＋9 个模板）内容不删减，仅更新相对链接。
* 修正版本索引指向、清理保留清单、lint 配置归属、官方校验命令与标准检索日。
* 版本号由 1.0.0 升至 2.0.0：目录结构、引用路径与开工流程不兼容。

### 迁移

* 旧路径 `00-guide/` 至 `09-appendix/` 现位于 `references/` 下。
* 旧路径 `08-templates/` 现位于 `assets/templates/`。
* 旧 `README.md` 的方法论总览现位于 `references/README.md`。
* 新项目开工前必须补一份 `.work/brief/inquiry.md` 询问记录；旧项目不追溯。

## 1.0.0 - 2026-12-10

### 新增

* 首版：九层结构、十二原则、ISO 17100／ISO 5060 对齐流程、PDF／AsciiDoc／PO 专章、七维错误分类、模板与附录。
