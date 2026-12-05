# T090 proptest 与 T099／T102／T103 Merkle

- 日期：2026-12-06（073-B4 代码批）
- 实现：`sep-core/tests/proptest_termbase.rs`、`sep-core/src/merkle.rs`、`sep-core/tests/proptest_merkle.rs`；`sep-core/Cargo.toml` 增 dev-dependency `proptest = "1"`。

## T090 性质测试（NFR-17）

| 类 | 测试 | 例数 | 结果 |
| ---- | ---- | ----: | ---- |
| 折叠 | `fold_converges`（三口径两轮收敛） | 10,000 | 通过 |
| 序列化 | `serialization_deterministic`（同输入两序列化字节一致） | 10,000 | 通过 |
| 往返 | `serialize_parse_roundtrip`（序列化→解析→再序列化字节一致） | 10,000 | 通过 |
| 边界回归 | `known_non_idempotent_quote_case_converges` | 1 | 通过 |

**发现的口径边界**（非 Rust 独有）：`norm_key_quote("ẚ")` 首轮为 `aʾ`、次轮为 `a'`——U+1E9A 经 NFD 分解为 `a`＋U+02BE（组合类 0 的修饰符，首轮不被引号折叠），次轮才归为 ASCII 撇号。Python `tools/register_lib.py::norm_key_quote` 行为完全相同（实测 `aʾ`→`a'`），故 **Rust 与 Python 口径一致（FR-04 保持）**，折叠为两轮收敛而非一步幂等；该反例已写入显式回归测试。未擅自改折叠语义（判定权在 rules/03，改动会影响登记册比对）。

**金样本（NFR-18）**：TBX 序列化以 `termbase check --idempotent` 与 `termbase render --check` 的 SHA-256 为准；任何输出变化须显式接受，无独立金样本文件新增。

运行：`cargo test --test proptest_termbase` → 4 passed，12.22 s。

## T099／T102 Merkle manifest（FR-34，无数据库）

- CLI：`sep merkle build --dir <相对路径> [--dir …] [--form tree|flat|set] [--out <相对路径>]`；`sep merkle verify --manifest <相对路径>`。
- 固定规则：路径仓库相对、`/` 分隔、UTF-8 字节序；叶＝sha256(文件字节)；父＝sha256(左‖右)（定长 32 字节）；奇节点提升并记 `promoted`；64 KiB 流式读取；按文件 rayon 并行、结果按路径归并；无 DB 依赖。
- 三形态：`tree`（完整树）、`flat`（扁平清单根）、`set`（集合摘要，`path\tsha`）。
- 实跑（`baseline/termbase/`，10 文件）：`root=c71d54bd3f020a9d6d7204d1e24db8a33f5d763c1fb4b8a13bb96bd725e930d3`；`verify` → `root_ok=true`、`first_diff=null`。
- 定位用例：临时目录两文件，改 `b.txt` 后 `verify` → `root_ok=false`、`first_diff=state/tmp/merkle-demo/b.txt`（与人工定位一致）。
- 边界：manifest 是派生件可重算，不作判据本身；`--out` 拒绝 `..` 与越出仓库根。

## T103 Merkle 规则测试（NFR-21）

| 类 | 测试 | 例数 | 结果 |
| ---- | ---- | ----: | ---- |
| 排序 | `order_insensitive`（输入反序后排序与根不变） | 10,000 | 通过 |
| 配对 | `pair_hash`（两叶根＝sha256(左‖右)） | 10,000 | 通过 |
| 奇节点 | `odd_node_promoted`（三叶：`promoted=[c]`、根＝sha256(sha256(a‖b)‖c)） | 10,000 | 通过 |

运行：`cargo test --test proptest_merkle` → 3 passed，3.97 s。

全量耗时实测（html／en，约 3 GB、34 万文件，本机 4 逻辑核）：见 `results/m8/t103-full-timing.txt`（NFR-21 只记录，不设阈值；任务书目标 ≤120 s 为 8 核场景，本机核数不同）。
