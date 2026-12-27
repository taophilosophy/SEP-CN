# K2 覆盖率升门记录（2026-12-27）

- 任务：073-K2（085 承接）“行覆盖升门：本地与 CI 均 ≥80%，再按 `specs/080` §4 连续两次 CI 绿后上调 `.github/workflows/rust.yml` 的 `--fail-under-lines`（升门前 70，2026-12-25 由 60 上调）”。
- 验收：`cargo llvm-cov` 本地与 CI 实测均 ≥80%；按 `specs/080` §4 连续两次 CI 绿后升门；新增测试须有效断言（非“调用即通过”）。
- 口径：`cargo llvm-cov --locked --summary-only`（`--locked`，未加 `--ignore`／排除文件／`cfg` 裁剪；新增测试代码计入分母，与既有口径一致）。

## 1 基线与补测结果

| 模块 | 补测前行覆盖（行／未覆盖） | 补测后行覆盖（行／未覆盖） | 新增测试 |
| ---- | ---- | ---- | ---- |
| `assembly/article_ledger_extract.rs` | 21.86%（1,633／1,276） | **75.83%**（1,870／452） | +15 例（`k2_misc_text_helpers` 等 15 个，含 helper／bib／`extract` 综合样本） |
| `checks/catalog.rs` | 41.84%（772／449） | **91.35%**（959／83） | +8 例（G1–G5 合成夹具、`parse_contents`、`english_title`／`build_en_summary` 等） |
| `checks/en_source.rs` | 38.82%（662／405） | **91.79%**（865／71） | +4 例（`classify`／`entry_target`／`check_*`／`run` 等） |
| `checks/v2.rs` | 61.24%（970／376） | **94.16%**（1,165／68） | +4 例（`score`／`score_file`／`check_archive`／`check_t175`／`check_tbx_sample`／`run`） |
| `rebuild_catalog.rs` | 53.70%（622／288） | **88.35%**（721／84） | +5 例（`check_paths`／`build`／`build_catalog_ledger` 夹具流、`enc`／`resolve`） |
| `termbase/render.rs` | 38.19%（254／157） | **94.13%**（341／20） | +3 例（kind helpers、人物行渲染、`render`／`check-md` 文件流与错误分支） |

- 本地总计：**77.30%**（70,194 行／未覆盖 15,932）→ **80.67%**（71,202 行／未覆盖 13,760），+3.37pt；新增测试全部通过（`cargo test --locked` 全绿），`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 0 告警，`cargo fmt --check` 0，`sep check --all` 30／30。
- CI 实测（commit `08affbda`，run `52114625350`，coverage job `161145275097`，门 70）：**80.48%**（71,202 行／未覆盖 13,897）——与本地差 0.19pt（平台口径见 `specs/080-coverage-backfill/results/platform-note.md`）。
- 上一 CI 实测：77.11%（run `52078708466`，coverage job `161030071387`）。

## 2 升门过程（`specs/080` §4 留痕）

1. 补测批次已推（`08affbda`）：CI（门 70）全绿，coverage 80.48%——**第 1 次连续绿**（run `52114625350`，coverage job `161145275097`）。
2. 记录落盘提交（`e0feee24`）：再次触发 CI（门 70）全绿（run `52118648580`，所有 workflow success）——**第 2 次连续绿**。
3. 升门提交（2026-12-27，`eee82495`）：`.github/workflows/rust.yml` 的 `--fail-under-lines` 由 70 改为 **80**，同时更新步骤名与注释（记实测数字 80.48%、日期 2026-12-27、两次绿 run 号）；同批落盘：`tasks.md` rev 89（K2 勾选，计数 **124／78／46**）、任务书 rev 40、`spec.md` rev 6、`specs/080` 状态行、本记录、`execution-log/2026-12-27.md`。CI 全绿（Rust 内核 run `52122954763`，coverage job success，门 80 下 TOTAL 行覆盖 80.48%；其余 workflow 均 success）——**门限 80 生效并验证通过**。

## 3 范围与边界

- 只新增 `#[cfg(test)]` 测试，不改生产语义；未触碰 `html/`／`en/`／`zh/`／`baseline/`。
- 无 `#[ignore]`、无 `cfg` 排除、无 `--ignore-filename-regex` 统计口径把戏；无删除既有测试。
- 每例均含实质断言（不变量／格式／错误分支／契约值）；未为覆盖率放宽生产断言。
