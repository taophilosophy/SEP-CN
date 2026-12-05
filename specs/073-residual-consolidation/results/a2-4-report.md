# A2.4 辅助链 parity 汇总报告（2026-12-06）

- 任务：073-A2.4（源 070-T033）辅助链残项：确认 divergence／patch pool／roundtrip 全迁；逐项 parity 报告；删 Python。
- 结论：完成。11 件中 9 件 `ported`、2 件 `retire`；逐项 parity 有既有报告与本轮复跑证据；删除动作按任务书归 A3.2 统一执行。

## 1 逐项对照

| 工具 | 状态 | parity 证据 |
| ---- | ---- | ---- |
| `check_en_patches.py` | ported | `t033-check-en-patches.md` 逐字段一致；本轮 `sep check en-patches --strict`：mismatch 0／admission_bad 0／index_bad 0／git_check_bad 0／public_candidates 0 |
| `check_render_artifacts.py` | ported | `t033-render-artifacts.md` 四类残留计数、排除块、实体反解同逻辑；C1 已接 `sep check render-artifacts` |
| `divergence.py` | ported | `t033-divergence*.md`（verify／list／register／unregister／carry 五面；`ledger_index` 4,847 与 Python 全等）；本轮 `sep check divergence`：4,924 件 pristine、0 divergent、0 failures |
| `drift_scan.py` | ported | `t033-drift-scan.md` |
| `en_integrity.py` | ported | 本轮三件对拍（abduction／goedel／set-theory）：Python 与 Rust `problems` 均 `[]` |
| `en_patch_lib.py` | ported | 被 `check_en_patches` 消费；同一门 strict 全 0（见上） |
| `en_source_audit.py` | ported | 本轮三件对拍：硬问题计数 Python／Rust 均 0／2／0，`errors` 均 0 |
| `gen_en_summary.py` | ported | `t033-gen-en-summary.md` 与 Python `build()` 逐字节全等 |
| `roundtrip_drift.py` | ported | `t033-roundtrip-drift.md` JSON 与 Markdown 报告逐字节／逐字段全等 |
| `patch_pack.py` | retire | `t033-patch-pack-retire.md`（补丁池列式化打包，已废弃） |
| `rebuild_dir.py` | retire | `t033-rebuild-dir-retire.md`（上游同构重建，已废弃） |

## 2 本轮复跑命令

```text
sep check en-patches --strict        # 全 0
sep check divergence                 # 4,924 pristine / 0 failures
sep check en-integrity --all         # problems []
python tools/en_integrity.py <slug>  与 sep check en-integrity <slug>（3 件）
python tools/en_source_audit.py <slug> 与 sep check en-source <slug>（3 件）
```

## 3 删除清单（交 A3.2）

`check_en_patches.py`、`check_render_artifacts.py`、`divergence.py`、`drift_scan.py`、`en_integrity.py`、`en_patch_lib.py`、`en_source_audit.py`、`gen_en_summary.py`、`roundtrip_drift.py`（9 件 ported）＋ `patch_pack.py`、`rebuild_dir.py`（2 件 retire）。按 A3.2 的 `git rm` 批次执行，禁 `git add -f`。
