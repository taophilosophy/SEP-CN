# A0 补遗：coverage 账本（677 处缺口）

- 日期：2026-12-05
- 任务：073-A0 补遗收口（coverage 账本）
- 状态：完成（677 条缺口已落 TSV；分布与 I0 关系已说明；只读，不修译文）
- 产物：
  - `specs/073-residual-consolidation/results/a0-coverage-gaps.tsv`（表头＋677 行；SHA-256 `f8c939493dfa3c74986807b878ab72f6a80962ce6ec684c4dab24347010dc1dd`）
  - 本报告 `specs/073-residual-consolidation/results/a0-coverage-report.md`
- 运行时二进制：`sep-core/target/debug/sep.exe`（SHA-256 `873ef58d53bc6396ef8beb7780420435d9c4bc603baec81eb23822ef9ec839ad`）
- 原始 JSON：`termbase coverage --json` 输出，SHA-256 `c11d2fcc03b4d260f53d5cdc8cbfe1ed9efedbedd292650983a4f1640ebd887b`

## 1 命令与口径

`sep termbase coverage --help` 只有 `[DOCS]...`、`--json`、`--quiet`、`--root`，**没有 `--out`／TSV 选项**；因此按任务允许的方式用 Python 只读解析 JSON 产 TSV，不改 Rust、不改 `check_all`、不改 TBX／池／正文。

命令：

```
./sep-core/target/debug/sep.exe termbase coverage --json
```

结果：`ok=true`、`exit_code=0`、`warnings=[]`、`errors=[]`；`docs_checked=14`、`registry_rows=14221`、`gaps=677`。

TSV 表头与字段：

```
doc	label	term	variants	first_seen	ctx
```

- `doc`：词条路径（`zh/<letter>/<slug>.md`，含补充材料子页）。
- `label`：`术语`／`人名`。
- `term`：登记册键（英文原形）。
- `variants`：登记册译法集合（`／` 连接）。
- `first_seen`：首现来源（slug 或回收口径）。
- `ctx`：英文源命中窗口；**截断到 160 字**，制表符替换为空格；CR／LF 也替换为空格以保持一行一条。本批 `ctx` 最长 133 字、无制表符、无换行，截断规则实际未触发。

TSV 共 678 行＝1 行表头＋677 行数据；行数与 `data.gaps` 完全一致。

## 2 分布

### 2.1 按 label

| label | 条数 | 占比 |
| ---- | ----: | ----: |
| 术语 | 655 | 96.75% |
| 人名 | 22 | 3.25% |
| **合计** | **677** | **100%** |

### 2.2 按 doc（14 件已检查，12 件有缺口）

`coverage` 的 `docs_checked=14` 是当前非存根已译词条数（`zh/` 下非空行 >10 的件，含补充材料子页）。其中 12 件有缺口，2 件零缺口；因此“涉及 14 件已译词条”应读作“检查 14 件、缺口落在 12 件”，不是 14 件都有缺口。

| doc | 术语 | 人名 | 合计 | 占 677 |
| ---- | ----: | ----: | ----: | ----: |
| `zh/h/habermas.md` | 106 | 0 | 106 | 15.66% |
| `zh/j/japanese-aesthetics.md` | 69 | 2 | 71 | 10.49% |
| `zh/a/action.md` | 63 | 4 | 67 | 9.90% |
| `zh/n/newton-principia.md` | 63 | 1 | 64 | 9.45% |
| `zh/l/logic-preference.md` | 62 | 1 | 63 | 9.31% |
| `zh/i/imprecise-probabilities.md` | 58 | 4 | 62 | 9.16% |
| `zh/e/environmental-aesthetics.md` | 57 | 4 | 61 | 9.01% |
| `zh/d/digital-art.md` | 56 | 0 | 56 | 8.27% |
| `zh/k/kokugaku-school.md` | 51 | 2 | 53 | 7.83% |
| `zh/a/axiom-choice.md` | 36 | 3 | 39 | 5.76% |
| `zh/l/logic-dynamic.md` | 34 | 0 | 34 | 5.02% |
| `zh/j/japanese-aesthetics.ryoanji.md` | 0 | 1 | 1 | 0.15% |
| `zh/j/japanese-aesthetics.late-spring.md` | 0 | 0 | 0 | 0.00% |
| `zh/j/japanese-aesthetics.tokyo-story.md` | 0 | 0 | 0 | 0.00% |
| **合计** | **655** | **22** | **677** | **100%** |

