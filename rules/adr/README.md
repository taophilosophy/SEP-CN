# 架构决策记录（ADR）

本目录记录影响面超出单词条的结构性决策。规则见 `rules/06-governance.md` 变更管理一节。

## 编号约定

* 文件名 `NNNN-标题.md`，NNNN 四位递增，标题用中文短句。
* 状态：proposed（提议）→ accepted（已采纳）→ superseded（被 NNNN 取代）。
* 只追加、不删除；被取代的记录保留原文并标注取代者。

## 记录格式

```
# NNNN. 标题

状态 | 日期

## 背景

（为什么需要做这个决策）

## 决策

（决定了什么）

## 后果

（正面与负面影响、需要跟进的事项）
```

## 索引

| ADR | 标题 | 状态 |
| ---- | ---- | ---- |
| [0001](0001-建立全局治理目录.md) | 建立全局治理目录（rules / tasks / tools） | accepted |
| [0002](0002-项目管理加固.md) | 项目管理加固（CI 门禁、进度汇总、tag 护栏、文档刷新） | accepted |
| [0003](0003-垃圾清理机制.md) | 垃圾清理机制（原始物不入库、门禁与清理器） | accepted |
| [0004](0004-单体文件治理.md) | 单体文件治理（叙事类文档超 1000 行/100KB 按文件夹拆分，check_doc_size 门禁） | accepted |
| [0005](0005-目录重建.md) | 目录重建 | accepted |
| [0006](0006-学术规范流程.md) | 学术规范流程 | accepted |
| [0007](0007-上游同构重建.md) | 上游同构重建 | accepted |
| [0008](0008-词条文件化.md) | 词条文件化（单文件、点号补充材料、assets 图片） | accepted |
| [0009](0009-AZ字母目录.md) | A–Z 字母目录 + SEP slug 单文件 | accepted |
| [0010](0010-yuanwen图片相对引用.md) | yuanwen 图片相对引用采用 ../assets/（修订 0009 第 4 条） | accepted |
| [0011](0011-引文原文语言与中文文献翻译.md) | 引文原文语言还原与中文文献条目翻译 | accepted |
| [0012](0012-译名依据源与人名表拆分.md) | 译名依据源裁定（弃维基百科、优先知网）与人名表拆分 | accepted |
| [0013](0013-阿拉伯伊斯兰人名与术语体例.md) | 伊斯兰阿拉伯人名与术语的识别、区分与翻译体例 | accepted |
| [0014](0014-包管理统一bun弃用npm.md) | 包管理统一 bun，弃用 npm | accepted |
| [0015](0015-仓库Wiki折叠退役.md) | 仓库 Wiki 折叠退役与派生文档边界 | accepted |
| [0016](0016-规则体系一致性收口.md) | 规则体系一致性收口（宪法 v1.1.0） | accepted |
| [0017](0017-参考文献双形态澄清.md) | 参考文献双形态澄清（底稿引用注释 vs 译文照录） | accepted（2026-11-13 收口） |
| [0018](0018-知难行易全局规则.md) | 知难行易全局规则（宪法 v1.2.0、rules/08、理论底稿 00b） | accepted |
| [0019](0019-渲染产物级门禁与生成器源修复.md) | 渲染产物级门禁与生成器源修复（星内空格双盲、镜像星流错位） | accepted |
| [0020](0020-译文语言质量门禁.md) | 译文语言质量门禁（反欧化条款、六道 MQM 映射与复核独立性） | accepted |
| [0021](0021-LLM辅助初译协议.md) | LLM 辅助初译协议（段落账本、反思式两步强制与守恒校验） | accepted |
| [0022](0022-现代学者人名体例澄清.md) | 现代学者人名体例澄清（有通行汉名者汉名＋首现括注；原编 0021，2026-11-06 让号为先立的 LLM 协议） | accepted |
| [0023](0023-根目录白名单与散件归置.md) | 根目录白名单与散件归置（check_junk 双向核对，散件归 script/state/specs bin） | accepted |
| [0024](0024-标题同步改本地门禁与CI只读校验.md) | 标题同步改本地门禁与 CI 只读校验（sync-headers 不再写回 main、H1↔SUMMARY 硬门禁、11 条标题收口） | accepted |
| [0025](0025-disability译名按域分用.md) | disability 译名按域分用（概念/标题用“残疾”，卫生经济语境用“失能”） | accepted |
| [0026](0026-双机双克隆工作区.md) | 双机双克隆工作区（本机迁入 C 盘、M2 保留 D:、origin 唯一同步面） | accepted |
| [0027](0027-原始物入库.md) | 原始物入库（取消 en/、yuanwen/ 的本地独占，宪法 II v1.3.0） | accepted |
| [0028](0028-双机定岗分工与同步积压线.md) | 双机定岗分工与同步积压线（M1 只做词条翻译、M2 管其余；收工清零；sync_guard 判弃自检；修订 0026；**定岗分工与积压线已分别被 [0066](0066-规则体系一致性收口与定岗取消收编.md)、[0059](0059-提交即推自动推送.md) 取代，存续面＝判弃自检与孤儿件处置**） | accepted |
| [0029](0029-文本卫生入闸与登记册防回归.md) | 文本卫生入闸与登记册防回归（直角引号＋冲突标记总检入闸，七项门禁；译法列混入 slug 判硬错误；生成物 LF） | accepted |
| [0030](0030-原文列取证来源扩展与人名表豁免.md) | 原文列取证来源扩展与人名表豁免（来源页→工具书两级取证；人名表原文留“—”不计告警；修订 rules/03） | accepted |
| [0031](0031-人名表籍属生卒取证来源扩展.md) | 人名表籍属／生卒取证来源扩展（与 ADR-0030 对齐的两级来源；禁推算；无代码改动） | accepted |
| [0032](0032-工具链基线更新与图片引用入闸.md) | 工具链基线更新（Python 3.15 / Node 26 / bun 1.4）与图片引用入闸（check_images `--gate` 进 check_all 与 CI） | accepted |
| [0033](0033-译文语体门禁.md) | 译文语体门禁（禁文言与仿古、破折号节制；语义判定＋s2/r1 留痕，禁关键词机检；存量词条 specs/015 全局复核） | accepted |
| [0034](0034-主代理单干禁调子代理.md) | 主代理单干（禁止调用子代理与 workflow 扇出，未经用户提示词显式批准不得派发；写入路径唯一，核对链闭合） | accepted |
| [0035](0035-工作区态目录豁免.md) | 工作区态目录豁免（`.workbuddy-ai` 登记入根目录白名单；只豁免规则二，不放宽跟踪清单；同类目录逐项走 ADR） | accepted |
| [0036](0036-词汇表并网与登记册改名.md) | 词汇表并网（废除发布视图、双表终局结构；术语登记册改名 `shu-yu-biao.md`；冲突以术语在线为准；修订 ADR-0001/0012、宪法 v1.3.1） | accepted |
| [0037](0037-表格与图片体例.md) | 表格与图片体例（表内文献骨架照录＋书名括注汉译；alt 与图注译中文；原编 0036，让号于《词汇表并网》） | accepted |
| [0038](0038-en源头勘误与全量重转.md) | en 源头勘误与全量重转（**决策 1“就地改正”已被 [0062](0062-en原始物文字冻结与全局勘误表.md) 取代**；转换器修正各条与全量重转继续有效） | accepted |
| [0039](0039-知难行易充分落实与返工防线.md) | 知难行易充分落实与返工防线（五机制：作废条件前置、基准钉、手段试金石、自报独立复算、返工归因登记） | accepted |
| [0040](0040-审计已译环节与题注编号.md) | 审计已译环节（二校后独立环节、已完成条目回炉）与题注编号（表 N 必配、公式编号对应、欧化与 AI 腔标准增补） | accepted |
| [0041](0041-标准对齐基线与偏离登记.md) | 标准对齐基线与偏离登记（ISO/IEEE/GB 清单版本钉、连接号一字线裁定、三项有意偏离、GB/T 1.1 助动词分级、29148 需求自检） | accepted |
| [0042](0042-标准文献启发式研读入开工门禁.md) | 标准文献启发式研读入开工门禁（知难行易的重要体现：00b 开工五问之标准基线问与 §6 筛查→吃透→落地、01 G0/G1 门禁钩子、rules/08 §13、方向声明增适用规范基线行） | accepted |
| [0043](0043-s2.5-checked前置阶段合并与全量回退.md) | s2.5_checked 前置阶段合并与全量回退（审计环节更名、术语校独立 s2.4、done 回退、r 链全重走） | accepted |
| [0044](0044-流程过程标准化.md) | 流程过程标准化（rules/09：12207 过程架构＋15289 信息项＋1028 评审体系＋1044/15939 异常与度量） | accepted |
| [0045](0045-原始物双账语义与分歧账.md) | 原始物双账语义与分歧账（files[].sha256 冻结为原始网页钉、en 就地勘误登记 baseline/divergences.json、verify 门禁入 check_all、compare 漂移判定与 fetch_entry 行为改口径、逆向补丁搬运流程） | accepted |
| [0046](0046-流程增补格式配对与一致性检查.md) | 流程增补：格式配对与一致性检查（check_pairs 七则告警级：括号配对方向、引用一致、数量对照、悬空） | accepted |
| [0047](0047-独立形态审校流程.md) | 独立形态审校流程（横向缺陷类收编：W7/W8/O1/O2 并入 s3 前置独立步骤，indep_review 六类扫描，不改状态机与 CI 硬门） | accepted |
| [0048](0048-术语落地差异处置标准.md) | 术语落地与差异处置标准（概念为一致性单位、条目主题优先、D1–D5 分类与三出口、禁机械替换、差异联网查证五要素、不改门禁口径） | accepted |
| [0049](0049-孤立希腊字母文字化体例.md) | 孤立希腊字母文字化体例（A 斜体／C 正体／B 保持三分、452 处铺开＋\unicode 族未知字符回退、rules/02 增补） | accepted |
| [0050](0050-上游更新引发的置空返工.md) | 上游更新引发的置空返工（reopen 前置 clear 仅留 H1、按新源全量重译不以旧译为底稿、变更文件降级审读辅助、s2.5 与 H1 边界） | accepted |
| [0051](0051-reopen分类与在途上游同步绕过.md) | reopen 分类学（R1 质量/R2 上游 done/R3 上游在途/R4 不打回）与在途上游同步绕过（--upstream-sync 四闸：显式声明+凭证+blocked 拒+状态限定；修订 ADR-0050 边界一） | accepted |
| [0052](0052-源审计前置与HTML本体核查.md) | 源审计前置（s0_source_checked 前置状态、HTML 本体核查先行、镜像轴自 s2.5 前移、en_integrity＋en_source_audit 机检挂钩、specs/036 存量补课） | accepted |
| [0053](0053-全量done回炉重走前置环节.md) | 全量 done 回炉重走前置环节（取消"非 A1 done 台账补课"豁免线：存量 done 一律 revert-state 重走 s0/s2.4/s2.5＋r 链，specs/028 面扩至 413、specs/036 done 台账线作废） | accepted |
| [0054](0054-终审须用户显式指定会话.md) | 终审须用户显式指定会话（R3 默认不进行：未指定时条目停 r2_reviewed、done 冻结；advance --step r3 必填 --mandate 用户指定记录；取代 ADR-0020 裁定②的 r3 默认自走面） | accepted |
| [0055](0055-构建壳与内容仓分权.md) | 构建壳与内容仓分权（依赖只装 taophilosophy.github.io 壳根；本仓删 package.json/bun.lock；主题层与配置层解耦；prepare 脚本与 cwd 解耦；仿 FreeBSD-Ask 结构） | accepted |
| [0056](0056-GitBook双语双空间变体.md) | GitBook 双语发布（双 space 变体＋Git Sync 目录映射；根与 `yuanwen/` 各一份 `.gitbook.yaml`；英文 TOC 由 `gen_en_summary.py` 生成 `yuanwen/SUMMARY-en.md`；不用 Agent 自动翻译；导入面以 SUMMARY 为白名单） | accepted |
| [0057](0057-SUMMARY占位母行去链接.md) | SUMMARY 集群占位母行改为无链接分组行（GitBook 一文件一页：182 行同指 README.md 触发导入报错；SUMMARY 两侧镜像同步改写；check_summary 认分组行＋空分组硬错误；站点侧栏渲染逐字节不变） | accepted |
| [0058](0058-语体留痕步级时点口径.md) | 语体留痕步级时点口径（task-style-attest 只查生效时点后的 s2/r1 步，生效前历史步不追溯；生效后缺留痕以“语体补记”补录；回炉 r1 留痕对齐 rules/02） | accepted |
| [0059](0059-提交即推自动推送.md) | 提交即推（解除“未经要求不 push”：每次 commit 成功后立即 push；推前 fetch／落后先 `sync_guard.py pull`，禁 force；积压线作废，收工核对 `git log origin/main..main` 为空；门禁红不阻断推送，可被用户临时叫停） | accepted |
| [0060](0060-别名行去链接.md) | 别名词条行去链接（ADR-0057 覆盖面扩展：557 个路径被 1198 行引用，641 行“——见”别名去链接、真实条目行独占入口；空分组门禁豁免别名行、片段残缺门禁改按 baseline 全集；侧栏别名链接消失属预期） | accepted |
| [0061](0061-CI同类合并为矩阵.md) | 同类 CI 合并为矩阵（checks 门禁矩阵以 `check_all --list-gates` 为唯一事实源、退役 sync-headers/file-name-check/check-images；format 三工具一条流＋禁改区；links 范围单点；render-audit 四片矩阵＋bun 运行时；create-pdf 钉 3.15 且首字母过滤按小节；壳仓 push/sync 部署二合一） | accepted |
| [0062](0062-en原始物文字冻结与全局勘误表.md) | en 原始物文字冻结与全局勘误表（ADR-0027 最初禁令恢复：`en/` 与原始钉逐字节一致，文字层与格式层一律不改；文字缺陷入全局勘误表＋中文译注，格式问题入 `baseline/en-patches/` 补丁池（一补丁一文件）由转换层应用、命中计数硬校验；`yuanwen/` 忠实于 HTML 文字；112 件历史改正全量回退、分歧账转 tombstone） | accepted |
| [0063](0063-中文体例归一入s2.4双轴与转换保真不变量.md) | 中文体例归一入 s2.4 双轴与转换保真不变量（s2.4 扩术语＋体例＋勘误三轴；尾序 canonical 且 `脚注` 末位、编号点号式与原文一致、H1 中英题＋作者括号；I2/I3 机检 `yuanwen` 文字≡`en`、格式补丁准入谓词与 C1–C4 四关；判定权只读与规则所有权矩阵；revert-state 目标扩 s2.4、回退面 416 含 done；规则可判性四件套与测量效度；LaTeX 第三轮否决存档） | accepted |
| [0064](0064-站点部署定时同步.md) | 站点部署定时同步（壳仓 `deploy.yml` 增 `schedule: 7,37` 每 30 分钟自动拉子模块并部署；定时档一律走同步路径，指针未变只跑 sync 作业不构建；此前从未定时——“自动拉取”旧名指自动拉子模块；cron 尽力而为、闲置 60 天自动停用；同日曾补 `on.push.paths:[docs]` 推送即部署＋`tools/deploy_bump.py` 顺手续期，**2026-11-17 用户裁定撤除，恢复 71e200e6 拉取制两入口：定时拉取＋手动拉取**） | accepted |
| [0065](0065-译者注释节与圈号锚点.md) | 译者注释节与圈号锚点（勘误承载改节级：`## 译者注释` 可选末节（脚注之后）、非强制、仅中文；正文句末圈号锚点连续编号 1..N、修订即重排；条目半自由句式与勘误表行对应；机检 `note-anchor` 入体例轴硬档＋`tail-order` 扩可选末节＋`count-vs-source` 豁免；取代 ADR-0062 决策 4 的句内括注形态，存量 396 处随回炉批迁移、过渡期两形态并存） | accepted |
| [0066](0066-规则体系一致性收口与定岗取消收编.md) | 规则体系一致性收口（specs/040 审计 F 组）：定岗取消收编（取代 0028 分工条款）、GPG 口径归一至 rules/05、force push 限定授权期、CNKI 优先级节冻结标注、已裁定面滞后文本对齐 | accepted |
| [0067](0067-目录布局单一源与容器规范.md) | 目录布局单一源与容器规范（`rules/layout.json` 七问字段唯一事实源＋`check_layout` L1–L4 门禁；specs 容器 schema 改必需＋黑名单＋命名；拼音命名域冻结、新增一律英文 slug；specs/001/005 根 JSON 登记例外；`specs/README.md` 索引生成器） | accepted |
| [0068](0068-日志为事实状态为视图.md) | 日志为事实、状态为视图（依据 zong-zhi-xing-shu：`rules/pipeline.json` 判据机读件 16 节点〔W2 转正〕、`rules/axioms.json` 公理登记 P1–P28〔W6 转正〕、`rules/journal-schema.json` 事件模型唯一源；journal 追加为事实、PROGRESS/tasks 为视图） | accepted |
| [0069](0069-废除礼貌抓取间隔规则.md) | 废除礼貌抓取间隔规则（删除 ≥5 秒最小间隔；退避重试与逐请求留痕不变；宪法 v1.4.0 联动修订） | accepted |
| [0070](0070-机检为筛人审为判.md) | 机检为筛、人审为判（全流程机检定位＝初筛、人审唯一裁判；B0/B1/I2/I3 盲区清单为审校必查；建议 1–5 落地：机检覆盖度如实标注、5% 抽样人审、B0 判据增强〔044〕、I3 白名单人审登记〔039〕、结构反向核验〔047〕） | accepted |
| [0071](0071-规范对齐全局落地与公理化.md) | 规范对齐全局落地与公理化（`rules/standards.json` 规范登记册单一事实源：S01–S08/S10 五类采纳〔ISO 5060 severity＋Critical 一票否决、CY/T 266 万分之一硬线、GB/T 7714-2025 要素、SBOM、OWASP LLM01〕；GB 45438-2025 记 not_adopted；许可链审计无缺口；specs/046 verify_standards 公理化） | accepted |
| [0072](0072-最佳建议立项与不进行全量翻译边界.md) | 最佳建议立项与不进行全量翻译边界（P0 B0 全库遍历 1,872 件只读审计、P1 结构反向核验立项、P2 独立模型族判官限测试词条、P3 增强项；否决多智能体重工作流与第三方 MT 初译；审计类可全量、LLM 类仅测试词条、全量翻译另批） | accepted |
| [0073](0073-判据与执行机制同视图原则.md) | 判据与执行机制同视图原则（doctrine 10 四律：同视图／交集／溯源／约束化；判官上线强制视图声明＋同源对照＋交集验证＋边界触发；即时修复＝B0 转换输入视图求值＋B1·I3 apply_patches=True＋扫描器四态对账勘误表/转换器账） | accepted |
| [0074](0074-术语在线解禁重抓.md) | 术语在线解禁重抓（仅解除术语在线新增查询、CNKI 维持不新增；`tl_jwt_crawl` JWT 直连＋断点续抓＋节流 8→30s；凭证只作证据、登记仍走人工 A/B/C；取代 rules/03 的 2026-11-14 两源限制中术语在线部分） | accepted |
| [0075](0075-存量回补与跨机收编账务.md) | 存量回补与跨机收编账务（specs/052：强制集 tighten 档重算记账〔pass 带 gate_version/witness、状态不迁移、fail 即停〕；账实不变量严格档入 check_all；判官崩溃不得读成被 judged 对象失败；18 件跨机收编 synthetic import＋回炉） | accepted |
| [0076](0076-英文侧审计产物三类目制.md) | 英文侧审计产物三类目制（baseline/ 受控库 T/P/E 三类目：`en-template/` 模板契约正典＋例外登记册、`en-patches/` 原位、`en-errata/` 收编勘误表与分歧账＋译注挂载台账；GB/T 26162/18894＋DA/T 22＋IEEE 828 组合推导并登记标准清单；取代 ADR-0062 决策 3 存放位置条款；specs/053 P0） | accepted |
| [0077](0077-页面级逆向装配与装配补集池.md) | 页面级逆向装配（B3.2）与装配补集池（`baseline/en-template/` 增 skeleton 冻结模板／page-layout 版式账／article-ledger 结构账／assembly-patches 补集池；分段模型 m/u/r 三类补丁＋P1 文字等值／P2 哈希命中／P3 全覆盖硬谓词；散文只来自 md、账内仅导航标签与字段；池体积为规则闭合率补数，证据语义与 B3.1/B2/I2 分层） | accepted |
| [0078](0078-目录条目标题体例判据.md) | 目录条目标题体例判据（三段式＋作者顿号〔CY/T 154〕、译注括注双轨、别名“——见”〔GB/T 22466-2023／ISO 999〕、分组行语序、间隔号 U+00B7、连接号归 rules/02；**标题连词“与／和”双轨不归一、不设机检**——用户 2026-11-25 裁定；en 侧禁规范化；specs/059 实施） | accepted |
| [0079](0079-六轴独立质量工序与状态机v3.md) | 六轴独立质量工序与状态机 v3（引文／逻辑／语法／语域／计量／标点各设独立工序与凭据，q1–q6 入状态机；判据所有权与执行责任分离；S6 对象域双登记防静默归并；specs/060） | accepted |
| [0080](0080-节点标识三层与状态名统一.md) | 节点标识三层与状态名统一（identifier／name／state 分离：`rules/naming.json` 单一事实源、22 号段含预留、pipeline id 换 identifier、历史 journal／steps 经 alias 不改写、tasks.state 按映射迁移＋重放分类不变校验、S7 命名词表谓词；复核计算否证“100% 重放”主张：803/1200，差异四类可归因） | accepted |
| [0081](0081-全库置空与进度纪元.md) | 全库置空与进度纪元（用户 2026-11-25 裁定：既有中文译文全部截为 H1、1,200 条任务游标归零；journal／steps 事实不删不改，`rules/epoch.json` 声明进度纪元，进度视图与账实不变量只统计纪元后的 pass；逐件留痕报告） | superseded（0082） |
| [0082](0082-置空翻译历史.md) | 置空翻译历史（用户追加授权：journal 1,199 文件 7,566 行截为 0、1,200 条任务 steps 6,536 条清空、state/axis 旧工单删除、撤除 epoch.json／epoch_lib 与三处纪元过滤；保留 state／version_pin／en／yuanwen／baseline／登记册；取代 ADR-0081 第 4 条） | accepted |
| [0083](0083-规范登记册分层与版本校正.md) | 规范登记册分层与版本校正（`rules/standards.json` v2：cited／adopted／deviations／not_adopted；README 标准表由 `tools/standards_table.py` 生成；`verify_standards` 增 V5 引用可解析；按 specs/061 校正 12207:2026、15489/17100 修订中、18587 DIS、5060 2024-02 等并补登 15 项） | accepted |
| [0084](0084-三审分离译后编辑定位与记录偏离.md) | 三审分离、译后编辑定位与记录偏离（D1=C 终审 actor 强制分离；D2=B LLM 辅助按译后编辑 ISO 18587／GB/T 40036，task 增 translation_mode／pe；D3=B 采 GB/T 19682 基本／特殊要求；D4=B 登记清史偏离并恢复未来留存；D5=B 术语概念层 baseline/term-concepts.md 先加定义与学科域） | accepted |
| [0085](0085-补丁三出口判据与出处二分类.md) | 补丁三出口判据与出处二分类（`origin: upstream-typo｜converter-gap` 必填；Q1 规则可表达／Q2 同形跨件／Q3 影响可枚举三问定出口；`check_en_patches` 公共性探针；存量 P-001～P-003 判为 upstream-typo 留池） | accepted |
| [0086](0086-标准条款锚点补遗与项目规格机检.md) | 标准条款锚点补遗与项目规格机检（新建 rules/10 承载 CY/T 123 锚点、CY/T 154 映射与机检子集、转写系统表 ISO 9／233／259／843／3602／7098／15919＋24229、ISO 5060 评分卡／抽样／评估者、TBX 字段；task `project_spec` 六项入 `tr-02` 机检；ISO 999／GB/T 22466 改列 not_adopted，F2575-25／J2450_201608 版本校正） | accepted |
| [0087](0087-非英语原文列查无留空为终态且输出降为提醒.md) | 非英语原文列查无留“—”为合规终态、检查器输出降为提醒（术语表“原文”列；人名表口径不变） | accepted |
| [0088](0088-术语在线审定引用须配对.md) | 术语在线审定引用须配对（模糊命中不构成凭证；配对判据入 check_terms） | accepted |
| [0089](0089-标准文件术语库引用同用配对判据.md) | 标准文件术语库（GB 标准）引用同用配对判据（ADR-0088 扩展） | accepted |
| [0090](0090-配对判据收紧与引证库名如实机检.md) | 配对判据收紧与引证库名如实机检（豁免词只认精确短语、待判文本只取依据列、多形译法拆形） | accepted |
| [0091](0091-人名表籍属生卒查无留空为终态.md) | 人名表籍属/生卒查无留空为终态（013 判定台账作豁免源；显式待办优先；终态另存索引） | accepted |
| [0092](0092-文档形态三分与规则作用域派生.md) | 文档形态三分与规则作用域派生（单页卡／标准三件／登记规则；作用域由 pipeline.json 派生，规则头禁写 applies_to；`check_doc_shape.py` 与 11 例正反例） | accepted |
| [0093](0093-项目规格扩展与四审分离.md) | 项目规格扩展与四审分离（`project_spec` 三类 16 字段、`tr-02` 全字段机检、RACI＋competence 记录、译者≠初审≠复审≠终审；撤销 V01 同人偏离） | accepted |
| [0094](0094-TBX概念库与机器生产治理.md) | TBX 概念库与机器生产治理（TBX-Core 增状态／日期／负责人／来源／语境／语法／交叉引用；迁移样本与校验；风险矩阵 A／B／C；模型／提示登记；出版件 full PE 硬门） | accepted |
| [0095](0095-ISO5060评分卡与学术编校清单.md) | ISO 5060 评分卡与学术编校清单（七类映射；机读评分卡与计分器；H2 分层抽样器；评估者登记与校准模板；出版 1/10000 与服务 1.5‰ 分写；八项编校清单） | accepted |
| [0096](0096-记录归档度量与AI治理.md) | 记录、归档、度量与 AI 治理（八类归档 manifest 与缺项硬红；留存／销毁／访问；八项指标基线 pending_pilot；AI 风险／影响／回归／供应商／事件；发布后五项） | accepted |
| [0097](0097-阶段轨与线级标记登记.md) | 阶段轨与线级标记登记（naming v2：stages 60／campaigns 6／marks 8／state_stage_map 19；阶段为派生视图、永不写入；ST1–ST9＋ST10–ST14；`stage_of.py` 唯一读取入口；specs/063 实施） | accepted |
| [0098](0098-Python项目根文件.md) | Python 项目根文件（允许 `pyproject.toml`／`uv.lock`；requires-python `>=3.15`、运行时零依赖、crawl／pdf／xml 可选组；`.venv` 本地态；layout v2 根白名单三条；uv 锁与 7 天冷却） | superseded（0126） |
| [0099](0099-Rust内核工程根目录.md) | Rust 内核工程根目录（`sep-core/`，二进制 `sep`；toolchain 1.100；`forbid(unsafe_code)`；clap／tokio／rayon／serde；退出码 0／1／2／3 与告警不入失败码；cargo-deny；layout v3；**工具链部分由 [0109](0109-工具链滚动stable.md) 取代**） | accepted |
| [0100](0100-本地运行态根目录登记.md) | 本地运行态根目录登记（仅保留 `.mimosa`；撤回 `.screenshots` 与 `CLAUDE-SECURITY-SMOKE`，后者与 ADR-0023／clean.py 冲突或无引用） | accepted |
| [0101](0101-R5抓取依赖与CDLA许可准入.md) | R5 抓取依赖与 CDLA 许可准入（`ureq` 阻塞＋tokio spawn_blocking；白名单逐跳；双账与 unchanged；CDLA 依赖准入与供应链审计） | accepted |
| [0102](0102-全量Python程序Rust化.md) | 全量 Python 程序 Rust 化（含 1.1／1.2／1.3 与转换器；取代 064 LPR-3 的禁迁与范围限制） | accepted |
| [0103](0103-全项目双审豁免.md) | 全项目双审豁免（取消 actor 分离与双评强制；保留机检、CI、用户 sg-03 与 Critical 一票否决） | accepted |
| [0104](0104-缓存与构建体积治理.md) | 缓存与构建体积治理（`sep clean --cache` 白名单与干跑；`panic="abort"`；CI 只缓存 registry 与必要 target 子目录；**预算与清理口径由 [0111](0111-缓存与产物治理.md) 扩展／取代**） | accepted |
| [0105](0105-源审计候选定性豁免清单与变更程序.md) | 源审计候选定性豁免清单与变更程序（`rules/11` §5.3 A–E 的规范地位、责任人与变更条件；G13 收口） | accepted |
| [0106](0106-登记表TBX唯一机器载体与Markdown装配化.md) | 登记表 TBX 唯一机器载体与 Markdown 装配化（terms／persons TBX；sha 前 16 位 id；profile／序列化固定；extract 一次性、render 唯一写者；回退与边界） | accepted |
| [0107](0107-CI全Rust与重复工作流废除.md) | CI 全 Rust 与重复工作流废除（目标态全线 `sep`；先补后删；删 `uv-shadow.yml`／`render-artifact-audit.yml`；门禁矩阵单一事实源；网络抓取为例外） | accepted |
| [0108](0108-workspace与lib-bin结构.md) | workspace 与 lib＋bin 结构（C1 根 workspace／C2 `lib.rs`＋`bin/sep.rs`＋`cli/*`；`main.rs` ≤300 行；212 测试＋黄金 31/31 硬门） | accepted |
| [0109](0109-工具链滚动stable.md) | 工具链滚动 stable 与可复现口径（Q5 C：不钉版、不承诺 MSRV；同一 `rustc` 内两次净构一致；漂移事件登记） | accepted |
| [0110](0110-依赖与供应链治理.md) | 依赖与供应链治理（Q6 B：SPDX 3.0.1＋GitHub attestation＋SHA-256；`DEPENDENCIES.md`；deny 收紧；不声称 ISO 编号） | accepted |
| [0111](0111-缓存与产物治理.md) | 缓存与产物治理（Q7 C 从宽档：target 4 GB／CI 5 GB／script 1 GB／state 1 GB；默认干跑；保护件与净构复验） | accepted |
| [0112](0112-supplement并入词条原子单位与阶段扩面.md) | supplement 并入词条原子单位与阶段扩面（545 件五类归属；shared 2 件归属包唯一建账；1.1 包内清单／1.2.3 保真扩面／1.3.1 建账分支／2.1–2.3 同批；既有 11 件重评；不新增阶段号） | accepted |
| [0113](0113-T037术语在线通道显式留项.md) | T037 术语在线通道显式留项（会话过期无法试金石；四件保留 Python，不新增 DPAPI／浏览器依赖；恢复会话后再复评） | accepted |
| [0114](0114-jian-yi-shu注销与建议书拆入规格凭证.md) | `zh/jian-yi-shu` 注销（10 件已实施建议书按承接规格拆入 042／043／056／059／064 results，英文主题-日期命名；冻结拼音域收窄；检查器、golden 与 parity 样本同步；历史引用不改） | accepted |
| [0115](0115-图片两套制.md) | 图片两套制（根 `assets/` 注销；`html` 原始钉＋`en/assets` 唯一派生库；zh 引用改 `../../en/assets/`；删 10 件消亡词条残件；镜像资产对账与中文基座入 `check_images`；builder 不改） | accepted |
| [0116](0116-P11别名行判据改判.md) | P11 别名行判据改判（新硬门 P11a 左段∈上游索引∪标题∈、P11b 左右皆无着落残段；3 条变体登记；旧谓词影子一周期；修正 norm／缺 li／内联标签三处解析缺陷） | accepted |
| [0117](0117-TBX切换公告与回退预案.md) | TBX 切换公告与回退预案（两 MD 停止手改、`sep termbase render` 唯一写者；漂移硬门；三类回退触发与动作、责任人；不设手改逃生口） | accepted |
| [0118](0118-QT准术语层TBX-profile-v2.md) | Q-T 准术语层（独立 `quotations.tbx`、`sep-cn/quotation`／profileVersion=2、上限 200、status=candidate、12 词阈值、不入首现括注与两 MD；既有 T 层命题式术语不迁移；入册 1 条＋留候 2 条） | accepted |
| [0119](0119-跨机并发写分支合并策略.md) | 跨机并发写＝分支合并（提交即推、推前 rebase、禁 force；不设跨机令牌；冲突人工合并，TBX 以 `check`／`check-md` 为判据；争议由所有者裁决） | accepted |
| [0120](0120-en-markdown千文件变动前置批准.md) | en markdown 千文件变动前置批准（一次操作／批次写入或重写 `en/**/*.md` ≥1000 件，或覆盖全部 `en/` 的重转，须先询用户并取得明确批准；不得拆批规避；批准不继承） | accepted |
| [0121](0121-Markdown-lint中英共用与转换链集成.md) | Markdown lint 中英共用规则面与 1.1／1.2／1.3 集成（`MD060` compact＋aligned_delimiter、CJK 记 2；中文加 md-padding＋autocorrect；en 不通过改转换器／补丁，禁关规则；补丁与转换规则分工；`lint-en` 只读 CI） | accepted |
| [0122](0122-en-Related-Entries本地交叉引用.md) | en Related Entries 本地交叉引用（相对／绝对／归档 SEP 条目链接统一为 `../<letter>/<slug>.md`；内层方括号转义；本地目标缺失只登记 `missing_entry_links`／TSV，不回退外链、不删链；纳入 1.1／1.2／1.3 验收） | accepted |
| [0123](0123-主题通用化与按卷TOC.md) | 主题通用化：核心＋预设＋按卷 TOC（放弃 GitBook 适配；`zola-sep` 由 SEP 专属改为通用文档主题＋SEP 预设；按卷目录与两套目录切换） | accepted |
| [0124](0124-数学渲染单文件MathJax-3.2.2.md) | 数学渲染改用单文件 MathJax 3.2.2（CSP 与零外联约束） | superseded（0125） |
| [0125](0125-恢复MathJax-4与自托管字形.md) | 恢复 MathJax 4.1.3 并自托管 newcm 字形（禁止无安全／功能理由的降级；取代 0124） | accepted |
| [0126](0126-术语在线通道冻结退役与Python面清零.md) | 术语在线通道冻结退役与 Python 面清零（四件 Python 工具退役；`tools/*.py` 清零、防复发门） | accepted |
| [0127](0127-B3.1判官复刻写盘链与引块空行规范形.md) | B3.1 判官复刻写盘链与引块空行规范形（notes 包路径、词条宏表、归一化、链接文字、特殊表开关；引块空行单形与尾部不落 `>`；判官只读、禁收窄判据） | accepted |
| [0128](0128-缺失本地条目链接按引用标题存否回退纯文字.md) | 缺失本地条目链接按引用标题存否回退纯文字（2026-12-19 用户裁定“逐个判断，原文指向标题不存在时，退回文字，不链接”；标题命中本地现存条目且非自指才改指本地，否则纯文字不链接；修订 0122 决策 4 的缺失面；缺失基线清零） | accepted |
| [0129](0129-术语指纹算法与profile版本规则.md) | 术语指纹算法与 profile 版本规则（TBD-08；SHA-256＋长度前缀编码＋字段序、TBX 逻辑指纹 v1、Merkle 树／扁平／集合三形态、奇节点提升、64 KiB 流式；`sortProfile v1` 与 profileVersion／指纹版本升版与迁移；编号因 0128 占用顺延） | accepted |

