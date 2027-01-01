# 词表（未校准）

本目录两份 TSV 数据文件，供 `scripts/check_output.py` 默认加载。列：`id`、`pattern`（字面词或 `re:` 开头的正则）、`level`（`info` 逐处提示／`metric` 只计数）、`axis`、`note`。

| 文件 | 用途 | 级别 |
| ---- | ---- | ---- |
| [ai-flavor-zh.tsv](ai-flavor-zh.tsv) | 中文 AI 味提示词 | info：逐处给出 `I_AI_FLAVOR`，只作复核线索，不判错、不自动改写 |
| [deeuro-patterns-zh.tsv](deeuro-patterns-zh.tsv) | 欧化句式模式 | metric：只计数进 `pattern_hits`，供密度报告 |

**未校准**：词表来自 zh 维基百科“AI 生成文的特征”关注词、社区词表与本项目归纳；中文没有同行评审的词频证据（英文有 Kobak 等 Science Advances 2025）。所有命中只作提示，不判错。校准时以同体裁原创语料（如 LCMC）加自有定稿为基线，按超额频率计算（见 [证据登记册](../../references/09-appendix/05-evidence-register.md) §8）。词表会随模型迭代失效，须定期重估。项目可用 `--lexicon` 追加或 `--no-lexicon` 停用。

**2027-01-01 开源去 AI 味技能调研结论**：

* AI 味检测独立于破折号／“一个”硬门，后续另立规格，采用结构指标＋语义判读＋校准词表分层。
* 纯词表命中不能判错（lieflat 配对复测中“赋能／闭环／抓手”等黑名单词 δ+0.10 无差异，首先／其次／总之连接词 δ+0.02 失效）。
* 本表 AI-033～AI-038（首先／其次／最后／此外／另一方面／总之）在 LCMC 原创学术汉语中同样高频，待 AI 味检测重做时移出或降为背景说明。
* 破折号分模型指纹、不能作 AI 判错依据（本技能已按独立硬上限 6/千 units 处理）。详见证据登记册 §8。
