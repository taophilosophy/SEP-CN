# 073 F 组复核整改摘要（2026-12-19）

- 范围：073-F1（Q 层引文台账）、F2（Q-T 层判定记录）、F3（`citation-overlap` 门）的 2026-12-19 已批准复核整改。
- 约束：不改 `baseline/citations/citations.json`、`specs/060-six-axis-quality-gates/results/q1-cite-ledger.md`、`en/**`、`zh/**`、`html/**` 与任务书；不运行 `cargo build/test`；不执行 git commit／push／checkout／reset／fetch；不调用子代理。数据重生成由主代理统一构建后执行。
- 历史报告（`f1-report.md`、`f2-report.md`、`f3-report.md`、`f-group-review.md`）只追加历史快照横幅／整改节，不改写历史正文。

## 1 本次实际修改

| 对象 | 修改 | 结果／证据 |
| ---- | ---- | ---- |
| `sep-core/src/checks/citations_ledger.rs` | `build` 默认 fail-closed：扫描出现正本不存在的新 ID 即 `EXIT_DATA_ERROR`、列出 id 且不写盘；新增 `run_build_with_admit(root, admit)`，仅 `--admit` 时以 pending 写入新条目。`initial_entry()` 补齐 schema 全部 20 必填字段及 `note`／`batch`／`suspect`／`source_file`／`len`／`words`，新条目固定 `disposition=pending`／`q_layer=false`／`verdict=fail`，不因扫描启发式命中而 pass | 见 §2；变更新增 `admitted`／`refreshed` 输出字段 |
| 同上 | 人工字段保护：`quote_lang`／`origin_lang` 已有非空值时保留（仅新条目或空值补填）；自动刷新限于 `loc`／`anchor`／`hash`／`quote`／`len`／`words`／`form` 与 `slug`／`scope`／`source_file`；保留人工值不计 `drifted`，hash 变化仍计 `drifted`，实际自动更新计 `refreshed` | `c-ikhwan-al-safa-002` 的手工 `french／fr` 不再被扫描回写；`c-hermann-lotze-002` 等锚点偏移将在重建时刷新 |
| 同上（`validate_ledger`） | 按 `schema.json` 的 20 个 required 字段校验；补字符串／布尔／整数类型、`form`／`carrier`／`scope`／`original_status`／`english_source`／`verdict`／`disposition` 枚举、`id`／`hash` 形态、`q_layer` 与 `disposition` 一致性；`pending` 计入问题使 `check` 返回 violation／`ok=false` | `validate_ledger` 返回问题列表；`run_check` 对 pending 非绿 |
| 同上（`#[cfg(test)]`） | 更新构建回归（`--admit` 写 pending、手动 `quote_lang=french` 保留、二次 build 幂等）；新增 fail-closed 拒绝且不写盘、pending check 报问题、全 20 必填字段逐项缺失、pending／q_layer 一致性测试 | 未执行 `cargo test`，待主代理验证 |
| `sep-core/src/checks/citation_overlap.rs` | 命中 `hash` 改取 Q 台账条目 `hash`（F1 原文 canonical hash）；新增 `norm_hash`＝归一化文本 SHA-256 前 16；更新单测断言 `hash` 与 F1 一致、`norm_hash` 为归一化值 | 见 §4；未改 overlap 比对归一化算法 |
| `sep-core/src/cli/check.rs` | `CitationsCommand::Build` 增 `--admit`，分派 `run_build_with_admit(root, admit)`；仅此参数接线，保留原有其他改动 | CLI 帮助：默认拒绝新 ID，`--admit` 接纳为 pending |
| `baseline/citations/schema.json` | `disposition` 枚举补 `pending` | 与 pending 初始条目及校验一致 |
| `baseline/citations/README.md` | 更新当前统计：正本 314 条（拉丁 160、法 21 等）、scan 2,422 件／316 行（拉丁 162）、2 条候选待 B0（`art-ethical-value` english、`japanese-confucian` book）；记录 fail-closed／`--admit`、人工字段保护、pending 校验、283／314 anchor 刷新、B3 23 条 editorial 待核 | 统计以 2026-12-19 只读 `scan`／正本复核为准 |
| `specs/073-residual-consolidation/results/f1-report.md` | 顶部加历史快照注记；追加 2026-12-19 复核整改节：B3 未完成／F1 拆状态、TSV 第 155 行不一致、283／314 anchor 刷新、3 条英文摘录异常待主代理数据修正、build fail-closed／schema 校验 | §1–§5 历史正文未改 |
| `specs/073-residual-consolidation/results/f2-report.md` | 追加小勘误节：36 `q_layer`＋12 `pool:italic`＝48；入册 key 4 词／候选整句 6 词；TBX `order=1` 与 TSV `order=0` 不一致；入册 1 条非 2 条（ADR-0118 已注） | 不重新核改原结论 |
| `specs/073-residual-consolidation/results/f3-report.md` | 顶部加 2026-12-06 历史快照横幅；追加 2026-12-19 节：`tbx_entries=14966`／`q_layer=75`／`hits=0` 成立；`hash` 改 F1 canonical＋`norm_hash`；历史 Python 路径已删 | §1–§6 历史正文未改 |
| `specs/073-residual-consolidation/results/f-group-review.md` | 仅追加 2026-12-19 复核整改注记（不改 §1–§6 历史正文） | 汇总 F1／F2／F3 与验证边界 |
| `rules/adr/0118-QT准术语层TBX-profile-v2.md` | 仅末尾追加“2026-12-19 勘误注记：入册 1 条（另有留候 2 条），原‘入册 2 条’为笔误，不改原决定” | 原决定与正文未改 |
| `specs/073-residual-consolidation/results/f-group-audit-2026-12-19.md` | 本摘要新建 | 记录修改、数据现状与待主代理动作 |

