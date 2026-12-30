# 089 任务清单

状态以实际证据更新（完成＝验收证据落盘）；`[x]` 仅表示主代理已复核并验收。

| ID | 任务 | 状态 | 证据/落点 |
| --- | --- | --- | --- |
| T01 | 读各仓 AGENTS/宪法/规则与既有审计，确认五对象与并发基线 | 完成 | 对话记录；D1–D7 |
| T02 | 17 个只读子审计（五对象、Zola 双版本、16 主题、既往重审、Vercel 文档） | 完成 | 临时 `agent-reports/` 17 份；总报告分册 |
| T03 | 主代理源码抽核与关键假设实测（含 Windows 文件系统微探针、`load_data` 探针、alias 覆盖、lychee/等） | 完成 | `results/audit-2026-12-30/05`、`08` |
| T04 | 平台设置：SEP-CN push protection＋ruleset、主题 tag ruleset | 完成 | ruleset `30870394`/`30870399`；平台 JSON 存证 |
| T05 | 壳仓部署链修复并推送（security.txt 归属/动态续期、点文件白名单、线上探针、轮询分叉、质量门去重、真实词条样本、配置补全） | 验证中 | shell commit `525474d`；部署 run `52699535719` |
| T06 | 主题四包（Z1–Z4）隔离实施、审核合并、回归、`v3.2.0` 发版 | 进行中 | 隔离分支 `wp/z1..z4`；`10-implementation-log.md` |
| T07 | SEP-CN 三包（S1–S3）隔离实施、审核合并、回归 | 进行中 | 隔离分支 `wp/sep1..3` |
| T08 | Thorndike 两包（T1–T2）隔离实施、审核合并、回归 | 进行中 | 隔离分支 `wp/th1..2` |
| T09 | 新 ADR（`0146`）与规格索引 `specs/README.md` 生成；SSOT 对齐 | 待做 | `rules/adr/0146-*.md`、`specs/README.md` |
| T10 | 审计报告分册落盘（SEP-CN `results/audit-2026-12-30/`、主题 `docs/audits/...`） | 进行中 | 见 `00-index.md` |
| T11 | 干净快照全量复算、壳仓指针同步与 Pages 线上实测、最终汇报 | 待做 | `10-implementation-log.md` |
