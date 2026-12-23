# 077 — 图片两套制：html 原始钉＋en/assets 唯一派生库

- 编号：`specs/077-image-two-copy`；立项日期：2026-12-05
- **状态**：实施中（2026-12-05 开工）
- 承办：主会话（ADR-0034 主代理单干）
- 上位：宪法 III（单一事实源）、II（零信任）、VII（知难行易）；`rules/01-repository-structure.md` 图片节；ADR-0008/0010/0023/0062；ADR-0115（本规格对应裁定）
- 定位：把词条图片从“html＋en/assets＋根 assets”三套物理副本收敛为两套，根 `assets/` 注销，`zh/` 引用改为直接指向 `en/assets/`
- 关系：不并入 073（073 正在收口且工作树有并行未提交改动）；本规格独立承载，编号 077 由用户 2026-12-05 批准

## 0 方向声明（`rules/08` §1）

### 0.0 意图复述

用户指令：**“只保留两份，html 和 en 的，zh 软连接到 en 的，其他的批准你的建议，或者提出更多建议，有问题逐个问我。”**

三问三答后的裁定（2026-12-05）：

1. **实现形态**：直接改引用，不用符号链接——删根 `assets/` 实体，`zh/` 的 75 条引用改为 `../../en/assets/`。
2. **en 侧残件**：删除 10 个消亡词条残件（`pineal-gland` 6 件、`qm-action-distance` 4 件）。
3. **任务承载**：新开本规格（077），不并入 073。

### 0.1 目标

1. **两套制**：全库图片只保留两份物理副本——`html/<slug>/`（原始网页钉，ADR-0027/0062 绝对冻结）与 `en/assets/<slug>/`（唯一派生库）。根 `assets/` 注销。
2. **引用改写**：`zh/<letter>/<slug>.md` 的图片引用由 `../../assets/<slug>/` 改为 `../../en/assets/<slug>/`，共 11 个文件、75 条引用；改写幂等、逐行可审、残余为零。
3. **残件清理**：删除 `en/assets/pineal-gland/`（6 件）与 `en/assets/qm-action-distance/`（4 件）——两词条在 `en/`、`html/`、`zh/SUMMARY.md` 三处均不存在。
4. **门禁落地**：`check_images.py` 增“镜像资产对账”——`en/assets` 与 `html` 包内图片集合封闭、同名文件字节一致；中文引用基座只认 `../../en/assets/`。`layout.json` 中“未引用即红”对根 `assets/` 的条款随条目注销。
5. **规则与 ADR 同步**：`rules/01` 图片节、`rules/layout.json`、`REUSE.toml`、`rules/05/tools.md` 同步；ADR-0115 记录裁定与取代链。

### 0.2 非目标

- 不动 `html/` 内任何字节（ADR-0062 冻结优先于本规格一切整理动作）。
- 不改 `en/<letter>/<slug>.md` 的引用写法（`../assets/` 不变，ADR-0010 继续有效）。
- 不修转换器、不重转换、不改 `en/assets` 内任何图片字节（含 SVG 行尾）。
- 不动壳仓 `taophilosophy.github.io` 的 builder 代码；只做静态验证并在本规格记录结论。
- 不处理 `html/` 内 3 个上游闲置资产与 18 个回退/多版本资产（见 §1.3），它们属镜像完整性，保留。

### 0.3 验收判据

| # | 判据 | 判定方式 |
| --- | --- | --- |
| A1 | 根 `assets/` 不存在，`git ls-files 'assets/**'` 为空 | `git ls-files` |
| A2 | `zh/` 内 `../../assets/` 残余为 0，`../../en/assets/` 引用 75 条全部可解析 | `grep` ＋ `check_images.py` |
| A3 | `en/assets` 对 `html` 包内图片集合封闭（无 html 对应者为 0，例外登记），同名文件字节一致 | 新对账门禁 |
| A4 | `en/assets/pineal-gland`、`en/assets/qm-action-distance` 不存在 | `ls` |
| A5 | `check_all.py` 全绿；Rust 侧 `cargo test/clippy` 不受影响（本轮无 Rust 改动） | 门禁输出 |
| A6 | 三件试金石（§5）引用解析、站点 URL 映射、门禁三通过 | 试金石记录 |
| A7 | `git log origin/main..main` 为空，工作树无本规格相关遗留 | 提交后核对 |

