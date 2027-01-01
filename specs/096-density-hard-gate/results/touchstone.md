# 096 试金石与门禁结果（2027-01-01）

## 1 三主样本（`sep-core/target/debug/sep.exe --json check density ...`）

| 样本 | dash2 | dash1 | han | units | per_1000 | yige_per_1000 | over |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `zh/a/action.md` | 54 | 9 | 28514 | 30343 | 2.08 | 3.39 | 否 |
| `zh/h/habermas.md` | 47 | 11 | 36450 | 38869 | 1.49 | 1.83 | 否 |
| `zh/i/imprecise-probabilities.md` | 40 | 3 | 16960 | 18880 | 2.28 | 3.81 | 否 |

* `registry_found=true`，`threshold=6.0`（`punct.dash.density`），`yige_threshold=6.0`（`style.yige`），`min_units=500`，退出码 0。

## 2 全量扫描与存量基线

* `sep check density --all --json`：`files_scanned=2423`（排除 5 个生成物与 `zh/qian-yan/`、`zh/guan-yu/`、`zh/fang-fa-lun/`）；`violations=[]`；退出码 0。
* `baseline_suppressed` 2 项（`rules/density-baseline.json` 棘轮）：
  * `zh/a/axiom-choice.md`：`yige_per_1000 = 11.53`（基线 11.53，`style.yige`）。
  * `zh/j/japanese-aesthetics.md`：`dash_per_1000 = 6.21`（基线 6.21，`punct.dash.density`）。
* 未登记基线时同一命令退出 1，报 `E_YIGE_DENSITY` 与 `E_DASH_DENSITY`（本日首次全量运行实证）；基线仅压制既有值，数值上升仍失败。

## 3 单测与反向对照

* `cargo test --locked -p sep-core --lib density`：7 项通过（排除围栏/引块/References、孤立 em dash、N 单位、硬门双错误码、短文本/合规样本、基线棘轮仅压制、`--all` 排除非词条目录）。
* `sep check --list-gates`：含 `density`（`state/sep check density --all`），`jobs`／`gates` 键集一致（单测 `jobs_match_gates_exactly` 通过）。

## 4 门禁

* `cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings -D unsafe_code`、`cargo test --locked -p sep-core`。
* `sep check doc-shape`、`sep check doc-size`、`sep check layout`、`sep check python-zero`、`sep check --all`、CI 矩阵（含新增 density 作业）。
