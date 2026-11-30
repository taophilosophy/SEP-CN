# T061 `check_catalog_network` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/catalog.rs`；命令 `sep check catalog`
- 范围：G1 装配等值、G2 en-SUMMARY 重放、G3 mu-lu 重放、G4 目录↔SUMMARY 对账、G5 官方基线快照
- 资源：`html4_entities.json`（HTML4 命名实体表，252 项；`enc` 逐字符编码用）

## 验证

```text
python tools/check_catalog_network.py --gate → ok true；五门全绿
sep --json --root . check catalog          → ok true；五门全绿
G1 sha_rebuilt／sha_snapshot／residual_used 与 Python 相等
G2 仅 detail 路径分隔符不同（en\SUMMARY-en.md vs en/SUMMARY-en.md），ok 相等
G3／G4／G5 字段与 Python 相等

python -m unittest tools.tests.test_rust_parity → 8 tests OK（含 catalog）
cargo test → 15 passed
cargo clippy --all-targets -- -D warnings -D unsafe_code → 通过
```

## 实现要点

1. **G1 不解析 HTML**：装配等值只需账⊕骨架⊕池重建行流，再与快照字节 sha256 比对；`enc` 用 HTML4 实体表＋十进制兜底。
2. **旧快照（20261027）** 用独立时点账／骨架／池；最新快照用 baseline 三件套；同内容旧 source 按 issue #58 修法放行。
3. **G2** 从 zh/SUMMARY 纯函数生成 en/SUMMARY-en.md 并逐字节比对；不写回。
4. **G3** 从 `baseline/mulu-map.json` 重放 mu-lu-s.md，含文字跟随 SUMMARY 子断言。
5. **G5** 解析最新 contents.html（HTML4 实体、li／strong／别名行）并与 official-snapshot、catalog 账三方比对。

## 边界

- 只读：不写 baseline、不改 SUMMARY／mu-lu-s、不改 en/。
- 与 Python 的 `detail` 文本不逐字对齐；`ok` 与数值／列表字段为契约。
