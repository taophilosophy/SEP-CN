# T100 无库路径验证

- 日期：2026-12-05
- 判据：零数据库依赖下可出全部一级判据。
- 实测：`cd sep-core && cargo tree --locked | grep -iE 'duckdb|sqlite|postgres|mysql|lmdb|rusqlite'` → **0 命中**（无任何数据库 crate）。
- 一级判据承载：
  - 1.1 目录四方：`sep check catalog-network --gate`（Rust 直接重建＋钉存 SHA 比对）；
  - 1.2 HTML 重建：`sep check fidelity --gate`（逐件 SHA-256）；
  - 补丁池：`sep check en-patches --strict`；勘误账：`sep divergence verify`；
  - 登记表：`sep termbase check`／`check-md`（TBX 与 MD 字节比对）。
- 结论：依赖清单中的数据库项为 0；本项只证明“无库可完整验收”，不声称已实现 Merkle（T102 另项）。
