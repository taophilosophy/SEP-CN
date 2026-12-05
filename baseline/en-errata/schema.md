# 勘误表记录 schema（`sep-cn-en-errata/1`）

- 日期：2026-12-05（T096）；依据：ADR-0062／ADR-0076／FR-33／V25
- 载体：人读正本 `baseline/en-errata/en-errata.md`（只追加，不追溯改写）；机读派生 `manifest.json`（禁手改，可重生成）。
- **不以 TBX 承载**（FR-33）：勘误属记录管理对象（ISO 15489-1），不是术语数据。

## 1 字段

| 字段 | 类型 | 必填 | 约束 |
| ---- | ---- | ---- | ---- |
| `errata_id` | string | 是 | `E-`＋`sha256(slug\|section\|line\|原文)[:8]` 小写；存量派生，新增起在表中显式登记 |
| `slug` | string | 是 | 词条 slug；与 `en/<letter>/<slug>.md` 双向解析 |
| `section` | string | 是 | 勘误表节号（如 `§九`、`§十二`） |
| `line` | int | 是 | 表内数据行号（1 起） |
| `原文` | string | 是 | 上游原串，照录不改写 |
| `参考读法` | string | 否 | 中文译文采用的读法或译注指向 |
| `处置` | string | 是 | 文字层（译注／不改）／格式层（转补丁 `P-NNN`） |
| `依据` | string | 是 | 凭证串或参考来源 |
| `登记日` | string | 是 | `YYYY-MM-DD` |

## 2 manifest（`sep-cn-en-errata/1`）

```json
{
  "schema": "sep-cn-en-errata/1",
  "source": "baseline/en-errata/en-errata.md",
  "source_sha256": "<64 hex>",
  "count": 0,
  "entries": [
    {"errata_id": "E-xxxxxxxx", "slug": "", "section": "§九", "line": 12,
     "row_sha256": "<64 hex>", "patch_id": null}
  ]
}
```

- `entries` 一行一条数据行；`count`＝`entries` 长度；`source_sha256` 为生成时正本哈希（用于判定 manifest 是否过期）。
- 格式层条目如有对应补丁，`patch_id` 填 `P-NNN`，与 `baseline/en-patches/INDEX.json` 互链。
- 可重生成：解析正本所有 `^| ` 数据行（跳表头与分隔行），按节分组；派生 id 与 `row_sha256` 确定性计算。
- **manifest 行数＝数据行数**（V25 的“行数＝文件数”在勘误侧按“一行一条登记”解释）。

## 3 校验（V25）

1. `errata_id` 唯一且可正向（行→id）与反向（id→行）解析；
2. `source_sha256` 与正本当前字节一致，否则 manifest 过期须重生成；
3. 每条 `slug` 能在 `en/` 解析到唯一词条；
4. `patch_id` 非空时必须存在于 `en-patches/INDEX.json`。

## 4 变更程序

新增勘误：先改 `en-errata.md`（只追加），再重生成 manifest；存量行 id 由派生规则稳定，不因重生成而变。schema 字段变更须 bump 版本并同步检查器。