## 1 背景与实测（2026-12-05）

### 1.1 三套现状

| 位置 | 角色 | 依据 |
| --- | --- | --- |
| `html/<slug>/` | 原始网页钉，图片随包存 | `rules/01:12`，ADR-0027/0062，绝对冻结 |
| `en/assets/<slug>/` | 英文镜像引用基座，`en/<letter>/<slug>.md` 写 `../assets/` | `rules/01:29`、`:125`，ADR-0008/0010 |
| 根 `assets/<slug>/` | 中文引用基座，`zh/<letter>/<slug>.md` 写 `../../assets/` | `rules/01:44`、`:125`，ADR-0023 澄清、2026-11-07 按词条补齐 |

实测：图片路径 3827 个、唯一 blob 1714 个（Git 内容寻址已去重）；`en/assets` 对 `html` 1830/1830 逐字节一致；根 `assets` 对 `en/assets` 155/156 一致，唯一分歧 `assets/idiolects/Kanizsa_triangle.svg` 为 CRLF→LF 的 1 字节漂移且该件无引用；中文实际只引用 5 个词条目录、75 条，根 `assets` 41 个目录中 36 个、81 件无引用。

### 1.2 构建消费面

- Zola 站 builder（壳仓 `builder/src/main.rs:651`）分别把根 `assets` → `static/assets`（中文页 `/assets/`）、`en/assets` → `static/en/assets`（英文页 `/en/assets/`），硬链接优先；`html/` 不进站点。
- 中文引用改为 `../../en/assets/` 后，builder 的 `resolve_target`（`main.rs:1161`）归一化为 `en/assets/...`，走 `else` 分支映射为 `/en/assets/...`，与英文页共用同一 URL；`copy_assets` 中根 `assets` 分支因目录不存在自动跳过。**builder 无需改动**（§5 试金石验证）。
- GitBook `root: ./`，`zh/` 内 `../../en/assets/` 相对解析成立。

### 1.3 en 侧 31 个“未引用”资产的分类（回源定性）

`check_images.py` 的 `SKIP_DIRS` 含 `en`、`html`，en 侧从未被孤儿检查覆盖。用同口径复算得 31 个未被 `en/*.md` 引用的文件，逐一回源 `html` 后分三类：

| 类 | 件数 | 定性 | 处置 |
| --- | --- | --- | --- |
| html 正文实际引用的回退/多版本资产 | 18 | `Figure3.png`（PNG 回退，正文主用 SVG）等；属镜像包完整性 | **保留** |
| html 包内闲置资产 | 3 | `logic-deontic/fig-box-b.svg`、`fig-square-b.svg`、`fig-vbox-a.svg`；html 有文件、无任何 html 引用 | **保留**（html 冻结，镜像跟随包） |
| 消亡词条残件 | 10 | `pineal-gland` 6、`qm-action-distance` 4；html 无对应、词条不在册 | **删除**（用户裁定） |

结论：`en/assets` 的完整性判据是“与 `html` 包内图片集合一致”，不是“每件至少被引用一次”；后者只适用于已注销的根 `assets`。

## 2 决策（与 ADR-0115 一致）

1. 图片只留 `html/<slug>/` 与 `en/assets/<slug>/` 两份；根 `assets/` 注销。
2. `zh/` 引用基座改为 `../../en/assets/<slug>/`；`en/` 保持 `../assets/<slug>/`。
3. `en/assets` 是 `html` 包内图片的字节副本：禁改写、禁行尾规范化；对账门禁硬校验同名同字节。
4. 删除 10 个消亡词条残件；21 个回退/闲置资产保留并登记分类依据。
5. 门禁：`check_images.py` 增镜像资产对账（集合封闭＋字节一致＋中文基座）；`check_tables_images.py` 的 `img-base` 改认 `../../en/assets/`；`sep-core/src/checks/images.rs` 同口径同步（`sep check` 是 CI 矩阵执行者），并入既有 `images` 门禁 key，清单不变。
6. `rules/01` 删根 `assets/` 条目与白名单描述，图片节改写为两套制；`layout.json` 删 `assets` 条目；`REUSE.toml` 删 `assets/**`。