## 2 F1 现行数据与代码口径（2026-12-19）

- **正本未改**：`baseline/citations/citations.json` 仍为 314 条；`count=314`；`q 73＋q_qt 2=Q 75`；`book 45`、`mixed 113`、`english 81`、`pending 0`；语种拉丁 160、德 79、希腊 34、法 21、汉 17、意 2、西 1；主件 290、点号件 24。
- **扫描差异**：`sep.exe audit citations scan` 只读输出 `files=2422`、`rows=316`；按语种拉丁 162、德 79、希腊 34、法 21、汉 17、意 2、西 1；按 scope 主件 292、点号件 24。比正本多 2 条候选：`art-ethical-value`（待 B0 判 `english`）、`japanese-confucian`（待 B0 判 `book`）。扫描层启发式未改，不静默并入。
- **build 行为**：
  - 默认（不加 `--admit`）：若扫描出现正本不存在的新 ID，返回非零 `EXIT_DATA_ERROR`，错误消息含“扫描出现正本不存在的新条目”及全部新增 id，且**不写盘**；现有正本保持字节不变。
  - `--admit`：允许将未知 id 以 `disposition=pending`、`q_layer=false`、`verdict=fail` 写入；初始条目补齐全部 schema 必填字段与 `note`／`batch`／`suspect`／`source_file`／`len`／`words`。pending 未清前 `check` 非绿（`ok=false`、问题含 `disposition=pending（待 B0 人工定性）`），不得假绿。
  - 人工字段：`quote_lang`／`origin_lang` 非空保留；其它人工字段（`carrier`／`original`／`original_status`／`english`／`english_source`／`register_system`／`verdict`／`reviewer`／`note`／`batch`／`suspect`／`disposition`／`q_layer`）保留。自动字段刷新 `loc`／`anchor`／`hash`／`quote`／`len`／`words`／`form` 及 `slug`／`scope`／`source_file`；保留人工值不计漂移，hash 变化计 `drifted`，实际自动更新计 `refreshed`。
