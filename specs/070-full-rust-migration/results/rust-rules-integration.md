# T070 Rust 规则合入既有规则与软件工程理论：证据

- 日期：2026-12-04（复核与补证；规则合入提交 `b9cc0e676`，tasks 勾选 `c09d62c83`）
- 范围：`rules/`、`AGENTS.md`、`rules/standards.json`、`sep-core/SUPPLY-CHAIN.md`；不含代码与译文
- 依据：`ren-wu-shu-rust-engineering.md` §3/T070、`rules/08-intent-first.md`、ADR-0039

## 1 归属与单一正文

| 约束 | 唯一正文 | 入口指针／登记 |
| ---- | ---- | ---- |
| 结构（workspace＋lib＋bin）、工具链、依赖、构建、发布、缓存、清理、CI 白名单、脚本分层、标准对标 | `rules/05/rust-engineering.md`（R1.1–R8.x） | `rules/05/index.md`、`rules/README.md` 规则地图 |
| Rust 工程参考方法论（不具约束力） | `rules/reference/engineering-doctrine/11-rust-engineering.md` | `rules/reference/engineering-doctrine/README.md` |
| 标准登记与条款承接 | `rules/standards.json`、`rules/10-standards-clauses.md` §10.9 | `sep check standards`／`standards-table --check` |
| 缓存预算口径（取代 ADR-0104） | `rules/adr/0111-缓存与产物治理.md` | 规则正文引用 |
| 仓库入口与开工收工 | `AGENTS.md` | 本文件与任务书 |

未新增 `rules/12`；未复制同一约束的第二份正文（`rules/05/rust-engineering.md` 为唯一正文，其余文件均链接）。

## 2 提交范围（`b9cc0e676`）

| 文件 | 变更 |
| ---- | ---- |
| `rules/05/rust-engineering.md` | 新增唯一正文（+87 行） |
| `rules/reference/engineering-doctrine/11-rust-engineering.md` | 新增参考层（+55 行） |
| `rules/standards.json` | 软件工程／供应链安全条目（+16 行） |
| `rules/10-standards-clauses.md` | §10.9 Rust 工程条款承接（+23 行） |
| `rules/README.md`、`rules/05/index.md`、`rules/06-governance.md`、`rules/09-process-standard.md`、`rules/05/tools.md` | 规则地图与交叉引用 |
| `AGENTS.md` | 规范层级、必读表、硬约束、W6 状态（不复制计数） |
| `sep-core/SUPPLY-CHAIN.md` | 供应链口径同步 |
| `rules/adr/0111-缓存与产物治理.md`、`rules/adr/README.md` | 预算口径取代声明 |

## 3 验证

| 判据 | 命令 | 结果（2026-12-04） |
| ---- | ---- | ---- |
| 全量门禁 | `python tools/check_all.py` | **25 项，失败 0，全绿** |
| 标准登记 | `sep check standards` | **4/4**（充分性／一致性／完备性／V5），adopted 23 |
| 标准表同步 | `sep check standards-table --check` | **matches: true**，cited 90 |
| 未核证即“符合” | `rg '符合.*(ISO\|GB\|标准)\|获得.*认证\|通过.*认证' rules` | 仅 `rules/10` 条款级承接句与“不得在未核证时写符合”禁令；无认证声称 |
| 规则地图 | `rules/README.md` 人工核对 | Rust 正文、参考层、ADR-0111 均在册 |

### 3.1 本次复核发现并修复的 parity 缺陷

Windows 检出 `rules/README.md` 为 CRLF 时，`sep check standards-table --check` 以原始字节比对，误报 `matches:false`；Python 文本模式按通用换行读入故为绿。已在 `sep-core/src/checks/standards_table.rs` 读入时统一 `\r\n`／`\r` → `\n`（与 Python 口径一致），修复后本地 `matches:true`，CI 行为不变。

## 4 结论

T070 的验收判据均成立：每条 Rust 约束有单一 owner；`rules/README.md` 地图完整；无重复／冲突正文；`AGENTS.md` 与任务书一致且不复制计数；`check_all` 25/25、`sep check standards` 4/4、`standards-table --check` 绿；无“未核证即符合”表述。本文件补齐任务书要求的证据件。