| [0130](0130-站点身份契约扩展与主题工具下沉.md) | 站点身份契约扩展与主题工具下沉（081：site.toml 首选名＋language_labels＋[build]；preset i18n 层；TOC 分组 key 本地化；hooks 契约；sepctl eagar/smoke/linkcheck/browser 选项；站点 QA 去 Bun/Playwright） | accepted |
| [0131](0131-主题开箱即用与构建器下沉主题.md) | 主题开箱即用与构建器下沉主题（082：sepctl site build/init、GitBook 通用暂存、构建器下沉主题、配置统一到 zola.toml [extra.sep.site]、复合 action 与精简工作流、README 精简＋docs） | accepted |

| [0132](0132-多语种译本对照归档与公开仓全文.md) | 多语种 SEP 译本对照归档（`baseline/xref/`；译者／编者实名＋单位准入，排除本项目／机翻／无单位；Q4 全文公开；`sep xref` CLI＋`sep check xref` 门禁） | accepted |
| [0134](0134-LLVM原生工具链与MSVC淘汰.md) | LLVM 原生工具链与 MSVC 淘汰（Windows 目标 `x86_64-pc-windows-gnullvm`＋llvm-mingw clang／lld；禁 MSVC、禁 GNU 工具；铁律入 `rules/05/rust-engineering.md` R2.5／R2.6） | accepted |
| [0133](0133-markdownlint冻结面与fix适用范围死规定.md) | markdownlint 冻结面与 `--fix` 适用范围死规定（补充 ADR-0121／0062／0132／0120；冻结面不入 globs、禁批量 `--fix`、参考译文目录 `translations/`） | accepted |
| [0135](0135-CI连红防线开工查CI与黄金回放入门禁.md) | CI 连红防线：开工查 main 的 CI 结论、红则先修红；`sep check golden` 入门禁矩阵（本地 `--all` 与 CI 同源，30 门）；回放标志线程局部与递归守卫 | accepted |
| [0136](0136-I组并行只读裁定常设授权.md) | 073-I 组并行只读裁定的常设授权（修订 ADR-0034 适用边界：只读裁定可派子代理，写库仍主代理单线程并逐条核对，073 关闭即失效） | accepted |
| [0137](0137-I组上游变动后的重钉与重扫.md) | I 组上游变动后的重钉与重扫（A／B／C 三档、重钉七项、单 slug 重扫六步、TBX 只加注不撤回、留档追加版；`i-az-sweep.md` §11） | accepted |
| [0138](0138-083J组只读通读切片常设授权.md) | 083 J 组只读通读切片常设授权（修订 ADR-0034 适用边界：未完成通读清单逐篇全篇通读可派子代理，主代理逐条核对后单线程并账；与 ADR-0136 并列） | accepted |
| [0139](0139-去欧化语义轴核对单与门禁强校验.md) | 去欧化语义轴核对单与门禁强校验（D-1…D-16 逐轴 verdict＋reviewer＋回源 evidence＋正文 SHA；修 `grammar` 门禁绕过与 `prose` 表格／脚注盲区；修订 ADR-0020／0033 适用边界；试金石与白名单版本化） | accepted |
| [0140](0140-LLM初译JSONL分治账本与写回单入口.md) | LLM 初译 JSONL 分治账本与写回单入口（`tasks/<首字母>/<slug>.ledger.jsonl`；kind 分治、双侧 SHA 绑定、`sep ledger init/check/compose/verify/migrate`、`tr-02` 硬门；修订 ADR-0021 载体） | accepted |
| [0141](0141-原文译文链接对应旁路源映射.md) | 原文—译文链接对应旁路源映射（SEP-CN 不污染 `zh/` 正文，账本／`state/align` 记录段级行区间与双侧 SHA；魔法书保留 `<!-- p.N -->`＋`[^pgN]` 并映射 kind；外部对齐器只作候选） | accepted |
| [0142](0142-规则再基线与本书适配注边界.md) | 规则再基线与本书适配注边界（逐文件四类分类、保留覆盖层与适配注、本书 ADR 从 0157 起、跨仓只读例外留痕、`sep-core` 副本同步与六轴硬门边界） | accepted |
| [0143](0143-目录页分层与左TOC契约.md) | 目录页分层与阅读站左侧 TOC 契约（前言／关于只在首页列出；卷目录不注入前言组；侧栏只列目录里确有的页面；分类分组可点；登记表页关侧栏；`mulu-map.json` 随源重建） | accepted |
| [0144](0144-TBX-isolate状态与池superseded状态.md) | 状态机扩展：TBX `isolate`（已裁定未启用，渲染照常）与池 `superseded:<原判类>`（预筛被推翻留痕，配 `prior_status`／`superseded_by`）；修订 ADR-0094 状态集合三处为四处 | accepted |
| [0145](0145-cap为每轮上限.md) | cap=4 为每轮上限（每件每批 registered 4 条），超限顺延 `deferred` 不入库，已入库者按 ADR-0144 恢复 `isolate`；严禁用 `withdraw`／`deprecated` 处置 cap 溢出 | accepted |
| [0146](0146-缓存构建清理治理与原子写安全.md) | 缓存构建清理治理与原子写安全（junction 零穿透与组件级保护、target 与 release 二进制保护、清理部分失败如实报告、统一原子写禁先删正本、TBX roxmltree 真解析、回放只读隔离、周净构与发布链加固） | accepted |
| [0147](0147-全量审计整改二与构建缓存周净构.md) | 全量审计整改（二）：清理策略单一事实源 `rules/clean-policy.json`、CI 只缓存 registry＋周净构、release/format/Auto-Assign 加固、门禁与写入 fail-closed、原子写统一、termbase 审计与 XML 字符校验 | accepted |
| [0148](0148-上游巡检三补取消正文顺序门与全量回源sha巡检.md) | 上游巡检三补：取消正文顺序门（目录漂移时照常执行 detect-updates 并标注不可采）、正文队列进 issue（`sep-upstream-updates`）、新增每日全量回源 sha 巡检（`upstream-drift-scan.yml`，`sep-drift-scan`）；取代 2026-11-22 顺序门与 issue 口径裁定 | accepted |
| [0149](0149-退出码与JSON契约统一.md) | 退出码与 JSON envelope 契约统一（0 成功／1 判据违例／2 输入缺失或用法／3 数据损坏或环境；`E_PARSE` 统一 exit 3；clap 错误在 `--json` 下输出 `E_USAGE` envelope；禁止新增裸字面退出码） | accepted |
| [0150](0150-方法论v3对齐与工程治理修订.md) | 方法论 v3.0.0 对齐、复核独立性统一为 ADR-0103、开工询问硬性化、证据四件套与 P0–P10 映射、开发构建瘦身、清理器 `llvm-cov-target` 与超预算告警语义、文档收口 | accepted |
| [0151](0151-上游变更分级与处置限度.md) | 上游变更分级与处置限度（T1 格式／T2 元数据／T3 链接／T4 字词／T5 段节／T6 全量＋目录事件＋附属件 F；修订 ADR-0050 决策 1、ADR-0051 分类表；CI 同步） | accepted |
| [0152](0152-WIP补遗审计整改与rust-live撤回.md) | WIP 补遗审计整改：撤回 `rust-live` 的 `--all`／CI 矩阵接线（保留独立子命令）；恢复 `relations` 多义发现器召回；`i_c_writeplan.js` 支持 `--date=`；参考副本去 Python 以过零 Python 门禁 | accepted |
| [0153](0153-子代理授权治理与切片校验修订.md) | 子代理授权治理与切片校验修订（修订 ADR-0034／0136／0138：单一事实源、073 到期程序与门禁、个数不限＋资源自适应调度、派发登记、切片契约与 Rust 校验器、`state/` 写面收口与边界审计、核对强度统一） | accepted |
| [0154](0154-方法论v3.1.0参考副本同步与检查器契约对齐.md) | 方法论 v3.1.0 参考副本同步与检查器契约对齐（参考副本升至 v3.1.0：检查器扩展与退出码／JSON 对齐、账本 v3、LLM 评判与 QE 规范、证据登记册、标准条款照录、提示词与词表；移除 AI 披露与登记条款；不含 scripts／tests，文档 Python 调用改为指向源仓） | accepted |
| [0155](0155-方法论v3.2.0规则登记册与密度阈值归一.md) | 方法论 v3.2.0 规则登记册与密度阈值归一（新增 rule-registry.json 与派生 07-rule-registry.md；破折号族归一为 punct.dash.form／function／density／repair；6/千字为 punct.dash.density 默认 info 级复核线；新增 M-42 与 yige_per_1000；宿主规则与门禁不改，Q5 不变） | accepted |
| [0156](0156-规则登记册接入与密度只读检查.md) | 规则登记册接入与密度只读检查（spec 092：`sep check density` info-only 子命令，不入门禁矩阵；试金石 action／habermas／imprecise-probabilities 1.97／1.42／2.26 与边界样本 6.87 仅候选；`--all` 2436 件 1 候选；通过） | accepted |
| [0157](0157-方法论v3.2.1参考副本补遗同步与密度候选语义复核.md) | 方法论 v3.2.1 参考副本补遗同步与密度候选语义复核（参考副本 references／assets 与源仓逐字节一致；`zh/qian-yan/ri-zhi-yu-bian-ji-gui-hua-1.md` 6.87/千字判 false-positive 非译文正文滥用；密度检查保持 info-only） | accepted |
| [0158](0158-规则登记册下沉宿主检查器批次1prose.md) | 规则登记册下沉宿主检查器批次 1（prose 语言族）：共享只读加载器 `rule_registry.rs`；`sep check prose` 读取 `lang.sentence-length` 阈值（回退 70），8/11 规则 ID 跨表输出 `registry_rule`，3 条留空不假对应；试金石三样本计数 9／138／7 不变；style／punct 留批次 2／3 | accepted |
| [0159](0159-方法论v3.3.0参考副本同步.md) | 方法论 v3.3.0 参考副本同步：`punct.dash.density`／`style.yige` 独立硬门 6.0/千 N 单位、`min_units=500`、`E_DASH_DENSITY`／`E_YIGE_DENSITY`；AI 味检测解耦；证据登记册 §8 记四份去 AI 味开源技能调研；references／assets 与源仓逐字节一致 | accepted |
| [0160](0160-宿主密度独立硬门与门禁接入.md) | 宿主密度独立硬门与门禁接入：`sep check density` 双阈值 + N 单位口径 + 硬门错误码；`--all` 排除非词条目录；`rules/density-baseline.json` 存量棘轮（axiom-choice 11.53、japanese-aesthetics 6.21）；`density` 接入 `--all`／`--list-gates`／CI 矩阵；`rules/02` 增独立硬上限，AI 味检测后续另立 | accepted |
| [0161](0161-审计第一批残余收口与style体例门接入.md) | 审计第一批残余收口（SEP-037／004／051／054／055／012）：`style --all` 入 `--all`／CI；退出码裸字面清零并加静态测试；`check_archive` IO fail-closed 与 `sep check netbuild` 4 周机检；clean IO 不静默；`trim-paths`＋`SOURCE_DATE_EPOCH`＋CI host 断言；`cargo-deny` 0.22.3、`DEPENDENCIES.md` 归 `sep-core/`、`cargo deny check bans` 判据 | accepted |
| [0161](0161-方法论v3.4.0参考副本同步.md) | 方法论 v3.4.0 参考副本同步：登记册 75→78（新增 lang.plural-men／lang.existential-sentence／lang.successfully-adverb）；AI-033～038 高基线连接词移出词表并转背景说明；独立 AI 味检测规格章入参考层；references／assets 与源仓逐字节一致，不新增宿主门禁 | accepted |
| [0162](0162-task-reopen与clear两步组合契约对齐.md) | task reopen 与 task clear 两步组合契约对齐：现行 Rust CLI 无 --clear 旗标，统一活跃文档与 contracts/cli.md 为 reopen＋task clear 两步；仅 T6 置空，对齐 ADR-0151 分级 | accepted |
| [0163](0163-密度基线清零与未舍入密度判定.md) | 密度基线两条存量清零与未舍入密度判定：axiom-choice 与 japanese-aesthetics 回源语义整改至远低于 6.0/千 units 并移出基线；判定与棘轮比较改用未舍入原值；done 状态不改、任务顶层 evidence 补记单审凭证 | accepted |
| [0164](0164-规则登记册下沉宿主检查器批次2style与prose跨表补全.md) | 规则登记册下沉批次 2（style）与 prose 跨表补全：sep check style 输出 registry_rule 与 registry 元数据（复合/方向相反/宿主偏离项如实不映射）；prose 跨表由 8/11 补齐为 11/11；不改计数、退出码与门禁 | accepted |
| [0165](0165-规则登记册下沉宿主检查器批次3punct.md) | 规则登记册下沉批次 3（punct）：sep audit punct 按发射点逐实例映射 registry_rule（P-8 等复合规则精确拆分），仅注入 stdout data，不改 --init Manifest、--out 报告、判定与退出码 | accepted |
