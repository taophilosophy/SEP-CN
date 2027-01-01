# 变更记录

本方法论采用语义化版本：主版本表示不兼容的结构或要求变更；次版本表示向后兼容的新增；修订号表示文字澄清、链接修复与判例补充。

## [Unreleased]

### 计划

* 年度标准复核；根据项目反馈校准默认阈值与指标权重。

## 3.4.0 - 2027-01-01

### 新增与变更

* **规则登记册新增三条语言语义告警规则**：`lang.plural-men`（类名词后“们”复数直译）、`lang.existential-sentence`（“存在着”存在句填充）、`lang.successfully-adverb`（“成功地”冗余副词），均 `mode=warn`、`level=warn`、`codes=[]`（`check_output.py` 暂不直接发诊断码，由宿主预检给线索、人审裁定）；登记册由 75 条增至 78 条，派生表 `07-rule-registry.md` 同步重生成。
* **语法与词表落点**：`01-grammar-and-syntax.md` 新增 §6.4“成功地”与冗余完成副词；`ai-flavor-zh.tsv` 移出高基线连接词 `AI-033`～`AI-038`（首先、其次、最后、此外、另一方面、总之），不再触发 `I_AI_FLAVOR`；编号永久退役不复用，六词转为 [词表 README](assets/lexicon/README.md) 背景研究说明并附回迁条件。
* **独立 AI 味检测规格**：新增 [独立 AI 味检测规格](references/07-tooling/05-ai-flavor-detection-spec.md)，确立结构指标＋语义判读＋校准词表三层架构、配对校准与效应量判据、误杀边界红线与阶段 0～3 落地阶梯；明确与破折号／“一个”独立硬门解耦、永不设纯词表 `error` 门、不自动改写。
* **测试**：`tests/test_check_output.py` 新增两项回归测试（六条高基线连接词不再触发 `I_AI_FLAVOR`；保留词表词条仍触发 `info` 且 `--strict` 下不失败）。
* 版本 3.3.0 → 3.4.0（次版本：向后兼容的规则登记册新增与独立规格新增；`info` 词表减少误报提示，不改变任何 `error` 硬门与退出码）。

## 3.3.0 - 2027-01-01

### 变更

* **独立密度硬门**：`punct.dash.density`（破折号）与 `style.yige`（量词“一个”）各设 **6.0/千 N 单位独立硬上限**（正文 `units ≥ 500` 才判定，超线报 `E_DASH_DENSITY`／`E_YIGE_DENSITY`，退出码 1），按用户 2027-01-01 裁定与既有 6/千字值执行；两者独立于 AI 味检测。
* **`check_output.py`**：读取登记册 `level=error` 的阈值并以其 `E_` 诊断码判错，支持 `threshold.min_units`；未达最小 units 的短文本只报指标；`--thresholds` 可覆盖数值但保留硬门属性；新增测试覆盖破折号/“一个”硬门与短文本豁免。
* **AI 味检测解耦**：`style.ai-flavor.*` 保持 info 线索，不判错；独立 AI 味检测（结构指标＋语义判读＋校准词表）后续另立规格。新增去 AI 味开源技能调研（lieflat-less-ai-tone、qu-ai-wei、speak-human-tw、ai-flavor-remover）至证据登记册 §8 与词表 README，明确黑名单词与连接词高基线问题。
* **校准与文档**：证据登记册 §7 增 LCMC 校准确认；同步规则登记册派生表、M-34／M-42、D-7／D-11、标点 §7.1、scripts README、规则登记册判定阶梯与 §5；`02-terminology.md` 修正一处超限“一个”。
* 版本 3.2.1 → 3.3.0（次版本：新增独立密度硬门；超限交付物现按 error 失败，需按语义改写或回源重译后交付）。

## 3.2.1 - 2027-01-01

### 变更

* **CI 依赖**：`actions/setup-python` 由 v5 升至 v7.1.0（钉 SHA `6d4fd22b20465ccc0f7354476588e8df7c9ca0e0`）；关闭过期 dependabot PR。
* **文档链接纯文本化**：`references/09-appendix/07-rule-registry.md` 的 scripts 引用与 `references/README.md` 的脚本清单改为纯文本，使宿主参考副本的 `references/` 与源仓可逐字节一致（不再依赖去链接改写）。
* **脚本参考**：`scripts/README.md` 补 `E_REGISTRY_UNREADABLE` 与 `I_REGISTRY_MISSING`。
* **证据登记册**：新增“密度基线抽测”（SEP-CN 主词条 20 篇：破折号中位 2.43、P95 5.80、最大 6.87；量词“一个”中位 2.02、P95 9.95、最大 12.95）。
* **审计台账**：`AUDIT-2027-01-01.md` 补 v3.2.0／v3.2.1 追加注记。
* 版本 3.2.0 → 3.2.1（文档与 CI 补遗；无规则语义变更）。