- **待主代理数据清单**：
  1. `f1-disposition.tsv` 第 155 行 `c-ikhwan-al-safa-002` 仍为 `english／latin／旧口径误判`，与正本 `q／french／origin_lang=fr` 不一致，待修正 TSV 该行。
  2. 283／314 条 anchor 需按当前 `en/` 源行号刷新（自动字段，重建时随 `refreshed` 写入；不视为人工字段漂移）。
  3. 3 条英文摘录异常待数据修正：`c-hermann-lotze-002` 改 `english_source=editorial` 并在 note 标 `to_verify`；`c-brentano-005`、`c-henry-ghent-005` 的 note 按摘录异常修正（不改正文）。
  4. 2 条新候选待 B0：`art-ethical-value` 判 `english`、`japanese-confucian` 判 `book`（可将 pending 转正，或先 `--admit` 后改判）。
  5. B3 未完成：23 条 `editorial` 仍标 `to_verify` 待逐条核；F1 状态拆记“主体完成／B3 未完成”，不得宣称 F1 全部闭合。

## 3 主代理待执行步骤

### 3.1 构建、测试与代码检查

```text
cd sep-core && cargo test --locked citations_ledger
cd sep-core && cargo test --locked citation_overlap
cd sep-core && cargo test --locked
cd sep-core && cargo clippy --all-targets --locked -- -D warnings -D unsafe_code
cd sep-core && cargo deny check
cd sep-core && cargo fmt --check
```

说明：本轮未运行以上命令；单测仅静态复核，待主代理统一验证（避免与并行构建冲突）。

### 3.2 数据重生成与 F1 收口（按序）

```text
sep audit citations build
```

预期：因扫描多出 2 条候选，返回非零并列出新 ID，`baseline/citations/citations.json` 不写盘（验证 fail-closed）。

```text
sep audit citations build --admit
```

预期：写入 283 条 anchor 自动刷新与 2 条 `pending` 新条目（`admitted` 含两 id，`refreshed` 为实际自动更新条目；人工 `quote_lang`／`origin_lang` 保留）。随后完成：

1. 按 B0 裁定 2 条候选（`art-ethical-value` → `english`、`japanese-confucian` → `book`；对应 `q_layer=false`，按 disposition 设 `verdict=waived` 等）；将 `pending` 清零。
2. 修正 `f1-disposition.tsv` 第 155 行及 3 条英文摘录异常数据（`c-hermann-lotze-002`、`c-brentano-005`、`c-henry-ghent-005`）。
3. 继续 B3：逐条核 23 条 `editorial`（`to_verify`）；未核前不得写成完成。
4. 重生成镜像并校验：

```text
sep audit citations mirror
sep audit citations check
sep check citation-overlap
sep check --all
```

预期：pending 未清时 `sep audit citations check` 必须非绿并报 pending；清完且数据一致后应为 `OK：正本 316 条，镜像与 SHA 一致`（如最终裁定不纳入新候选则按实际条数）。`sep check citation-overlap` 复核 `q_layer=75`、`tbx_entries=14966`、`hits=0`（或当前实跑数）并退出 0。

## 4 F2／F3 现状与文档口径

- F2：候选表 48 行＝36 `q_layer`＋12 `pool:italic`；入册 1 条（`adaequatio rei et intellectus`），留候 2 条；入册 key 4 词、候选整句 6 词；TBX 首条 `order=1` 与 `f2-verdicts.tsv` 的 `order=0` 不一致已留注；原结论不重核。ADR-0118 只追加勘误，不改决定。
- F3：`hash` 现为 Q 台账条目的 F1 canonical hash（原文 SHA-256 前 16），`norm_hash` 为归一化文本 SHA-256 前 16；二者分别输出；历史 Python `tools/check_citation_overlap.py` 已删。2026-12-19 复核数据 `tbx_entries=14966`、`q_layer=75`、`hits=0`。
- 文档：`baseline/citations/README.md` 已同步现行正本／扫描统计、B3 未完成与 pending 规则；F1／F2／F3 报告与 `f-group-review.md` 仅增历史快照／整改节，历史正文未改写。

