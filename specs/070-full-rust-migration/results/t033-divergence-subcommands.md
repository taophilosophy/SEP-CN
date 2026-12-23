# 070 T033：divergence list／register／unregister 迁 Rust（2026-12-02）

- 范围：`tools/divergence.py` 的 `list`／`register`／`unregister` → `sep check divergence list|register|unregister`。
- `verify` 已在 `results/t033-divergence.md` 收口；本轮补三个登记面。

## 1 list 对拍

```text
python tools/divergence.py list
sep --json --root . check divergence list
```

| 字段 | Python | Rust | 相等 |
| ---- | ---- | ---- | ---- |
| schema | sep-cn-divergences/1 | 同 | 是 |
| updated_at | 2026-11-16T07:24:23Z | 同 | 是 |
| count | 0 | 0 | 是 |
| divergences | [] | [] | 是 |

## 2 register 口径

- 从 `baseline/entries.json` 取 `path → (slug, 原始钉, bytes)`；本地文件 SHA-256 必须**不等于**钉，否则拒绝“无需登记”。
- 已在账路径拒绝重复登记；`--commit` 缺省时取该路径最新提交，`--commit` 给定则解析该提交。
- `find_base_commit`：沿 `git log -- <path>` 从新到旧找 `git show <commit>:<path>` 的 SHA-256 == 原始钉。
- 条目字段与顺序照 Python：slug／path／upstream_sha256／local_sha256／bytes／commit／subject／base_commit／reason／registered_at。
- 写回 `baseline/en-errata/divergences.json`：`schema`／`updated_at` 更新，indent 2、无末换行（与 `write_json_verified` 同）。
- 真实仓库未执行成功登记（会改 tracked 账目）；测试覆盖“不在台账”拒绝路径。

## 3 unregister 口径

- 移除 `divergences[]` 命中项，补 `unregistered_at`／`unregister_reason`，推入 `tombstones[]`；账目文件同格式写回。
- 临时夹具验证：list 1 → unregister → divergences 空、tombstones 1、原因保留。

## 4 单元测试

`cargo test divergence` → **19 passed／0 failed**（verify 17＋list/unregister 往返、register 未知路径拒绝）。

## 5 余项（T033）

`patch`（原始→本地 unified diff）与 `carry`（三方合并、快照归档、钉前移、账目更新）。
