# 069 T046 CI 现状清点（2026-12-05）

只读清点，不改文件；改动由 T047–T050 执行。

| 工作流 | 现状（2026-12-05） | 与 TBX 切换的关系 | 本 WP 处置 |
| ---- | ---- | ---- | ---- |
| `checks.yml` | **矩阵模式**：`plan` 作业构建 `sep` 并上传 `sep-bin`；矩阵作业下载后以 `state/sep` 跑已迁门，`unittest` 仍 Python。门禁清单唯一事实源为 `sep check --list-gates --json`（ADR-0061／0107）。**2026-12-02 之前“checks.yml 无 Rust”的描述已过时** | 26 门中不含 parity；parity 不进矩阵（FR-24） | 不改 |
| `rust.yml` | build 矩阵（ubuntu／windows）：fmt→build→test→catalog-network→clippy→doc；ubuntu 另跑 `cargo deny`。无 termbase 作业 | 切换后的 TBX 校验与 parity 无 CI 面 | **T047 增 `termbase` 作业**（含 TBX 缺失显式 skip） |
| `format.yml` | PR 只读 markdownlint；手动三工具开 PR。禁改区 git pathspec 排除 `shu-yu-biao.md`／`ren-ming-biao.md`（约 96 行）与 `en/`、`yuanwen/`、`SUMMARY.md`、夹具、站点产物 | 两 MD 不得被格式化改写 | **T049 注释补充**（生成物，手改由 parity 拦） |
| `uv-shadow.yml` | **已删除**（ADR-0107，2026-12-02；与 checks.yml 重复跑 check_all） | 无 | T049 标“不适用（对象已删）”，不恢复 |
| `codeql.yml` | 语言矩阵含 python；Rust 支持未核证 | 去 Python 归 T069／A3.4 | 不改 |
| `catalog-drift.yml` | 每日三次；已全切 `sep`（fetch catalog／fetch drift／check catalog-network／detect-updates），工作流内无 Python | G10 试金石命令与 T047 相同 | 不改 |
| `en-roundtrip.yml` | 2026-12-03 起全线 `sep`（divergence／fidelity／en-patches／assemble／roundtrip-drift），无 Python | G11／G13 命令来源 | 不改 |
| `rules/05/ci-workflows.md` | 作业表已有 checks／rust／format／codeql 等行；`rust.yml` 行未含 termbase | 文档与工作流须一致 | **T050 补 termbase 作业说明** |

## 改动清单（T047–T050）

1. `rust.yml`：新增 `termbase` 作业（release 构建 → TBX 入库探测 → `check --idempotent` → `check-md` → G10／G11／G13）。
2. `format.yml`：仅注释一行，排除逻辑不变。
3. `tools/check_all.py`：`OPTIONAL` 增 terms／persons parity 两项（`rust=True`），无二进制显式 skip。
4. `rules/05/ci-workflows.md`：`rust.yml` 行补 termbase 作业说明。
5. `uv-shadow.yml`：不重建、不新增。
