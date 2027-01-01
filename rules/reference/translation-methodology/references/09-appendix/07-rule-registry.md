# 规则登记册（Rule Registry）

**定位**：本文件是 [assets/rules/rule-registry.json](../../assets/rules/rule-registry.json) 的人读派生表与管理条例。**JSON 是单一事实源**：规则编号、级别、阈值与实现映射只在 JSON 定义；本文件的“登记册总表”由 JSON 生成，`scripts/validate_skill.py` 校验两者一致（`E_RULE_REGISTRY_SYNC`）。修改规则时改 JSON、重生成此表、同步相关章节引用并升版本，不要手改表格行。

**相关**：[标点数字规范](../04-standards/05-punctuation-numbers-units.md)、[去欧化十六轴](../04-standards/07-deeuropeanization-axis.md)、[指标与阈值](../06-quality/02-metrics-and-thresholds.md)、检查器参考 `scripts/README.md`、[证据登记册](05-evidence-register.md)。

## 1 为什么要归一化

破折号、量词“一个”、AI 腔、欧化句式、标点形态这些规则在本技能与宿主项目里一度散落在多处：标点章写形式，去欧化章写 D-11 语义，指标章写 M-34 密度，提示词写“破折号降频”，检查器各有代码，宿主 SEP-CN 又有自己的 `rules/02-style.md`、`specs/015` 与 `dash-scan`。同一件事多处各说各话，阈值与级别就会漂移。

归一化后的约定：

1. **一条规则一个 ID**：稳定、层级化、与检查器代码解耦（例如 `punct.dash.density`、`deeuro.D-4`、`style.yige`）。
2. **单一事实源**：规则定义、级别、阈值、实现映射只在 `assets/rules/rule-registry.json`。
3. **章节引用 ID**：`05-punctuation-numbers-units.md` §7.1、`07-deeuropeanization-axis.md` D-11、`02-metrics-and-thresholds.md` M-34、`assets/prompts/` 一律引用同一组 ID，不再另立数字或口径。
4. **级别与可判性分离**：`mode` 说明这条规则怎么判（硬判／警告／密度／语义／流程），`level` 说明它的输出级别（error／warn／info／none）。

## 2 字段说明

| 字段 | 含义 |
| ---- | ---- |
| `id` | 稳定规则编号（小写、点分、语义化）；跨版本不复用 |
| `family` | 规则族：`punct`、`encoding`、`space`、`structure`、`output`、`bilingual`、`language`、`ai-flavor`、`deeuro`、`terminology`、`tool` |
| `title` | 一句话规则名 |
| `mode` | `hard`（标准有明确对错，机检硬判）／`warn`（启发式候选）／`density`（只测不判）／`semantic`（人审或 LLM 语义判断）／`process`（流程要求） |
| `level` | `error`（失败）／`warn`（`--strict` 升为错误）／`info`（只提示，永不失败）／`none`（无机检，靠人审留痕） |
| `codes` | 检查器输出的诊断代码（E_／W_／I_），可在 `scripts/README.md` 查到含义 |
| `metric` | 密度指标名（对应 `check_output.py --json` 的 `data.files[].metrics`） |
| `lexicon` | 词表文件或词条 id（AI 腔、欧化模式） |
| `threshold` | 阈值对象：`default`、`unit`、`basis`（来源）；没有校准依据的写 `null`，不得凭空设数 |
| `axis` | 去欧化轴 D-n（如适用） |
| `error_dim` | 七维错误分类中的主类（`error_dim`；无语义错误对应用空） |
| `source` | 依据：标准条款、本方法论章节或证据登记册条目 |
| `chapter` | 规则正文的归属章节（单一权威处） |
| `notes` | 边界、豁免与使用说明 |

## 3 判定阶梯（级别与生命周期）

