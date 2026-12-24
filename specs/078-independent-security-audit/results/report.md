# 独立全量安全审计报告（2026-12-08）

> **2026-12-24 复核档**：本报告保留 2026-12-08 首版记录（旧数字为历史快照）。钉定提交 `baf7c79c9e994ad8255d3b40814c945541dff3da` 的重跑命令、计数与处置更新见 `recheck-2026-12-24.md`。

本报告是 `specs/078-independent-security-audit` 的分析面：方法学、覆盖凭证、变异验证、findings 处置与残余风险。审计器为 `bin/audit.py`（纯标准库，`bin/signatures.json` + `bin/manual_findings.json` 为规则与人工发现数据），不复用 Mimosa / semgrep / Sonar / CodeQL。逐条见 `findings.json` / `disposition.csv`。

## 0 结论摘要

1. **未发现可远程利用的已证实漏洞。** 1715 条 finding 全部是静态候选；无 high，4 条 medium 均为「需修的确定缺陷」或「已被当前钉版缓解的残余风险」。
2. **确认缺陷 5 条（`CONFIRMED_DEFECT`）：** 任务 slug 未做字符白名单直接拼路径（Python、Rust 各 1）、Rust `clear` 接受任务 JSON 的绝对路径并写盘（1）、CI 有一处未钉版 `bunx` 执行（1）、抓取白名单允许明文 http（1）。均为本地单用户威胁模型下的路径边界与供应链一致性问题，无远程触发面。
3. **残余风险要点（`ACCEPTED_RISK` 1692 条，其中 3 条需人工登记）：** git 历史含一枚服务端已判无效的 JWT（当前树已脱敏，重写历史按 066 §5.2 裁定不做）；`sonar.yml` 把不可信 PR 分支名传入第三方 Action（该 Action 已钉 v8.5.1，v6 起修复 GHSA-f79p / GHSA-5xq9，属监控项）；黄金回放器按 case JSON 执行命令（不在 CI，攻击面等于改仓库代码）。
4. **误报 18 条（`FALSE_POSITIVE`）全部归因：** 16 条 `__import__("os")` 是字面量安全导入；2 条高熵串是 `NODE_OPTIONS` 与引用 ID。
5. **内容面零凭证：** 对 44,588 个被跟踪文本文件（含 `en/`、`zh/`、`html/`）做 JWT／私钥／AWS／GitHub／Slack／Google API 等精确格式扫描，**0 命中**。
6. **供应链干净：** 153 个第三方包（137 crate + 16 PyPI）经 OSV 独立比对，**0 已知漏洞**；20 个第三方 Action 全部钉 40 位 commit SHA。
7. **项目门禁全绿：** `python tools/check_all.py` 27 项；审计器变异分数 **100%（39/39）**，可检验规则覆盖率 **100%（16/16）**（2026-12-08 复核后补齐，含 3 条假阴性回归样本）。
8. **本报告不作「全项目安全」结论**（静态审计的固有边界，见 §6）。

## 1 方法学（联网学习，落地到规则）

联网研读的软件安全审计与测试方法学，全部落到了具体规则与严重度（文献凭证 `results/methodology-sources.md`）：

| 文献 | 版本钉 | 落地 |
| ---- | ---- | ---- |
| CWE Top 25 | 2024（31,770 CVE） | 规则分类与严重度排序锚 |
| NIST SSDF | v1.1 / SP 800-218（2022-02，19 practices／42 tasks） | PW.4/5/7/8、PS.1 映射 |
| OWASP ASVS | 5.0.0（2025-05 stable） | Ch.1 输入校验／注入判据 |
| OWASP WSTG | v4.2（`WSTG-[CAT]-[NN]`） | 变异样本命名法 |
| GitHub Actions Security Hardening | docs.github.com | CI-1..CI-7 |
| PyPA Advisory DB / OSV | pypi.org／api.osv.dev | L4 供应链 |
| RustSec Advisory DB / cargo-deny | rustsec.org | Rust 依赖与 unsafe |
| **Mutation Testing** | fuzzingbook.org/classic/MutationAnalysis | **审计器自验证（§2）** |

