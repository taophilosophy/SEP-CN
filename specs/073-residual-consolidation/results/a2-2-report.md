# A2.2 抓取与目录零件收口报告（2026-12-06）

- 任务：073-A2.2（源 070-T031）`fetch`／`fetch_all` partial 收口；apply-add 实跑验收；drift `--assembly`；删 Python。
- 结论：完成可验证部分。`fetch --all` 的 `--dry-run`／`--resume` 与 Python 逐字段全等；`fetch drift --latest --assembly` 与 Python 全等；apply-add 临时树演练 6/6。删除 11 件 `ported` Python 工具归 A3.2 统一执行。

## 1 fetch／fetch_all 对拍

| 用例 | Python | Rust | 结果 |
| ---- | ---- | ---- | ---- |
| `fetch_all --dry-run` | total 1873／resume_skip 0／would_fetch 1873／config B | 同 | 全等 |
| `fetch_all --dry-run --resume` | total 0／resume_skip 1873／would_fetch 0 | 同 | 全等 |

- `tools/fetch_all.py` 的 CLI 参数（`--config`／`--limit`／`--only`／`--resume`／`--no-convert`／`--dry-run`）在 `sep fetch --all` 全部有对应。
- `tools/fetch.py` 是无 CLI 的函数库（退避重试、逐请求留痕、白名单拒绝留痕），能力由 `http.rs`／`fetch.rs` 承接；`fetch_catalog.py`／`fetch_entry.py`／`fetch_audit.py` 已 `ported`。

## 2 drift `--assembly`

`sep fetch drift --latest --assembly` 与 `python tools/catalog_drift.py --latest --assembly` 对拍：

| 项 | Python | Rust |
| ---- | ---- | ---- |
| assembly.ok | true | true |
| residual_count | 194 | 194 |
| sha_rebuilt | `8ce1263e…` | `8ce1263e…` |
| sha_snapshot | `8ce1263e…` | `8ce1263e…` |
| changed | false | false |
| snapshot | `20261128T014744Z-contents.html` | 同 |

## 3 apply-add 实跑（临时树演练）

`bin/a2_2_apply_add_drill.py`：复制生产 `zh/SUMMARY.md`，最小 baseline（测试 slug），跑 `sep catalog summary-add`。

| 断言 | 结果 |
| ---- | ---- |
| 首次成功（exit 0） | 通过 |
| SUMMARY 新行 `* [申请演练 Apply Add Drill (Jane Doe)](z/zz-apply-add.md)`、追加末尾 | 通过 |
| stub 仅 H1、文字与 SUMMARY 一致 | 通过 |
| baseline `zh_doc` 回填 | 通过 |
| envelope 报 `convert_ok` | 通过（临时树无 html 包 → false，属预期） |
| 二次运行拒绝（目标已存在，exit 3） | 通过 |

说明：`display_authors` 将 `Doe, Jane` 显示为 `Jane Doe`（与 Python 一致）；真实树有完整包时 `convert_ok=true`。

## 4 删除清单（交 A3.2）

T031 的 11 件：`fetch.py`、`fetch_all.py`、`fetch_catalog.py`、`fetch_entry.py`、`fetch_audit.py`、`catalog_drift.py`、`check_catalog_network.py`、`rebuild_catalog.py`、`spec_index.py`、`summary_sync.py`、`sync_official_snapshot.py`（状态：2 partial＋9 ported；parity 已过，统一 `git rm`）。
