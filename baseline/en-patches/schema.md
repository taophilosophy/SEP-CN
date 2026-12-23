# 补丁池记录 schema（`sep-cn-en-patches-dir/1`）

- 日期：2026-12-05（T096）；依据：ADR-0062／ADR-0085／FR-33／V25
- 载体：正本 `baseline/en-patches/<id>.patch`（一补丁一文件）；`INDEX.json` 为生成物（禁手改）。
- **不以 TBX 承载**（FR-33）：补丁是变更操作记录，TBX 无语义位置。

## 1 字段（INDEX.json，schema=`sep-cn-en-patches-dir/1`）

| 字段 | 类型 | 必填 | 约束 |
| ---- | ---- | ---- | ---- |
| `schema` | string | 是 | 固定 `sep-cn-en-patches-dir/1` |
| `generated_at` | string | 是 | UTC ISO-8601；派生件可重生成 |
| `note` | string | 是 | “生成物，禁手改；正本为同目录 *.patch” |
| `count` | int | 是 | 必须等于 `patches` 数组长度与 `*.patch` 文件数 |
| `patches[].id` | string | 是 | `P-NNN`，**稳定 ID**，追加不复用 |
| `patches[].slug` | string | 是 | 词条 slug，用于与 `en/<letter>/<slug>.md` 双向解析 |
| `patches[].file` | string | 是 | 被补丁的原始 HTML 路径 |
| `patches[].expect` | int | 是 | 命中次数硬校验值（转换时失配即失败） |
| `patches[].category` | string | 是 | 类别（如“格式层（空格）”） |
| `patches[].source` | string | 是 | 勘误表节位（如 `en-errata.md §九 格式层`） |
| `patches[].origin` | string | 是 | 来源分类（`upstream-typo` 等，ADR-0085） |
| `patches[].patch` | string | 是 | 相对仓库根的补丁路径 |
| `patches[].sha256` | string | 是 | 补丁文件字节哈希（64 位小写十六进制） |

## 2 校验（V25）

1. `count`＝`patches` 长度＝`baseline/en-patches/*.patch` 文件数；
2. `id` 唯一，且与文件名 `<id>.patch` 一致；
3. 每条 `sha256` 与文件字节复算一致；
4. 每条 `slug` 能在 `en/` 解析到唯一 `<slug>.md`（双向链接：schemadoc ← slug → 词条）。
- 现行校验器：`sep check en-patches --strict`（含命中／准入／INDEX／公共性）；本 schema 不改判据，只固定字段与 ID 规则。

## 3 变更程序

新增补丁：先落 `<P-NNN>.patch` 与勘误表条目，再重生成 `INDEX.json`；ID 递增、不复用。schema 字段变更须 bump 版本并同步检查器。