补充说明：

- 14 件中 3 件是 `japanese-aesthetics` 的补充材料子页（`late-spring`、`ryoanji`、`tokyo-story`）；其中 `ryoanji` 有 1 条人名缺口，另两件零缺口。
- 前 5 件（habermas、japanese-aesthetics、action、newton-principia、logic-preference）合计 371 条，占 54.80%；缺口高度集中。
- 对两件零缺口件单独复跑 `coverage` 确认：`docs_checked=2`、`gaps=[]`、退出码 0。

### 2.3 观察（不作结论）

- 高频键含 `the First`（11）、`mean`（10）、`character`（9）、`idea`（9）、`understanding`（8）、`matter`（8）、`the One`（7）、`Topics`（7）、`Fall`（7）、`Categories`（6）。其中部分为普通词或书名／专名，可能是通用键造成的候选噪声；是否真缺口须在 I 组逐波裁定，A0 不预判。
- `first_seen` 前几位为“语料回收（specs/050 候选池）”88 条、“语料回收（标题词）”57 条、“语料回收（specs/058 全库提取）”51 条、“语料回收（词汇表并网）”48 条；说明缺口多来自历史回收入口，不全是新登记。
- 缺口定义：英文源（`en/`，裁掉 References 等尾部）出现登记键、但中文译文不含任何登记变体。它是“未落实”报告，不等于错译；可能是未译、译名变体未登记、专名保留英文、或候选键本身不适合作术语。

## 3 与 I0 的关系

- **I0 是前置核验，不是修复波**：`073-I0`（源 074-P0）只读 A0 证据、重钉 HEAD／TBX／persons／池／en／html／`rustc -V`、抽 1 件含 supplement 的样本只读试跑，并写 `results/az/p0-preflight.md`；其验收是“A0 七条全绿＋基准钉一致或差异有解释＋样本四跑可跑＋写队列空＋用户批准”，不含修译文。
- **逐波核销在 I1–I27**：每波六步为源侧抽取（含 `from_supplement`）→三源对账→逐条裁定（A／B／C、依据、出口）→概念行（D1／D2）→入库（manifest＋单线程写＋`check --idempotent`＋`render --check`）→四跑门禁。coverage 缺口应在对应波的“逐条裁定”中定性并处置（补译名、登记变体、豁免或判为非术语），而不是在 A0 内改译文。
- **本 TSV 是 I 组的只读清单**：677 行按 doc 可直接映射到 27 波；`japanese-aesthetics.ryoanji.md` 的 1 条人名缺口属补充材料子页，I 组按原子全量与 `from_supplement=true` 处理，并与 A5.3 的包内全量发现对接。
- **A0 的责任边界**：A0 只把 677 处缺口落成可复核账本，不写 `zh/`、不写 TBX、不改 `tasks/term-pool.json`、不改正文；这样既满足“抓取／检查失败显式化”，也不越权替 I 组做译法裁定。

## 4 性质：报告缺口，不是硬错误

- `sep termbase coverage` 退出码 **0**，`ok=true`，`warnings=[]`、`errors=[]`；677 是 `data.gaps` 的报告条数，不是失败计数。
- 该检查器的定位是“只报告不修改”（源码注释与 `--help` 均如此）；它不进硬门，不因缺口非零而红。
- A0 条件中的“命令面可用、硬错误 0 或逐条登记”因此可以这样读：coverage 命令可跑且无硬错误；677 处报告缺口已逐条登记在本 TSV，交 I0／I 组核销。**不得把“677 条缺口”写成 A0 阻塞项，也不得把 `exit_code=0` 写成“缺口已清零”。**

## 5 复核

```
./sep-core/target/debug/sep.exe termbase coverage --json
# docs_checked=14, registry_rows=14221, gaps=677, exit=0
```

- TSV：678 行（含表头），677 条数据；`wc -l` 与 Python 行数复核一致。
- TSV SHA-256：`f8c939493dfa3c74986807b878ab72f6a80962ce6ec684c4dab24347010dc1dd`
- JSON SHA-256：`c11d2fcc03b4d260f53d5cdc8cbfe1ed9efedbedd292650983a4f1640ebd887b`
- 运行时二进制 SHA-256：`873ef58d53bc6396ef8beb7780420435d9c4bc603baec81eb23822ef9ec839ad`
- 只读边界：未改 Rust、`check_all`、TBX、`tasks/term-pool.json`、`zh/` 正文；只写 073 `results/` 下两份产物。
