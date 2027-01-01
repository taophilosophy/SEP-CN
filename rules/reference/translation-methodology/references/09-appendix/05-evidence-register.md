# 证据登记册

**定位**：本文件记录本方法论每条规则所依据的实证证据，供复核与更新。每条注明证据、出处、检索日、核实程度与适用范围。核实程度分三级：**全文**（读过原文全文）、**摘要**（只读到摘要页）、**转述**（二手来源或经批准转述）。检索日 2027-01-01。证据会更新，规则引用前须复核。

**相关**：证据的逐条复核记录见 [AUDIT-2027-01-01.md](../../AUDIT-2027-01-01.md)；标准状态见 [02-standards-register.md](02-standards-register.md)；条款原文见 [06-standard-clauses.md](06-standard-clauses.md)。

## 1. LLM 辅助翻译流程

| 规则 | 证据与关键数字 | 出处 | 核实 | 限定 |
| ---- | -------------- | ---- | ---- | ---- |
| 只做一轮反思；同模型自评自改不提质量 | Xu 等，ACL 2024：自精炼改善流畅与可懂度但不改善质量；自我偏好随轮次放大 | <https://aclanthology.org/2024.acl-long.826/> | 全文 | 4 个低资源→英方向、各 100 句；以 BLEURT 测量；“更大模型”仅 LLaMA2 7B/13B/70B |
| 译前研究与润色贡献最大 | Briakou 等，WMT24：MetricX-23 均值 3.04→2.20，中文 3.48→2.42；仅起草与零样本几乎无差；仅校对增益小 | <https://arxiv.org/abs/2409.06790> | 全文 | 文档上限 250 英文词；仅 Gemini 1.5 Pro；仅自动指标；ChrF 下降 |
| 温度 0；常规句段不开长思考 | Zebaze 等，EMNLP 2026：思考 token 无显著收益（通常差 <0.5 MetricX，个别达 9.26）；T=0 最佳 | <https://arxiv.org/abs/2510.11919> | 全文 | Qwen3 0.6B–32B、10 方向；温度结论来自 Qwen3-32B |
| 推理长度与质量非单调 | Liu 等，EMNLP 2026：中等推理可竞争，过长常退化 | <https://aclanthology.org/2026.emnlp-main.2499/> | 全文 | — |
| 整篇一次翻译会漏译与截断 | WMT25：文档级一次翻译成功率 GPT-4.1 97.1%、Gemini-2.5-Pro 95.1%、Claude-4 67.5%、Qwen3-235B 65.6%、DeepSeek-V3 57.2%、Qwen2.5-7B 35.7%、Llama-3.1-8B 27.1%；温度 0 | <https://aclanthology.org/2025.wmt-1.22/> | 全文 | 失败后回退逐段；Gemini 开推理、Qwen3-235B 关 |
| 每次调用不超过约 5 段 | Science Across Languages，EACL 2026 Findings：>5 段偶有截断；408 篇结构保持率 98%；问答基准 95.9% | <https://aclanthology.org/2026.findings-eacl.204/> | 全文 | 主力仅 GPT-4o-2024-08-06；部分模型 22%/70% 译文缺公式表格 |
| 先给全文再分块 | Hu、Vamvas、Sennrich，Findings EMNLP 2025：单轮整篇在最长 10 篇漏译；分段/多轮缓解；dBLEU/BlonDE 24.44/33.67→25.42/37.91 | <https://aclanthology.org/2025.findings-emnlp.1289/> | 全文 | 仅自动指标；Llama-3.1-8B 中→英 |
| 术语锁定与首现人工确认 | TARL，WMT26：术语成功率 68.6%→95.7%；Track 2 80.4%（zh→en 85.5%）；术语一旦写入即锁定 | <https://aclanthology.org/2026.wmt-main.119/> | 全文 | — |
| 术语账本与验证修复 | STRA-MT，WMT26：43.3→87.3（提示内术语表）→92.4（账本＋验证修复） | <https://aclanthology.org/2026.wmt-main.123.pdf> | 全文 | 开发集数字；同配置账本约 +0.8 点 |
| 文档级术语最易失守 | WMT25 术语任务：金融英↔繁中术语准确率降到 70–80%；正确术语同时提升整体质量 | <https://aclanthology.org/2025.wmt-1.30/> | 全文 | — |
| 修订以初稿为锚、最小修改 | Vu 等（英→越）：直译随窗口 1→7 句降 4.50 COMET、7.47 BLEU；句级初稿加上下文改写几乎不降 | <https://arxiv.org/abs/2612.08864> | 全文 | 非“改写翻译得更好”；每组合训 LoRA 格式适配器 |
| 后编辑优于自精炼、优于直接翻译 | Xiao 与 Chao，AACL 2026：Sockeye＋Qwen3-8B 后编辑 +0.0203 COMET，74.2% 句改善；自精炼均值近零 | <https://aclanthology.org/2026.aacl-long.58/> | 全文 | 仅自动指标；英→中 |
| 风格规则与示例结合有效 | Guo，HCII 2024：命中 44→95，召回 36.67%→79.10% | <https://doi.org/10.1007/978-3-031-76806-4_2> | 摘要 | 归于规则＋示例“混合法”；单一作者；120 个应改点；全文未获取 |
| 显式指令优于 few-shot | Merx 等，EMNLP 2026：指令对适配度优于 few-shot 与段落上下文；4B 模型加指令后严重失败率 2.4–7.5%→4.8–45.5% | <https://aclanthology.org/2026.emnlp-main.2523/> | 全文 | 50 语种、8 领域 |
| 多轮辩论收益集中在首轮 | Shen 等，EAMT 2026：首轮最好；后续过度修改引入语义漂移；推理模型无稳定优势 | <https://aclanthology.org/2026.eamt-1.16/> | 全文 | 仅英↔日；BLEU/BERTScore 降幅明显，xCOMET 稳定 |
| 多智能体精简流程常无显著收益 | Simple Beats Spend，Findings EMNLP 2026：仅 6%（DOLFIN）与 12%（WMT25-Term）的智能体设置显著优于同模型零样本 | <https://aclanthology.org/2026.findings-emnlp.1767/> | 全文 | 金融长文档 |
| 记忆提高专名一致性 | DelTA，ICLR 2025：一致性最高 +4.58 个百分点；英→中 LTCR-1 +6.17（对句级基线）；Guofeng 上 Qwen2-7B 85.50 vs 37.00 | <https://arxiv.org/abs/2410.08143> | 全文 | 37.00→85.50 是整体专名一致率（网文中→英），非“长程术语” |
| 组合核对的证据有限 | ASKQE，Findings ACL 2025：回译＋问答 BIOMQM Kendall τ 0.265；QE4PE，TACL 2025：高亮未必加快审校 | <https://aclanthology.org/2025.findings-acl.899/> | 摘要 | 回译为弱到中等证据；“变慢倍数”未核到，不写 |

