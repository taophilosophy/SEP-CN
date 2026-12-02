# 070 T033：drift_scan 迁 Rust（2026-12-02）

- 范围：`tools/drift_scan.py` → `sep drift-scan [--limit N] [--only slug...] [--channels 64] [--report]`。
- 实现：`sep-core/src/drift_scan.rs`；复用 `http::get`，rayon 并发，64 路默认。

## 1 联网单件对拍

```text
python tools/drift_scan.py --only action
sep --json --root . drift-scan --only action
```

| 字段 | Python | Rust | 相等 |
| ---- | ----: | ----: | ---- |
| scope | main index.html vs files[].sha256 原始钉 | 同 | 是 |
| channels | 64 | 64 | 是 |
| total | 1 | 1 | 是 |
| unchanged | 1 | 1 | 是 |
| failure | 0 | 0 | 是 |
| changed／soft404／http_404／http_error／failures | [] | [] | 是 |
| 退出码 | 0 | 0 | 是 |

全库 1873 件批量扫描未在本轮执行（耗时与上游负载）；`--limit`／`--only`／`--report` 路径已实现，报告落 `specs/001-sep-sync-pipeline/results/drift-scan-<ts>.json`。

## 2 口径

- 取 `files[kind=main].sha256` 为钉；`source_url` 含 `/archives/` 的撤稿/归档件跳过。
- 200：先判软 404（`<title>Document Not Found|Update Your Link`），再比 sha；404／其他状态分别归类。
- 输出键序照 Python：`changed`／`soft404`／`http_404`／`http_error` 先计数后被列表覆盖（保留键位），`failure` 计数与 `failures` 列表并存。
- 退出码：total 为 0 或至少一件非 failure 即 0；全 failure 为 1。

## 3 单元测试

`cargo test drift_scan` → **2 passed／0 failed**：软 404 标题识别、200 unchanged／changed、404、500、软 404 分类。

## 4 en_patch_lib 登记

`tools/en_patch_lib.py` 的解析／准入／加载／应用已分别落在：
- `sep-core/src/patch_pool.rs`：`parse_patch`／`load`／`apply`；
- `sep-core/src/yuanwen/patches.rs`：`parse_patch`／`admission`／`probe_key`／`load`／`apply`／`check`。

故 `en_patch_lib` 登记为 **ported**，不另立重复模块；删除 Python 版随 T041。
