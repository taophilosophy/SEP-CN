# 070 T030 工具清单回写（2026-12-02）

## 1 回写范围

2026-12-01 建清单后，T031／T032／T033／T034／T035／T036／T038 又完成 21 件 Rust 迁移、2 件退役；`tool-inventory.json` 原快照（ported 30／partial 7／missing 70／retire 5）已落后。本次按各模块文件头与提交逐件回写 24 条状态：

| 批次 | 状态变更 |
| ---- | ---- |
| T031 | `rebuild_catalog`／`summary_sync` → ported |
| T032 | `yuanwen` → ported |
| T033 | `check_en_patches`／`gen_en_summary`／`check_render_artifacts`／`roundtrip_drift` → ported；`divergence` → partial（仅 verify） |
| T034 | `stage_of`／`journal_lib`／`journal_view`／`replay_state`／`progress`／`journal_migrate`／`detect_updates` → ported；`repair_loop`／`migrate_exec` → retire（一次性／废弃留档） |
| T035 | `check_doc_shape`／`check_images`／`check_layout`／`check_mulu_s`／`check_v2` → ported |
| T036 | `check_term_concepts` → ported |
| T038 | `standards_table` → ported |
| T033 | `drift_scan` → ported；`en_patch_lib` 由 `patch_pool`／`yuanwen::patches` 覆盖 → ported；`rebuild_dir` 实测 check 口径已坏且其余遗留 → retire；`patch_pack` 无生产调用、列式打包为体积派生 → retire；`divergence` 的 patch 原实现损坏 → retire，其余子命令 ported；`qa_sample` → ported；`wipe_history`／`wipe_translations` 一次性已执行 → retire；`qchain` → ported |

## 2 计数（非测试口径 112 件）

| 状态 | 12-01 快照 | 12-02 回写 |
| ---- | ----: | ----: |
| ported | 30 | 56 |
| partial | 7 | 7 |
| missing | 70 | 38 |
| retire | 5 | 11 |
| 合计 | 112 | 112 |

有效覆盖＝（ported 56＋retire 11＋partial×0.5 3.5）／112＝**70.5／112＝62.9%**；纯 ported 口径 50.0%。

`counts.total` 仍为 196（含 T040 测试 84 件）；`counts.rust` 只统计 112 件非测试，与建清单口径一致。

## 3 依据

- 各 Rust 模块文件头注明来源 Python 文件（如 `//! 自 tools/xxx.py 迁移`）。
- 退役依据：`results/t034-retire-legacy.md`、`rules/05/tools.md`、ADR-0008／0066。
- 本轮提交：`352cb0c17`（progress）、`5ac3363bb`（journal_migrate）、`50c691984`（detect_updates）、`43dcd1b47`（退役登记）及并行车道 T035／T055 提交。