## 3.2.0 - 2027-01-01

### 新增

* **规则登记册**：`assets/rules/rule-registry.json`（单一事实源，75 条规则，覆盖检查器 91 个诊断代码）与派生表 `references/09-appendix/07-rule-registry.md`（字段说明、判定阶梯、阈值归一化、破折号族示范、开源对照、维护清单）；`validate_skill.py` 新增 `E_RULE_REGISTRY_*` 校验（schema、字段、编号唯一、代码覆盖、派生表同步）。
* **规则 ID 与诊断字段**：`check_output.py` 诊断新增 `rule` 字段（规则 ID 映射）；破折号族归一为 `punct.dash.form`、`punct.dash.function`、`punct.dash.density`、`punct.dash.repair`；`05-punctuation` §7.1、D-11、M-34、`assets/prompts/03` 改为引用规则 ID。
* **默认密度阈值**：`check_output.py` 从登记册读取默认阈值——`punct.dash.density` 的 `dash_per_1000` 默认 info 复核线 6.0/千 N 单位（来自 SEP-CN `specs/015` 的 `per_1k ≥ 6/千字` 复核口径，可 `--thresholds` 覆盖或 `--baseline` 校准）；新增 `yige_per_1000` 指标与 M-42 量词“一个”密度。
* 证据登记册补“规则登记册与密度阈值依据”一节：SEP-CN 破折号/“一个”口径与开源项目对照（zh-punct、zh-anti-slop、anti-slop、humanizer、zh_tells、vale-styles、sloplint、ai-slop-check）。

### 变更

* 版本 3.1.0 → 3.2.0（次版本：新增规则登记册、规则 ID 与默认阈值、M-42 指标）。
* `assets/prompts/README.md`：step2 提示词更新后重算 SHA-256。

## 3.1.0 - 2027-01-01

### 新增

* **LLM 评判与 QE 使用规范**：`references/06-quality/07-llm-judge-and-qe.md`，覆盖 QE 只排序不放行、GEMBA 系评判协议、ESA 错误片段标注、偏差控制、统计与报告。
* **证据登记册**：`references/09-appendix/05-evidence-register.md`，逐条记录规则、证据、出处、核实程度与适用范围；附季度标准复核清单。
* **标准条款照录**：`references/09-appendix/06-standard-clauses.md`，逐字照录 GB/T 15834—2011、GB/T 15835—2011、两部差错率法规、《国家通用语言文字法》、GB/T 19363.1—2022、ISO 5060 与 ISO 18587 预览、MQM（CC BY 4.0）、CY/T 154 与 CY/T 266 所依据的条款。
* **提示词模板**：`assets/prompts/` 六件（译前研究、step1 忠实初译、step2 语言优化、锚定评审、问答核对、错误片段评判），带版本与 SHA-256 清单。
* **词表**：`assets/lexicon/ai-flavor-zh.tsv`、`deeuro-patterns-zh.tsv`（未校准，提示级；可覆盖或停用）。
* **账本与核对单校验器**：`scripts/check_ledger.py`（`llm-ledger/v3` 字段、枚举、主键复算、守恒；`deeuropeanization-checklist/v1` 字段与枚举）。
* **指标 M-34…M-41**：破折号密度、AI 腔套话密度、数字守恒率、长度比异常段数、元话语与未译段数、灾难性译文数、评判者异构性、评判者与人工一致度。
* **脚本参考**：`scripts/README.md`（错误码、级别、退出码、JSON 结构、参数）。

### 变更

* **检查器扩展**：分列如下。