## 2. 评估方法与偏差

| 规则 | 证据与关键数字 | 出处 | 核实 | 限定 |
| ---- | -------------- | ---- | ---- | ---- |
| ESA 可用、快、一致性较高 | Kocmi 等，WMT24：ESA 94.9%（ρ 0.973）、MQM 94.9%（0.967）、DA+SQM 88.5%（0.890）；τ-c 0.254 vs 0.116；快约 32%；minor:major≈1:4.8；锚点 0/33/66/100 | <https://aclanthology.org/2024.wmt-1.131/> | 全文 | 归一化错误计数相关性低于未归一化；自动指标对低 ESA（<10）检出弱 |
| GEMBA-MQM V2 协议 | Junczys-Dowmunt，WMT25：GPT-4.1-mini、温度 0.4、JSON、10 次采样、去 2σ、RRWA；平均相关 0.728（MetricX-24 0.725、XCOMET 0.719）；GPT-4o 漂移 | <https://aclanthology.org/2025.wmt-1.67/> | 全文 | 权重 25/5/1（原始 GEMBA-MQM WMT23 与 MicrosoftTranslator/GEMBA 仓库同为 25/5/1，次要点号 0.1；无 1/5/10 说法） |
| 高质量区间指标相关性弱、自偏好 | Agrawal 等，EMNLP 2024：高质量子集 Spearman GEMBA-MQM 0.368、CometKiwi-XXL 0.327、CometKiwi 0.182；GEMBA-MQM 偏好 GPT-4 输出 | <https://aclanthology.org/2024.emnlp-main.802/> | 全文 | — |
| QE 不能作免审闸门 | Gladkoff 等，ICNLSP 2026：104,762 段；最大 F2 标记 70.6% 段、精度 9.1%；最大分流收益召回 60.5%；无阈值满足 50/80/1.5 | <https://aclanthology.org/2026.icnlsp-1.38/> | 全文 | — |
| 长度偏差 | Zhang 等，2025：学习型 QE 偏好较短译文（原文 55%–64%；v4 总体 53.2%–55.3%，基线 50%） | <https://arxiv.org/abs/2510.22028> | 摘要 | — |
| 输入长度效应 | Domhan 与 Zhu，EMNLP 2025：输入越长，LLM 标出错误越少；Focus Sentence Prompting 与微调可缓解 | <https://aclanthology.org/2025.emnlp-main.402/> | 摘要 | — |
| 来源标签效应 | Li 与 Han，2026：580,480 条判断、504 源段；盲评偏好 LLM 译文，标明来源后反转 | <https://benjamins.com/catalog/dt.26027.li> | 摘要 | 年份未核到 |
| 创造性惩罚 | Gerrits 等，EAMT 2026：LLM 评判系统性偏好机翻、惩罚创造性贴切译法 | <https://aclanthology.org/2026.eamt-1.43/> | 摘要 | 文学翻译 |
| 样本量与显著性 | Koehn 2004（成对自助法）；Deutsch 等 TACL 2021（PERM-BOTH）；Kocmi 等 2024（<500 段方差大）；Wei 等 WMT22（1–2 DA 分需 2–3 倍样本） | <https://arxiv.org/abs/2104.00054> | 全文 | Koehn 原句“可能太小”，基于 BLEU |

