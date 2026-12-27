# 088 任务清单

> 批次号与提交对应；完成即勾选，不在文档复述计数。

## B1 规格与 ADR

- [ ] T-01 新建 `specs/087`／`specs/088` 并 `sep specs index` 再生 `specs/README.md`；推送占号。
- [ ] T-02 ADR-0139「去欧化语义轴核对单与门禁强校验（修订 ADR-0020／0033 适用边界）」。
- [ ] T-03 ADR-0140「LLM 初译 JSONL 分治账本与写回单入口（修订 ADR-0021 载体）」。
- [ ] T-04 ADR-0141「原文—译文链接对应：旁路 source map 与不得污染 zh 契约」。
- [ ] T-05 ADR-0142「SEP-CN 与魔法书规则再基线与适配注边界（修订 §9.4 执行记录）」。
- [ ] T-06 ADR 索引与 `rules/adr/README.md` 追加；`sep check doc-shape` 绿。

## B2 提示词模板与规则

- [ ] T-07 `fan-yi-mu-ban.md` 全量重写：版本头／修订表一致、去 Python、`en/` 路径、尾序 canonical、pubinfo 引块、译者注释圈号、表格与脚注覆盖说明。
- [ ] T-08 新增 `specs/005/...` 提示词集文件（step1／step2／二校／六轴逐轴）或拆入 `notes/prompts/`（<1000 行/册）。
- [ ] T-09 `rules/02` 反欧化体系重构（D-1…D-16 轴与 Q5 核对单、机检边界、误报白名单）。
- [ ] T-10 `rules/04` 账本与校次更新（JSONL、`sep ledger`、`tr-02` 门禁、试金石）。
- [ ] T-11 `rules/05/tools.md` 登记 `sep ledger` 与门禁变化；`pipeline.json` 同步（若节点不变则注记）。
- [ ] T-12 `specs/060/checklists/q3-grammar.md` 校准：节点名、G-2、和制汉语路径、表格脚注对象、verdict 字段。

## B3 Rust 实现

- [ ] T-13 `sep-core/src/ledger.rs`：解析／kind 分治／SHA／差异度／compose（幂等）。
- [ ] T-14 `sep ledger init/check/compose/verify` CLI＋JSON envelope＋退出码。
- [ ] T-15 `grammar.rs` gate 强校验与逐条过期重算；`Issue` 增 `reviewer/evidence`（或报告 schema v2）。
- [ ] T-16 `prose.rs` 表格行与脚注定义纳入（排除书目照录／代码／公式）；单测更新。
- [ ] T-17 `academic.rs` 语体结构化留痕校验；`task.rs` `tr-02` 接 `ledger::check`。
- [ ] T-18 单测 ≥12 项与 golden 对照；`cargo fmt/clippy/test/deny` 绿。

## B4 试金石与存量

- [ ] T-19 旧门禁基线：`action`、`habermas`、`imprecise-probabilities` 三件存档。
- [ ] T-20 新门禁复跑与逐条定性；误报白名单版本 bump。
- [ ] T-21 11 篇正文逐篇逐轴回炉（不清空、不机械替换）；evidence 留痕。
- [ ] T-22 试金石报告与结论入 `specs/088/results/`。

## B5 skill

- [ ] T-23 `translation-methodology`：多语双向、去中式英语专章、D-1…D-16、格式章（epub/html/Markdown/LaTeX/公式图表）、对齐与 source map、JSONL 账本、哲学方法论、精选书目。
- [ ] T-24 三处同步与哈希比对；官方 `skills-ref` 与自带脚本 0 错；markdownlint 0。
- [ ] T-25 SEP-CN `rules/reference/translation-methodology/` 参考布局升级（`08-templates/` 映射、链接改写、README 版本对应）。

## B6 魔法书

- [ ] T-26 `rules/` 再基线 diff 分类表与合并；`00-book-project.md` §8 映射更新（Python／路径／命令）。
- [ ] T-27 本书 ADR（0157 起）：账本 kind 与页锚／脚注／side-head 映射、提示词与试金石边界。
- [ ] T-28 `sep-core` 副本同步（不碰 `thorndike-core`）；`cargo test/clippy/deny`、`thorndike check toolchain/repo`、termbase 六项、markdownlint。
- [ ] T-29 书籍版提示词模板与 `en/` 样页结构演练（不产出正式译文）。

## B7 收口

- [ ] T-30 全量 `sep check --all`（含 golden）＋还原 `en-integrity-full.json` `ran_at`。
- [ ] T-31 分批提交、fetch＋rebase、推送；`git log origin/main..main` 空；`gh run list` CI 绿。
- [ ] T-32 更新项目记忆（`.workbuddy-ai/memory`）与交接摘要。
