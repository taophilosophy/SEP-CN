# Z1 070 全量验证：2026-12-25 落账（如实分三类）

- 来源：用户指令“复核073，补遗，推送，继续”＋本轮裁定“Z1 现在落账，如实分三类”。
- 落账原则：**不宣称全绿**。逐项给命令原文、真实退出码、归属与去向；红项分“既有遗留”“新发现”“环境脏态”三类。
- 环境：`main` 起点 `2d5a95d4`（073 复核补遗）→ 落账时 HEAD `4b6e1279`（并行 083／085 会话已提交）。
- 工具链：`sep 0.1.0`；`rustc 1.100.1 (20ddd0171 2026-11-25)`。
- **纪律**：所有退出码单独取得（`cmd > log 2>&1; echo "EXIT=$?"`）。本轮曾出现 `cmd | tail; echo $?` 吞码致“clippy exit 0”误报，已修正并全文重测。

## 1 三类划分口径

| 类 | 定义 |
| ---- | ---- |
| 绿 | 实测退出 0，且在当前 HEAD 与当前工作树均成立 |
| 红-A 既有遗留 | 在当前 **HEAD**（不含工作树未提交改动）即复现；与本轮改动无关 |
| 红-B 新发现 | 本轮首次发现、此前日志未登记；有明确根因 |
| 红-C 环境脏态 | 仅因**并行会话在途未提交改动**（他人全仓 Markdown 重排）导致；HEAD 上不复现 |

## 2 逐项实测

