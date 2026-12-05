# 077 任务表

| 任务 | 内容 | 验收 | 状态 |
| --- | --- | --- | --- |
| T001 | 建 spec 四件套与 ADR-0115 | 文件齐备、编号无冲突 | 完成 |
| T002 | zh 75 条引用改为 `../../en/assets/` | 替换 75 条、残余 0、diff 逐行审阅 | 完成 |
| T003 | 删根 `assets/` 与 en 侧 10 件残件 | A1、A4 成立 | 完成 |
| T004 | `check_images.py` 镜像资产对账；`check_tables_images.py` 基座 | A3 成立、门禁可红可绿 | 完成 |
| T005 | 同步 `rules/01`、`rules/02`、`rules/04`、`layout.json`、`REUSE.toml`、`rules/05/tools.md` | L2 一致、许可无悬空 | 完成 |
| T006 | `check_all.py` 全绿；三件试金石；builder 静态验证 | A5、A6 成立 | 完成 |
| T007 | 提交推送（排除并行改动） | A7 成立 | 进行中 |

## 负向测试（T004 完成后）

1. 临时把 `en/assets/japanese-aesthetics/ginkakuji1.jpg` 改名 → 对账应报 `asset_orphan` 且 `--gate` 退出 1；复原。
2. 临时改一个 SVG 字节 → `asset_mismatch` 退出 1；复原（不改 html）。
3. 在 `zh/` 临时写一条 `../../assets/...` 引用 → 基座校验红；复原。
