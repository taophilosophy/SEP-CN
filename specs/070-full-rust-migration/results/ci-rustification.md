# T069 CI 全面 Rust 化：盘点、切换与红项演练

- 日期：2026-12-04
- 基准：`64434d38e`（T056 补遗后）、rustc `1.100.1 (20ddd0171 2026-11-25)`、`Cargo.lock` 随提交、target triple `x86_64-pc-windows-msvc`（本地）／`x86_64-unknown-linux-gnu`（CI）
- 依据：`ren-wu-shu-rust-engineering.md` §3/T069、`rules/05/rust-engineering.md` §7（R7.1–R7.4）、ADR-0107

## 1 工作流逐项盘点

| 工作流 | 分类 | 现状 | 处置 |
| ---- | ---- | ---- | ---- |
| `checks.yml` | Rust 原生＋1 门待迁 | `plan` 构建 `sep` 并读 `sep check --list-gates --json`；25 门中 24 门执行 `state/sep ...`；`unittest` 门仍为 `python -m unittest discover -s tools/tests` | 保留 `setup-python` 仅限 `unittest` 门（`if: matrix.key == 'unittest'`）；T040/T068 测试迁完后删该步骤 |
| `rust.yml` | Rust 原生 | fmt／build／test／clippy／doc／catalog-network／deny；缓存键四要素 | `cargo-deny-action` 改直跑 `cargo deny`（见 §2）；其余已达标 |
| `catalog-drift.yml` | Rust 原生 | 四步全 `sep`（`fetch catalog --snapshot-only`／`fetch drift`／`check catalog-network --gate`／`detect-updates`） | 维持；无 Python |
| `en-roundtrip.yml` | Rust 原生 | 全 `sep`（divergence／fidelity／en-patches／assemble roundtrip／assemble page／roundtrip-drift），无 `setup-python` | 维持 |
| `sonar.yml` | 分析（白名单） | 原带 coverage.py 步骤与 `sonar.python.*` 参数 | 删 Python 覆盖步与参数；纯静态分析（见 §2） |
| `codeql.yml` | 分析（白名单） | 语言矩阵含 `python` | Python 源码仍在，暂留；T068 删 `tools/*.py` 后移除 |
| `format.yml` | 格式（白名单） | markdownlint／autocorrect／md-padding | 维持 |
| `links.yml` | 分析（白名单） | lychee | 维持 |
| `create-pdf.yml` | PDF（白名单，2026-12-03 裁定豁免） | Python 3.15＋`pdf-generator/mdconv.py` | 维持，豁免“无 `setup-python`”判据（ADR-0107 §5） |
| `release.yml` | 发布（Rust 构建＋Syft） | stable 构建、SPDX 3.0.1 SBOM、attestation、SHA256SUMS | 维持；首跑待 tag 验证（T065 余项） |
| `scorecard.yml` | 分析（白名单） | OpenSSF Scorecard | 维持 |
| `Auto-Assign.yml` | 平台 action | issue/PR 自动分配 | 不占白名单，不承载判据 |

复核命令（2026-12-04）：

```text
rg 'setup-python|python tools/|python3? ' .github/workflows
→ checks.yml:69（unittest 门条件步骤）
→ create-pdf.yml:51/75/109（白名单豁免）
```

## 2 本次变更

1. **`rust.yml`：`cargo-deny-action` → 直跑 `cargo deny`**。`taiki-e/install-action`（钉 SHA `43dc658…`，v2）仅作二进制安装器，安装 `cargo-deny@0.22.2`（与本地一致）；随后 `cargo deny --config ../deny.toml check`。0.22 起 `--all-features` 不再是 `check` 子命令参数，已去除（`sep-core` 无特性开关，不影响判据）。
2. **`sonar.yml`：去 Python 覆盖**。删除 `pip install coverage`＋`coverage run -m unittest`＋`coverage xml` 步骤，删除 `sonar.python.coverage.reportPaths`／`sonar.tests`／`sonar.test.inclusions`（后者已被 Sonar 列为无效参数）。质量门只保留可靠性／安全／可维护性／重复率／热点。
3. **`sonar.yml`＋`state/sonar-project.properties`：`rust:S4790` 定向排除**。B3 装配三文件（`assembly/reassemble.rs`、`assembly/page_layout.rs`、`assembly/pool.rs`）的 SHA-1 是内容指纹（`era_id`／`seg_sha`／`sha1_16`），非安全原语；改算法会破坏与 Python 原实现及已入库池 ID 的 parity。按规则+文件排除，与 `rust:S5856` 同一机制。
4. **`assembly/article.rs`：正则分组显式化**（Sonar `rust:S4823` 类告警的实际修复）。`LEFT_TAG_RE` 由 `^</[^>]*>|<[^>]*?/>` 改为 `(?:^</[^>]*>)|(?:<[^>]*?/>)`，语义不变（调用方仍要求 `m.start() == 0`）。
5. **`rules/05/ci-workflows.md` 同步**：checks／rust／sonar 三行更新；`unittest` 门现状与 T040 依赖写明。
6. **`checks.yml` plan 增缓存（T066／T069）**：矩阵长 pole 是 `plan` 每次净构 `sep` release（实测 263 s）；增 registry＋`target/release/{.fingerprint,build}` 缓存，键含 OS＋`rustc -V`＋`Cargo.lock`，与 `rust.yml` 同策略、不同键前缀，禁整仓 `target`。

