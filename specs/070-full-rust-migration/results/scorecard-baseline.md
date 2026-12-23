# OpenSSF Scorecard 基线（T064）

- 状态：`scorecard.yml` 已建（v2.6.0，钉 SHA `56eaeac`），每周一 04:23 UTC 与 main push 运行；结果上传 SARIF artifact，保留 14 天。
- 用途：仓库安全基线（分支保护、依赖更新、令牌权限、危险工作流等），只产报告，不阻断。
- 首次运行：2026-12-03 run `47049485263`，success；SARIF artifact 已下载核对。
- 首个告警：`BranchProtectionID` score 0——`main` 未启用分支保护。属仓库设置，需维护者在 GitHub 设置中处理；本文件不代为更改。
- 总评分：OpenSSF 公共 API 尚未索引（`api.securityscorecards.dev` 404），待下次发布后回填；不在本地伪造。
- 关联：Q2 裁 B 允许“分析”类第三方工具；Scorecard 不承载门禁判据。