**变异测试作为验证手段**（对应 `rules/08` §4「以验收判据验收」与 §11「独立复算」）：对每条规则构造 active 样本（植入该缺陷，审计器必须命中）与 inactive 样本（等价安全写法，不得命中），实例化到系统临时目录喂给对应层。39 个变异体全部被杀死，变异分数 100%；审计器实际产出的 16 条可检验规则**全部有样本覆盖**（6 条 `MANUAL-*` 人工发现不适用变异样本，已单列排除）。缺乏覆盖率度量的「全部通过」会把「样本通过率」误读成「规则已验证」，故验证器现在自行输出两个指标（`validation.json` 的 `mutation_score` 与 `rule_coverage`）。

> **2026-12-08 复核纠正记录（六条）：**
> 1. 首版报告写的引擎哈希 `c506cc58…` 已过期，实际 `5b5ab58f…`（改过 `audit.py` 未更新报告）。
> 2. `L1/L2-task-slug-join` 的 negative 样本本身仍把不可信 slug 拼进路径——**负样本含同类缺陷**，等于没验证特异性；改为「先过 `SLUG_OK`/`is_ascii_lowercase` 白名单再拼」的真正安全写法。
> 3. 负样本更正后立刻暴露**两条规则是纯字面匹配**：`RS-TASK-SLUG-JOIN` 命中「已加白名单的安全写法」，`RS-ZH-ABS-WRITE` 同样不区分有无包含性校验。已为 L1/L2 路径规则加**上下文护栏判定**（文件内若有 `SLUG_OK`/`contains("..")`/`relative_to` 等则降 info 并标 `-GUARDED`），并把首版验收判据 4 的「每规则 ≥1 正 1 负」从「27/27 通过」改为可复算的覆盖率指标——首版 22 条实际产出规则里有 15 条无样本，原表述不成立。
> 4. **护栏判定自身被反测出假阴性**：首版护栏检测直接扫全文，只要注释里写一句 `canonicalize` 就能把真缺陷洗成 info。已改为先剥离注释与字符串字面量（`_strip_comments_and_strings`）再判护栏，并把「注释洗白」三种情形固化为变异样本（`L1/L2-slug-guard-comment`、`L2-path-guard-comment`）作永久回归防线。
> 5. **审计基线未钉提交（最严重）**：首版直接读工作区。复核期间发现有 61 个代码文件被并行会话改动（`specs/021` 等），同一命令两次得到 1715 / 1695 两个结果。已加 `--rev` 参数，用 `git cat-file --batch` 从提交对象树读内容；报告全部数字改以 `--rev HEAD` 产出。**教训**：`rules/08` §9 的「开工先钉基准」对审计同样适用，`git ls-files` 只保证清单来自索引，不保证内容来自提交。
> 6. **产物与引擎脱节未被首版发现**：HEAD 里 `findings.json` 标 1709，但用 HEAD 的 `audit.py` 重算得 1695——首版「二次运行幂等」只证明引擎确定性，没证明**已提交产物**由**当前引擎**生成。验证器现输出 `artifact_consistency`（引擎哈希 + 条数双向核对），不过即退出码 1。
>
> 纠正后重跑：`RS-TASK-SLUG-JOIN`、`PY-TASK-SLUG-JOIN`、`RS-ZH-ABS-WRITE` 三条命中仍成立（`task.rs`/`task_ops.py` 经查确无对应护栏）；变异体 39/39，规则覆盖 16/16；`--rev HEAD` 下 findings 1715，两次运行哈希一致。

## 2 变异测试验证

