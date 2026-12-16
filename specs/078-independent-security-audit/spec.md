# 078 — 独立全量安全审计（2026-12-08）

* 编号：`specs/078-independent-security-audit`；立项日期：2026-12-08；**状态**：执行完成（2026-12-08；结论见 `results/report.md`）
* 承办：主会话（ADR-0034 主代理单干）
* 上位：项目宪法（`.specify/memory/constitution.md`）、`rules/` 与其 ADR
* 本卡只记录本次审计的**范围、方法学、凭证、处置与残余风险**，不改写任何既有规则

## 0 方向声明（rules/08 §1）

### 0.1 用户指令

> 对项目中所有可审计文件进行全量安全审计，不采用既有工具。联网学习软件测试方法，安全审计方案。

### 0.2 意图复述

对 SEP-CN 仓库内**全部被 git 跟踪的代码、配置与工作流文件**做一次安全审计，审计器**自行实现**（不用 Mimosa / semgrep / Sonar / CodeQL 等既有扫描器），并先联网学习软件安全审计与测试方法学，据此设计方案；最终产出可复核的 finding 清单、严重度分级、逐条处置与残余风险。

### 0.3 目标

1. 建立**独立**审计方法与工具链，覆盖 Python（633）、Rust（134）、CI 工作流 YAML（42）、shell/PowerShell（12）、以及关键配置/锁文件（`pyproject.toml`、`Cargo.toml`/`Cargo.lock`、`uv.lock`、`deny.toml` 等）。
2. 覆盖 OWASP/CWE/NIST-SSDF 在本项目可判定的维度：命令注入、代码注入（eval/exec）、不安全反序列化、路径穿越、TLS 校验缺失、SSRF、不安全的临时文件、硬编码凭证/密钥、CI 表达式注入、不可信 Action 钉版、依赖已知漏洞（供应链）、不安全的随机数。
3. 每条 finding 给出 `file:line`、CWE 映射、严重度（CVSS 3.1 定性档 high/medium/low/info）、判定依据与处置建议，不掩盖误报。
4. 用**变异测试法**（mutation testing，Fuzzing Book）构造正/负样本验证审计器自身的检出能力，避免「自己写自己夸」。

### 0.4 非目标

1. 不修改任何被审计文件的源码（本审计只产出 findings 与建议；修复须另立任务，ADR-0063 §14 评估类不含实施）。
2. 不扫描 `html/`（ADR-0062 冻结原文，且非代码）、`node_modules`、构建产物 `target/`。
3. 不重写 git 历史、不做 force push、不轮换任何第三方凭证。
4. 不把本审计器接入 `check_all.py` 或 CI 常驻（除非用户另裁）。
5. 不依赖既有 Mimosa/semgrep/Sonar/CodeQL 作为判定依据；可作为**交叉参照**（独立复算对照），但不作结论来源。

### 0.5 验收判据（rules/08 §4，二值可执行）

1. 审计器覆盖文件清单 = `git ls-files` 中扩展名属 `{py,rs,sh,ps1,yml,yaml,toml}` 且不在 `html/ node_modules/ target/` 下的全部文件；`results/inventory.json` 记录扫描集合与计数，与 `git ls-files` 复算一致。
2. `results/findings.json` 每条含 `rule_id, cwe, severity, file, line, snippet, rationale, disposition` 七字段，缺任一即判未完成。
3. `results/disposition.csv` 行数 == `findings.json` 条数；`disposition` 取值受控（`CONFIRMED_DEFECT / ACCEPTED_RISK / FALSE_POSITIVE / OUT_OF_SCOPE`），无空值。
4. `results/validation.md` 记录变异测试：每个规则至少 1 个正样本（应命中）+ 1 个负样本（不应命中），列出命中率。
5. 历史结果快照可复核：审计已于 2026-12-08 执行完成，`results/findings.json` 为冻结快照；原审计器 `bin/audit.py` 按 073-A3.6 转历史冻结脚本（不再作可独立复跑命令，不要求二次运行幂等）。
6. `results/report.md` 给出结论 + 按 CWE 聚合 + 真问题清单 + 残余风险 + 建议，不写「未核证即符合」。

### 0.6 作废条件（rules/08 §1）

- 若审计器漏掉任一**已知真缺陷**（见 066 已修复 5 类，见 §2 交叉参照），则该规则集作废，须补强后重跑（机检层）。
- 若 `findings.json` 出现无法定位 `file:line` 的条目（语义层不可复核），作废（语义留痕层）。
- 若变异测试命中率 < 100% 且未被登记为已知盲区，则「全量审计」结论作废（机检层）。

### 0.7 约束与代价

- 只读审计，零源码改动；负面后果由本卡承担（不触发门禁红）。
- 联网检索遵守 `rules/05` 抓取纪律（失败显式化）。

### 0.8 适用规范基线（rules/08 §13，联网筛查留痕）

