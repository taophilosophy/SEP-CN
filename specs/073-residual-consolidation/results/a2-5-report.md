# A2.5 task_ops 残项收口报告（2026-12-06）

- 任务：073-A2.5（源 070-T034）`task_ops` 残项：create 覆盖 flags、`find_zh_doc` 三级、term `--docs` 定点、错误码映射。
- 依据：`specs/070-full-rust-migration/results/t034-task-ops-core.md` §5 列出的三项残项＋错误码。
- 结论：完成。三项残项全部收口，错误码与 Python 对齐；`cargo test` task 6／terms 3 全绿；e2e 7/7。

## 1 改动

| 残项 | 改动 | 证据 |
| ---- | ---- | ---- |
| create 覆盖 flags | `TaskCommand::Create` 增 12 个 `--spec-*`（audience／purpose／register／basis／delivery／qa／content-type／subject-field／pe-level／risk-level／confidentiality／qualifications），`build_project_spec` 用非空覆盖默认后强制回填 `pe_level`（与 Python `_build_project_spec` 同序同判）；`--from` 作为兼容位接受并忽略（Python 侧解析后亦未使用） | e2e「spec-audience 覆盖生效」「spec-pe-level 与 human 冲突 → 2」「含 --from」 |
| `find_zh_doc` 三级 | 一、二级保持；新增三级：英文标题整词短语、≥2 词、全 SUMMARY 唯一命中才返回（多命中＝歧义返回 None）；标题取自 `baseline/entries.json` 的 `title`（`baseline_title`） | e2e「三级命中 c/other.md」 |
| term `--docs` 定点 | `term_gate(ctx, zh)` 改传 `&[zh]`（原为全库 `&[]`），tr-01／rv-02 两处调用同步；`checks::terms` 的 docs 模式修复“丢弃登记册硬错误”的缺陷——现保留 `hard` 计数并在硬错误时退出 1，定点缺译法只告警（与 Python `check_terms.py --docs` 同判） | 单测 `docs_mode_keeps_registry_hard_errors`／`docs_mode_warns_without_failing` |
| 错误码 | 新增 `TaskError { kind, message }`：`NotFound→1`、`Usage→2`、`Precondition→3`、`Internal→3`；对外 10 个 task 命令改 `TaskResult<T>`，lib.rs 按 `e.exit_code()` 映射 | e2e「show 不存在 → 1」「kind 非法 → 2」「已存在 → 3」 |

## 2 对拍与验证

| 项 | 命令 | 结果 |
| ---- | ---- | ---- |
| task_plan 决策 | `python specs/073.../bin/a2_5_plan_parity.py` | ORDER 19／STEPS 56／expected_prev 56 逐项全等 |
| 序列化字节 | 同上 | 1,279 vs 1,279，逐字节相等，无末换行 |
| e2e | `python specs/073.../bin/a2_5_e2e.py` | 7/7 通过（临时树，不触碰生产任务账） |
| Rust 单测 | `cargo test --locked --lib task::` | 6 passed |
| 术语定点单测 | `cargo test --locked --lib checks::terms` | 3 passed |

## 3 影响面

- `sep task create` 新增 12 个可选参数，旧调用参数面不变；`--from` 接受但无效果（与 Python 行为一致）。
- `term_gate` 由全库扫改定点扫：tr-01／rv-02 的术语门耗时下降，判据口径与 Python 对齐（登记册硬错误仍拦）。
- 错误码变化：此前所有 task 错误统一 3，现在 1／2／3 分档；依赖退出码的脚本（若按 Python 语义编写）行为更一致。

## 4 未做

- 未删 `tools/task_ops.py`（A3.2 统一退役）。
- 未改 `rules/04` 状态机判据与 gate 内容（只改调用参数与错误分类）。
