# 089 任务清单

状态以实际证据更新（完成＝验收证据落盘）；`[x]` 仅表示主代理已复核并验收。

| ID | 任务 | 状态 | 证据/落点 |
| --- | --- | --- | --- |
| T01 | 读各仓 AGENTS/宪法/规则与既有审计，确认五对象与并发基线 | 完成 | 对话记录；D1–D7 |
| T02 | 17 个只读子审计（五对象、Zola 双版本、16 主题、既往重审、Vercel 文档） | 完成 | 22 册审计分册（`results/audit-2026-12-30/00-index.md`） |
| T03 | 主代理源码抽核与关键假设实测（含 Windows 文件系统微探针、`load_data` 探针、alias 覆盖、lychee/等） | 完成 | `results/audit-2026-12-30/05`、`08`、`09` |
| T04 | 平台设置：SEP-CN push protection＋ruleset、主题 tag ruleset | 完成 | ruleset `30870394`/`30870399`；`10-implementation-log.md` §3 |
| T05 | 壳仓部署链修复并推送（security.txt 归属/动态续期、点文件白名单、线上探针、轮询分叉、质量门去重、真实词条样本、配置补全） | 完成 | shell commit `525474d`；部署 run `52699535719` success |
| T06 | 主题四包（Z1–Z4）隔离实施、审核合并、回归、`v3.2.0` 发版 | 完成 | `zola-sep` `fc65e0d`、`dd8143a`、`6f8a8f7`、`a5beafd`、`5af0a8e`、`5ecb242`、`7d5c533`、`2a7e566`、`47597ae`；CI 全绿、Release 与 `v3` 见 `10-implementation-log.md` §2.3 |
| T07 | SEP-CN 三包（S1–S3）隔离实施、审核合并、回归 | 完成 | `18df1a36`、`6228432b`、`159c92ca`、`7d8f6291`、`2f0badbc`、`f3113b10`；CI（Rust 内核／一致性／CodeQL／Markdown）全绿 |
| T08 | Thorndike 两包（T1–T2）隔离实施、审核合并、回归 | 完成 | `102f8bb`、`2663918`、`5accc2e`、`fab382d`；331 测试通过、clippy/fmt 绿、CI（Ubuntu＋Windows）success |
| T09 | 新 ADR（`0146`）与规格索引 `specs/README.md` 生成；SSOT 对齐 | 完成 | `rules/adr/0146-*.md`（`18df1a36`）、`specs/README.md`（`fbe20838` 后 `specs index --check` 通过） |
| T10 | 审计报告分册落盘 | 完成 | `results/audit-2026-12-30/` 22 册 + `00-index.md` + `10-implementation-log.md`（`fbe20838` 起） |
| T11 | 干净快照全量复算、壳仓指针同步与 Pages 线上实测、最终汇报 | 完成 | 四仓 CI 全绿（干净提交复算）；壳仓与演示站线上探针实测通过；`10-implementation-log.md` §2 |
