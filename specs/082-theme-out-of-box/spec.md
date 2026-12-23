# 082 — 主题开箱即用与部署链精简（2026-12-22）

* 编号：`specs/082-theme-out-of-box`；立项日期：2026-12-22；**状态**：执行中（用户 2026-12-22 批准全部推荐方案）
* 上位：ADR-0131、ADR-0123、ADR-0130、`rules/05/rust-engineering.md`
* 范围：主题仓 `taophilosophy/zola-sep`、部署壳 `taophilosophy.github.io`；不改正文冻结面

## 0 方向声明

用户指令：重写主题/部署 README 为几步可部署 GitBook 结构项目；重构部署与主题配置；主题开箱即用；避免 hack、保持最大向上兼容；讲求项目最佳实践并落地可采用的最高标准；同时继续上一轮“实际部署站全量测试＋火焰图＋控制台告警清零”。

已批准选项：并行推进（线上基线与重构并行）、构建器整体下沉主题、配置统一到 `zola.toml`（旧 `site.toml`/`sep-site.toml` 兼容）、精简 README 并在 `docs/` 保留参考。

## 1 目标

1. 主题 `README.md` 精简为快速开始/常用配置；完整参考进 `docs/guide/`。
2. `sepctl site init`/`site build` 覆盖 GitBook、SEP-CN 与普通 Zola；GitBook 暂存与 SEP 预设分层。
3. 配置统一：[extra.sep.site] 为规范位置，兼容旧文件；check-site/模板/构建器一致。
4. 主题复合 action + 壳仓工作流精简。
5. 线上：全量基线（4,923 URL × 双视口）＋火焰图；修复移动端长标题溢出等异常。

## 2 验收判据

- `sepctl site build` 在 GitBook 最小样例与部署壳（docs/zh+docs/en）均成功；`--check` 通过。
- `sepctl theme-contract`/`i18n`/`check-site` 通过；主题 `gates --except browser` 全绿；clippy/fmt/test 通过。
- 主题/壳仓 CI 与 Pages 部署 success。
- 线上复测基线异常页（3 个 503 页面、kant-conceptualism 双视口溢出）归零；火焰图产物与报告落盘。

## 3 证据与结果

- `results/baseline-2026-12-22.md`：全量线上基线（9,846 加载）、终态全量复测、部署后定向复测与火焰图分析。
- `results/optimization-2026-12-22.md`、`flame-after-2026-12-22.json`：JS 热点优化前后对照、导航/profile 修复与 CI 复验。
- 主题提交 `4b870b7`、`3509685`、`2c72946`、`707e769`、`80e5cfc`；壳仓提交 `8b2f0f3`、`5eb063e`、`c696903`、`618f4d0`；内容仓 `80020fd21`、`d66909504`。
