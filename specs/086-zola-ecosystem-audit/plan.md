# 086 实施计划（建议书承接）

* 说明：本文件按 ADR-0092「有 `tasks.md` 必有 `plan.md`」补建，内容依据 `spec.md`（审计结论与 8 项裁定）与 `tasks.md`（T-01～T-29）整理，不新增事实。
* 当前状态：**只出任务清单**（2026-12-26 用户裁定第 8 项）。T-00（建议书＋裁定落纸）已 done；T-01～T-29 全部 `pending`，未动生产代码。
* 执行波次：W1（T-01～T-05，P0 只增不改）→ W2（T-06～T-09，serve CSP／`zola check` 门禁／忽略表单一事实源／`min_version` 断言）→ W3（T-10～T-15，原生 `hidden` 双读／backlinks／阅读时长／feed／立即 throw／作者单页）→ W4（T-16～T-19，CSP 分档／资产巡检／Lighthouse 定时只报告／契约机器化）→ W5（T-20～T-25，404 搜索／数据迁 `static/`／响应式图片全量／版本矩阵／可复现声明／sitemap 样式）→ W6（T-26～T-29，P3 工程化）。
* 依赖：W1 无前置；W2 依赖 W1 合并；W3 起需先做 `tasks.md` §H 的「需实测清单」再改模板；W5 的 T-22（全量 srcset）须先记录构建时长与磁盘基线。
* 风险与回退：
  1. T-14（立即 throw）与 T-10（原生 hidden）改变现有失败／输出行为 → 必须配 `MIGRATION`＋`CHANGELOG` 并升次版本号；回退即 revert 对应提交并保留旧读法。
  2. T-22（全量 srcset）显著增加构建时长与磁盘 → 以 `budgets.toml` 记录预算，超预算即回退该开关（组件级默认关闭可退）。
  3. 所有新增主题键同时进 `theme.toml` 默认值、`docs/configuration.md`、`theme-contract` 三处，缺一即红；回退时三处同退。
  4. 不引入 `spec.md` §7 的「不建议」项（第三方 CDN、评论系统、PWA、Nix／Node 打包、自动 OG 生成、`now()` 入产物等）。
* 验收：每个波次收工复跑主题仓 gates 与壳仓 `sep check --all`（应 29／29）；提交即推（ADR-0059），`git log origin/main..main` 为空；本文件与 `tasks.md` 状态列同步回填。
* 回退：本卡为待排期任务书，未执行前无代码回退；若撤销立项，仅需保留 `spec.md`／`plan.md`／`tasks.md` 归档并将 `specs/README.md` 状态标注为「归档（未执行）」。