## 3. 错误分析、保真与 AI 味

| 规则 | 证据与关键数字 | 出处 | 核实 | 限定 |
| ---- | -------------- | ---- | ---- | ---- |
| 数字一致性检查（大单位） | Tang 等，2025：大单位准确率 81.9%（EN→ZH）、78%（ZH→EN）；PE 策略 0.932–0.963，优于 ICL 与 CoT | <https://arxiv.org/abs/2501.04927> | 全文 | — |
| 幻觉最严重时 QE 不可靠 | Dale 等，ACL 2023：完全脱离型 AUC/P@R90 ALTI 98.7/67.4、LaBSE 98.5/70.3、XNLI 98.7/60.4、COMET-QE 66.1/6.0 | <https://aclanthology.org/2023.acl-long.3/> | 全文 | 只对应完全脱离型 |
| 限定语抹除与润色越界 | DANMEI-EPV，Findings EMNLP 2026：限定语抹除各模型 ≥35%；声音塌缩 0.29–0.53、内涵扁平化 0.26–0.46（约 5×/6×）；RSP 降 27.4% 与 19.6% | <https://aclanthology.org/2026.findings-emnlp.512/> | 全文 | 5–6 倍属于声音塌缩与扁平化，不是限定语；RSP 相对零样本、8 模型均值 |
| 翻译腔普遍 | Li 等，ACL 2025：跨度比 >0.2 判为显著翻译腔；英→中 45.0%；ALMA-13B 36.0%、Mistral-7B 76.0% | <https://arxiv.org/abs/2503.04369> | 全文 | — |
| 机译腔识别与密度特征 | Kong 与 Macken，MT Summit 2025：236 特征；原创对机译约 99%；原创新闻句长中位 50 字、机译不足 40；转折连词 2 倍以上；结论“证据不足”表明 LLM 更少机译腔 | <https://aclanthology.org/2025.mtsummit-1.8> | 全文 | — |
| 英文 AI 词频实证 | Kobak 等，Science Advances 2025：1510 万摘要；delve 28.0、underscore 13.8、showcase 10.7；454 超额词（379 风格词）；至少 13.5% 经 LLM；中国/韩国/台湾 Δ≈0.20、英国≈0.05 | <https://pmc.ncbi.nlm.nih.gov/articles/PMC12219543> | 全文 | 英文；中文无同等词频证据 |
| 提示注入可改变翻译输出 | Miceli-Barone 与 Sun，WMT24：干净输入 6% 变“回答”；直接注入通用 LLM 46% 变回答、27% 语言错误；翻译专用 26%、在线 14% | <https://aclanthology.org/2024.wmt-1.30/> | 全文 | — |
| 中文欧化是频度差异 | 贺阳《现代汉语欧化语法现象研究》商务印书馆 2008；胡明扬序转述 | 转述（原文未获取） | 转述 | 原句未核到，只可转述 |
| 余光中原题 | 《怎样改进英式中文？——论中文的常态与变态》，《明报月刊》1987 年 10 月号 | <https://www.translators.com.cn/archives/2007/10/1071> | 全文 | 原题“变态”，非“病态” |
| 浏览器翻译外泄敏感值 | WPES 2026：4 个浏览器翻译与 Immersive Translate，135 次运行，敏感值包含率 59.2%，125/135 至少外传一项；USENIX Security 2025：9 个 GenAI 扩展送整页 DOM | <https://xavier2dc.fr/papers/leaked-in-translation-wpes2026.pdf> | 摘要 | — |

