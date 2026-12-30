# 治理

本文件说明 SEP-CN 的决策、角色、变更与发布治理。上位文件是 `.specify/memory/constitution.md` 与 `rules/`；冲突时以上位为准。

## 角色

| 角色 | 职责 |
| ---- | ---- |
| 维护者（Maintainer） | 合并变更、管理发布、处理安全报告、维护 ADR 与规则 |
| 贡献者（Contributor） | 提交翻译、校对、工具、文档与缺陷修复 |
| 审查者（Reviewer） | 按 `rules/04`、`rules/07`、`rules/10` 复核译文与工程变更 |
| 安全响应者 | 按 `.github/SECURITY.md` 处理漏洞报告与凭据事件 |

当前维护者与代码所有权见 `.github/CODEOWNERS`；维护者变更须经现有维护者同意并更新该文件。

## 决策

1. **宪法与规则优先**：日常决策按 `rules/README.md` 的规范层级；结构、流程、标准与不可逆动作走 ADR。
2. **ADR**：`rules/adr/` 只追加、不删除；状态 proposed → accepted → superseded；被取代的记录保留原文并标注取代者。
3. **知难行易**：新任务先写方向声明（目标／非目标／验收判据），再选手段；含糊先问不猜（`rules/08`）。
4. **单一事实源**：结构看 `zh/SUMMARY.md`，术语看 `baseline/termbase/terms.tbx`（人名看 `persons.tbx`；`zh/shu-yu-biao.md` 与 `zh/ren-ming-biao.md` 为其渲染装配产物，禁手改），版本看 `baseline/`，任务看 `tasks/`，标准看 `rules/standards.json`。
5. **可追溯**：变更须有 commit、证据与必要的 ADR／任务记录；不以口头结论替代证据。

## 变更与评审

* 小步提交，中文一行提交信息；提交即推（ADR-0059），推前 `git pull --rebase`，禁 force。
* 译文变更按 `rules/04` 的状态机与三审三校执行；工程变更按 `rules/05` 的门禁与 `rules/06` 的并发纪律执行。
* 破坏性动作（删 Python、删缓存、改工作流、改结构）逐项前置确认；先干跑、后执行、再复算。
* 评审以 `sep check --all`（门禁清单以 `sep check --list-gates` 为准）、`cargo test --locked`、Rust 工程门、黄金回放与 CI 为机器判据；人审负责语义、体例与学术判断。

## 发布

* 版本遵循 SemVer 2.0.0；变更记录见 `CHANGELOG.md`（Keep a Changelog 1.1.0）。
* release 记录 `rustc -V`、`Cargo.lock` SHA-256、SBOM（SPDX 3.0.1）、provenance 与 SHA-256 checksums（Q6 裁 B）。
* 发布前跑 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo deny check`、`sep golden --all` 与 `sep check --all`。

## 安全

* 漏洞报告走 GitHub 私密漏洞报告，详见 `.github/SECURITY.md`。
* 不在 issue、PR、日志或提交中放置令牌、密码、私钥或个人信息。
* 供应链事件、依赖撤回与工具链漂移按 `rules/06` 与 ADR-0109／0110 登记。

## 标准与合规

* 标准采用“条款级对标，不认证”（Q3 裁 A）；不声称 ISO／GB 认证或等级保护测评。
* 标准登记只改 `rules/standards.json`；矩阵与证据见 `specs/070-full-rust-migration/results/engineering-standards-matrix.md`。
* 许可：Rust 工具与项目自有治理文本按 BSD-2-Clause；SEP 词条原文与本项目译文按 CC BY-NC-SA 4.0；`translations/` 第三方外译本及其他第三方材料权利归原作者／机构，按 `NOTICE` 与 `REUSE.toml` 标注。