| 阶梯 | 含义 | 升级条件 | 回退 |
| ---- | ---- | -------- | ---- |
| info | 只提示、不判错、不改写（密度指标、词表命中、软候选） | 经试金石证明低误报、有依据 | 改回 info 或入白名单 |
| warn | 可疑候选，`--strict` 升为错误 | 误报率可接受且规则明确 | 降回 info；同类误报两次入白名单 |
| error | 标准有明确对错的形态硬判（引号、省略号、占位符等） | 直接来自 GB/T 条款或结构守恒 | 只能修规则或修文档，不得临场关规则 |
| semantic | 人审／LLM 判断（D 轴、语体、AI 腔语义） | 必须留 verdict、reviewer、evidence | — |
| process | 流程门（账本、核对单、哈希绑定） | 由门禁校验字段与枚举 | — |

归一化纪律：**密度不得以通用计数直接判错**；仅 `punct.dash.density` 与 `style.yige` 两项按用户 2027-01-01 裁定设独立硬上限（6.0/千 N 单位，正文 units ≥ 500，超线判 error），独立于 AI 味检测；其余密度仍只输出 `info`，项目用 `--thresholds` 或 `--baseline` 自定复核线；阈值变更须记录依据并同步登记册与测试。

## 4 阈值归一化

| 规则 | 指标 | 默认 | 来源与定位 |
| ---- | ---- | ---- | ---------- |
| `punct.dash.density` | `dash_per_1000` | 独立硬上限 6.0/千 N 单位（error；units ≥ 500） | 用户 2027-01-01 裁定按既有 6/千字（SEP-CN `specs/015`“per_1k ≥ 6/千字”复核口径）设独立硬上限；超线判 `E_DASH_DENSITY`；不并入 AI 味检测。SEP-CN 成稿抽测约 1.2–2.3/千字（`specs/064`）；LCMC J 最大 3.77、SEP 译文最大 6.35（units，SEP-CN `specs/093`） |
| `lang.sentence-length` | 单句汉字数 | info 70 汉字 | 本方法论 `01-grammar` §2.1；`I_LONG_SENTENCE` 只提示 |
| `style.yige` | `yige_per_1000` | 独立硬上限 6.0/千 N 单位（error；units ≥ 500） | 用户 2027-01-01 裁定 6.0/千 units，与破折号同值；LCMC J P95 6.56、SEP 译文 P90 5.95（SEP-CN `specs/093`）；超线判 `E_YIGE_DENSITY`；不并入 AI 味检测 |
| AI 腔词表 | `ai_hits_per_1000`、`I_AI_FLAVOR` | 未校准（info 线索；AI-033～038 已移出） | 独立 AI 味检测按 [AI 味检测独立规格](../07-tooling/05-ai-flavor-detection-spec.md) 的“结构指标＋语义判读＋校准词表”三层执行，与破折号／“一个”独立硬门解耦；高基线连接词处理与开源调研见 [证据登记册](05-evidence-register.md) §8 |

校准方法：以同体裁原创语料（如 LCMC）加自有定稿为基线，计算超额频率或每千字密度；阈值由项目简报登记；`--baseline corpus.md` 可直接输出相对基线的倍数提示（`I_BASELINE_RATIO`）。

## 5 破折号族（首个归一示范）

破折号是“同一规则多处表述”的典型。归一后由四个 ID 分工，各处只引用 ID：

| 规则 ID | 管什么 | 判定方式 | 权威章节 | 机器实现 |
| ------- | ------ | -------- | -------- | -------- |
| `punct.dash.form` | 形式与占位：`——` 两个 U+2014；单个一字线提示可能为起止线 | warn（输出 info） | `05-punctuation` §7.1、§14 | `I_SINGLE_EM_DASH`、密度 `dash` |
| `punct.dash.function` | 功能节制：只作插入、转折、解释；同段多处或可换冒号／括号／分句 | semantic（D-11） | `07-deeuropeanization-axis` D-11、`05-punctuation` §7.1 | 人审或 LLM 核对单 D-11 |
| `punct.dash.density` | 密度：每千 N 单位；独立硬上限 6/千字（units ≥ 500） | density（`M-34`） | `06-quality/02-metrics` M-34、§8.1 | `dash_per_1000`；超线判 `E_DASH_DENSITY`；`--thresholds` 可覆盖数值 |
| `punct.dash.repair` | 修复：回源整句重译，禁符号层机械替换 | process | `05-punctuation` §7.1、`07-deeuropeanization-axis` §5 | 流程记录；不自动改文件 |