## 4. 标准与法规

标准状态、版本与阶段码见 [02-standards-register.md](02-standards-register.md)（检索日 2027-01-01，已逐条联网复核）。条款原文见 [06-standard-clauses.md](06-standard-clauses.md)。

**已撤稿、不得引用**：arXiv:2603.10351（多语言 LLM 评判的翻译腔偏差）于 2026-12-29 撤稿（v2 撤稿版本，v1 为 2026-03-11）。

## 5. 季度标准复核清单

* [ ] ISO 17100 修订进度（ISO/AWI 17100，20.00）。
* [ ] ISO 18587 第 2 版（DIS，40.60）是否发布。
* [ ] ISO 30042 第 3 版（CD 30.99）进度。
* [ ] ISO 12620-1／-2（DIS 40.20）。
* [ ] ISO 8601-1（ISO/CD）。
* [ ] GB 3100-2026（2028-05-20 实施）、GB/T 3102 新系列（2028-01-01 实施）。
* [ ] GB/T 15834 修订计划 20240034-T-360（暂缓）。
* [ ] T/TAC 新团标与《微短剧出海智能译制》编号。
* [ ] MQM 类型学与评分模型更新（themqm.org，CC BY 4.0）。
* [ ] 证据登记册中“摘要”“转述”条目的补核。

## 6. 规则登记册与密度阈值依据（2027-01-01 补充）

* SEP-CN 破折号节制：`rules/02-style.md`（只承担插入、转折、解释；不按个数机械判定）；修复方式为回源整句重译、禁符号层机械替换（ADR-0033、ADR-0039、ADR-0048）。
* SEP-CN 复核口径：`specs/015-style-register-review/spec.md` §判定口径 5、7 与第 38 行“先做 dash-scan 密度 ≥6/千字的高密度段（共 51 条）”；`results/dash-handoff.md` 高密度段 50 条均判 abused；`specs/064` 抽测成稿约 1.2–2.3/千字。
* SEP-CN 全局密度统计：`rules/04-translation-workflow.md` 记破折号数、量词“一个”频次、AI 高频词共现；量词“一个”节制仿破折号限制（`rules/02-style.md`）。
* 开源对照：zh-punct（<https://github.com/uppercrusteve/zh-punct>）、wanght0921/zh-anti-slop（<https://github.com/wanght0921/zh-anti-slop>）、SkeinLLC/anti-slop（<https://github.com/SkeinLLC/anti-slop>）、mad01/humanizer（<https://github.com/mad01/humanizer>）、jiji262/wechat-publisher（<https://github.com/jiji262/wechat-publisher>）、benbalter/vale-styles（<https://github.com/benbalter/vale-styles>）、DW-Studio/sloplint（<https://github.com/DW-Studio/sloplint>）、bonniegeng-max/ai-slop-check（<https://github.com/bonniegeng-max/ai-slop-check>）。
* 采用原则：仅 `punct.dash.density` 与 `style.yige` 按用户 2027-01-01 裁定设独立硬上限（6.0/千 units，正文 units ≥ 500，超线 error），独立于 AI 味检测；其余密度只输出 info；阈值必须写 `basis`，未校准不设数；规则数据与检查代码分离；一条规则一个稳定 ID。