| 项 | 命令 | 退出码 | 摘要 | 类 |
| ---- | ---- | ----: | ---- | ---- |
| cargo test | `cargo test --locked` | **101** | 1260 passed／**1 failed**：`assembly::reassemble::tests::reassemble_matches_python_fixtures`（`action 无账正文` 尖括号转义差异，oracle 不可写） | 红-A（12-23／12-24 已两次登记） |
| cargo clippy | `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` | **0** | 0 error（并行 `4b6e1279` 已修 5 处：`get(&lang)` ×2、`vec!` ×3） | 绿 |
| cargo fmt | `cargo fmt --check` | **0** | 无 diff（同上提交已修 32 处） | 绿 |
| cargo deny | `cargo deny check` | **0** | advisories ok／bans ok／licenses ok／sources ok | 绿 |
| cargo doc | `cargo doc` | **0** | 生成成功、无 warning | 绿 |
| sep check --all | `sep check --all` | **1** | total 29／passed **24**／failed **5**（stages、docsize、catalog-net、v2-checks、xref） | 红-C（详见 §3） |
| sep golden --all | `sep golden --all --json` | **1** | cases 53／passed **49**／failed **4**（`check_term_pool`、`check_terms`、`mech_audit`、`term_audit`） | 红-B（详见 §4） |
| tools/*.py | `git ls-files 'tools/*.py' \| wc -l` | 0 | `0` | 绿 |
| 门数／全 Rust | `sep check --list-gates` | 0 | 29 门；`run` 字段去重 29 条全形如 `state/sep check …`，无 `.py` | 绿 |
| specs 索引 | `sep specs index --check` | **0** | 重生成后无 diff（起点时为 exit 1，083 提交后漂移，已重生成修复） | 绿 |

## 3 `sep check --all` 5 红的归因（全部红-C：并行会话在途重排）

当前工作树有 **1,289 个已跟踪文件未提交改动**，系并行会话的全仓 Markdown 重排（删多余空行、`-`→`*`、裸 URL 包 `<…>` 等）。以下 5 红均由该脏态引起，**HEAD 上不复现**（本轮早前在干净起点测得 29／29 绿）：

| 门 | 报错 | 归因 |
| ---- | ---- | ---- |
| `stages` | `E_STAGES 1 项失败` | 判据登记表与在途改动不一致 |
| `docsize` | `E_DOC_SIZE 10 个文件超限` | `specs/056-mulu-entrywise-adjudication/results/evidence-b1..b10.md` 各被重排撑到 **1,130 行**（限 1,000 行）；原 ≤1,000，属重排加密空行所致 |
| `catalog-net` | exit 1（无 errors 字段） | 同脏态 |
| `v2-checks` | exit 1（无 errors 字段） | 同脏态 |
| `xref` | 多条 `norm_sha256 不符`（`ja-waseda-2024__moral-responsibility`、`zh-thepaper-2024__locke-personal-identity`、`pt-sif-ufpel-15453820__pseudo-science` 等） | `baseline/xref/` 下的源文件被重排规范化后的 SHA 与 catalog 记录不符 |

结论：**5 红不归 073，不归本轮改动**；须待并行会话提交或还原后复测才能判 Z1 的 `check --all` 面。

## 4 `sep golden --all` 4 红的定性（红-B：本轮首次发现）

此前 `2026-12-23.md` 记 golden 53／53 绿；`2026-12-24.md` 开工基线只跑 `check --all`、**未跑 golden**，故该 4 红静默两天未被发现。

### 4.1 根因：`2fa8fe1b`（2026-12-24）“仓库重整”删除了 4 个**判据输入**

| golden 例 | 输入（被删） | 删除后果 |
| ---- | ---- | ---- |
| `check_term_pool` | `specs/008-terminology-campaign/results/prescreen-2026-11-18.json`（301,338 B） | `term-pool.rs:77-93` 用 `Option`＋`.ok()?` 读取，缺失即 `manifest_keys=null`、I2 孤儿检查整段跳过，**仍返回 ok=true**（门静默降级） |
| `check_terms` | `specs/058-term-full-reextraction/results/term-pair-index.json.gz`（9,397,475 B）、`std-pair-index.json.gz`（222,657 B） | `terms.rs:806` 的 `if pair_path.is_file()` 在索引缺失时跳过整段 → 少 **11 条**审定配对告警（期望 141＝130 缺原文＋10 配对＋1 汇总行） |
| `term_audit` | `specs/008-terminology-campaign/results/queries/`（25,754 个 json，4 provider，实测 395 MB） | `audit.rs:192` 以“四 provider 均无凭证记录”判 `未查证`；凭证缓存全消失 → `未查证` 1,900→15,007；`rows 15007`／`wiki 21` 仍精确相等，反证业务数据未动 |
| `mech_audit` | `zh/a/action.md` 的**提交历史**（`2fa8fe1b` 将历史压平为无父 root，全仓仅 40 提交） | `mech_audit.rs:149-190` 数据源为 `git log -- <path>`＋`git show -U0`；压平后该路径只有 1 条纯新增提交，取不到 (old,new) 对 → `conn 90→0`／`pure 8→0`／`spots 106→0`／`susp 8→0` |

**共同点**：4 例都不是业务数据变化，而是**判据输入被删**。批量 `--record` 重录会把 I2 孤儿门、ADR-0088 审定配对门、termbase 凭证查证门与机械替换回溯审计**同时降级为永久空壳**，故**禁止重录**。

### 4.2 本轮已处置（用户 2026-12-25 裁定“从 37e9bd476 取回被删输入”）

已从远端 blob 精确取回三件，**hash 与远端 blob SHA 逐字节相同**：

| 文件 | 字节 | blob SHA-256 校验 |
| ---- | ----: | ---- |
| `specs/008-terminology-campaign/results/prescreen-2026-11-18.json` | 301,338 | `957da4a5…` ✓ |
| `specs/058-term-full-reextraction/results/term-pair-index.json.gz` | 9,397,475 | `e78ac7f2…` ✓ |
| `specs/058-term-full-reextraction/results/std-pair-index.json.gz` | 222,657 | `b478c1a8…` ✓ |

**取回后复测**：`golden check_term_pool` → **ok=true、exit 0**（I2 门恢复生效）。

### 4.3 仍红的三例与去向

| 例 | 现状 | 去向 |
| ---- | ---- | ---- |
| `check_terms` | 仍 exit 1；225 处差异（`orig_missing` 109＋`warnings` 116）**全部为行号漂移**（如 `891 vs 892`） | 红-C 变体：根因为工作树 `zh/shu-yu-biao.md` **10,202 行 vs HEAD 10,177 行**（+25，他人重排）。待重排收口后复测；**此刻绝不可 record** |
| `term_audit` | 仍红：`queries/` 尚未恢复 | 用户裁定“全量入库 395 MB”，取回作业已启动（25,754 文件，后台运行）。完成后复测；JWT 按 `.github/SECURITY.md` 现状不再处理（服务端已判无效、HEAD 已脱敏、历史不重写） |
| `mech_audit` | 仍红：历史压平不可逆 | 需恢复 `zh/a/action.md` 的 7 个历史提交可达性（`37e9bd476`…`eec2dbfa2` 对象在远端仍在），或该例登记 skip 并注明“历史压平”。**不得录 0** |

## 5 Z1 结论

**Z1 不可判完成。** 逐项：

- 已绿 6 项：clippy、fmt、deny、doc、`tools/*.py=0`、29 门全 Rust、specs 索引。
- 红-A 1 项：`cargo test` 1 fail（既有遗留，12-23/24 已登记，oracle 不可写）。
- 红-B 1 项：`golden` 4 例（本轮新发现；已修复 1 例，2 例等数据/历史，1 例等重排收口）。
- 红-C 5 项：`check --all` 的 5 门（他人 1,289 文件在途重排所致）。

Z1 原验收“全部退出 0”当前不成立。待清顺序：① 并行会话重排落定 → 复测 `check --all` 与 `check_terms`；② `queries` 取回完成 → 复测 `term_audit`；③ `mech_audit` 待用户裁定恢复历史或登记 skip；④ `cargo test` 1 fail 按既有遗留豁免或另立卡。

## 6 本轮副作用与止损记录（如实披露）

- 子代理直调 `sep check terms`（该命令**非只读**：`terms.rs:1077` 在非 golden 路径会 `write_reports`／`write_pair_reports`／`write_person_reports`）改写了 2 个已跟踪文件：`specs/008-terminology-campaign/results/orig-missing.txt`（109 行行号后移）、`specs/013-person-attribution/results/person-terminal-2026-11-26.tsv`（510 行重排）。**已 `git checkout` 还原至 HEAD 字节**，`git status` 对二者为空。
- 本轮所有 `golden` 单例复测均以 `--json` 只读方式执行，未触发写入。
