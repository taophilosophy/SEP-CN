# 073-A5.5 `compare` supplement-changed 与三用例

- 日期：2026-12-06
- 基点：验证树 `9d0d3fdd8`＋本改动（`lib.rs` 的 task 修复与 `compare.rs` 的 A5.5；`citation_overlap` 用占位保持 match 穷尽）
- 实现：`sep-core/src/compare.rs`（`compare_bundle`）、`sep-core/src/lib.rs`（`Compare --bundle`）
- 单测：`cargo test -p sep-core --lib compare::tests` → 5 passed（含新增 `bundle_detects_supplement_change_shared_and_added`）

## 1 行为

- `sep compare <slug> --html <主件> --bundle <新包目录>`：主件 sha 与 `files[].sha256` 一致时，按 `entries.files` 中 `kind=supplement` 的条目逐件比 sha256。
- 输出新增 `changed_kind`（`main`／`supplement`）与 `supplement_changes[]`（`path`／`status`＝changed／missing／added／`old_sha256`／`new_sha256`）。
- 仅补充变：`changed=true`、`changed_kind=supplement`、`main_unchanged=true`，退出码 1。
- shared 两件（`goedel/incompleteness-hilbert.html`、`set-theory/basic-set-theory.html`）按**归属包**判定：`goedel`／`set-theory` 报，引用包不报，也不把 shared 文件误记为 added（ADR-0112 裁定 A）。
- `added` 只收 bundle 目录出现而 `entries.files` 未登记的 html（排除 `index.html`）；`notes.html` 不属独立 supplement 原子。
- `--bundle` 目录不存在 → 错误值、退出码 2；多 slug 时忽略 `--bundle`（与 `--html` 同规则）。

## 2 三用例＋shared 反例（实跑）

夹具：`%TEMP%/a55-cases`；`baseline/entries.json` 三条（`case`、`goedel`、`goedel-incompleteness`），原始件 sha 由 `sha256sum` 钉入。

| 用例 | 命令（cwd＝夹具根） | 结果 |
| ---- | ---- | ---- |
| 主文变＋补充变 | `sep compare case --html bundles/case-a/index.html --bundle bundles/case-a` | `changed=true`，`changed_kind=main`；`supplement_changes=[html/case/sup.html status=changed a2039242→cc3ad248]`；退出码 1 |
| 仅补充变 | `sep compare case --html html/case/index.html --bundle bundles/case-b` | `changed=true`，`changed_kind=supplement`，`main_unchanged=true`；`sup.html changed`；退出码 1 |
| 仅共享件变（归属包） | `sep compare goedel --html html/goedel/index.html --bundle bundles/goedel` | `changed=true`，`changed_kind=supplement`，`main_unchanged=true`；`incompleteness-hilbert.html changed 365a223c→cd49ac06`；退出码 1 |
| 共享件变（引用包，反例） | `sep compare goedel-incompleteness --html html/goedel-incompleteness/index.html --bundle bundles/ref` | `changed=false`；shared 文件不建账、不误报 added；退出码 0 |

## 3 复算

```bash
# 单测
cargo test -p sep-core --lib compare::tests

# 夹具（微型 HTML，无外网依赖）；四个用例依次：
sep compare case --html bundles/case-a/index.html --bundle bundles/case-a --json
sep compare case --html html/case/index.html --bundle bundles/case-b --json
sep compare goedel --html html/goedel/index.html --bundle bundles/goedel --json
sep compare goedel-incompleteness --html html/goedel-incompleteness/index.html --bundle bundles/ref --json
```

## 4 边界与未做

- 本改动不改变无 `--bundle` 时的原行为（主件一致即“无变更”）。
- 真实上游比对应由抓取器落地新包目录后调用 `--bundle`；本轮按任务书面验要求用夹具验证，未对线上 SEP 发请求。
- 夹具与验证树在系统临时目录，不属仓库产物；`--bundle` 的补充件清单以 `baseline/entries.json` 的 `files[].kind` 为准（与 `catalog.bundle` 同源）。