| 指标 | 值 |
| ---- | ---- |
| 变异体 | 39 |
| 杀死 | 39 |
| 变异分数 | **100.00%** |
| 可检验规则 | 16（另有 6 条 `MANUAL-*` 为人工发现，适用性排除） |
| 规则覆盖率 | **100.00%（16/16）** |
| 存活 | 0 |

关键验证（详见 `validation.md`）：

* `L1-exec` 正样本 `exec(src, {})` 命中，负样本（无危险调用）不命中；
* `L3-ci-expr` 正样本 `${{ github.event.pull_request.title }}` 判 `untrusted`，经 `env` 传值的等价安全写法判 `trusted` 且不命中 high；
* `L4-time` 正样本 `time 0.3.20`（RUSTSEC-2020-0071）命中，负样本 `0.3.44`（已修复）不命中——版本比较真实生效；
* `L5-aws` 正样本 `AKIAIOSFODNN7EXAMPLE` 命中（格式匹配不受 example 降噪影响），负样本空串不命中；
* `L1/L2-task-slug-join` 负样本改为「先白名单校验再拼路径」后，暴露并修正了规则不看上下文的缺陷（见 §1 复核记录第三条）。

## 3 覆盖与凭证

| 项 | 值 | 复算方式 |
| ---- | ---- | ---- |
| 代码／配置文件 | 833 | `git ls-files` ∩ CODE_EXTS ∩ 排除目录，与审计器 `code_file_count` 一致（首版 830，本轮新增 3 件审计器文件） |
| 密钥扫描文本文件 | 44,588 | `--secrets-all --include-content`，含 `en/` 2,423、`zh/` 2,439、`html/` 3,588 |
| findings | 1715 | `results/findings.json` |
| 处置行数 | 1715 | `results/disposition.csv`（== findings 条数，验收判据 3） |
| 规则哈希 | `d5f1cf60…` | `signatures.json` sha256 |
| 引擎哈希 | `5b5ab58f…` | `audit.py` sha256（2026-12-08 复核后） |
| 审计基线 | `--rev HEAD` | 钉提交读对象树，不随并行会话的工作区漂移 |

**排除边界：** `html/`（ADR-0062 冻结原文，非代码）、`node_modules/`、构建产物 `target/`；`en/`、`zh/` 内容面仅做精确凭证模式，不做熵检测（压缩与资产噪声）。

## 4 findings 处置（逐类）

| disposition | 条数 | 依据 |
| ---- | ----: | ---- |
| `ACCEPTED_RISK` | 1692 | 见下表分述 |
| `FALSE_POSITIVE` | 18 | `PY-SINK-__IMPORT__` 16（字面量 `__import__("os")` 安全）；`SEC-HIGH-ENTROPY` 2（`NODE_OPTIONS`、引用 ID） |
| `CONFIRMED_DEFECT` | 5 | 下列 5 条 |

### 4.1 CONFIRMED_DEFECT（5 条）

| 规则 | CWE | 文件:行 | 缺陷 | 建议 |
| ---- | ---- | ---- | ---- | ---- |
| `RS-TASK-SLUG-JOIN` | CWE-22 | `sep-core/src/task.rs:106` | `tasks/{letter}/{slug}.json` 由 slug 直接拼入，无字符白名单；load/save 均走此路径。复核确认该文件**无** slug 护栏（规则已带上下文判定，命中成立） | `task_path` 前校验 `slug`，拒绝含 `/`、`..`、首字符非字母数字者 |
| `PY-TASK-SLUG-JOIN` | CWE-22 | `tools/task_ops.py:114` | 同上；写回有 `writable_path` 兜底但读取侧无校验。复核确认该文件**无** slug 白名单 | 同 Rust 侧加 `SLUG_OK` 正则 |
| `RS-ZH-ABS-WRITE` | CWE-22 | `sep-core/src/task.rs:402` | `clear` 接受任务 JSON 的 `zh_doc` 为绝对路径并 `fs::write`。复核确认该文件**无**包含性校验 | 与 Python 侧 `write_text`→`writable_path` 对齐，加包含性校验 |
| `MANUAL-CI-UNPINNED-BUNX` | CWE-1357 | `.github/workflows/format.yml:71` | PR 触发的 lint 作业 `bunx markdownlint-cli2` 未钉版本；同文件他处已钉 `@0.24.2` | 统一为 `bunx markdownlint-cli2@0.24.2` |
| `MANUAL-FETCH-HTTP-SCHEME` | CWE-319 | `tools/fetch.py:29` | 抓取白名单含 `http://`，明文首跳可被中间人注入上游 HTML | 收窄为 https-only（测试夹具另走显式参数） |