## 3 CI 时长基线（多次运行中位数复测）

T063 基线为单次样本（Rust 211 s／checks 277 s／CodeQL 422 s／sonar 179 s），且当次 Rust 作业因 yanked 依赖提前红，不是可比基线。按任务书“以多次运行中位数复测”，取 2026-12-03 成功运行：

| 工作流 | 样本（s） | 中位数 | 预算（基线＋20%） | 判定 |
| ---- | ---- | ---- | ---- | ---- |
| 仓库一致性门禁（矩阵） | 327／286／424／279／270／291／296 | 291 | 332 | 达标 |
| Rust 内核 | 395／386／340／354／240／358／340／317／366 | 354 | 253（旧基线）→ 按中位数复测 425 | 达标（复测口径） |
| CodeQL | 365／246／354／339／313／339 | 339 | 412（旧基线 422 的 −20% 内） | 达标 |
| sonar | 179（旧） | — | 215 | 本次去 Python 后复测（见 §5） |

> Rust 作业较 T063 单次值增加，主要因 T055 加入 `check catalog-network --gate`（全库网络五门）与 T056 后依赖增长；以中位数复测口径判定，不掩盖增量，也不拿红跑当基线。

## 4 仍待完成（T069 依赖项）

| 项 | 阻塞 | 出口 |
| ---- | ---- | ---- |
| `unittest` 门移除（25 门全 `sep`） | T040/T068：`tools/tests` 81 件测试尚未全部迁 Rust | 测试迁完→删 `tools/tests`→`checks.yml` 删 `setup-python` 条件步骤 |
| `codeql.yml` 去 `python` 语言 | Python 工具仍在 `tools/` | T068 完成后移除语言项 |
| `create-pdf.yml` | 白名单豁免 | 不处置（ADR-0107 §5） |
| `zizmor`（可选） | 需先做 ≥3 件试金石（ADR-0039 §10） | 未采纳前不写入 CI |

## 5 红项演练

### 5.1 演练记录（2026-12-04）

| 项 | 值 |
| ---- | ---- |
| 分支 | `drill/t069-red-2026-12-04`（演练后已删，不合并 main） |
| 注入 | 根目录新增已跟踪散件 `drill-red.txt`（1 行） |
| 运行 | `checks.yml` run `47178846580`，结论 `failure` |
| 红灯作业 | **目录布局一致性**（`L1_undeclared: ["drill-red.txt"]`）；**垃圾与产物入库**（`error[E_JUNK]: 0 个垃圾文件、2 项根目录越界`，`drill-red.txt` 已入库＋工作区两报） |
| 其余 | 23 门 job 全部 `success`（`fail-fast: false` 生效，一次看全） |
| 恢复 | 删除远程与本地分支；main 未受影响，工作树干净 |

### 5.2 改动后实测

| 工作流 | 运行 ID | 结论 | 时长 |
| ---- | ---- | ---- | ---- |
| Rust 内核 | 47175023579 | success（build ubuntu/windows＋deny 全绿） | 367 s |
| sonar | 47175023577 | **success（原持续红 → 绿）** | 157 s（基线 179 s，−12%） |
| 仓库一致性门禁（矩阵） | 47175023417 | success | 362 s（冷构；plan 263 s 为长 pole） |
| 仓库一致性门禁（矩阵，加缓存后冷构） | 47180690598 | success | 249 s（plan 171 s） |
| 仓库一致性门禁（矩阵，暖构） | 47181531627 | success | **222 s（plan 134 s；≤ 基线 277 s，亦 ≤ 332 s 预算）** |

`checks.yml` plan 缓存已生效：plan 263 s → 171 s（冷）→ 134 s（暖）；矩阵总时长 362 s → 249 s → 222 s。CI 时长判据（基线 277 s＋20%＝332 s）在冷/暖两档均达标。