各处原有表述的归一对照：

* `05-punctuation-numbers-units.md` §7.1：形式与用法 → 引用 `punct.dash.form`、`punct.dash.function`、`punct.dash.repair`。
* `07-deeuropeanization-axis.md` D-11：语义与节奏 → 引用 `punct.dash.function`；密度独立硬上限 → `punct.dash.density`（6/千 units）。
* `06-quality/02-metrics-and-thresholds.md` M-34：指标与阈值 → 引用 `punct.dash.density`。
* `assets/prompts/03-step2-language-optimization.md`：提示词“破折号降频”→ 引用 `punct.dash.function` 与 `punct.dash.repair`。
* 检查器：`I_SINGLE_EM_DASH`、`E_DASH_DENSITY`、`E_YIGE_DENSITY`、`dash_per_1000`／`yige_per_1000` 指标。
* 宿主 SEP-CN：`rules/02-style.md` 破折号节制与修复方式、`specs/015` 复核口径；宿主 `sep check density` 已升级为独立硬门并接入门禁矩阵（specs/096）；修复仍须回源整句重译，禁机械替换。

## 6 与开源项目的对照借鉴

| 做法 | 来源 | 本登记册的取舍 |
| ---- | ---- | -------------- |
| 稳定规则编号＋逐条级别覆盖（error／warn／off） | [zh-punct](https://github.com/uppercrusteve/zh-punct) ZP001–ZP010、textlint 规则配置、markdownlint MD001… | 采用：`id`＋`level`；不做自动 `--fix`（本技能只读，不改文件） |
| 规则数据与代码分离（JSON／YAML／TSV） | [wanght0921/zh-anti-slop](https://github.com/wanght0921/zh-anti-slop) `rules.json`、[SkeinLLC/anti-slop](https://github.com/SkeinLLC/anti-slop) `.antislop.yml`、[bonniegeng-max/ai-slop-check](https://github.com/bonniegeng-max/ai-slop-check) `rules.yaml` | 采用：JSON 单一事实源＋派生 Markdown 表 |
| 规则可列举、可解释（metadata＋before/after） | [mad01/humanizer](https://github.com/mad01/humanizer) `rules list`／`rules explain`；SkeinLLC `antislop rules` | 部分采用：`source`、`notes` 字段；不复制外部词表 |
| 密度预算（em dash 每 500 词 1 个、同段 3+ 提示） | [SkeinLLC/anti-slop](https://github.com/SkeinLLC/anti-slop)、[benbalter/vale-styles](https://github.com/benbalter/vale-styles) AIPatterns `EmDash`／`EmDashDensity`、[jiji262/wechat-publisher](https://github.com/jiji262/wechat-publisher/blob/24358951c467410df34a822fdab19a80005841ce/scripts/zh_tells.py) `DASH_DENSITY_MAX=3.0/千字`（provisional） | 采用：密度只作 info；默认线取 SEP-CN 6/千字（复核口径）；不用英文阈值直接套中文 |
| 阈值标注 provisional、未校准不判错 | zh_tells：“拿到真人基线前，不许为让存量稿 FAIL 调参”；sloplint 分正则／密度与语义两层 | 采用：`threshold` 必填 `basis`；未校准写 `null`；语义规则单列 |
| 只判 GB/T 可机械判定部分，其余人判 | [zh-punct](https://github.com/uppercrusteve/zh-punct) 明确边界；本方法论 ADR-0033／Q5 | 采用：`hard`／`warn` 与 `semantic` 分列 |

## 7 登记册总表（由 JSON 生成）

| ID | 族 | 标题 | mode | level | 实现 | 阈值 | 轴 | 来源 |
| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |
| `punct.quote.curly` | punct | 引号形态（弯引号；禁直角／全角直／英文直双引号） | hard | error | `E_RIGHT_ANGLE_QUOTE`、`E_FULLWIDTH_QUOTE`、`E_STRAIGHT_QUOTE` | — | — | GB/T 15834-2011 4.8；references/04-standards/05-punctuation-numbers-units.md §2 |
| `punct.quote.ascii-single` | punct | 英文直单引号（撇号除外） | warn | warn | `W_STRAIGHT_SINGLE_QUOTE` | — | — | references/04-standards/05-punctuation-numbers-units.md §2 |
| `punct.quote.paired` | punct | 弯引号成对 | warn | warn | `W_QUOTE_PAIR` | — | — | references/04-standards/05-punctuation-numbers-units.md §2 |
| `punct.ellipsis.form` | punct | 省略号形式（……，两个 U+2026） | hard | error | `E_ELLIPSIS_FORM` | — | — | GB/T 15834-2011 4.11、5.1.5；references/04-standards/05-punctuation-numbers-units.md §6 |
| `punct.ellipsis.repeat` | punct | 省略号连用不超过两个 | warn | warn | `W_ELLIPSIS_RUN` | — | — | GB/T 15834-2011 A.9.1；references/04-standards/05-punctuation-numbers-units.md §6 |
| `punct.ellipsis.with-deng` | punct | 省略号不与“等／等等”连用 | warn | warn | `W_ELLIPSIS_WITH_DENG` | — | — | GB/T 15834-2011 A.9.2；references/04-standards/05-punctuation-numbers-units.md §6 |
| `punct.dash.form` | punct | 破折号形式与占位（—— 两个 U+2014） | warn | info | `I_SINGLE_EM_DASH` | — | D-11 | GB/T 15834-2011 4.10.2、5.1.4；references/04-standards/05-punctuation-numbers-units.md §7.1、§14 |
| `punct.dash.function` | punct | 破折号功能节制（只作插入、转折、解释；语义判定） | semantic | none | 人审／语义 | — | D-11 | GB/T 15834-2011 4.10.3、B.1.7；references/04-standards/05-punctuation-numbers-units.md §7.1；references/04-standards/07-deeuropeanization-axis.md §4 D-11；SEP-CN rules/02（ADR-0033） |
| `punct.dash.density` | punct | 破折号密度（每千 N 单位；独立硬上限） | density | error | `E_DASH_DENSITY`；指标 `dash_per_1000` | 6.0 per_1000_N（用户 2027-01-01 裁定：按既有 6/千字（SEP-CN specs/015 per_1k ≥ 6/千字复核口径）设独立硬上限） | D-11 | GB/T 15834-2011 4.10；references/06-quality/02-metrics-and-thresholds.md M-34；SEP-CN specs/015、specs/064；SEP-CN specs/093–094、specs/096 |
| `punct.dash.repair` | punct | 破折号滥用修复（回源整句重译，禁机械替换） | process | none | 人审／语义 | — | D-11 | references/04-standards/05-punctuation-numbers-units.md §7.1；SEP-CN rules/02、ADR-0033/0039/0048 |
| `punct.connector.tilde` | punct | 数值范围用浪纹线／一字线，不用半角 ~ | warn | warn | `W_RANGE_TILDE` | — | — | GB/T 15834-2011 4.13.3.2；references/04-standards/05-punctuation-numbers-units.md §7.4 |
| `punct.connector.en-dash` | punct | 中文旁不用 en dash（–） | warn | warn | `W_EN_DASH`、`I_RANGE_EN_DASH` | — | — | GB/T 15834-2011 4.13；references/04-standards/05-punctuation-numbers-units.md §7 |
| `punct.connector.hyphen-range` | punct | 数字间短横线（起止用一字线；日期与编号除外） | warn | info | `I_RANGE_HYPHEN` | — | — | GB/T 15834-2011 4.13.3.1；references/04-standards/05-punctuation-numbers-units.md §7.3 |
| `punct.halfwidth` | punct | 中文旁不用半角标点 , ; : ? ! ( ) | warn | warn | `W_HALFWIDTH_PUNCT` | — | — | GB/T 15834-2011 4.1；references/04-standards/05-punctuation-numbers-units.md §1、§13 |
| `punct.space-near` | punct | 中文标点旁不留空格 | warn | warn | `W_SPACE_NEAR_PUNCT` | — | — | references/04-standards/05-punctuation-numbers-units.md §2、§4、§13 |
| `punct.colon.nest` | punct | 同一句内不套用两个以上冒号 | warn | info | `I_COLON_NEST` | — | — | GB/T 15834-2011 4.7.3；references/04-standards/05-punctuation-numbers-units.md §4.4 |
| `punct.gb-supplement` | punct | GB/T 15834 附录 A 其余可判条款（问号语气、顿号顺序、日期短横、冒号范围、书名号等） | hard | none | 人审／语义 | — | — | GB/T 15834-2011 附录 A；references/04-standards/05-punctuation-numbers-units.md §4–§8 |
| `encode.file` | encoding | 文件编码与行尾（UTF-8 无 BOM、LF、末尾恰一换行、无控制字符） | hard | error | `E_BOM`、`E_CRLF`、`E_FINAL_NEWLINE`、`E_FINAL_BLANK_LINES`、`E_UTF8`、`E_CONTROL` | — | — | references/04-standards/06-markdown-output.md §2 |
| `space.invisible` | encoding | 零宽字符、软连字符与私用区字符 | hard | error | `E_INVISIBLE_CHAR`、`W_INVISIBLE_CODE` | — | — | references/04-standards/05-punctuation-numbers-units.md §14；references/04-standards/06-markdown-output.md §2 |
| `space.cjk-latin` | space | 中文与西文、数字之间半角空格 | warn | info | `I_CJK_LATIN_SPACE` | — | — | references/04-standards/05-punctuation-numbers-units.md §13 |
| `space.trailing` | space | 行尾空格 | warn | warn | `W_TRAILING_SPACE` | — | — | references/04-standards/06-markdown-output.md §2 |
| `space.tab` | space | 制表符 | warn | warn | `W_TAB` | — | — | references/04-standards/06-markdown-output.md §2 |
| `space.blank-run` | space | 段落之间只留一个空行 | warn | warn | `W_BLANK_RUN` | — | — | references/04-standards/06-markdown-output.md §4 |
| `space.long-line` | space | 散文行不超过 200 字符（表格行除外） | warn | warn | `W_LONG_LINE` | — | — | references/04-standards/06-markdown-output.md §4 |
| `space.code-span` | space | 行内代码未闭合 | warn | warn | `W_UNCLOSED_CODE_SPAN` | — | — | references/04-standards/06-markdown-output.md §12 |
| `struct.heading` | structure | 标题（唯一 H1、层级不跳级、非空、不重复） | hard | error | `E_NO_HEADING`、`E_FIRST_H1`、`E_H1_COUNT`、`E_EMPTY_HEADING`、`E_HEADING_SKIP`、`W_DUPLICATE_HEADING` | — | — | references/04-standards/06-markdown-output.md §3 |
| `struct.fence` | structure | 代码围栏（闭合、语言标注、信息串） | hard | error | `E_FENCE_UNCLOSED`、`E_FENCE_INFO`、`W_FENCE_LANG` | — | — | references/04-standards/06-markdown-output.md §12 |
| `struct.table` | structure | 表格（分隔行列数、每行列数、空表体、孤立管道行） | hard | error | `E_TABLE_SEP`、`E_TABLE_COLS`、`W_TABLE_EMPTY`、`W_ORPHAN_TABLE_ROW` | — | — | references/04-standards/06-markdown-output.md §7 |
| `struct.link` | structure | 链接（根内、可达、锚点、引用定义、禁裸 URL） | hard | error | `E_LINK_BROKEN`、`E_LINK_ESCAPE`、`E_LINK_EMPTY`、`W_LINK_ANCHOR`、`W_REF_UNDEFINED`、`W_BARE_URL` | — | — | references/04-standards/06-markdown-output.md §8；references/07-tooling/04-threat-model.md §2.3 |
| `struct.footnote` | structure | 脚注（marker 与定义一一对应，无孤立定义） | hard | error | `E_FOOTNOTE_DUP_DEF`、`E_FOOTNOTE_MISSING_DEF`、`E_FOOTNOTE_UNUSED_DEF` | — | — | references/04-standards/06-markdown-output.md §10 |
| `struct.html` | structure | HTML（仅 sub／sup／br；禁危险标签与事件属性） | hard | error | `E_HTML_UNSAFE`、`W_HTML_TAG` | — | — | references/04-standards/06-markdown-output.md §14 |
| `struct.frontmatter` | structure | front matter 与注释闭合 | hard | error | `E_FRONTMATTER_UNCLOSED`、`E_COMMENT_UNCLOSED` | — | — | references/04-standards/06-markdown-output.md §15 |
| `output.meta-discourse` | output | 元话语（“以下是译文”等） | warn | warn | `W_META_DISCOURSE` | — | — | references/07-tooling/01-ai-and-machine-translation.md §6、§11 |
| `output.unresolved-marker` | output | 未处置标记（[术语?]、[待确认]、TODO） | warn | warn | `W_UNRESOLVED_MARKER` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8 |
| `output.double-word` | output | 重复词 | warn | warn | `W_DOUBLE_WORD` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8 |
| `output.duplicate-paragraph` | output | 整段重复 | warn | warn | `W_DUPLICATE_PARAGRAPH` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8 |
| `output.repeated-ngram` | output | 同一片段重复三次以上（振荡） | warn | warn | `W_REPEATED_NGRAM` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8 |
| `output.sentence-end` | output | 段落末尾不是句末标点（疑似截断） | warn | warn | `W_SENTENCE_END` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8 |
| `output.untranslated` | output | 整段西文疑似未译 | warn | info | `I_UNTRANSLATED_PARAGRAPH` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8 |
| `bilingual.placeholder` | bilingual | 占位符数量守恒 | hard | error | `E_PLACEHOLDER_MISMATCH` | — | — | references/07-tooling/01-ai-and-machine-translation.md §8；references/04-standards/06-markdown-output.md |
| `bilingual.year` | bilingual | 年份对齐（1990s 可写 20 世纪 90 年代） | warn | warn | `W_YEAR_MISMATCH` | — | — | references/06-quality/02-metrics-and-thresholds.md M-36 |
| `bilingual.url` | bilingual | URL 集合一致 | warn | warn | `W_URL_MISMATCH` | — | — | references/06-quality/02-metrics-and-thresholds.md M-36 |
| `bilingual.marker` | bilingual | 标记计数一致（脚注、链接、强调、数学、标签） | warn | warn | `W_MARKER_COUNT_MISMATCH` | — | — | references/04-standards/05-punctuation-numbers-units.md §1；references/04-standards/06-markdown-output.md |
| `bilingual.number` | bilingual | 数字归一化守恒（大单位换算比对） | warn | info | `I_NUMBER_MISSING`、`I_NUMBER_EXTRA` | — | — | references/06-quality/02-metrics-and-thresholds.md M-36；证据登记册 Tang 等 2025 |
| `bilingual.length` | bilingual | 段落长度比与段落数 | warn | info | `I_LENGTH_RATIO`、`I_PARAGRAPH_COUNT` | — | — | references/06-quality/02-metrics-and-thresholds.md M-37 |
| `bilingual.unpaired` | bilingual | 未找到配对源文 | warn | warn | `W_SOURCE_UNPAIRED` | — | — | references/06-quality/02-metrics-and-thresholds.md M-36 |
| `lang.sentence-length` | language | 单句长度（>70 汉字提示复核） | warn | info | `I_LONG_SENTENCE` | 70 han_per_sentence（本方法论 01-grammar §2.1 筛查阈值） | — | references/04-standards/01-grammar-and-syntax.md §2.1 |
| `lang.de-chain` | language | “的”字定语链密度 | density | info | 指标 `de_chain_sentences` | — | D-4 | references/04-standards/01-grammar-and-syntax.md §4.2；references/04-standards/07-deeuropeanization-axis.md D-4 |
| `lang.passive` | language | “被”字密度 | density | info | 指标 `bei_per_1000` | — | D-2 | references/04-standards/01-grammar-and-syntax.md §5；references/04-standards/07-deeuropeanization-axis.md D-2 |
| `lang.weak-verb` | language | 弱动词＋抽象名词密度（进行／作出／加以／予以） | density | info | 指标 `weak_verb_per_1000` | — | D-3 | references/04-standards/01-grammar-and-syntax.md §6；references/04-standards/07-deeuropeanization-axis.md D-3 |
| `lang.adversative` | language | 转折连词密度 | density | info | 指标 `adversative_per_1000` | — | — | 证据登记册 Kong 与 Macken 2025（机译转折连词约为原创两倍） |
| `lang.plural-men` | language | 类名词后“们”复数直译（作者们／科学家们） | warn | warn | 人审／语义 | — | — | references/04-standards/01-grammar-and-syntax.md §7.2 |
| `lang.existential-sentence` | language | “存在着”存在句填充（无实义“着”字结构） | warn | warn | 人审／语义 | — | — | references/04-standards/01-grammar-and-syntax.md §7.3 |
| `lang.successfully-adverb` | language | “成功地”冗余副词（完成义重复与“地”字赘余） | warn | warn | 人审／语义 | — | — | references/04-standards/01-grammar-and-syntax.md §6.4 |
| `style.yige` | language | 量词“一个”密度（每千 N 单位；独立硬上限） | density | error | `E_YIGE_DENSITY`；指标 `yige_per_1000` | 6.0 per_1000_N（用户 2027-01-01 裁定：6.0/千 units 为独立硬上限（与破折号同值）） | D-7 | references/04-standards/01-grammar-and-syntax.md §7.1；references/04-standards/07-deeuropeanization-axis.md D-7；SEP-CN rules/02（仿破折号限制）；references/06-quality/02-metrics-and-thresholds.md M-42；SEP-CN specs/093–094、specs/096 |
| `style.ai-flavor.lexicon` | ai-flavor | AI 腔词表命中（提示级） | warn | info | `I_AI_FLAVOR`；词表 `ai-flavor-zh.tsv` | — | D-12 | references/06-quality/02-metrics-and-thresholds.md M-35；assets/lexicon/ai-flavor-zh.tsv（未校准） |
| `style.ai-flavor.density` | ai-flavor | AI 腔套话密度（每千 N 单位） | density | info | 指标 `ai_hits_per_1000` | — | D-12 | references/06-quality/02-metrics-and-thresholds.md M-35 |
| `style.ai-flavor.semantic` | ai-flavor | AI 腔与套话（语义判定：增译、空洞拔高、模糊归因、公式化排比） | semantic | none | 人审／语义 | — | D-12 | references/04-standards/07-deeuropeanization-axis.md §4 D-12；references/07-tooling/01-ai-and-machine-translation.md §6 |
| `style.density.generic` | language | 密度指标通用阈值输出（I_THRESHOLD、I_BASELINE_RATIO） | density | info | `I_THRESHOLD`、`I_BASELINE_RATIO` | — | — | references/06-quality/02-metrics-and-thresholds.md §8.1 |
| `term.deprecated` | terminology | 弃用译法 | hard | error | `E_DEPRECATED_TERM` | — | — | references/06-quality/02-metrics-and-thresholds.md M-17；references/04-standards/02-terminology.md |
| `term.missing-preferred` | terminology | 源文出现而译文未找到定译 | warn | info | `I_TERM_MISSING` | — | — | references/06-quality/02-metrics-and-thresholds.md M-04；references/04-standards/02-terminology.md |
| `tool.input` | tool | 输入与配置（文件／目录缺失、参数错误、词表无法读取等） | process | error | `E_INPUT_MISSING`、`E_INPUT_DIR_MISSING`、`E_NO_INPUT`、`E_ROOT`、`E_SOURCE_MISSING`、`E_BASELINE_MISSING`、`E_TERMS_UNREADABLE`、`E_TERMS_FORMAT`、`E_THRESHOLDS_UNREADABLE`、`E_LEXICON_UNREADABLE`、`E_LEXICON_MISSING`、`E_LEXICON_FORMAT`、`I_LEXICON_MISSING`、`E_REGISTRY_UNREADABLE`、`I_REGISTRY_MISSING` | — | — | scripts/README.md |
| `deeuro.d-1` | deeuro | D-1 语序与倒装 | semantic | none | 人审／语义 | — | D-1 | references/04-standards/07-deeuropeanization-axis.md §4 D-1 |
| `deeuro.d-2` | deeuro | D-2 被动与受事 | semantic | none | 词表 `DE-01` | — | D-2 | references/04-standards/07-deeuropeanization-axis.md §4 D-2 |
| `deeuro.d-3` | deeuro | D-3 名词化与物称 | semantic | none | 词表 `DE-02`、`DE-05` | — | D-3 | references/04-standards/07-deeuropeanization-axis.md §4 D-3 |
| `deeuro.d-4` | deeuro | D-4 定语链与“的” | semantic | none | 词表 `DE-06` | — | D-4 | references/04-standards/07-deeuropeanization-axis.md §4 D-4 |
| `deeuro.d-5` | deeuro | D-5 介词与框架 | semantic | none | 词表 `DE-03`、`DE-10`、`DE-11`、`DE-12`、`DE-13` | — | D-5 | references/04-standards/07-deeuropeanization-axis.md §4 D-5 |
| `deeuro.d-6` | deeuro | D-6 代词与指代 | semantic | none | 人审／语义 | — | D-6 | references/04-standards/07-deeuropeanization-axis.md §4 D-6 |
| `deeuro.d-7` | deeuro | D-7 量词与冠词 | semantic | none | 词表 `DE-04`、`DE-09` | — | D-7 | references/04-standards/07-deeuropeanization-axis.md §4 D-7 |
| `deeuro.d-8` | deeuro | D-8 连词与并列 | semantic | none | 词表 `DE-07`、`DE-08` | — | D-8 | references/04-standards/07-deeuropeanization-axis.md §4 D-8 |
| `deeuro.d-9` | deeuro | D-9 时态与体貌 | semantic | none | 词表 `DE-14`、`DE-15` | — | D-9 | references/04-standards/07-deeuropeanization-axis.md §4 D-9 |
| `deeuro.d-10` | deeuro | D-10 伪术语与虚量词 | semantic | none | 人审／语义 | — | D-10 | references/04-standards/07-deeuropeanization-axis.md §4 D-10 |
| `deeuro.d-11` | deeuro | D-11 破折号与节奏（见 punct.dash.function 与 punct.dash.density） | semantic | none | 人审／语义 | — | D-11 | references/04-standards/07-deeuropeanization-axis.md §4 D-11 |
| `deeuro.d-12` | deeuro | D-12 AI 腔与套话（见 style.ai-flavor.*） | semantic | none | 人审／语义 | — | D-12 | references/04-standards/07-deeuropeanization-axis.md §4 D-12 |
| `deeuro.d-13` | deeuro | D-13 语体与文风 | semantic | none | 人审／语义 | — | D-13 | references/04-standards/07-deeuropeanization-axis.md §4 D-13 |
| `deeuro.d-14` | deeuro | D-14 和制汉语 | semantic | none | 人审／语义 | — | D-14 | references/04-standards/07-deeuropeanization-axis.md §4 D-14 |
| `deeuro.d-15` | deeuro | D-15 术语与专名 | semantic | none | 人审／语义 | — | D-15 | references/04-standards/07-deeuropeanization-axis.md §4 D-15 |
| `deeuro.d-16` | deeuro | D-16 英→中类型学 | semantic | none | 人审／语义 | — | D-16 | references/04-standards/07-deeuropeanization-axis.md §4 D-16 |

## 8 维护清单

* [ ] 新增或修改规则先改 `assets/rules/rule-registry.json`，再重生成 §7 表；不手改表行。
* [ ] 编号不复用；废弃规则在 `notes` 标 superseded，保留 ID。
* [ ] 阈值有依据（标准、基线、历史数据、证据登记册）；无依据写 `null`，标“未校准”。
* [ ] 变更检查码时同步 `scripts/README.md` 与 `tests/`；跑 `validate_skill.py --strict --audit`。
* [ ] 相关章节只引用规则 ID，不另写数字或口径。
* [ ] 版本变更写入 `CHANGELOG.md`。
