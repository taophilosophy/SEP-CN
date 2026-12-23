# 077 执行记录

## 2026-12-05 开工

### 开工核对

- `git log --oneline -5`：最新 `7cd560778 073-I0 前置核验：样本三源、概念行正反例与四跑全绿`。
- `git status`：工作树有并行会话未提交改动 26 项（ADR-0114 `zh/jian-yi-shu` 注销与建议书拆入规格，涉及 `rules/01`、`rules/layout.json`、`rules/adr/README.md`、`.gitignore`、`tools/` 多件与 `specs/*/results/` 迁移）。本规格不碰这些 pathspec；`rules/01` 与 `layout.json` 的编辑须避让（见 plan.md §4）。
- `sep sync pull`：`本地与远端一致，已是最新。`
- `git log origin/main..main`：空。

### 实测（回源定性）

- 图片路径 3827、唯一 blob 1714；`en/assets` 对 `html` 1830/1830 一致；根 `assets` 对 `en/assets` 155/156 一致，唯一分歧 `assets/idiolects/Kanizsa_triangle.svg`（CRLF 508 B vs LF 507 B，且该件无引用）。
- 中文引用：11 个文件、75 条，涉 5 个词条目录（japanese-aesthetics 66、newton-principia 3、logic-dynamic 2、logic-preference 2、imprecise-probabilities 2）。
- 根 `assets`：41 个目录 156 件，其中 36 个目录 81 件无引用。
- `en/assets`：1840 件，未被 `en/*.md` 引用 31 件。逐件回源 `html`：
  - 18 件为 html 正文引用的回退/多版本资产（如 `Figure3.png` 回退于 SVG）；
  - 3 件为 html 包内闲置资产（`logic-deontic` 三件变体）；
  - 10 件为消亡词条残件（`pineal-gland` 6、`qm-action-distance` 4）。
- 结论：`en/assets` 完整性判据取“与 html 包内图片集合一致”，不取“引用归零”。

### 用户裁定（2026-12-05）

1. 直接改引用，不用符号链接。
2. 删除 10 个消亡词条残件。
3. 新开 spec 077 承载。

### 状态

- T001 完成：spec.md、plan.md、tasks.md、execution-log.md、ADR-0115 与 ADR 索引行。
- T002 完成：11 个文件 75 条替换，旧形态残余 0、新形态 75；`check_images` 可解析 75。
- T003 完成：根 `assets/` 156 件与 en 侧 10 件删除（清单存 `results/deleted-*.txt`）；`en/assets` 剩 1830 件。
- T004 完成：`check_images.py` 镜像对账（asset_orphan／asset_mismatch／html_only）与中文基座校验；`check_tables_images.py` img-base 改认 `../../en/assets/`；测试 3 处同步（981 项 OK）。
- T005 完成：`rules/01`（职责表、白名单、图片节、门禁）、`rules/02:40`、`rules/04:82`、`rules/05/tools.md`、`rules/layout.json`、`REUSE.toml`、`rules/adr/README.md`。
- T006 完成：`check_all.py` 26 项全绿；`check_layout` L1–L4 全绿（声明 52 条）、`check_junk` 0 命中。

### 负向测试（T004）

| 注入 | 结果 | 复原 |
| --- | --- | --- |
| 改一图扩展名（`ginkakuji1.jpg.bak`） | 悬空 1、html 未镜像 1，gate 退出 1 | 已复原 |
| 向 `zeno-elea/graphic1.jpg` 追加 1 字节 | 镜像不一致 1，gate 退出 1 | 已复原（sha256 与原一致） |
| `zh/j/_negtest_img.md` 写入 `../../assets/` 引用 | 中文基座违规 1，gate 退出 1 | 临时文件已删 |

### 试金石

| 件 | 结果 |
| --- | --- |
| japanese-aesthetics（66 图，含 7 件补充材料） | 66 条引用全部解析；基座检查 0 违规 |
| newton-principia（3 图） | 3 条引用全部解析 |
| imprecise-probabilities（2 SVG） | 2 条引用全部解析；`en/assets` 与 `html` 同名同字节（对账 0 不一致） |

builder 静态验证：`zh/...` 的 `../../en/assets/<slug>/x` 在 `resolve_target`（壳仓 `builder/src/main.rs:1161`）归一化为 `en/assets/<slug>/x`，非 `shared_asset`，走 `else` 分支映射 `/en/assets/<slug>/x`；`copy_assets` 的根 `assets` 分支因目录不存在跳过。GitBook `root: ./` 下同一相对路径成立。

### 全量门禁

```
== 汇总：26 项，失败 0，全绿
```

（`管线单元测试` 981 项 OK、skipped 2；本轮新增／改写 4 个用例：镜像 orphan／mismatch、中文基座、旧基座拒绝。）

### Rust 侧同步（收工前补）

- `sep-core/src/checks/images.rs` 同步两套制：镜像对账（`asset_orphan`／`asset_mismatch`／`html_only`）、中文基座校验、报告与 gate；`sha2` 为既有依赖，未新增依赖。
- 验证：`cargo build --locked` 通过；`cargo test --locked` 全过（含 4 项 golden）；`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 通过；`cargo deny check` 为 advisories／bans／licenses／sources 全 ok。
- `sep check images --gate` 输出与 Python 一致：md 3132、可解析 75、悬空 0、镜像缺失／不一致／html 未镜像 0、中文基座 0。

### 部署与线上验证（2026-12-05）

- 壳仓 `deploy.yml` 手动拉取档触发：run `47491720868`，sync 56s、build 2m52s、deploy 13s，全绿（用户指令“立刻生效”后执行）。
- 线上 `https://taophilosophy.github.io/` 验证：
  - 中文页 `/j/japanese-aesthetics/` 返回 200，图片属性为 `src=/en/assets/japanese-aesthetics/ginkakuji1-thumb.jpg` 等（两套制生效）；
  - 新 URL `/en/assets/japanese-aesthetics/ginkakuji1.jpg` 返回 200；
  - 旧 URL `/assets/japanese-aesthetics/ginkakuji1.jpg` 返回 404（根 assets 已注销，预期）；
  - 英文页 `/en/j/japanese-aesthetics/` 返回 200。

### 待办

- 无（T007 完成，部署与线上验证通过）。
