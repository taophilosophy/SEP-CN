# 规格目录索引

<!-- 本文件由 `sep specs index` 生成，不手改；门禁 check_layout 的 L3 以此文件为 specs 的索引。 -->

容器 schema 见 `rules/layout.json` 的 `specs_container`：必需 `spec.md`；禁止 `tmp/`、`__pycache__/`；规格根不得放 JSON（`results/` 承载）；`execution-log.md` 与 `execution-log/` 二选一。

历史档案说明：部分早期规格与执行记录保留当时的 Python 命令（Python 工具面已于 2026-12-17 清零，ADR-0126），现行命令以 `rules/05/tools.md` 与 `sep check --list-gates` 为准。

| 编号 | 标题 | 状态 | bin | results | 执行记录 |
| --- | --- | --- | --- | --- | --- |
| [001-sep-sync-pipeline](001-sep-sync-pipeline/spec.md) | Feature Specification: SEP 同步管线（抓取 · 更新 · 比较 · 翻译） | — | ✓ | ✓ | 单文件 |
| [002-term-consistency](002-term-consistency/spec.md) | Feature Specification: 术语一致性检查器（tools/check_terms.py） | — | — | — | — |
| [003-academic-norms](003-academic-norms/spec.md) | Feature Specification: 学术规范门禁（tools/check_academic.py） | — | — | — | — |
| [004-engineering-doctrine](004-engineering-doctrine/spec.md) | 004 · rules/reference/engineering-doctrine 落地映射与技术债务登记 | Draft | — | — | — |
| [005-translation-campaign](005-translation-campaign/spec.md) | 规划书：全流程翻译与债务偿还（specs/005） | 草稿（待用户批准基线） | ✓ | ✓ | — |
| [006-verification-revision-mechanisms](006-verification-revision-mechanisms/spec.md) | Feature Specification: 全流程一致性验证与修订机制（SUMMARY/en/yuanwen） | — | — | — | — |
| [007-review-campaign](007-review-campaign/spec.md) | Feature Specification: 全库 A–Z 审阅战役（抓取→本地HTML比对→英语markdown复核） | — | ✓ | ✓ | 单文件 |
| [008-terminology-campaign](008-terminology-campaign/spec.md) | Feature Specification: 术语战役（全量审阅 + 逐篇抓取 + 知网查证 + 人名表拆分） | — | ✓ | ✓ | 目录 |
| [009-normalization-review](009-normalization-review/spec.md) | Feature Specification: 目录与镜像归一性复核（SUMMARY ↔ mu-lu-s ↔ yuanwen ↔ en） | — | ✓ | ✓ | 单文件 |
| [010-mulu-recategorize](010-mulu-recategorize/spec.md) | 010 mu-lu-s 分类体系重构 | — | ✓ | ✓ | 单文件 |
| [011-translation-review](011-translation-review/spec.md) | specs/011 全量翻译复核战役（复核既有所有翻译 + 术语表同步 + 人名表反向校对） | — | ✓ | ✓ | 单文件 |
| [012-orig-column](012-orig-column/spec.md) | Feature Specification: 登记册「原文」列（非英语术语原文规范） | — | — | — | 单文件 |
| [013-person-attribution](013-person-attribution/spec.md) | Feature Specification: 人名表「籍属」「生卒/鼎盛年」两列 | — | ✓ | ✓ | 单文件 |
| [014-multi-machine-cutover](014-multi-machine-cutover/spec.md) | Feature Specification: 双机双克隆工作区（M1 迁入本地 C 盘） | — | ✓ | — | 单文件 |
| [015-style-register-review](015-style-register-review/spec.md) | specs/015 译文语体全局复核（禁文言与破折号滥用） | — | ✓ | ✓ | — |
| [016-mulu-history-recategorize](016-mulu-history-recategorize/spec.md) | 016 mu-lu-s 按传统哲学史重分类 | — | ✓ | ✓ | 单文件 |
| [017-mulu-completeness](017-mulu-completeness/spec.md) | 017 mu-lu-s 分类完整性修订 | — | ✓ | ✓ | — |
| [018-yuanwen-en-audit](018-yuanwen-en-audit/spec.md) | 018 — yuanwen ↔ en 原文转换逐段人眼审计战役 | — | ✓ | ✓ | 目录 |
| [020-table-image-audit](020-table-image-audit/spec.md) | 020 — 表格与图片逐个复核战役（正确性·一致性·可渲染·格式） | — | — | ✓ | 目录 |
| [021-math-formula-audit](021-math-formula-audit/spec.md) | 021 — 数学公式全量审计战役（en/ 基准面 + 译文修订面 + 规则修订） | — | ✓ | ✓ | 目录 |
| [022-post-reconvert-proofread](022-post-reconvert-proofread/spec.md) | 022 重转后基准偿还校对战役（zh ↔ yuanwen@b20ab51b8） | — | ✓ | ✓ | 目录 |
| [023-triple-regression-audit](023-triple-regression-audit/spec.md) | 023 三向回归审校战役（en ↔ yuanwen ↔ 译文，逐行人审） | — | ✓ | ✓ | 目录 |
| [024-mathjax-v4-upgrade](024-mathjax-v4-upgrade/spec.md) | 024 MathJax v4 升级（阅读站数学渲染 3.2.2 → 4.1.3） | — | — | — | — |
| [025-standards-alignment](025-standards-alignment/spec.md) | 规格：标准规范对齐基线（standards-alignment） | 基线（Tier 1+2 获批，Tier 3 未批） | ✓ | — | 单文件 |
| [026-standards-tier3-rollout](026-standards-tier3-rollout/spec.md) | 规格：标准对齐 Tier 3 与 P1-P16 全面执行（standards-tier3-rollout） | 执行中（批 A1 连接号归一已落地；批 A2 已出任务书 ren-wu-shu-a2.md 转阶段交付；批 B/C/D 归治理会话） | ✓ | ✓ | 单文件 |
| [027-audit-stage-tasks](027-audit-stage-tasks/spec.md) | 任务书：审计已译环节增项与存量撤销（audit-stage-tasks） | 任务书交付（本会话仅出任务书，不执行具体任务——用户指令「你仅出任务书。具体任务交付给 s3_checked 之前的阶段，既有 s3_checked 完成的也撤销到该任务之前」） | — | — | — |
| [028-s25-termchecked-rollout](028-s25-termchecked-rollout/spec.md) | 任务书（合并版）：s2.4/s2.5 前置阶段滚动执行（s25-termchecked-rollout） | 执行中（回退批次） | ✓ | ✓ | — |
| [029-process-audit](029-process-audit/spec.md) | 流程全量审计 | 已完成（2026-11-15 执行） | — | — | — |
| [030-independent-review](030-independent-review/spec.md) | 独立形态审校流程（specs/030） | — | — | ✓ | — |
| [031-term-judgment-tools](031-term-judgment-tools/spec.md) | 术语判读台账与机械替换回溯工具（specs/031） | — | — | — | 单文件 |
| [032-greek-letter-style](032-greek-letter-style/spec.md) | 孤立希腊字母文字化体例试金石（specs/032） | — | ✓ | ✓ | 单文件 |
| [033-register-library](033-register-library/spec.md) | 登记册共享解析/折叠库（specs/033） | — | ✓ | ✓ | 单文件 |
| [034-register-dedup](034-register-dedup/spec.md) | 两登记册去重（specs/034） | — | ✓ | — | 单文件 |
| [035-entry-pdf](035-entry-pdf/spec.md) | 词条 Friends 版式仿排 PDF 管线 | — | ✓ | — | 单文件 |
| [036-source-preaudit](036-source-preaudit/spec.md) | 源审计前置与存量补课（specs/036） | — | — | ✓ | 单文件 |
| [037-vitepress-sep-theme](037-vitepress-sep-theme/spec.md) | SEP 版式 VitePress 主题（specs/037） | — | — | ✓ | 单文件 |
| [038-bilingual-compare](038-bilingual-compare/spec.md) | 中英比较界面重做（specs/038） | — | — | ✓ | 单文件 |
| [039-md-standardization](039-md-standardization/spec.md) | 中文 Markdown 标准化（s2.4 三轴与派生保真） | — | ✓ | ✓ | 单文件 |
| [040-coherence-audit](040-coherence-audit/spec.md) | 全系统融洽性审计（数理逻辑证明＋计算） | 进行中 | ✓ | ✓ | 单文件 |
| [041-axiom-system](041-axiom-system/spec.md) | 项目公理体系与形式化充分性审计（存根） | 已整合（存根） | ✓ | ✓ | 单文件 |
| [042-progress-model-v2](042-progress-model-v2/spec.md) | 进度模型重建（v3 · 三段 · 节点可插 · 类型定判据） | 已整合（C 系列并入 `rules/axioms.json` P 系列；三级结构落地为 `rules/pipeline.json`） | ✓ | ✓ | — |
| [043-pipeline-axioms](043-pipeline-axioms/spec.md) | 总执行书的公理化验证 | — | ✓ | ✓ | — |
| [044-b0b1-baseline](044-b0b1-baseline/spec.md) | 044 — B0/B1 前置基线：HTML 模板一致性与 markdown 跨词条一致性的公理化充分性证明 | — | ✓ | ✓ | — |
| [045-parallelism](045-parallelism/spec.md) | 045 — 全翻译流程并行性的公理化证明：充分性、一致性、完备性 | — | ✓ | — | — |
| [046-standards-compliance](046-standards-compliance/spec.md) | 046 — 规范对齐公理体系：翻译质量/校对/参考文献/工具链安全/合规的充分性、一致性、完备性 | — | ✓ | ✓ | — |
| [047-structural-reverse-check](047-structural-reverse-check/spec.md) | 047 — 结构反向核验：md ↔ HTML 结构比对补 I2 自证盲区 | — | ✓ | ✓ | 单文件 |
| [048-independent-judge](048-independent-judge/spec.md) | 048 — 独立模型族辅助判官：GEMBA-MQM 落地（供人审，不替代） | — | — | — | — |
| [049-enhancements](049-enhancements/spec.md) | 049 — 翻译增强三件：术语自动提取回填 / 回译核验 / 实时术语提示 | — | — | — | — |
| [050-term-extraction-denoise](050-term-extraction-denoise/spec.md) | specs/050 术语提取降噪（标本兼治） | — | — | ✓ | — |
| [051-pipeline-gap-audit](051-pipeline-gap-audit/spec.md) | 翻译全流程遗漏审计（2026-11-19） | — | — | — | — |
| [052-mandatory-backfill](052-mandatory-backfill/spec.md) | 强制集存量回补与跨机收编件处置（specs/052） | — | ✓ | ✓ | — |
| [053-en-template-audit](053-en-template-audit/spec.md) | 053 — EN 语料模板审计与勘误装配线 | — | ✓ | ✓ | 目录 |
| [054-catalog-network-replay](054-catalog-network-replay/spec.md) | specs/054 — 目录四方重放网络（catalog 网络转换完备性） | — | — | ✓ | 单文件 |
| [055-mulu-frontier-recategorize](055-mulu-frontier-recategorize/spec.md) | specs/055 — mu-lu-s 前沿分类重审（两案骨架预览→选型→写回） | — | ✓ | ✓ | — |
| [056-mulu-entrywise-adjudication](056-mulu-entrywise-adjudication/spec.md) | specs/056 — mu-lu-s 逐条目分类研判（不计成本全量覆盖） | — | ✓ | ✓ | — |
| [057-mulu-fine-split](057-mulu-fine-split/spec.md) | 现象学／存在主义／诠释学拆分与全库“能细分就细分” | — | ✓ | ✓ | — |
| [058-term-full-reextraction](058-term-full-reextraction/spec.md) | 规格：全库术语二次提取与 A–Z 总表（specs/058） | — | ✓ | ✓ | 目录 |
| [059-toc-title-normalize](059-toc-title-normalize/spec.md) | specs/059 — 目录条目标题体例规范化实施（甲类机械＋乙类补译，丙类裁定不归一） | — | ✓ | ✓ | — |
| [060-six-axis-quality-gates](060-six-axis-quality-gates/spec.md) | 六轴独立质量工序建议书（标点、语法、语域、引文、计量、逻辑） | — | ✓ | ✓ | — |
| [061-standards-realignment-2026](061-standards-realignment-2026/spec.md) | 翻译全流程国标／国际规范复核（2026-11-25） | — | — | — | — |
| [062-phase12-recheck](062-phase12-recheck/spec.md) | 062 — 阶段 1.1／1.2：目录四方互转复核与 HTML 重抓·基线·转换补丁复核 | — | ✓ | ✓ | — |
| [063-stage-naming](063-stage-naming/spec.md) | 063 — 阶段轨命名与线级标记登记（rev 3：四段纯流程＋独立战役块） | — | — | ✓ | — |
| [064-flow-spec-audit](064-flow-spec-audit/spec.md) | 064 — 翻译全流程全要素审计、公理化、标准化与规范化任务书 | — | — | ✓ | — |
| [065-lean-formalization](065-lean-formalization/spec.md) | 065 — Lean 引入处置与机械化编目任务书 | rev 4 归档（2026-11-28 用户裁定：不做 SEP 条目论文正确性；W1–W3 全部停止，证据留档） | — | ✓ | — |
| [066-mimosa-security-audit](066-mimosa-security-audit/spec.md) | 066 — Mimosa 全库深度安全审计（2026-11-28） | 执行完成（分析 PR 待评审，不自动合并） | — | ✓ | — |
| [067-logic-scope-audit](067-logic-scope-audit/spec.md) | 067 — q2 辖域初筛与 Lean 离线仲裁 | 执行中 | — | ✓ | — |
| [068-duckdb-storage-eval](068-duckdb-storage-eval/spec.md) | 068 — 全项目 DuckDB 2.0.1 存储适用性评估 | 评估完成（结论＋证据＋建议＋改判表；不含生产迁移） | ✓ | ✓ | 单文件 |
| [069-tbx-standardization](069-tbx-standardization/spec.md) | 069 — 登记表 TBX 标准化与 Markdown 装配化任务书 | 任务书 rev 16（五库已废弃；已获原则批准；历史沿革见 git） | — | ✓ | — |
| [070-full-rust-migration](070-full-rust-migration/spec.md) | 070 — 064／069 剩余工作合并、全量 Rust 化与缓存治理 | rev 3（2026-12-03 增补 Rust 工程治理任务书与 T063–T070；用户 2026-12-03 批准开工，T063 已完成；rev 2 为 2026-12-01 全量复核 064 后并入 E2E 残留 G13／G14／G26／G28／G29／G31／G32／G33、形态门与状态同步；rev 1 经用户 2026-12-01 批准：合并 064 剩余与 069 全部剩余；所有 `tools/*.py` 与 1.1／1.2／1.3 全链按 Rust 重写；全项目双审豁免；新增缓存清理机制并立刻执行） | ✓ | ✓ | — |
| [071-az-term-person-sweep](071-az-term-person-sweep/spec.md) | 071 — AZ 全量遍历：术语／人名登记收口与概念层生成 | rev 2（2026-12-04），**任务书修订已获用户指令批准并落纸；写库动作仍按批次另行批准** | ✓ | ✓ | 单文件 |
| [072-zola-site](072-zola-site/spec.md) | 072 — 阅读站迁移至 Zola（Rust 构建器 + Pagefind） | rev 2 草案；方向已获用户确认（Zola／Rust；URL 迁移不在范围；**2026-12-03 用户裁定：不做中英文比较阅读，对照任务撤销**）；试点已跑（4,333 页／15.7–21.5 s／730 MiB／Pagefind 140.6 s）；主题仓 `taophilosophy/zola-sep` 已建并公开；**主站已切 Zola 并上线，VitePress 已退役；后续硬化项待批准** | ✓ | ✓ | — |
| [073-residual-consolidation](073-residual-consolidation/spec.md) | 073 — 070 剩余与 071 合并收口（含 074／075 补遗） | rev 14（2026-12-28 K3 收口：C-18 按用户裁定“改义重建 D3/D7”——relations ① 改中文译名主形口径、265 组判例重建并落 TBX、D7 门禁同步 265 组；K1 206／206 全部 FIXED、K3 完成、K 组 3／3；计数 124 单元／82 完成／42 剩余；上一版 rev 13 2026-12-28 K3 第三批 low 69 收口、FIXED 205、1,650 测试；上一版 rev 12 K3 第二批 144 测试；上一版 rev 11 K3 第一批 56 测试；上一版 rev 10 E4 收口 124／81／43；rev 9 K1 完成 124／80／44；rev 8 E2；rev 7 复核补遗；rev 6 K2 升门；rev 5 复核整改）；**原 074（AZ 遍历）并入 073-I，原 075（P11 别名行）并入 073-H，两号销号**；本卡只出任务书、合并映射、进度基线与补遗分析，不执行迁移、写库、删除、CI 变更；执行须按批次另行批准。rev 3 追加 §6.2：A0.0 存量 Python 复核＋替换确认即删。 | ✓ | ✓ | 目录 |
| [076-073-supplement](076-073-supplement/spec.md) | 076 — 073 补遗：并入 074／075、并行性与完备性复核 | 补遗完成（2026-12-04）；本卡是 073 的补遗记录，不另设执行任务；074／075 已销号 | — | ✓ | 单文件 |
| [077-image-two-copy](077-image-two-copy/spec.md) | 077 — 图片两套制：html 原始钉＋en/assets 唯一派生库 | 实施中（2026-12-05 开工） | — | ✓ | 单文件 |
| [078-independent-security-audit](078-independent-security-audit/spec.md) | 078 — 独立全量安全审计（2026-12-08） | 执行完成（2026-12-08；结论见 `results/report.md`） | ✓ | ✓ | — |
| [079-theme-generalization](079-theme-generalization/spec.md) | 079 — 主题通用化：核心＋预设＋按卷 TOC（2026-12-08） | 执行中（用户 2026-12-08 全部批准，含子代理滚动批准） | — | ✓ | — |
| [080-coverage-backfill](080-coverage-backfill/spec.md) | 080 — sep-core 测试覆盖率补测（2026-12-15 立项） | 目标达成（第 1 波完成，见 `results/batch-01.md`；门限 46→52→56→60（2026-12-16 各级连续两次 CI 绿后上调）→70（2026-12-25，085 移交时上调）→**80**（2026-12-27，073-K2 连续两次 CI 绿后上调）；**≥80% 目标已达成**：本地 **80.67%**／CI **80.48%**〔2026-12-27，71,202 行，`results/k2-coverage.md`〕；余低覆盖模块与 B5 二期留作后续可选） | — | ✓ | — |
| [081-theme-site-decoupling](081-theme-site-decoupling/spec.md) | 081 — 主题与部署站去硬编码、去耦合（2026-12-20） | 完成（三仓 CI 绿；验收记录见 `results/2026-12-20-acceptance.md`） | — | ✓ | — |
| [082-theme-out-of-box](082-theme-out-of-box/spec.md) | 082 — 主题开箱即用与部署链精简（2026-12-22） | 执行中（用户 2026-12-22 批准全部推荐方案） | — | ✓ | — |
| [083-multilingual-xref-archive](083-multilingual-xref-archive/spec.md) | 083 — 多语种 SEP 译本对照归档任务书（2026-12-22） | **并入 073 执行**（2026-12-25 用户指令“083任务也合入073”）。保留本目录与正本（spec／plan／tasks／results／execution-log 均不迁移），承办方改由 073 会话；073 `tasks.md` 的 **J 组**只记指针与册分布统计（权威清单在本卡 `tasks.md`，勾选在本卡维护以避免双账；**J 组不计入 073 执行单元**；2026-12-27 校正未完成为 191）。此前状态沿革：执行中（用户 2026-12-22 18:17 批准 Q1–Q7；Q4 裁定“所有的都公开”；2026-12-23 并入 073 子任务、段落级 0 信任对齐全量 35 条；同日晚按用户 7 条指令扩展去重／原文标准化／元数据化／三表交叉／评价书；Q8–Q13 已裁定（Q13 改为机械全量＋全篇通读）；原文标准化全量 255 条落地；22:00 再裁定 Q14–Q20：非中文全篇通读、完整性分语种分档、缺陷只登记另建 `ref-errata.tsv`、评价书严格一版到位、非中文逐段判据、§16 口径更正、评价范围更正为 257 篇；22:40 收口 liberty（90 段／27 条）；23:00 重抓重建 aesthetic-judgment（128 段，body_defect 解除）；23:40 交付 sentence-diff（164,492 句对，254／257）与 scope（501 段排除）；23:55 差异表拆 245 片；2026-12-24 01:55 审美判断修目录重复并全篇通读（105 段／37 条）；02:10 洛克的道德哲学通读（129 段／17 条）；04:10 中文 35／35 通读收口；11:00 机械代理层 35 条；11:30 非中文索引与葡文分档；12:00 葡文第一批启动；14:00 完成 13 条；17:10 第二批 12 条／4,117 段／418 条（全 query）；rev 25） | — | ✓ | 目录 |
| [084-theme-security-audit](084-theme-security-audit/spec.md) | 084 — 主题仓完整安全审计（2026-12-24） | 执行完成（2026-12-24；审计基线 `zola-sep@95ac726`，产物 `results/`：424 文件／9 findings（7 CONFIRMED_DEFECT、2 ACCEPTED_RISK）；R4 clippy 门禁在主题仓提交 `14a7f67`；7 项确认缺陷已修复于 `01fee60`，首档 `d724a82`，见 `results/remediation-2026-12-24.md`） | — | ✓ | — |
| [085-full-audit-quality-hardening](085-full-audit-quality-hardening/spec.md) | 085 — 全量工程审计、原生适配、测试密封化与覆盖率提升任务书（2026-12-25） | 已移交 073（2026-12-25 用户指令“把085任务完全移交给073”；2026-12-27 余项入 073 K 组 K1–K3）。原“执行中”状态终止；剩余工作（findings 清单、覆盖率升 ≥80%、剩余缺陷修复）由 `specs/073-residual-consolidation/` 承接记账。移交记录见 `specs/073-residual-consolidation/results/085-handover-2026-12-25.md`。已完成部分：CI 结构修复（fmt 拆独立 job）＋golden 回放纳入 CI＋golden `retired` 机制与 4 例显式退役（`sep golden --all` = 53 例／49 通过／0 失败／4 退役，exit 0）。 | — | — | — |
| [086-zola-ecosystem-audit](086-zola-ecosystem-audit/spec.md) | 086 — Zola 生态全面审计与主题/站点改进建议书（2026-12-26） | — | — | — | — |
| [087-llm-translation-research](087-llm-translation-research/spec.md) | 087 — 开源 LLM 翻译与相关能力项目调研、源码精读与建议书目 | — | — | ✓ | — |
| [088-methodology-deeuropeanization-landing](088-methodology-deeuropeanization-landing/spec.md) | 088 — 去欧化汉语与方法论落地工程（SEP-CN＋魔法书） | — | — | — | — |
| [089-comprehensive-audit-and-remediation](089-comprehensive-audit-and-remediation/spec.md) | 089 全量审计与整改：五对象、Zola 生态与 Rust 工程治理 | 已完成（2026-12-30；22 册审计分册与实施记录落盘，SEP-CN／Thorndike／zola-sep／壳仓整改已推送并回归，主题 `v3.2.0` 发布、`v3` 快进；证据见 `results/audit-2026-12-30/10-implementation-log.md`） | — | ✓ | — |
| [090-comprehensive-audit-and-engineering](090-comprehensive-audit-and-engineering/spec.md) | 090 SEP-CN 全量审计与 Rust 工程治理（二） | — | — | ✓ | — |
| [091-mulu-full-audit](091-mulu-full-audit/spec.md) | specs/091 — mu-lu-s 全量评估（分类／题名／作者人名，联网逐条） | — | — | ✓ | 单文件 |
| [092-rule-registry-density](092-rule-registry-density/spec.md) | specs/092 — 规则登记册接入与密度只读检查（试金石） | — | — | ✓ | — |
| [093-threshold-calibration](093-threshold-calibration/spec.md) | specs/093 — 语料基线阈值校准研究（破折号密度／M-42／AI 味词表） | — | — | ✓ | — |
| [094-rule-registry-prose](094-rule-registry-prose/spec.md) | specs/094 — 规则登记册下沉宿主检查器（批次 1 prose 语言族） | — | — | ✓ | — |
| [095-mulu-independent-reaudit](095-mulu-independent-reaudit/spec.md) | specs/095 — mu-lu-s 第二轮独立全量复评（分类／题名／作者人名，联网逐条） | — | — | ✓ | 单文件 |
| [096-density-hard-gate](096-density-hard-gate/spec.md) | specs/096 — 密度独立硬门（破折号／量词“一个”）与门禁接入 | — | — | ✓ | — |
| [097-density-baseline-clearance](097-density-baseline-clearance/spec.md) | specs/097 — 密度基线两条存量清零与未舍入判定 | — | — | ✓ | — |
| [098-rule-registry-style](098-rule-registry-style/spec.md) | specs/098 — 规则登记册下沉宿主检查器批次 2（style） | — | — | ✓ | — |
| [099-rule-registry-punct](099-rule-registry-punct/spec.md) | specs/099 — 规则登记册下沉宿主检查器批次 3（punct） | — | — | ✓ | — |

共 96 个规格目录。
