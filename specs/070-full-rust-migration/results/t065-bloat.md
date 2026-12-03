# T065 cargo-bloat 基线（2026-12-03）

- 工具：`cargo-bloat 0.12.1`（用户级安装，非运行时依赖）
- 命令：`cargo bloat --release --locked --bin sep --crates -n 20`
- 说明：cargo-bloat 构建带 debuginfo，`.text` 与文件体积略高于 strip 后的 release 二进制；本表用于相对占比基线，不替代发布件体积。

## 结果

| 占比（文件） | 占比（.text） | 体积 | crate |
| ----: | ----: | ----: | ---- |
| 44.3% | 53.1% | 3.8 MiB | `sep_core` |
| 11.9% | 14.2% | 1.0 MiB | `std` |
| 4.2% | 5.0% | 369.8 KiB | `rustls` |
| 3.5% | 4.2% | 308.5 KiB | `regex_automata` |
| 2.5% | 3.0% | 222.7 KiB | `clap_builder` |
| 2.0% | 2.4% | 175.7 KiB | `regex_syntax` |
| 1.6% | 1.9% | 138.8 KiB | `aho_corasick` |
| 1.4% | 1.7% | 126.3 KiB | `ureq` |
| 1.3% | 1.6% | 113.8 KiB | `ring` |
| 1.3% | 1.5% | 112.1 KiB | `rayon_core` |

合计：`.text` 7.2 MiB，文件 8.6 MiB（cargo-bloat 构建口径）。

## 结论与预算

- 发布件（strip）实测 8,999,424 B（8.58 MiB），在 10 MB 预算内。
- 主要体积来自 `sep_core` 自身（44.3%）与 `std`（11.9%）；依赖侧以 `rustls`、regex 族、`clap` 为主。
- 后续若需压体积，优先评估 `rustls` 特性、regex 族合并与 `clap` 特性裁剪；不得以牺牲测试／门禁为代价。
