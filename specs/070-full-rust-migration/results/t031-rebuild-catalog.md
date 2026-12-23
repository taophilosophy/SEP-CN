# T031 `rebuild_catalog` 迁移证据（2026-12-02）

- 范围：`tools/rebuild_catalog.py` → `sep catalog rebuild`（check／build／build-account）
- 快照：`html/_catalog/20261128T014744Z-contents.html`
- 结论：三种模式与 Python **逐字节全等**；T031 余 `summary_sync`。

## 1 `--check` 重放

| 项 | Rust | Python |
| ---- | ---- | ---- |
| equal | true | true |
| sha_rebuilt | `8ce1263ea583134f7198f8058547cd648b277d8fba68161314b6e247bc7ab28a` | 同左 |
| sha_snapshot | 同左 | 同左 |
| residual_used | 194 | 194 |

## 2 `--build` 骨架账／残差池

Rust 与 Python 输出到 `script/tmp/{rust,py}-{skel,resid}.json`：

| 项 | 值 |
| ---- | ---- |
| skeleton 字节 | 53,605，逐字节全等 |
| residual 字节 | 45,601，逐字节全等 |
| exact／residual／fixed_rows／tail | 2518／194／952／77 |

## 3 `--build-account`

`script/tmp/{rust,py}-account.json`：542,310 字节，逐字节全等；items 1873／alias_rows 652／cluster_mothers 187。

## 4 检查

- `cargo test`：68 passed（单元）＋4 passed（golden）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
- 新增单测：事件渲染（`&`／重音实体）、A5 变体谓词。

## 5 下一步

T031 仅余 `summary_sync`（report／apply-add／apply-remove／apply-rename／mu-lu-s-dedupe／migrate-plan）Rust 化。
