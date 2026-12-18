# A5.2 证据：catalog `bundle` 正本＋`bundles.json` 投影

> **2026-12-18 复核整改**：后续上游同步（`6d619c843`、`56eedadd5` 等）新增/变更条目后未重建 bundle，`sep catalog bundle --check` 曾红 `changed=[pseudo-scotus, social-procedures, understanding]`；已执行 `sep catalog bundle --write` 重建，实测 `checked=1876`、`changed=[]`、`missing_package=[]`，`baseline/catalog.json` 1,876 项全部含 `bundle`、`baseline/bundles.json` 1,876 个 bundle，Rust 测试 `a_group_evidence.rs` 守护投影一致。涉及上游条目已联网复核（SEP `pseudo-scotus` 页面 HTTP 200，First published Thu Dec 10, 2026）。

- 日期：2026-12-05
- 范围：`baseline/catalog.json` 增 `bundle`（包内文件名＋sha256 有序清单）；自动生成 `baseline/bundles.json` 只读投影
- 状态：完成（A5.2）

## 实现

- `sep-core/src/catalog_bundle.rs`；命令 `sep catalog bundle`：
  - 默认干跑；`--check` 比对现有 bundle 与盘面（差异退出 1）；`--write` 全量写回（须全量，不可与 `--slug` 连用）。
  - 扫描 `html/<slug>/` 递归全部文件，按相对路径排序，逐件 SHA-256。
  - 正本：`baseline/catalog.json` 每项 `bundle: [{file, sha256}]`。
  - 投影：`baseline/bundles.json` 由正本重放生成，含 `source`、`catalog_fetched_at`、`bundles`；无时间戳，保证可重生成字节一致。

## 试金石

```bash
./sep-core/target/debug/sep.exe catalog bundle --check \
  --slug abduction --slug goedel --slug set-theory --json
```

三件（单 supplement／多 supplement／shared）均被检出：`changed=[abduction, goedel, set-theory]`，`missing_package=[]`。

## 全量落账与一致性

```text
$ sep catalog bundle --write --json
checked=1873  changed=1873  missing_package=0  write=true

$ sep catalog bundle --check --json
checked=1873  changed=0  missing_package=0
```

- `baseline/catalog.json`：1,873 项全部带 `bundle`；无包缺失。
- `baseline/bundles.json`：1,873 个 bundle；`abduction` 示例含 `index.html`、`peirce.html`。
- 二次 `--write` 后 `sha256sum -c`：`baseline/catalog.json`、`baseline/bundles.json` 均 OK（正本与投影可重生成、空 diff）。

## G1–G5 对账

```bash
./sep-core/target/debug/sep.exe check catalog-network --gate --json
```

结果：`exit 0`、`ok=true`；G1 两个快照 sha 重建全等、G2 重放一致、G3/G4/G5 均 ok，`account_mismatch=[]`、`duplicates=[]`。

## 备注

- `bundle` 只增不改旧字段语义；别名／占位母行无包时 bundle 为空数组。
- 投影不手改；若需更新，只重跑 `sep catalog bundle --write`。
