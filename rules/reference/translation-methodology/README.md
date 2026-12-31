# 学术翻译方法论（Agent Skill）

> **本副本说明**：按宿主仓库零 Python 门禁（R-14／`python-zero`），本参考副本不含 `scripts/` 与 `tests/`；校验脚本与测试见源仓 `translation-methodology`。文档与模板同源；为过零 Python 门禁，文档中的校验命令已改为指向源仓（不逐字节一致）。

一套可迁移的学术文本翻译方法论（源语 X → 目标语 Y 可参数化），按 [Agent Skills](https://agentskills.io/specification) 开放规范组织为可直接加载的 skill。

面向学术论文、专著章节、百科词条、研究报告与课程材料；源格式支持 PDF（含扫描件）、AsciiDoc、PO/gettext 等；默认交付中文 Markdown，并提供中译英与其他语言对的判据。

## 这是什么

* **完整流程**：P0 立项到 P10 维护，含入口、出口与回退判据。
* **可执行标准**：语体、语法、去欧化汉语十六轴（D-1…D-16）、多语互译与中译英、术语、专名、引文、标点数字、Markdown 交付。
* **交换格式**：TBX／XLIFF／TMX 的导出、校验、回写与 round-trip（ISO 30042、ISO 21720:2024、ETSI GS LIS 002）。
* **LLM 初译工程**：JSONL 分治账本、反思三段（step1／step2／review）、内容寻址、重试与幂等、令牌／成本预算。
* **质量体系**：ISO 5060／MQM 七维错误分类、Critical／Major／Minor、加权密度阈值、抽样置信区间、评分者间信度、MQM 公式对齐、LLM 评判与 QE 使用规范。
* **源格式保真**：PDF、AsciiDoc、PO 的检查、转换与校验；DOCX／HTML／EPUB／LaTeX 最小处理规则。
* **合规与安全**：工具与模型许可证矩阵、威胁模型（提示注入、数据外泄、路径穿越、供应链）。
* **可填写模板**：13 个模板，涵盖翻译简报、询问记录、术语条目、风格决策、审校报告、评分卡、缺陷日志、签收单、任务书、四件套、去欧化核对单、JSONL 账本、交换导出记录。
* **提示词与词表**：6 件版本化提示词模板；AI 味词表与去欧化模式词表。
* **判例与清单**：常见失败模式、阶段检查清单、外部标准登记、证据登记册。

它不替代出版机构的编校、法律审读、版权审查与学科专家审稿，也不认证任何组织“符合 ISO 17100／ISO 5060”。

## 安装

本目录本身就是一个 skill：目录名 `translation-methodology` 与 `SKILL.md` 的 `name` 一致。把整个目录复制或软链到客户端的 skills 目录即可：

| 客户端 | 安装位置 |
| ------ | -------- |
| ZCode（项目级） | `.agents/skills/translation-methodology/` |
| ZCode（用户级） | `~/.zcode/skills/translation-methodology/` |
| Claude Code | `~/.claude/skills/translation-methodology/` |
| 其他兼容 agentskills.io 的客户端 | 按其文档指定的 skills 目录 |

在 SEP-CN 仓库内，本目录位于 `rules/reference/translation-methodology/`，作为非约束性参考方法论；安装到 skills 目录只改变加载方式，不改变其定位。

## 使用

加载后直接用自然语言描述任务，例如：

* “把这篇 PDF 论文译成中文 Markdown，先做源审计。”
* “审校这份译稿，按七维错误分类给出评分和放行结论。”
* “为一个哲学百科词条项目写翻译简报和术语表。”
* “检查这份 Markdown 译文的脚注、引文和标点是否合规。”

技能会**先要求逐项询问**读者、用途、范围、质量等级、语域、许可、保密、AI 与署名、术语与专名政策、引文与译注政策、交付格式、审校配置、验收判据等；未回答项会阻塞，不会默认开工。随后按任务路由到 `references/` 中的对应分册；模板在 `assets/templates/`，提示词模板在 `assets/prompts/`。

## 结构

```text
translation-methodology/
├── SKILL.md                 # Agent 入口：触发、方向声明、任务路由、质量门
├── README.md                # 人类入口（本文件）
├── AUDIT-*.md               # 审计台账（按日期）
├── CHANGELOG.md             # 版本与变更
├── CITATION.cff             # 引用元数据
├── CODE_OF_CONDUCT.md       # 行为准则（Contributor Covenant 2.1）
├── CONTRIBUTING.md          # 贡献与版本规则
├── LICENSE                  # BSD-2-Clause
├── LICENSES/                # 许可证全文（REUSE）
├── RELEASING.md             # 发布清单
├── REUSE.toml               # REUSE 许可标注
├── SECURITY.md              # 安全边界与漏洞报告
├── .gitignore               # 忽略规则：运行态与中间产物不入库
├── .github/                 # CI 工作流、issue／PR 模板、CODEOWNERS、dependabot
├── scripts/
│   ├── README.md            # 检查器参考：错误码、级别、退出码、JSON 结构、参数
│   ├── check_ledger.py      # 只读校验 LLM 账本与去欧化核对单
│   ├── check_output.py      # 只读检查交付物：编码、标题、脚注、表格、围栏、链接、引号
│   └── validate_skill.py    # 只读校验：frontmatter、链接、版本、安全边界、危险模式
├── tests/                   # unittest 回归测试与夹具
├── references/
│   ├── README.md            # 方法论总览与逐文件索引
│   └── 00-guide/ ... 09-appendix/
└── assets/
    ├── templates/           # 13 个可填写模板
    ├── prompts/             # 6 件版本化提示词模板
    └── lexicon/             # AI 味与去欧化模式词表（TSV）
```

渐进披露：启动时只加载 `name` 与 `description`；触发后加载 `SKILL.md`；具体分册与模板按需读取。

## 文档地图

完整总览、采用方式、规范层级与逐文件索引见 [references/README.md](references/README.md)。按角色的阅读路径见 [references/00-guide/00-reading-paths.md](references/00-guide/00-reading-paths.md)。

## 校验

官方规范校验（`skills-ref` 0.1.1 需 Python 3.11+；在父目录运行）：

```sh
cd ..
uvx --from skills-ref==0.1.1 agentskills validate translation-methodology
```

或在本目录运行自带校验（需 Python 3.11+；只读、无网络）：

```sh
源仓 scripts/validate_skill.py --strict --audit
源仓 scripts/check_output.py --strict output/your-file.md
源仓 scripts/check_ledger.py --help
源仓 tests/ 下 unittest
```

`check_ledger.py` 只读校验 LLM 账本与去欧化核对单，参数见其 `--help`；三个检查器的错误码、级别、退出码、JSON 结构与参数见 源仓 `scripts/README.md`。

测试命令会写字节码：加 `-B` 或设 `PYTHONDONTWRITEBYTECODE=1`，否则解释器会在技能目录写出 `__pycache__/`，被自带校验判为卫生错误。

规范要求：`name` 1–64 字符、小写字母数字与连字符、与父目录同名；`description` 1–1024 字符；`SKILL.md` 不超过 500 行（官方规范为建议值，本包校验超限按错误处理）。本包另做链接闭包检查，确保 `references/` 与 `assets/` 中所有相对链接可达。

## 版本与许可

* 版本：3.2.0（2027-01-01）。变更见 [CHANGELOG.md](CHANGELOG.md)。
* 许可：BSD-2-Clause，全文见 [LICENSE](LICENSE)；版权归 SEP-CN contributors。
* 引用标准：凡规则依赖某标准条款才能执行，必须逐字照录该条款原文并注明标准编号、版本、条款号与出处；拿不到原文时的降级办法见 [CONTRIBUTING.md](CONTRIBUTING.md) 第 1 节。
* 标准版本与检索日见 [references/09-appendix/02-standards-register.md](references/09-appendix/02-standards-register.md)。
* 贡献见本仓库 [CONTRIBUTING.md](CONTRIBUTING.md)；行为准则见 [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)（Contributor Covenant 2.1）。

## 与 SEP-CN 规则的关系

本方法论从 SEP-CN 的 `rules/`、`specs/` 与 ADR 中提炼，但不复述项目特有条款。在 SEP-CN 仓库内，约束性规则仍以 `rules/` 与宪法为准；本目录与 SEP-CN 规则冲突时，以 SEP-CN 规则为准。在其他项目中，以该项目简报与本方法论为准。
