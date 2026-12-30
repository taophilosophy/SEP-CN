# 089 实施计划

## 阶段 A：审计与调研（已完成）

1. 17 个只读子代理并行审计：五对象逐文件、Zola 双版本源码/文档、16 主题、既往审计重审、Vercel 官方文档；全部产出存临时 `agent-reports/`，原仓库零写入。
2. 主代理独立源码抽核与实测，纠正子代理间冲突结论（详见 `results/audit-2026-12-30/09-prior-audit-recheck.md`）：
   - `.well-known` 404 根因＝`upload-pages-artifact@v5` 默认 `include-hidden-files: false`；
   - `theme.toml [extra]` 递归合并成立，演示站因未设 `theme` 走 `sep-defaults`；`config.theme` 在 Tera `config` 为空；
   - `compile_sass=false` 时主题 `sass/` 仍无条件编译；主题 `static/` 复制不受站点 `ignored_static` 控制；
   - 站点根 `data/`、`i18n/` 可被 `load_data` 读取且不入 `public/`；
   - 站点级 `templates/internal/alias.html` 可覆盖内建（线上验证），主题级因命名空间 `theme/templates/` 永远不生效；
   - `poll-upstream.sh` “变更即退出窗口”属设计行为，真缺陷是 `pin_to_main` 分叉/无本地 main；
   - Windows `fs::rename` 原生原子替换、`MetadataExt::file_attributes() & 0x400` 识别 reparse、`remove_dir_all(junction)` 不穿透。

## 阶段 B：隔离分支实施（进行中）

| 包 | 对象/分支 | 范围 |
| --- | --- | --- |
| Z1 | `zola-sep` `wp/z1-builder` | `tools/sepctl-site/**`：CJK 文件名塌缩与碰撞 fail-closed、TOC 嵌套、`wrap_math`/脚注/文献回链真 href、非破坏 staging、`data/` 构建期 JSON、gitbook 路径守卫 |
| Z2 | `zola-sep` `wp/z2-tools` | `sepctl-core`/`sepctl`/`sepctl-browser`：junction 安全、进程树与 Chrome profile RAII、门禁假绿（browser-merge/预算/负控/allowlist）、flaky 测试、weights 双计、linkcheck/audit、version-check、CLI JSON/退出码 |
| Z3 | `zola-sep` `wp/z3-templates` | 模板/`theme.toml`/`zola.toml`/CSS/JS/演示内容/文档：词典不发布与统一 helper、site 深合并、feed、图片、脚注多引用、CSP、通用文案去 SEP、对比度/a11y、可选借鉴特性、文档契约对齐 |
| Z4 | `zola-sep` `wp/z4-ci-gov` | `.github/**`、`gates.toml`、`Cargo.toml`、`deny.toml`、`LICENSES/`、`REUSE.toml`、`THIRD-PARTY.lock`、CFF/CoC/SECURITY/CONTRIBUTING/smoke：`cargo test` 门、clippy browser、release 顺序、缓存安全、REUSE、cargo-deny、compat labels |
| S1 | `SEP-CN` `wp/sep1-clean-atomic` | `clean.rs`/`ops.rs`/`atomic_file.rs`/`lib.rs`(仅 mod)/`task.rs`/`campaign.rs`/`harvest.rs`/`divergence.rs`/`tbx.rs`/`terms.rs`(只读默认且不改 Options) |
| S2 | `SEP-CN` `wp/sep2-gates-ci` | `doc_size`/`junk`/`python_zero`/`term_anchor`/`golden`/`style`/`images`/`qchain`、SEP-CN `.github/workflows`、dependabot、周净构 |
| S3 | `SEP-CN` `wp/sep3-docs-reuse` | `AGENTS/rules 01 06 README/CONTRIBUTING/GOVERNANCE/README/SECURITY/REUSE.toml/NOTICE/DEPENDENCIES.md` |
| T1 | `thorndike` `wp/th1-wm-tool` | `wm.rs`/`witness.rs`/`util.rs`/`toolchain.rs`/`summary.rs`/`checks/pages.rs` 及内嵌单测 |
| T2 | `thorndike` `wp/th2-fork-ci` | fork `sep-core` `clean.rs`/`ops.rs`/`tbx.rs`/`v2.rs`/`render.rs`；`links.yml`/`ci.yml`/`rules/05/ci-workflows.md` |
| M | 主代理（原工作区） | 壳仓部署链（已推 `525474d`）；主题/SEP/Thorndike 各分支审核、原工作区应用、`--only` 提交推送；平台设置（已生效）；快照/权重表/`specs/README` 重生成；`v3.2.0` 发版；报告汇编 |

## 阶段 C：合并与回归

1. 对每个分支：`git diff origin/main...HEAD` 逐文件审核；核对原工作区该文件 `git status --porcelain` 为空且 blob SHA 与分支基点一致，再用 `git apply` 应用并用 `git commit --only -- <显式路径>` 提交；推送前 `git fetch`，若远端前进用干净集成 worktree cherry-pick 推送并以 `git reset --keep`/路径恢复安全对齐。
2. 跨包接口落位：`gates.rs` `EXPECTED_GATE_COUNT`、`theme_contract`/`i18n` 词典新路径、`tests/snapshots`、`content/docs/reference.md` 体积表、`tests/deploy-smoke.toml`、壳仓 `docs`/`themes/zola-sep` 指针。
3. 干净快照复算（不依赖并发 WIP）：每仓 `origin/main` 干净 worktree 跑全量门禁、构建、浏览器/烟测；与含 WIP 原工作区结果分开汇报。
4. 主题 `v3.2.0`：写 CHANGELOG 3.2.0 与 CITATION 版本 → 提交推送 → 推送 tag `v3.2.0` 触发修复后的 `release.yml` → 验证 Release、资产、`v3` 快进。
5. 壳仓：更新 `docs`/`themes/zola-sep` 子模块指针到新发布提交，提交推送触发部署，等待并验证 `quality_gate`、`build`、`deploy`、线上探针；人工 curl 复验。

## 回退

- 主题：`git revert` 对应提交；tag/ruleset 删除需按平台流程（本任务只新增不改旧 tag）。
- SEP-CN/Thorndike：各改动为独立小提交，单提交 `git revert` 可退；不重写历史、不 force push。
- 平台设置：push protection 可关闭；rulesets 可 PATCH enforcement=disabled（保留记录）。