* 体例硬判：`check_output.py` 增加 GB/T 15834—2011 可机检条款（省略号、连接号、半角标点、冒号套用、标点旁空格）、元话语与振荡检测、`--source` 双语对账（数字、年份、URL、占位符、标记、段落长度比）、`--terms` 术语表、`--thresholds`、`--baseline`、`--lexicon`／`--no-lexicon` 与密度报告；`--dir` 可重复；默认链接检查根改为当前目录或输入公共祖先。
* **脚本修复**：`check_output.py` 不再探测根目录以外路径（新增 `E_LINK_ESCAPE`），front matter 不再误判，行内代码等长匹配，引用式链接目标可达性，表格空表体与孤立行提示，零宽字符与私用区字符检查，脚注孤立定义升为错误（`E_FOOTNOTE_UNUSED_DEF`）；`validate_skill.py` 补 `io.open`／`Path.open`／`os.open` 等写盘检测、导入白名单按完整模块名匹配、读失败显式报错、版本一致性补 CITATION.cff 与 `TOOL_VERSION`。
* **退出码与 JSON 契约**：三个脚本统一为 0 成功、1 判据违例、2 输入缺失或参数错误、3 数据或实现错误；JSON 信封改为 `{schema,tool,command,tool_version,ok,exit_code,errors,warnings,infos,data}`，诊断为 `{level,code,kind,message,path,line}`。**迁移**：旧版 `E_*`／`W_*` 名称多数保持不变；`W_FOOTNOTE_UNUSED` 改为 `E_FOOTNOTE_UNUSED_DEF`；参数错误由返回 1 改为 2。
* **运行环境**：脚本下限升为 Python 3.11；CI 矩阵改为 3.11、3.12、3.14、3.15，并设 `PYTHONDONTWRITEBYTECODE=1`；文档中的测试命令一律加 `-B`。
* **账本升级 `llm-ledger/v3`**：补 `params`、`target_lang`、`context_sha256` 使 `key` 可复算；新增 `skip_reason`；`kind` 改为封闭枚举；重试改为原地递增 `attempt`；正文段差异度给出默认区间（≥0.02 且 ≤0.6）。v2 记录读取时兼容映射。
* **LLM 流程纪律**（`07-tooling/01-ai-and-machine-translation.md`）：只做一轮反思；评审锚定源文与 step1 并换用不同家族模型；无错不改、最小必要修改并列出改动位置；译前研究为 P2 必产物；段落为单元、先全文后分块、每次不超过约 5 段；温度 0；常规句段不开长思考；术语锁定且首现人工确认；问答式核对优先于回译；限定语清单；提示注入预扫描；QE 只排序不放行；未发表稿件只用本地或契约服务。
* **错误分类**：补机器幻觉、过度直译、假朋友、限定语抹除、完整性缺失、保留源文事实错误、不当委婉、歧义未消、未配对引号或括号等子类，并标注 MQM-Full 对应；套话型增译归 Accuracy 主类；引文编造与抄错、整条脚注与句内漏译的分级澄清。
* **标准登记册更新**：GB 3100-2026（2026-12-28 发布，2028-05-20 实施）、GB/T 3102 七个 2026 版分册、GB/T 7408.2-2025、T/TAC 8–18.1 与《微短剧出海智能译制》系列、各 ISO 标准阶段码与日期、GB/T 15834 修订计划暂缓、CY/T 118–124 范围更正、Keep a Changelog 1.1.1；删除 COPE／ICMJE 行。。

* 标准登记册更新（续）：
* **工具链与许可证矩阵**：补 AutoCorrect（含 unsafe）、sacreBLEU、COMET（权重许可分化）、MetricX-24、GEMBA、OpenXLIFF、Weblate／Translate Toolkit；新增许可证警示表（AGPL 只作独立进程、非商业权重、Hunyuan 与 Hy-MT 分别登记、含 unsafe 工具、无许可证项目）。
* **威胁模型**：补浏览器翻译扩展与 AI 插件风险、提示注入预扫描与元话语检测、单测覆盖声明。
* **编号**：缺陷 DEF-、审校问题 REV-、Critical 条目 CRT-、核心询问项 CORE-1…CORE-6、译后差异 DIFF-；根因改为 RC-1…RC-8。
* **状态名**：统一 12 态，删除旧 `done`／`in_progress`；交付为 `delivered`，清理后转 `maintained`。
* **版本规则**（CONTRIBUTING）：工具契约的向后不兼容变更（退出码、JSON 结构、schema、运行环境下限）随次版本发布并写明迁移办法。

### 移除

* **全部 AI 披露与登记条款**：删除按出版方／期刊／机构政策披露 AI 的要求、AI 使用登记（`.work/ai/` 及清单项）与“不得声称纯人工”“隐瞒 AI”等条款；保留数据边界与安全条款。`SECURITY.md`、`07-tooling/01-ai-and-machine-translation.md`、`01-principles/` 等相关表述同步改写。
* **“不复制标准原文”规则**：`CONTRIBUTING.md`、`README.md`、`references/README.md`、标准登记册检查项删除该规则，改为“规则依赖的条款必须逐字照录并注明出处”。
* **重复的完成报告模板正文**：`06-finalization-and-maintenance.md` §10 改为引用唯一模板。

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
* **标准登记册更新**：补 ISO 21720:2024、ISO 639:2023、ISO 15836、ISO 8601、GB/T 7408.1-2023、GB/T 40035-2021、GB/T 42092-2022、GB/T 30539-2025、CY/T 118-125、CY/T 170-174、T/TAC 10-2024、SemVer、Keep a Changelog、REUSE、SPDX、SLSA、WCAG 等。

* 更正 ISO 17100 条款映射、ISO 18587 修订方向、ISO 5060 归属与 ISO 25964 表述。

* 标准登记册更新（续）：注明 GB/T 35364 与翻译无关。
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