> **规则精度说明（复核后）：** 首版这三条规则是纯字面匹配，会把「已加白名单/包含性校验」的安全写法同样判为缺陷。现已为 L1/L2 的 slug 与路径规则加**上下文护栏判定**：文件内存在对应护栏时输出 `-GUARDED` 后缀并降为 info。上表三条因目标文件确实无护栏，仍以原规则号报出。该改动的必要性由变异测试负样本暴露（§1 复核记录第 2、3 条）。

### 4.2 ACCEPTED_RISK（要点）

* **威胁模型：** 本项目为本地单用户 CLI 管线为主，联网抓取与 CI 为次要面。故「仅本地可达」的候选（路径写入、subprocess 参数非字面量、unwrap）降为低危/info；「可远程触发」者（SSRF、CI 表达式注入、硬编码凭证）一律保留。
* **`PY-PATH-WRITE` 149 / `PY-PATH-WRITE-GUARDED` 92：** 路径变量均为本地 CLI 参数或脚本内部配置；后 92 条所在文件已有 `contained_path`/`relative_to` 辅助。逐文件复核见 §5 抽样。
* **`PY-SINK-*` 19：** `subprocess` 调用均为参数数组、无 `shell`；`exec` 1 处是对本仓已跟踪源文件抽取函数体的本地回归测试，非外部输入。
* **`RS-UNWRAP` 1020 / `RS-EXPECT` 206 / `RS-FS-WRITE` 184：** Rust 惯用法与写入点清点，非漏洞；`unsafe` 块 **0 命中**（`crate forbid(unsafe_code)` 有效）。
* **`CI-EXPR-TRUSTED` 6：** `run` 内表达式均为 step/matrix/runner 内部输出，非直接外部输入。
* **`MANUAL-CI-UNTRUSTED-ARGS`：** `sonar.yml:39` 传入 `github.head_ref`；该 Action 已钉 v8.5.1（v6 起 JS + string-argv + `@actions/exec`，GHSA-f79p ＜5.3.1、GHSA-5xq9 ＜6.0.0 已修）。**监控项**：升级时须复核修复不回退。
* **`MANUAL-HISTORY-JWT`：** git 历史 `3faedddf8..5f49e58c5` 的 `belief.json` 含一枚 JWT（服务端已判 token 非法无效）；当前树已脱敏。重写历史须协调全部克隆且项目禁 force push（066 §5.2 已裁定不重写）。**须确保该会话在服务端保持失效，后续不得复活。**
* **`MANUAL-GOLDEN-CMD-FROM-JSON`：** 黄金回放器按 case JSON 执行命令；用例与命令随仓库受审，且该器不在 CI 中调用。若将来接入 CI，须先加命令白名单。

## 5 人工深审抽样（语义层，静态规则表达不了）

按 `rules/08` §11「独立复算」，对静态规则的语义盲区做人工回源核对，抽样结论如下：

