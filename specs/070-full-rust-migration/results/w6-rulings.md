# W6 任务书裁定台账（2026-12-03 起）

- 用途：逐项记录用户对 `ren-wu-shu-rust-engineering.md` §10 Q1–Q8 的裁定；本文件只记裁定，不执行任务
- 状态：Q1 已裁；Q2–Q8 待裁

## Q1 本地长期脚本范围：A（2026-12-03）

**裁定**：采用 **A＝Tier A＋Tier B**。

- **Tier A**：`rules/05/tools.md` 登记的非废弃长期工具（2026-12-03：非测试 112 件＝ported 58／partial 7／missing 36／retire 11；测试 81 件＝已迁 7／余 74）→ 全部 Rust 化。
- **Tier B**：CI 直接调用、未登记脚本（当前 `specs/053-en-template-audit/bin/reassemble.py`／`page_assemble.py`，T056）→ Rust 化。
- **Tier C**：`specs/**/bin` 一次性战役脚本（404 个 py）→ 只分类留档；仍被文档调用者升 Tier B，不逐个重写。
- **Tier D**：`script/` 本地草稿（2.1 GB）→ 不迁，按 T067 清理。

**影响**：T068 验收面＝Tier A＋B；`git ls-files 'tools/*.py'` 为空＋Tier B 两脚本删除；Tier C 出清单与裁定，不计入“零 Python”红线。T069 的 `en-roundtrip` 去 Python 以 T056 完成前提。

**落点**：任务书 §3/T068、§7.1、§10 Q1；`tasks.md` T068；`spec.md` §7。

## Q2–Q8 待裁

| 编号 | 问题 | 状态 |
| ---- | ---- | ---- |
| Q2 | CI 必要第三方白名单 | 待裁 |
| Q3 | “符合标准”口径（对标 vs 认证） | 待裁 |
| Q4 | 项目结构（单 crate／workspace＋单 crate／workspace＋lib＋bin） | 待裁 |
| Q5 | MSRV／工具链 | 待裁 |
| Q6 | SBOM／签名 | 待裁 |
| Q7 | 预算数值 | 待裁 |
| Q8 | 第三方 Rust 工具 | 待裁 |