## 7. 密度基线抽测（SEP-CN 主词条，2027-01-01）

* 样本：`zh/<letter>/<slug>.md` 主词条中正文（dash_scan 口径）汉字＋中文标点数 ≥ 500 的 20 篇；口径同 `dash_scan.py`（排除围栏、引块、References 照录区）。
* 破折号（`——` 加孤立 `—`）每千字：中位 2.43、P90 5.03、P95 5.80、最大 6.87、均值 2.58；≥6/千字 1 篇（`zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md`）。
* 量词“一个”每千字：中位 2.02、P90 6.50、P95 9.95、最大 12.95、均值 2.80；≥4 有 3 篇、≥5 有 3 篇、≥6 有 3 篇（未设阈值，只作 M-42 基线）。
* 结论：6/千字复核线落在当前定稿 P95 之上，唯一边界样本只生成候选。
* LCMC 校准（SEP-CN `specs/093-threshold-calibration`，2027-01-01）：LCMC 字符版 J 类 80 篇 vs SEP-CN 11 篇完整译文。破折号 LCMC J 最大 3.77（dash_scan）／4.20（units），SEP 最大 5.74／6.35；`一个` LCMC J P95 6.56 units（6.14 scan），SEP P90 5.95 units（6.13 scan）。
* 用户 2027-01-01 裁定：破折号与“一个”均按 **6.0/千 units、正文 units ≥ 500、超线判 error** 设独立硬门；不升级 AI 味词表检测，AI 味检测另立后续。
* AI 味词表仍缺原创汉语词频基线，保持未校准（info 线索）；开源去 AI 味技能调研见 §8。
* v3.4.0 落地：独立 AI 味检测规格见 [独立 AI 味检测规格](../07-tooling/05-ai-flavor-detection-spec.md)；AI-033～038 六条连接词已移出词表、编号退役并转背景说明。

## 8. 去 AI 味开源技能调研（2027-01-01）

* 样本来源（GitHub，检索日 2027-01-01）：
  * `larashero3-dotcom/lieflat-less-ai-tone`（11788 星，两轮语料 1,169 篇／约 520 万汉字／50 万次语义判断）：配对复测显示“不是 A 而是 B”、用词过少重复（MTLD）、结构切碎、句长过匀、前置定语过长、结论提示冒号、衔接过度顺滑、密集并列、比喻贴切度为核心信号。
  * 同一研究：**黑名单词（赋能／闭环／抓手等）δ+0.10 无差异，首先／其次／总之连接词 δ+0.02 失效**，序数词小标题、“这意味着”、空转引列表、概括替代经配对复测被否决；破折号是分模型指纹（GPT −0.54 vs Opus +0.95，人类中位约 0.83/千字，AI 2.02/千字），仅作密度排序不判错。
  * `LifelongLazyLearner/qu-ai-wei`（MIT，1266 星）：简体中文改稿 skill，pattern-catalog 标注证据等级（中文实证／研究启发／编辑实践），强调先保义再按语体与密度判断，目录明确“不用于翻译”，其结构/标点/保义原则可借鉴但不得直接套作译文润色。
  * `Raymondhou0917/speak-human-tw`（MIT，1324 星）：繁体中文 38 种 AI 痕迹；破折号建议“每 300–500 字最多 1 次、同段不连续两次”（约 2–3.3/千字，属网络写作经验，非学术阈值），并附误杀边界。
  * `hylarucoder/ai-flavor-remover`（1222 星）：纯 prompt 型泛化润色，无词表或统计证据，仅作反例参照。
* 对技能的影响（v3.4.0 更新）：①AI 味检测按 [独立 AI 味检测规格](../07-tooling/05-ai-flavor-detection-spec.md) 的“结构指标＋语义判读＋校准词表”三层执行，不把词表命中当判错；②词表去噪已落地：AI-033–038（首先／其次／最后／此外／另一方面／总之）已移出词表并转背景说明；③破折号与“一个”独立硬门保持不变；④禁止机械制造句长参差、机械替换标点。