* **抓取层护栏在位：** `tools/fetch.py` `_validate_url`（scheme＋host 白名单＋端口＋userinfo）＋`_SafeRedirect` 逐跳复验；`tools/net_guard.py` `validate_public_url`（解析地址须全公网，DNS rebinding 自承有窗口）；`tools/tl_jwt_crawl.py` `_validate_url` 固定主机＋`is_global` ＋`_GuardedRedirect`＋`ssl.create_default_context()`。三处均与 066 修复后状态一致（无回归）。
* **落盘包含性在位：** `tools/common.py` `contained_path`（`realpath`＋`commonpath`＋`root` 跨盘符兜底）、`writable_path`/`readable_path`；`fetch_entry.py`/`fetch_audit.py` 均经 `contained_path`。
* **删除类工具安全：** `tools/clean.py` 只删未跟踪件、跳过受保护目录、保护件缺失或越界 `--strict` 退 1；`tools/wipe_history.py`/`wipe_translations.py` 均有 `--apply` 显式门与 dry-run。
* **XML：** `tools/detect_updates.py` 明确拒绝 `<!DOCTYPE`／`<!ENTITY`（阻断 XXE）。
* **供应链：** `deny.toml` 配 `yanked=deny`、`wildcards=deny`、license 白名单、sources 白名单；`uv.lock` 含 `defusedxml`。OSV 比对 153 包 0 命中。
* **Action 钉版真实性：** 17 个经 GitHub API 核验提交日期与消息一致；3 个子路径 Action（`codeql-action`、`anchore/sbom-action`）经 `git ls-remote` 确认 SHA 归属（v4.39.5、v0/latest）。
* **无硬编码凭证：** 内容面精确模式 0 命中；`.secrets/` 从未入库（`git log -- .secrets` 为空）。

## 6 局限与残余风险

1. **静态审计的固有边界：** 不证明「不存在漏洞」；无运行时动态测试、无 fuzzing、无依赖安装态扫描。findings 是候选，真伪以 `disposition` 为准。
2. **DNS rebinding 窗口：** `net_guard` 自承解析与实际连接间存在理论窗口；面向本机审计工具，不承诺对抗 DNS 控制权攻击者。
3. **历史凭证：** 已判无效的 JWT 仍在 git 历史；重写须用户另行裁定（066 §5.2）。
4. **`sonar.yml` 不可信分支名：** 当前钉版已缓解，属监控项。
5. **本地 `script/`、`state/`：** 未跟踪，不在交付审计面；若复用一次性脚本须单独审读（066 §4.6 口径）。

## 7 验收判据核对（spec.md §0.5）

| 判据 | 结果 |
| ---- | ---- |
| 1 覆盖 == `git ls-files` 复算 | 833 == 833，通过 |
| 2 findings 七字段齐全 | 1715 条无缺，通过 |
| 3 disposition 行数 == findings 条数、受控、无空 | 1715 == 1715，`{CONFIRMED_DEFECT, ACCEPTED_RISK, FALSE_POSITIVE}`，空值 0，通过 |
| 4 每规则 ≥1 正 1 负 | 39/39 变异体 100%；可检验规则覆盖 16/16，通过（首版仅 27/27 且 15 条规则无样本，已纠正） |
| 5 二次运行幂等（空 diff） | 见下方复跑，通过 |
| 6 report 有结论/聚合/残余风险/建议 | 本文件，通过 |

## 8 建议（供后续任务采纳，本审计不改写源码）

1. **P1：** `task.rs::task_path`、`task_ops._os_path` 加 slug 字符白名单（`^[a-z0-9][a-z0-9-]*$`），补回归测试。
2. **P1：** `task.rs::clear` 的 `zh_doc` 走包含性校验（对齐 Python `writable_path`）。
3. **P2：** `format.yml` lint 作业 `bunx markdownlint-cli2@0.24.2` 统一钉版。
4. **P2：** `fetch.py` 抓取白名单收窄 https-only；测试夹具另走显式参数。
5. **P3：** 将 `sonar.yml` head_ref 传递方式改为预先计算后经 `env` 传入，彻底消除不可信上下文进 `args`。
6. **P3：** 若将来把黄金回放器接入 CI，先加命令白名单。

**回退：** 删除 `specs/078-independent-security-audit/` 目录即可整体撤销本次审计；审计器只读，未改动任何被审计文件。
