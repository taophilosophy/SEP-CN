# 077 实施计划

## 1 顺序与依赖

```
T001 规格＋ADR（无依赖）
  ↓
T002 zh 引用改写（无依赖；可先于删除）
  ↓
T003 删除根 assets 与 en 残件（依赖 T002 的引用改写完成，避免中间态悬空）
  ↓
T004 检查器改造（依赖 T003 的终态集合）
  ↓
T005 规则/许可同步（依赖 T001 的 ADR 文本；rules/01 与 layout.json 须避让并行会话）
  ↓
T006 门禁＋试金石（依赖 T002–T005）
  ↓
T007 提交推送（依赖 T006 全绿）
```

## 2 各步要点

### T002 引用改写

- 范围：`zh/**/*.md` 中全部 `](../../assets/` 形态。
- 方法：一次性幂等替换 `](../../assets/` → `](../../en/assets/`；替换前后计数必须为 75。
- 逐行审阅：`git diff --stat` 与 `git diff` 全量过目；不得出现非图片链接被误改。
- 不改 `zh/` 之外任何文件的 `../../assets/`（历史规格与 ADR 不动）。

### T003 删除

- `git rm -r assets`（156 件；删除前 `git ls-files 'assets/**'` 清单落盘到 execution-log）。
- `git rm -r en/assets/pineal-gland en/assets/qm-action-distance`（10 件）。
- 保留 21 个回退/闲置资产，分类依据已在 `spec.md` §1.3。

### T004 检查器

`check_images.py`：

1. 保留现有悬空/大小写/外链/绝对路径逻辑与 `SKIP_DIRS`。
2. 删除对根 `assets/` 的孤儿扫描（目录将不存在），改为**镜像资产对账**：
   - `en/assets/**` 图片集合 vs `html/<slug>/**` 图片集合：`en` 有而 `html` 无 → `asset_orphan`（硬红，当前应为 0；10 件删除后）；
   - 同名文件 sha256 不一致 → `asset_mismatch`（硬红）；
   - `html` 有而 `en` 无 → 只报告（镜像侧允许未复制，如上游闲置资产策略变化）。
3. `--gate` 判定加入 `asset_orphan` 与 `asset_mismatch`；报告新增两段。
4. 中文引用基座校验：`zh/` 内图片引用必须以 `../../en/assets/` 开头（`../../assets/` 残余即红）。

`check_tables_images.py`：

- `img-base` 对中文词条允许的基座由 `("../assets/", "../../assets/")` 改为 `"../../en/assets/"`；
- `en/` 分支（`yuanwen=True`）保持 `../assets/` 不变。

### T005 规则与许可

- `rules/01`：删 `assets/` 职责表行与白名单描述中的 `assets/`；图片节改写为两套制；门禁描述补“镜像资产对账”。
- `rules/layout.json`：删 `assets` 条目（与 `rules/01` 同步，过 L2）。
- `REUSE.toml`：`path` 列表删 `assets/**`。
- `rules/05/tools.md`：`check_images.py` 描述补对账职责。
- `rules/README.md` 规则地图：若提到根 `assets/` 则同步（实测未命中）。

### T006 门禁与试金石

- `python tools/check_all.py` 全绿。
- 三件试金石按 `spec.md` §5 记录解析结果与 builder URL 映射。
- Rust 侧无改动，不新增 `cargo` 跑动；`sep check --list-gates` 门禁清单不变（对账并入既有 `images` key）。

### T007 提交

- 只 `git add` 本规格 pathspec：`specs/077-*`、`rules/adr/0115-*`、11 个 zh 文件、`tools/check_images.py`、`tools/check_tables_images.py`、`REUSE.toml`、`rules/05/tools.md`、`rules/01-repository-structure.md`、`rules/02-style.md`、`rules/04-translation-workflow.md`、`rules/layout.json`、被删目录。
- 并行会话的 ADR-0114 相关改动（`rules/adr/README.md`、0114 文件、`zh/jian-yi-shu` 迁移、tools 其它文件）**不纳入**；若 `rules/01`、`layout.json` 的并行改动仍未提交，按 §4 风险处置征询用户。
- 中文一行提交信息；提交即推；收工核对 `git log origin/main..main` 为空。

## 3 不做什么

- 不建符号链接（用户已裁定直接改引用）。
- 不改壳仓 builder。
- 不重转换、不动 `en/assets` 字节。
- 不追改历史规格中的根 `assets/` 文字。
