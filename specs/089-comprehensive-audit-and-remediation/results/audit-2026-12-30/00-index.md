# 089 全量审计与整改──审计分册总索引（2026-12-30）

本目录是 `specs/089-comprehensive-audit-and-remediation` 的审计产物（原始记录）。分册依据
2026-12-30 的五对象全量审计、Zola 双版本源码研读与 16 款主流主题源码级调研汇编而成；
正文由各只读子审计的基础材料加主代理复核证据、脚本化装箱而成，单册均 <100 KB、<1000 行。

## 1 审计对象与方法

| 对象 | 范围 | 主要分册 |
| --- | --- | --- |
| SEP-CN 项目 | `sep-core` Rust 内核、检查器、TBX 术语数据、治理文档与许可声明 | 01、02、03 |
| Thorndike | `thorndike-history-of-magic`（`thorndike-core`、工具、`wm` 水印／`witness` 见证） | 04 |
| 主题 `zola-sep` | 模板、主题选项、`sepctl` 工具链、测试、CI 与发布流程 | 05、08、09、10、11 |
| 部署网站 `taophilosophy.github.io` | 部署链、`security.txt`、线上探针、Vercel 文档专题参考 | 05、06、07 |
| Zola 生态 | `master`（`9e243b4e`）与 `v0.23.6`（`1969d846`）源码对照、官方文档、二进制夹具实证 | 09、10 |

方法要点：逐文件静态核查 ＋ 实测复现（干净快照重跑门禁、负控注入）＋ 跨仓交叉验证；每条
发现含位置（commit＋文件＋行号）、证据、严重程度、影响范围、修复建议与处置状态。

## 2 分册清单

| 分册 | 文件 | 行数 | 字节 | 内容 |
| --- | --- | ---: | ---: | --- |
| 01 | `01-sep-cn-findings.md` | 403 | 88025 | SEP-CN 全量问题台账（代码、检查器、数据、文档） |
| 02 | `02-sep-cn-rust-governance-plan.md` | 359 | 96738 | SEP-CN Rust 工程治理、缓存、构建与垃圾清理专项方案（含 ADR-0146 基础） |
| 03 | `03-prior-audit-recheck.md` | 402 | 96149 | 既往审计结论重审、平台治理交叉复核 |
| 04 | `04-thorndike-findings.md` | 503 | 88599 | Thorndike Rust 内核与工程治理问题台账（含 `wm`／`witness` 数据安全） |
| 05-1 | `05-deploy-site-findings-01.md` | 436 | 85474 | 壳仓部署网站问题台账（上半） |
| 05-2 | `05-deploy-site-findings-02.md` | 79 | 15269 | 壳仓部署网站问题台账（下半） |
| 05-A | `05-appendix-hardcode-and-options.md` | 57 | 14270 | 附录：站点逐条处置速查表与硬编码／上收清单 |
| 06 | `06-security-txt-rfc9116.md` | 621 | 59702 | `.well-known/security.txt` 根因取证、RFC 9116 合规与修复方案 |
| 07 | `07-vercel-docs-research.md` | 546 | 77446 | Vercel 官方文档研读精要与可迁移最佳实践（专题参考，非部署目标） |
| 08-1..4 | `08-theme-findings-01..04.md` | 448/402/457/520 | 84279/85510/86660/84223 | 主题 `zola-sep` 全量问题台账（140 项完整分册） |
| 09 | `09-zola-source-assumptions.md` | 120 | 38739 | Zola 双版本源码与关键假设实证（80 行总表 + 源码摘录） |
| 10-1 | `10-themes-16-survey-01-overview.md` | 30 | 9486 | 16 款主流主题总表、许可红线 |
| 10-2..5 | `10-themes-16-survey-details-01..04.md` | 300/387/392/204 | 78563/78039/84951/41730 | 16 款主题逐款源码详审（含 tabi、adidoks、duckquill、anemone、even） |
| 10-6 | `10-themes-16-survey-lessons.md` | 25 | 6542 | 16 主题借鉴结论与优先清单 |
| 11 | `11-theme-implementation-matrix.md` | 64 | 18260 | 60 项主题实现点三分法判定总表（复用内建／最佳实践／hack） |

## 3 整改落地对照（证据入口）

| 主题 | 落地位置 | 验证 |
| --- | --- | --- |
| SEP-CN 清理越界与 junction 防护、统一原子写 | `SEP-CN` `sep-core/src/checks/clean.rs`、`atomic_file.rs` 等；ADR-0146；提交 `18df1a36` | `cargo test -p sep-core`、全目标 `clippy -D warnings -D unsafe_code` |
| TBX 真 XML 解析、`terms` 默认只读 | `sep-core/src/termbase/tbx.rs`、`checks/terms.rs`；提交 `159c92ca` | 11,339/4,960/1 条零差异、逐字节一致；截断即拒 |
| 治理文档、REUSE 许可分层、ureq 依赖栈更正 | `AGENTS.md`、`README.md`、`REUSE.toml`、`LICENSES/` 等；提交 `6228432b` | REUSE lint、文档门禁 |
| Thorndike `wm`／`witness`／`util` 数据安全 | `thorndike-history-of-magic` 分支 `wp/th1-wm-tool`（`102f8bb`、`2663918`） | `cargo test -p thorndike-core` 331 通过 |
| 主题四包 Z1–Z4（模板、i18n、feed／OG、CI 治理） | `zola-sep` 提交 `fc65e0d`、`dd8143a`、`6f8a8f7` | 本地 windows 腿 21 条门禁全绿；CI 结果见实施记录 |
| 壳仓部署链与 `security.txt` | 壳仓提交 `525474d` 及后续；部署工作流 | 线上探针（见 `10-implementation-log.md`） |
| 平台最小安全设置 | SEP-CN ruleset `30870394`、主题 tag ruleset `30870399` | 平台 JSON 存证 |

## 4 阅读顺序建议

1. 先读 `11-theme-implementation-matrix.md`（结论总表）与 `10-...-overview.md`（主题总表）。
2. 再读 `08-*`（主题问题台账）与 `09`（Zola 假设实证），可按问题编号跳读。
3. 需要了解 SEP-CN 与 Thorndike 的整改范围时读 `01`、`02`、`04`；治理与平台层面读 `03`。
4. `05`、`06`、`07` 为部署站与安全文书的专项记录。
