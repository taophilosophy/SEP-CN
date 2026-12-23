# 联网方法学凭证（specs/078 §0.8）

检索日：2026-12-08。本文件归档联网学习到的软件安全审计与测试方法学，作为规则设计的回源依据。

## 1. CWE Top 25（2024，MITRE）

数据集：31,770 条 CVE 记录；排名 = 严重度 + 普遍性。完整 Top 25 已落卡 `spec.md` §0.8 引用。
本项目可判定的 Top CWE 锚点：CWE-78/94/502/22/89/295/377/330/798/269/200/400。

## 2. NIST SSDF v1.1（SP 800-218，2022-02）

四实践组、19 practices、42 tasks。本项目映射：

- **PW.4** 获取并维护良好安全的软件组件 → L4 供应链（Cargo.lock/uv.lock）
- **PW.5** 遵循安全编码实践 → L1/L2 静态模式
- **PW.6** 配置编译/解释/构建流程改善可执行安全性 → Rust `unsafe_code=forbid`、CI
- **PW.7** 人工阅读/分析代码识别漏洞 → 本审计
- **PW.8** 可执行代码测试找漏洞 → 变异测试自验证
- **PS.1** 代码按最小权限存储 → 硬编码凭证、git 历史密钥

## 3. OWASP ASVS 5.0.0（2025-05，stable）

章节 1「Encoding and Sanitization」、1.2「Injection Prevention」。本项目为本地 CLI 为主，取输入校验/注入判据结构，不逐条满足（ASVS 面向 Web 应用，多数条目对本项目 N/A，已在 report 标注）。

## 4. OWASP WSTG v4.2

测试 ID 命名 `WSTG-[CAT]-[NN]`。本项目为白盒源码审计，取 WSTG 的**测试用例组织法**（按攻击类别编号），用于 `mutation_samples/` 命名（如 `WSTG-INP-01` 输入校验）。

## 5. GitHub Actions Security Hardening（docs.github.com）

本项目 CI 规则直接来源：

1. **SHA 钉版**：Action 用完整 commit SHA 而非浮动标签 → CI-5（CWE-1357）
2. **GITHUB_TOKEN 最小权限**：默认 read-only，按需在工作流内提权 → CI-6（CWE-269）
3. **`pull_request_target` 风险**：不可在检查 fork PR 代码时使用 → CI-3
4. **表达式注入**：不可信输入（`github.event.pull_request.title` 等）不得内插进 `run`，须经 `env` → CI-1（CWE-78）
5. **密钥处理**：`::add-mask::` 掩码派生值；结构化数据勿整体作密钥 → CI-4（CWE-200/312）
6. **自托管 runner**：公共仓库禁用自托管 → CI-7

## 6. PyPA Advisory DB / OSV（pip-audit）

Python 依赖已知漏洞扫描（CVE/GHSA/PYSEC）。本项目 `dependencies = []`（无运行时 Python 依赖），仅可选 `crawl`/`pdf` 组——故 L4 对 Python 侧主要查 `uv.lock` 是否含已知漏洞包，Rust 侧查 `Cargo.lock`。

## 7. RustSec Advisory DB（cargo-audit / cargo-deny）

Rust crate 已知漏洞、unsound、license、yank。本项目 `deny.toml` 已配置（CI `rust.yml` 跑 `cargo deny`）。L4 独立复算：解析 `Cargo.lock`，比对 RustSec 已知漏洞 ID 与 license 白名单，与 `cargo deny` 结论交叉（不以其为唯一源）。

## 8. Mutation Testing（Fuzzing Book, MutationAnalysis）

**方法学**：向程序注入人工缺陷（mutant），检验测试/检测器能否"杀死"变异体（输出与原件不同即被识别）。变异分数 = 被杀变异体 / 全部变异体。等价变异体（semantically equivalent）不可判定、会稀释分数。

**本项目用途**：审计器自身的验证手段。对每个规则造 1 正样本（植入该缺陷，审计器应命中）+ 1 负样本（安全写法，不应命中）。命中率 100% 且无等价变异体歧义，则该规则可信。这是「自己写、自己验」的独立性保障，避免既当运动员又当裁判而不留证据。