## 5 测试覆盖与未执行声明

新增／修改单测覆盖：

1. 新 ID 未 `--admit` 时 `build` 返回 `EXIT_DATA_ERROR`、列出新 ID、磁盘零写入；已有正本字节不变。
2. `--admit` 后新条目写入 `pending`／`q_layer=false`／`verdict=fail`，schema 必填字段齐全；镜像后 `check` 返回 `EXIT_VIOLATION`／`ok=false` 并报 pending。
3. 已有 `quote_lang=french`（及 `origin_lang` 非空）在 `build` 后保持 `french`，人工字段保留、自动字段刷新；二次 `build` 字节幂等。
4. schema 20 个必填字段逐一缺失均由 `validate_ledger` 报出。
5. `pending` 与 `q_layer` 不一致、`q/q_qt` 与 `q_layer=false` 等一致性校验报错。
6. `citation_overlap` 命中 `hash` 等于 F1 canonical hash，`norm_hash` 等于归一化文本 hash。

**未执行**：本轮未运行 `cargo build`／`cargo test`／`cargo clippy`／`cargo deny`／`cargo fmt`，未运行 `sep.exe` 写子命令；未修改 `citations.json`、060 镜像、`en/**`、`zh/**`、`html/**`、任务书；未执行任何 git 变更命令。代码与文档仅为静态整改结果，最终以主代理构建、测试、重生成及门禁实跑为准。

## 6 主代理 2026-12-19 执行收尾

- `cargo test --lib` 1200 例绿（含 citations_ledger／citation_overlap 新增测试）；`sep audit citations build` 默认返回 exit 3 并列出 2 个新 ID、未写盘；`--admit` 得 316 条、`refreshed=283`；两条候选 B0 定性为 `english/waived`（art-ethical-value）与 `book/waived`（japanese-confucian）；`c-hermann-lotze-002` 改 `editorial`／`to_verify`，`c-brentano-001`／`c-henry-ghent-007` notes 标注非严格逐字；`f1-disposition.tsv:155` 改为 `q/french`。
- `sep audit citations mirror` 重建 060 镜像（`ledger_sha=b73601bbee28cf8a`、316 条）；`sep audit citations check` → `OK：正本 316 条，镜像与 SHA 一致`；`sep check citation-overlap` 仍 `q_layer=75` / `hits=0`。
- **仍留项**：B3 23 条 editorial `to_verify` 逐条核实；F1 保持“部分完成”；F2 文档小勘误（候选 36＋12、key 4 词、order 注记）随 `cfbede400` 入库；F3 hash 字段与 `norm_hash` 已落地并测过。

## 7 2026-12-20 F1 B3 收口

- **24 条原 `editorial` 逐条核**（B1 23 条＋2026-12-19 新增 `c-hermann-lotze-002`）：原文均为 `original_status=present`，核对 SEP 英文原文并复核英译；原待核项清零；22 条仍为 `editorial`，按 q1-cite C-4 保留 `to_verify` 标记（2026-12-20 全量复核补正）。
- **2 条改采通行英译**（`english_source=published`）：`c-grice-001` Goethe → Thomas Carlyle 1824（`Know’st thou the land where the lemon-trees bloom?`）；`c-personalism-001` Boethius → Stewart & Rand Loeb 1918（`the individual substance of a rational nature.`）。
- **2 条译文修订**（仍 `editorial`）：`c-francis-marchia.primum-001`（there is such power in the ideas…）、`c-richard-sophister-001`（being of relation / being which is the operation of a being）。
- **现行分布**：Q 层 75 条全 pass＝sep-inline 41、sep-paraphrase 8、published 4、editorial 22；`verifiable` 未给原文 0、`unavailable` 0；镜像 `ledger_sha=7084a5ce2efa32f5`（316 条；2026-12-20 复核补正），`sep audit citations check` 绿。
- **状态**：F1 完成（B1–B3 闭环）；F 组 3／3，合计 69／119、剩余 50。历史记录保留。
