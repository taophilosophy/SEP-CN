# 变更记录

本方法论采用语义化版本：主版本表示不兼容的结构或要求变更；次版本表示向后兼容的新增；修订号表示文字澄清、链接修复与判例补充。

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