| 文献 | 版本/日期 | 落地条款 | 用途 |
| ---- | ---- | ---- | ---- |
| CWE Top 25 | 2024（MITRE，31,770 CVE 数据集） | 全规则分类锚 | CWE 编号与严重度排序依据 |
| NIST SSDF | v1.1 / SP 800-218，2022-02（19 practices / 42 tasks） | PW.4 / PW.5 / PW.7 / PW.8 / PS.1 | 安全开发生命周期映射 |
| OWASP ASVS | 5.0.0，2025-05（stable） | Ch.1 Encoding & Sanitization、1.2 Injection Prevention | 输入校验/注入判据 |
| OWASP WSTG | v4.2，测试 ID `WSTG-[CAT]-[NN]` | 黑盒/灰盒测试组织 | 测试用例命名参照（本项目为白盒，取结构） |
| GitHub Actions Security Hardening | docs.github.com（SHA 钉版、最小权限、`pull_request_target`、表达式注入、密钥掩码、自托管 runner） | CI-1..CI-6 | 工作流审计规则 |
| PyPA Advisory DB / pip-audit / OSV | pypi.org/project/pip-audit | PY-1 | 依赖已知漏洞（供应链） |
| RustSec Advisory DB / cargo-audit / cargo-deny | rustsec.org | RS-1 | Rust 依赖已知漏洞、license、yank |
| Mutation Testing（Fuzzing Book） | fuzzingbook.org/classic/MutationAnalysis | 审计器自验证（变异样本） | 验证检出能力 |

* 检索日：2026-12-08；凭证归档 `results/methodology-sources.md`。
* 结论：上述均为**未登记域**（`rules/README` 规范性引用标准表未含安全审计域），按 §13 已联网检索并落条款，判「适用」。

## 1 方法学（自主实现，非既有工具）

审计器分五个正交层，每层独立可判定，结果汇入统一 finding 模式：

| 层 | 文件域 | 技术 | 主要 CWE |
| ---- | ---- | ---- | ---- |
| L1 静态模式（Python） | `*.py` | AST 解析 + 危险 sink/源配对（taint-lite） | 78/94/502/22/89/295/377/330/798 |
| L2 静态模式（Rust） | `*.rs` | 词法/正则 + 结构启发（crate 禁 unsafe，故聚焦 FFI 边界、unwrap、Command、env） | 78/242/367/798 |
| L3 CI 工作流 | `*.yml`（`.github/workflows`） | YAML 解析 + GitHub Actions 专用模式 | 78（表达式注入）/1357（钉版）/269（权限） |
| L4 供应链 | `Cargo.lock` `uv.lock` `pyproject.toml` | 锁文件解析 + 已知漏洞/弃用/license 比对（离线基线 + 可选在线 OSV） | 1104/1358/937/1035 |
| L5 密钥与敏感数据 | 全仓库文本 | 熵检测 + 已知凭证格式（JWT/私钥/API key/手机号/邮箱） | 798/312/359 |

**严重性分级**：CVSS 3.1 定性档（High/Medium/Low/Info），结合 CWE Top 25 2024 排名与本项目实际攻击面（本地 CLI 工具 vs 联网抓取 vs CI）调整。**本项目威胁模型**：本地单用户 CLI 管线为主，联网抓取与 CI 为次要面——故「可被远程触发」的缺陷权重更高（SSRF/CI 注入），「仅本地可达」的降档处理，但硬编码凭证一律保留（违反 PS.1）。

**误报处置纪律**（呼应 rules 06 单一事实源、宪法 IV 可追溯）：每条 finding 的 `rationale` 必须给出**为何命中**与**为何是真问题或为何可接受**，不接受「扫描器命中即结论」。可接受风险须显式登记威胁模型理由。

## 2 与既有审计（specs/066）的交叉参照

066（Mimosa）已修复 5 类真缺陷（3 处 TLS 校验、`fetch.py` 协议/主机边界、`fetch_entry`/`fetch_audit` 路径穿越、CI 表达式注入、25 处 Action 未钉 SHA）。本审计作为**独立复算**（ADR-0039 §11）：若这些位置在 HEAD 仍被本审计器报出，即为回归；若不再报出，说明修复在位，本审计器在该维度有效（变异样本佐证）。本卡不复用 Mimosa 的任何 finding 作为自身结论。

## 3 范围与覆盖

- 纳入：`git ls-files` 中 `*.py *.rs *.sh *.ps1 *.yml *.yaml *.toml`，排除 `html/`（冻结）、`node_modules/`、`target/`、`.git/`。
- 排除：`html/*.js`（SE 上游资产，随 html 冻结）、`en/*.md`（转换镜像，非代码）、`zh/*.md`（译文，非安全审计对象）、`journal/`、`tasks/`（数据）。
- 覆盖凭证：`results/inventory.json`（文件清单 + sha256 + 行数）、`results/run-manifest.json`（审计器版本、规则集哈希、扫描时刻）。

## 4 交付物

- `bin/audit.py`（历史冻结审计器，2026-12-08 一次性审计；随 073-A3.6 只保留源码与结果快照，不再作可复跑命令）
- `bin/mutation_samples/`（变异测试正/负样本）
- `results/methodology-sources.md`（联网文献凭证）
- `results/inventory.json` / `run-manifest.json`
- `results/findings.json` / `disposition.csv`（逐条）
- `results/validation.md`（变异测试命中率）
- `results/report.md`（结论 + 聚合 + 残余风险 + 建议）