## 3 执行步骤

| 步骤 | 内容 | 产物 |
| --- | --- | --- |
| T001 | 建本规格四件套与 ADR-0115 | `specs/077-*`、`rules/adr/0115-*` |
| T002 | 改 zh 75 条引用（幂等脚本，逐行 diff 审阅） | 11 个 zh 文件 |
| T003 | `git rm -r assets`；`git rm -r en/assets/pineal-gland en/assets/qm-action-distance` | 目录删除 |
| T004 | 改 `check_images.py` 资产对账；改 `check_tables_images.py` 基座 | 工具 |
| T005 | 同步 `rules/01`、`layout.json`、`REUSE.toml`、`rules/05/tools.md` | 规则与许可 |
| T006 | 跑 `check_all.py` 全绿；三件试金石；builder 静态验证 | 门禁与试金石记录 |
| T007 | 提交推送（中文一行信息；排除并行会话改动） | 提交 |

## 4 风险与回退

| 风险 | 处置 |
| --- | --- |
| 并行会话正在改 `rules/01`、`layout.json`（ADR-0114 未提交） | 本规格最后处理这两个文件；若仍未提交，征询用户后再决定提交边界，绝不 `git add` 整文件裹带他人改动 |
| 中文引用改写误伤非图片链接 | 只替换 `](../../assets/` 形态并以 75 条清单逐行核对；残余与超额双向计数 |
| builder 未同步导致中文页图片 404 | 静态验证 `resolve_target` 分支；试金石产出 URL 样例；壳仓不改代码 |
| 历史规格引用根 `assets/` 的文字过时 | ADR 只追加、历史规格不追改；`rules/01` 与 ADR-0115 为现行口径 |
| 回退 | 单一提交 `git revert` 即整体撤销；`html/` 全程未动，原始钉不受影响 |

## 5 试金石（`rules/08` §10；≥3 件）

本轮沿用既有检查器与 git 流程，不引入新工具链；三件用于验证“改引用后引用解析、站点 URL、门禁”三面：

| 件 | 规模 | 验证点 |
| --- | --- | --- |
| `japanese-aesthetics` 及其 7 件补充材料 | 66 图（全库最大） | 批量引用改写、补充材料路径、GitBook 解析 |
| `newton-principia` | 3 图（含 supplement） | 多文件同目录引用 |
| `imprecise-probabilities` | 2 图（SVG） | SVG 文本资产行尾不动、字节不变 |

通过判据：三件在 `check_images.py` 全部可解析；`check_tables_images.py` 无 img-base 违规；builder `resolve_target` 归一化为 `en/assets/...` 且映射 `/en/assets/...`。

## 6 标准筛查（`rules/08` §13）

本变更是记录布局与资产处置，沿用 ADR-0067 已引标准做条款级对标（不认证）：ISO 15489-1:2016（记录处置的授权与可追溯）、ISO 23081-1:2017（记录元数据连续性）、ISO/IEC/IEEE 42010:2022（架构描述一致性）。筛查结论：无新增适用条款；不涉及术语与翻译标准；不引用 GB/审定库。资产注销的授权凭证即用户 2026-12-05 裁定与本规格。

## 7 交付物与证据

- `specs/077-image-two-copy/{spec,plan,tasks,execution-log}.md`
- `rules/adr/0115-图片两套制.md`
- 11 个 zh 文件引用改写 diff（75 条）
- 删除清单：根 `assets/` 156 件；`en/assets` 10 件
- `tools/check_images.py`、`tools/check_tables_images.py`、`sep-core/src/checks/images.rs` 同步
- 门禁输出与三件试金石记录（`execution-log.md`）
