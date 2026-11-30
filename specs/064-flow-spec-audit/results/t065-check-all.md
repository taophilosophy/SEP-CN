# T065 `sep check --all` 并行编排与基准

- 日期：2026-11-30
- 实现：`sep-core/src/checks/all.rs`；命令 `sep check --all [--full]`
- 范围：`check` 家族八门（doc-size／junk／quotes／stages／catalog／pairs／summary／taskfile）；`clean` 是清理动词且会全盘遍历工具缓存（`.mimosa` 90 万文件），不并入本编排

## 线程模型

| 项 | 决定 |
| ---- | ---- |
| 编排层 | rayon 索引并行（八门互不依赖、只读同一工作树） |
| 判据内层 | 文件级／闸门级 rayon（pairs、doc-size、quotes、junk、summary、taskfile、catalog G1–G5、stages 事件文件） |
| I/O 型 | tokio multi-thread 留给 R5 抓取（网络请求），本批不涉及网络 |
| 确定性 | `par_iter().map(..).collect()` 保持输入序；报告再按固定键排序；线程完成顺序不影响 JSON |
| 上界 | rayon 默认线程池（逻辑 CPU 数）；无队列堆积、无写盘 |
| 失败语义 | 各门独立执行并全部收集；任一非零 → 总退出码 1（违例）／3（数据错误优先）；`E_CHECK_FAILED` 列出失败门 |
| 回退 | 逐门 Python 命令仍可单跑；`check --all` 不替代门禁清单 |

配套优化（T062 遗留）：`pairs` 的固定正则改 `LazyLock` 预编译、圈号改哈希表、en 书目每文件只取一次、状态别名表只读一次；文件级并行后本机实测 35.7s → 2.2s（轻载时）。

## 基准方法

- 固定平台：本机 Windows（`nt-win32`），9 轮＋1 轮预热，Rust 与 Python 交替执行以抵消机器 I/O 波动。
- 固定输入：HEAD `3929dcf`；工作树含本任务改动（基准脚本记录 HEAD，未提交改动不改变被检文件集）。
- Python 基线：同一八门的纯 Python 实现，`ThreadPoolExecutor(max_workers=4)`（与 `check_all.py` 编排一致），不含编排进程自身内存。
- 峰值内存：Rust 取 `sep` 进程 `PeakWorkingSetSize`；Python 取同时存活的各门禁子进程峰值之和。
- 数据：`specs/064-flow-spec-audit/results/t065-bench.json`；脚本 `tools/bench_check_all.py`（可复跑）。

## 结果

| 指标 | Rust `sep check --all` | Python 等效八门 | 比值（Python／Rust） |
| ---- | ---- | ---- | ---- |
| 墙钟 P50 | 8111.9 ms | 16463.6 ms | **2.03×** |
| 墙钟 P95 | 9758.0 ms | 18910.3 ms | **1.94×** |
| 峰值内存 | 234.24 MB | 350.30 MB | **1.50×**（Rust 更低） |

同轮次内 Rust 最小值 7059.7 ms、最大值 9808.8 ms；Python 最小值 12160.9 ms、最大值 19809.8 ms。

## 裁定与限制

1. **不预设 30 s**：任务书明确不设绝对秒数门；本次仅登记固定平台比值，未把墙钟写进 CI 门禁。
2. **环境波动**：同日较早一次基准 Python 基线 P50 为 8.2 s、本轮为 16.5 s（机器 I/O 负载变化）。因此只采信同轮交替的比值，不跨轮比较绝对秒数。
3. **clean 未纳入**：其全盘遍历 `.mimosa`（约 90 万文件）使单次 1–4 分钟，且不属于 `check` 家族；`clean` 自身已做顶层分支并行与 tracked 目录集 O(1) 判定。
4. **未迁移门禁不在基线**：术语、学术规范、六轴等仍走 Python，待 R6／R7 迁移后并入 `check --all`。

## 验证

```text
python -m unittest tools.tests.test_rust_parity → 9 tests OK（全部 parity）
cargo test → 18 passed
cargo clippy --all-targets -- -D warnings -D unsafe_code → 通过
python tools/check_all.py --quiet → 待收工复跑
```
