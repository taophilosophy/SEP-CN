# 084 — 主题仓完整安全审计（2026-12-24）

* 编号：`specs/084-theme-security-audit`；立项日期：2026-12-24；**状态**：执行完成（2026-12-24；审计基线 `zola-sep@95ac726`，产物 `results/`：424 文件／9 findings（7 CONFIRMED_DEFECT、2 ACCEPTED_RISK）；R4 clippy 门禁在主题仓提交 `14a7f67`；7 项确认缺陷已修复于 `01fee60`，首档 `d724a82`，见 `results/remediation-2026-12-24.md`）
* 承办：主会话＋经用户当轮批准的子代理（限制见 `specs/078-independent-security-audit/spec.md` §5.3）
* 上位：项目宪法、`rules/`、ADR-0034（当轮子代理例外）、ADR-0079、ADR-0131
* 审计对象：`taophilosophy/zola-sep`，基线钉提交 **`95ac726`**（主题仓 424 个跟踪文件）；壳仓仅作部署边界参照，不纳入本次代码审计对象

## 0 方向声明（rules/08 §1）

### 0.1 用户指令

> 全部批准。先补遗后开工。有问题问我，批准多个子代理。（对 R4 的追问选择“本轮同时做完整审计”。）

### 0.2 意图复述

对主题仓 `zola-sep` 当前钉定提交做一轮**独立、完整、可复核**的安全审计，覆盖其全部跟踪文件（Rust 构建器／CLI 工具、模板、前端 JS、CI 工作流、配置与第三方锁），产出 inventory、逐条 findings、处置与残余风险报告；本轮不自动实施审计发现的源码修复（除已批准的 CI clippy 门禁）。

### 0.3 目标

1. **钉定基线**：以 `zola-sep@95ac726` 为审计提交；读取内容一律来自该提交（不读并行会话工作区漂移）。
2. **全量覆盖**：`git ls-files` 在 `95ac726` 的全部 424 个文件纳入 inventory；按层分类清点（Rust、模板/JS、工作流/配置、文档/资产）。
3. **独立复核**：不把既有 `SECURITY-AUDIT-2026-12-23.md` 当作结论；对其已报项做在位复核，并对全部代码面重新判定。覆盖命令执行、路径穿越、输入校验、模板/XSS/CSP、URL scheme 白名单、密钥与敏感数据、CI 供应链钉版与权限、依赖与锁、资源上限/DoS、构建脚本。
4. **可追溯产出**：`results/inventory.json` 记录基线提交、文件清单与计数（与 `git ls-files` 复算一致）；`results/findings.json` 每条含 `id/rule_id/cwe/severity/file/line/snippet/rationale/disposition/layer`；`results/report.md` 给出结论、按层/严重度聚合、接受风险与建议。
5. **圈定边界**：明确区分“主题仓代码/CI”与壳仓部署配置；后者不在本次审计范围，仅作信任边界说明。

### 0.4 非目标

1. 不修改主题仓源码、模板、工作流（已批准的 R4 clippy CI 门禁除外，单独提交）。
2. 不运行线上浏览器全量扫描、不部署、不写库、不改 `zh/`/`en/`/`html/`/`baseline/`/`tasks/`/`journal/`。
3. 不把既有历史审计报告（2026-12-08/09/23）改写或删除；本轮只新增 084 产物。
4. 不代用户裁定高风险项；发现交用户决定是否另立修复。

### 0.5 验收判据（二值）

1. `results/inventory.json` 的 `rev` = `95ac726`（完整 40 位 SHA），`files` 条目数 == `git ls-tree -r --name-only 95ac726 | wc -l` 复算值（424）。
2. `results/findings.json` 每条含 10 个必需字段，`file:line` 可回源到 `git show 95ac726:<file>`；每条 finding 有 rationale 与 disposition（`CONFIRMED_DEFECT`/`ACCEPTED_RISK`/`FALSE_POSITIVE`/`OUT_OF_SCOPE`）。
3. `results/report.md` 含：审计范围与基线、方法、门禁/测试复核结果、findings 汇总（按严重度与处置）、残余风险、建议；结论不写“未核证即符合”。
4. 本轮 R4 另交付：主题仓 CI clippy 门禁接入且本地验证通过（与审计产物分开提交）。
5. `specs/README.md` 已由 `sep specs index` 重生成并包含 084；`sep check --all` 29/29 绿。

### 0.6 作废条件

- 未钉定提交、读取工作区漂移内容或以既有审计报告冒充新审计 → 审计结论作废。
- inventory 计数与 `git ls-tree` 复算不符或 findings 无法定位到基线 `file:line` → 产物作废。
- 未经批准改动主题仓源码／工作流（除已批准 clippy CI 项）或接入未授权子代理范围 → 本轮结论作废并返工。

### 0.7 约束与代价

- 只读审计（除 R4 clippy 门禁改动）；所有产出由主代理复核后统一提交推送。
- 子代理纪律：不得扇出、不得写主题仓源码、不得自行提交/推送；仅可读审计并写入 `specs/084-theme-security-audit/results/`。
- 不泄露任何真实密钥；自测/示例凭据不写入交付物。

### 0.8 适用规范基线（沿用 078 §0.8，2026-12-24 复核）

CWE Top 25 (2024)、NIST SSDF v1.1、OWASP ASVS 5.0.0、OWASP WSTG v4.2、GitHub Actions Security Hardening、RustSec Advisory DB、Mutation/自验证方法。上述为本项目已登记安全审计域基线；本轮不引入新标准，不宣称“符合”未核证条款。

## 9 修复与回归授权（2026-12-24）

> 用户 2026-12-24 指令：“全部批准。有问题问我，批准多个子代理，同时进行回归测试”。

- **批准范围**：修复 084 报告 §7 的 7 项 `CONFIRMED_DEFECT`（SEC-084-01…07）；在主题仓另落 `SECURITY-AUDIT-2026-12-24.md` 汇总首档；不实施 2 项 `ACCEPTED_RISK` 的行为变更。
- **子代理授权（ADR-0034 当轮例外）**：用户明确批准多个子代理并行，仅限本轮 084 修复与回归测试；按互不重叠文件面分派（A：01/05/07；B：04/06；C：02/03），不得再扇出，不得提交/推送，不得改主仓 `baseline/`/`zh/`/`en/`/`html/`/`tasks/`/`journal/`；主代理统一审查、整合、提交推送。
- **验收判据**：7 项 finding 各有代码修复与回归测试；`cargo fmt --all --check`、`cargo clippy --locked --all-targets -- -D warnings -D unsafe_code`、`cargo test --workspace --locked`、`sepctl gates --verify` 通过；新增回归测试能复现/防回归；`SECURITY-AUDIT-2026-12-24.md` 记录基线、修复提交、测试结果与残余风险。
- **作废条件**：仅改测试不改代码、修复未覆盖原 finding 路径、回归测试不能在修前失败/修后通过（除平台专属说明外）、或改坏现有门禁/CI 安全边界，则该项不合格。
