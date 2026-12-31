# 073-I AZ 条目遍历与术语／人名抽取（原 074 并入）

- 归属：`specs/073-residual-consolidation` I 组；原 `specs/074-az-sweep-execution` 于 2026-12-04 并入本组并销号。
- 前置：`073-A0` 签门。未签只可只读试跑，不得写 TBX／登记册。
- 执行方：可由用户指定的其他模型／会话执行；任务归属仍为 073，回传交 073-Z4／Z5／Z7。
- 历史正本：原 074 的 spec／任务书／plan；本文件取其执行面，冲突以 073 任务书与用户裁定为准。

## 1 目标与边界

- 27 波遍历 1,877 件目录主件（2026-12-27 重钉；2026-12-09 为 1,875、原 1,873）；抽取源为词条原子全量（主文＋同目录 `<slug>.<base>.md` 次级页）。
- 三源对账（候选／TBX／池）；逐条裁定；概念行随波生成；人名收口；每波 manifest＋四跑；最终回传。
- 不做：翻译正文、改 `zh/`／`en/`／`html/`、迁工具、改 CI、删 Python、W3 关系、W5 L1／L3／L4／L5、W6 引文、W8 既有译件重评（这些属 073 B–H）。
- 不把整句引文登记为术语；Q／Q-T 交 073-F。不重裁 DC-1／2／3、T050、shared 归属；未裁标阻塞。
- 子代理依 ADR-0034、ADR-0136、ADR-0153（只读裁定切片；草稿只写 `state/`，个数不限、资源自适应调度）；写库单线程；并行只到 manifest。

## 2 前置（073-A0）

| 条件 | 证据 |
| ---- | ---- |
| A1 完成（含 A1.10 受控域表） | 073 `results/handoff-gate-074.md`（文件名保留，内容改指 073-I） |
| A2.7 `term_harvest` 五路引擎可用 | 同上；≥3 试金石 |
| A5.2–A5.4、A5.7 完成 | 同上 |
| `sep` 命令面可用（terms／term-concepts／relations／coverage／flow／render） | 同上命令输出 |
| 基准钉（HEAD／TBX SHA／池 SHA／en／html 快照／rustc） | 同上 SHA 与日期 |
| 写锁／写队列空 | 同上 |
| 用户批准 I 组写库批次 | 签注 |

**前置链**：A1.1–A1.10＋A2.7＋A5.2–A5.4＋A5.7 → A0 → I0 → I1–I27 → I28／I29–I33 → I34。A5.7 依赖 A5.2、A5.3、A5.4；A5.3 与 A5.4 可并行。A5.1／A5.5／A5.6／A3 不是 I 组硬前置；A0 不要求 T041 已删 Python；A0.0 亦非 I 组硬前置（只约束对件删除）。

## 3 输入与权威源

| 输入 | 路径 | 用法 |
| ---- | ---- | ---- |
| 目录主件 | `zh/<letter>/<slug>.md` | 遍历单位；只读；1,877 件 |
| 英文主文 | `en/<letter>/<slug>.md` | 抽取主源；只读 |
| 英文次级页 | `en/<letter>/<slug>.<base>.md` | 原子成员；`from_supplement`＝真 |
| HTML 包 | `html/<slug>/` | 首现括注与结构对照；只读 |
| 术语库 | `baseline/termbase/terms.tbx` | 写回唯一载体（ADR-0106） |
| 人名库 | `baseline/termbase/persons.tbx` | 人名登记唯一载体 |
| 候选池 | `tasks/term-pool.json` | 三源之一；按裁定改 meta／status |
| 受控域 | `tools/data/subject-fields.json` | `subjectField` 唯一取值表（A1.10） |
| 原子清单 | `catalog.json` 的 `bundle`／`results/supplement-crosswalk.*` | 包内全量清单与五类归属 |
| A1 产物 | `anchor-map.tsv`／`anchor-none.tsv`／`domain-draft.tsv`／`basis-tier-*.tsv` | 只读消费 |

## 4 27 波

| 波 | 节 | 件数 | 顺序 | 波 | 节 | 件数 | 顺序 |
| ---- | ---- | ----: | ----: | ---- | ---- | ----: | ----: |
| 073-I-c | `c` | 171 | 1 | 073-I-n | `n` | 50 | 14 |
| 073-I-p | `p` | 165 | 2 | 073-I-e | `e` | 99 | 15 |
| 073-I-a | `a` | 161 | 3 | 073-I-g | `g` | 49 | 16 |
| 073-I-s | `s` | 160 | 4 | 073-I-j | `j` | 38 | 17 |
| 073-I-l | `l` | 144 | 5 | 073-I-k | `k` | 36 | 18 |
| 073-I-m | `m` | 139 | 6 | 073-I-w | `w` | 36 | 19 |
| 073-I-f | `f` | 96 | 7 | 073-I-q | `q` | 33 | 20 |
| 073-I-d | `d` | 92 | 8 | 073-I-o | `o` | 21 | 21 |
| 073-I-r | `r` | 85 | 9 | 073-I-v | `v` | 15 | 22 |
| 073-I-i | `i` | 77 | 10 | 073-I-z | `z` | 6 | 23 |
| 073-I-t | `t` | 70 | 11 | 073-I-u | `u` | 4 | 24 |
| 073-I-b | `b` | 63 | 12 | 073-I-x | `x` | 3 | 25 |
| 073-I-h | `h` | 61 | 13 | 073-I-y | `y` | 2 | 26 |
| — | — | — | — | 073-I-1 | `1` | 1 | 27 |
| — | — | — | — | — | 合计 | 1,877 | — |

> 2026-12-09 上游同步后重钉：`art-ethical-value`（a）与 `taxation`（t）两件 intake，总数 1,873→1,875；新基准与漂移见 `results/az/p0-preflight-2026-12-09.md`，其余 25 节件数不变，I-c 仍 171 件。
> 2026-12-27 再次重钉：`pseudo-scotus`（p）与 `ibn-arabi-school`（i）两件新 intake，总数 1,875→1,877；见 `results/az/p0-preflight-2026-12-27.md`；i 76→77、p 164→165，其余 25 节不变。

顺序依据 071 §5：`c`→`p`→`a`→`s`→`l`→`m`→`f`→`d`→`r`→`i`→`t`→`b`→`h`→`n`→其余；`e` 属“其余”段，按件数优先排第 15；`z`／`u`／`x`／`y`／`1` 并入相邻波收尾。

## 5 每波六步

1. **源侧抽取**：主文＋同目录 `<slug>.<base>.md`；候选字段 `key`／`type`／`freq`／`docs`／`from_supplement`／`first_seen`／`source_file`；非术语标 `non_term`。
2. **三源对账**：候选 ↔ TBX ↔ `term-pool`；四态 `registered`／`pool_unjudged`／`pool_rejected`／`new`；每件四态计数。
3. **逐条裁定**：A／B／C 档；译法＋依据＋出口；依据写“审定”须 ADR-0088／0090 配对；B 档联网查证留凭证。
4. **概念行生成**：`definition`＋`subjectField`＋`relatedConcept`；D1／D2 才算；D3／空壳 0；`subjectField` 只取受控表。
5. **入库**：manifest 落 `tasks/manifests/<日期>-az<节>.json`；单线程 `sep termbase` 写；写后 `check --idempotent`＋`render --check`。
6. **门禁**：`sep check terms`／`sep check term-concepts --strict`／`sep termbase relations --all`／`sep termbase coverage`；另跑 `sep check terms --docs`（该节已译件）；结果附 `gates.log`。

## 6 概念、锚点、人名

- 锚点：5,484 条无有效 slug；1,626 可解析剥壳；3,290 反查；568 其他；零命中入 `anchor-none.tsv`，不猜。
- `definition`：属＋种差，12–80 字；禁“指……的术语”“即……”“又称……”；禁含键的中文主形；禁循环；禁 <8 字或“某概念”式占位。
- `subjectField`：只取 `tools/data/subject-fields.json`；一级必填；二级用 `.`；禁自由文本。
- `relatedConcept`：只写 `上位`／`下位`／`关联`；目标键须存在；单条 ≤5；无可靠关系不写。
- 多义三证（语境／域／译法）齐→分行；缺一→并键；撞形只标“疑似”交 073-D，不自行并键。
- 人名：稳定身份＋可区分；仅出现一次不入表；禁 GND／Wikidata 批量；终态只增不减；T050 未裁前不改 4,935 条占位串。

## 7 输出契约

| 产物 | 路径 | 必填 |
| ---- | ---- | ---- |
| 波次 TSV | `results/az/<节>.tsv` | slug／标题／源侧词数／候选数／新登记／缺概念／from_supplement／状态／凭证；1,877 行总 |
| 裁定 TSV | `results/az/<节>/adjudication.tsv` | key／type／freq／docs／档／译法／依据／出口 |
| 概念 TSV | `results/az/<节>/concepts.tsv` | key／definition／subjectField／relatedConcept／D 级／锚点 |
| 人名 TSV | `results/az/<节>/persons.tsv` | name／译法／籍属／生卒／依据／状态 |
| manifest | `tasks/manifests/<日期>-az<节>.json` | 波次／节／slug／新增／改字段／formerId／依据／日期／owner／门禁 |
| 门禁日志 | `results/az/<节>/gates.log` | 四跑命令、退出码、摘要 |
| checkpoint | `results/az/<节>/checkpoint.json` | 波次／件数／候选／新增／缺概念／未决／门禁／日期／token |
| 回传 | `results/az-handback.md` | 27 波计数／1,877 行／9,244 概念／5,484 锚点／545 原子／人名／未决／索引 |

## 8 Token 控制与停止条件

- 一波一批；不把全库正文装进上下文；已签波只读 TSV／manifest。
- 单波候选 >2,000 行按 slug 段子批次；子批次也写 checkpoint；单波 token 超预期 2 倍即停。
- 停止条件：A0 未签／基准漂移；写库冲突；锚点失败 >10%；概念 D3 >20% 或空壳 >0；人名终态下降；三源差 >1% 无解释；门禁红无法归因；需改判据／受控域／抽取源。
- 红则停手，回 073-A 或请用户裁；不自行降级。

## 9 验收

- 27／27 波；1,877／1,877 行；缺件列原因。
- 有锚点术语 100% D1／D2；无锚点入 `anchor-none`；D3／空壳 0。
- 人名新增／拆键／归并完成；终态 ≥767；T050 有裁定或阻塞记录。
- 545 件原子五类 0 未判；`from_supplement` 可分离；shared 2 件归属句。
- 回传八项齐全；073-Z7 独立复算通过。
- 未改 `html/`／`en/`／`zh/` 正文；未迁工具；未做 073 B–H。

## 10 波完成判据与并行授权（2026-12-10 用户裁定）

### 10.1 波完成判据（解除“永不闭合”）

- **入队**：`termhood_ok` 为真且（`freq≥5` 或跨件数 `files≥2`）者，逐条裁定 A／B／C。
- **不入队**：其余候选显式标 `triage=deferred`，逐件计数，计入四态里的 `new`／`pool_unjudged`，**不得省略、不得伪造成已判**。
- **波完成**＝该节 100% 行有 TSV ＋ 四态求和闭合（`registered＋pool_unjudged＋pool_rejected＋new`＝候选总数）＋ 入队者 0 未判 ＋ 概念 D3／空壳 0 ＋ 四跑绿或逐条登记。`deferred` 不等于完成，但也不再阻塞波关闭。
- 依据：现行 §9 未写 deferred 边界，按最严口径（全候选逐条裁定）本节 443,635 行不可能闭合（I-c 队列 7,389 行、单线程约 38 工作日，全库同密度约 420 日）。

### 10.2 并行授权（2026-12-10 当轮授权；2026-12-27 起常设，ADR-0136；2026-12-31 修订，ADR-0153）

- **常设授权**（用户 2026-12-26 裁定，ADR-0136）：073-I 组的只读裁定切片可由主代理滚动多个子代理，**范围只限 073-I**；073 关闭（Z8）即失效，用户可当面撤销。2026-12-10 的当轮授权是本链路的首次试金石，已被常设授权取代。
- 边界：子代理**只读裁定**，产出 `adjudication-*.tsv`／`concepts-*.tsv`／`persons-*.tsv`／`counts-*.tsv`／`findings-*.md`／`manifest-draft-*.json` 草稿，**只写 `state/<批次>/sq<N>/`**；**写库仍单线程由主代理执行**，子代理产物是待核草稿、不是登记，主代理先跑 `sep slice verify-az` 校验并逐条核对后晋升至 `results/az/`／写库；子代理不得再扇出、不得写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`／`specs/`／`rules/`、不得调用 `sep termbase` 写命令、不得提交。
- **个数不限**：不设子代理总数与同时运行数硬上限；资源自适应调度、增量落盘、熔断续跑与派发登记按 `rules/06-governance.md` §子代理禁用与 `rules/05/subagent-slice-contract.md`。
- **整片退回**：核对发现依据与实际检索不符、使用禁用通道（CNKI 翻译助手）、机械替换译法或越界写入，该片整片退回重做并记 `execution-log`；同一子代理二次退回即停用该链路。
- 契约：本批共用 BRIEF（含硬边界、判据、输出列定义）＋ `rules/05/subagent-slice-contract.md`（ADR-0153）。
- 定位：本批为并行链路的**试金石**（ADR-0039／`rules/08` §10），首批 30 件；验过后按 39 件／片扩量。

### 10.3 档位口径（本批起，不追溯历史）

- `A_direct`：学界通行直译且依据可指既有 zh 译／权威辞书，无需联网核证。
- `B_check`：需联网核证、多译法择一或存疑后定，依据须留检索日期与来源名。
- 存量 204 条均记 `A_direct` 而依据含“Tavily 核证”，属档位口径不一致；**本批起按上表执行，存量重定归 Z7 复算，不追溯改写历史登记**。

### 10.4 cap 口径（ADR-0145，2026-12-30 用户裁定）

- **cap=4 是每件每批（每轮）的 `registered` 上限**，不是件的终生上限。跨片按 slug 汇总累计（机检见 `bin/i_c_writeplan.js` H1）。
- **超限处置是顺延，不是撤回**：超出者台账 `exit` 记 `deferred`、`basis` 注“跨片 cap 超限顺延至下一批”；本轮不进 TBX，下一批再裁（见 `results/az/c/cap-deferred-b6-2026-12-29.tsv` 的既有体例）。
- 若因操作失误已进库，按 ADR-0144 决策 3 恢复为 `isolate`（已裁定、译法已定、暂不启用），**严禁**用 `withdraw`／`deprecated`——`deprecated` 的语义是“旧译名弃用”，对从未进入译文的条目使用会造成不可追溯的语义错置。
- **cap 只限 `registered` 名额**：`deferred`／`reject_fragment`／`reject_trunc`／`person_line`／`work_line`／`merge_request`／`verify` 均不占名额；同一片的行数不受 cap 限制，全部入队行都必须给出出口（§10.1“入队者 0 未判”）。
- 每批开工须核对上一批顺延项是否已裁，`checkpoint.json` 记 `cap_deferred` 计数。

## 11 上游变动后的 I 组调整（2026-12-27 用户裁定；ADR-0137）

> 触发：上游词条实质修订或新增／删除，导致已抽取的源文或基准钉变化。§8 停止条件“基准漂移”只管波内停手；本条定“已扫词条再变”的处置。

### 11.1 变更分档（判据同 sync-2026-12-09 §2.1 与 `sep compare`）

- **A 仅题注日期（pubinfo `substantive_revision` 日期）变、正文无 diff**：不重扫。重算该 slug 行 `source_words`（有变才改）；`evidence` 记“题注日期变、文未变（`compare/<slug>.json` 无段落 diff）”。
- **B 主文／补充（`<slug>.<base>.md`）／notes 文字实质变**（`compare` 有段落级 diff、`entries.files[]` sha 变）：该 slug 进重扫队列，**单 slug 重扫**（11.3），不整波重跑。
- **C 多件／全库漂移**（批量重抓、`en/` 再生成、新增／删除词条）：停手重钉（11.2），再续开工。

### 11.2 重钉（C 档与定期核对）

- 停手：当前波不继续写库；已有未提交的中间产物保留。
- 重钉项：HEAD、`terms.tbx` SHA-256、`persons.tbx` SHA-256、`term-pool.json` SHA-256、`en/` 树对象（`git rev-parse HEAD:en`）、`html/` 树对象（`git rev-parse HEAD:html`）、词条数（`baseline/entries.json` 计）；另记 `rustc -V` 与日期。
- 落 `results/az/p0-preflight-<日期>.md`：新钉 vs 上钉对照、漂移解释（哪些由上游变更、哪些由并行组写库、哪些由转换器重转）、27 波台账件数更新。
- 新增词条：按 slug 插入对应 `<节>.tsv`（排序位置就近插入）；`source_words` 取现 `en/` 主文词数（空白分隔 token，同 `bin/a1_wave_ledger.py` 口径）；`status=待执行`，其余列 0；并更新本节 §4 表与 §9 行数。删除件：该行 `status` 记“缺件”与原因（§9 要求缺件列原因）。
- 示例：12-09 重钉（`results/az/p0-preflight-2026-12-09.md`；2 件 intake 1,873→1,875）；12-27 重钉（`results/az/p0-preflight-2026-12-27.md`；2 件 intake 1,875→1,877）。

### 11.3 B 档单 slug 重扫六步（复用 §5 六步，只做该件）

1. 触发登记：`compare/<slug>.json` 在案＋该 slug `entries.files[]` sha 变；记 `evidence`（含 `compare/<slug>.json` 路径与日期）。
2. 重抽：以新 `en/<letter>/<slug>.md` 与同目录 `<slug>.<base>.md` 重跑抽取（同口径，含 `from_supplement`）。
3. 三源对账＋diff：新候选集与旧候选集比：新增／消失／`freq`·`docs` 变；四态（registered／pool_unjudged／pool_rejected／new）重新求和闭合。
4. 差集裁定：仅对新增候选按入队阈值（`termhood_ok` 且 `freq≥5` 或跨件 `files≥2`）逐条 A／B／C；消失或降频的旧候选按 11.4 处置。
5. 概念／锚点复核：`anchor-map.tsv`、`anchor-none.tsv` 该 slug 重算；该 slug 为据的 `definition` 回源复核（概念行变更写 `baseline/term-concepts.md` 后 `termbase render`，不改派生视图）。
6. 写库＋门禁：单线程写差集（`sep termbase` 写命令＋池）；写后四跑（`termbase check --idempotent`、`render --check`、`check term-concepts --strict`、`check terms`）＋`check term-anchor --threshold 2.0`，追写 `gates.log`。

### 11.4 已登记术语与旧记录（2026-12-27 用户裁定）

- **只加注不撤回**：源文变动不自动 withdraw／deprecated 任何已登记 TBX 术语（含概念行）；即使该条唯一依据来自该 slug 且相应文字消失，也**保留登记**，只在依据栏加注“源文变动（`compare/<slug>.json`，日期）”并回源复核；是否另行处置由用户裁定。
- **留档追加版**：旧 TSV 行、旧 `adjudication*.tsv`／`concepts*.tsv`／`persons.tsv`、旧 manifest 留档不改；新 manifest 名带 `-rescan`（`<日期>-az<节>-<slug>-rescan.json`）；TSV 行加版本标记（`rescan r1` 与日期）；`checkpoint.json` 记 rescan 事件；波状态不整波重开，该 slug 重扫后回到相应状态（四态求和仍须闭合，否则波不闭合）。
- 同一 slug 多次重扫：`rescan rN` 递增，每次须有 `compare` 文件在案。

### 11.5 停止条件补充

- 重扫中发现三源差 >1% 无解释、概念 D3／空壳、人名终态下降等，按 §8 停止条件停手回 073-A 或请用户裁。
- 重扫后 §9 波完成判据仍适用；未闭合不得宣称波完成。

## 12 I-c 恢复批 b3（2026-12-29）

- 触发：C-18 重建使 TBX 变动，2026-12-10 钉失效；用户 2026-12-28“复核后全量推进，最多5个子代理”批准恢复。重钉见 `results/az/p0-preflight-2026-12-28.md`；harvest 缓存已重建（`sep termbase harvest --letter c`，240 文件）。
- 切片：c 波剩余 148 件按队列负载切 5 片（25／27／29／35／32 件），只读裁定；产出归档 `results/az/c/slices/b3/`，合并台账 `adjudication-b3.tsv`（1,450 行）与 `concepts-b3.tsv`（322 行）。
- 写库：单线程 322 条全部成功（`sep termbase add`），TBX 10,593→**10,915**；概念层 +322 行；`write-apply-b3-2026-12-29.log`。
- 撞形：relations ① 265→**275** 组（+10），逐组规范句落 TBX；`d3-collisions.tsv`／`d3-cases.md` 275 行；`d7_closure` D3_EXPECTED=275；`term_collision_notes` 基线 590 行（豁免 391／改定 44／处置 137／残余并键 18）、未留痕 0。
- 状态：`checkpoint.json` = `b3-partial`；c.tsv 83 完成／88 部分。**未闭合**：88 件队列达 cap 而候选有余，须再开回扫；verify 24／merge_request 26／人名 12／疑似撞形 20+ 见 `i-c-b3-report-2026-12-29.md` §6。

### 12.1 b4 二轮回扫

- 基点：b3 写库提交 `7127b525` 为起点；TBX 10,915、撞形 275 组、撞形记录基线 590。
- 切片 5 片，只读裁定；合并 `adjudication-b4-2026-12-29.tsv` **1,831 行**、`concepts-b4-2026-12-29.tsv` 238 行。
- 写库：`sep termbase add` **238 条全部成功**（TBX 10,915→**11,153**）；`writeplan-b4-2026-12-29.tsv` 238 行；概念层 +238（D1 154／D2 84）。
- 撞形 275→**285** 组（+10）；`d7_expected` 285；撞形记录基线 600（豁免 398／改定 44／处置 140／残余并键 18）。
- 状态：61 完成／27 部分。跨片同键 `causal account` 1 条降为 deferred（先登片保留）。
- 证据 `results/az/c/i-c-b4-report-2026-12-29.md`。

### 12.2 b5 三轮回扫

- 基点：TBX 11,153、撞形 285 组。
- 19 件，裁定 **591 行**；写库 **38 条**（TBX 11,153→**11,191**）；`writeplan-b5-2026-12-29.tsv` 38 行。
- counts 口径统一与校验器双契约；sq4 切片 40 行后停滞，余 48 行由主代理直裁（ADR-0034 常态）。
- 修 `human non-human chimeras` 译法去斜杠，消伪撞形。
- 证据日志改 `.txt`（`9182e6c8`，junk 日志规则禁 `.log` 入库）；`write-apply-b5-2026-12-29.txt`、`gates-b5-2026-12-29.txt`。
- 状态：12 完成／7 部分（7 件有余量：carnap 756／chaos 244／church 207／chance-randomness 156／consciousness-temporal 26／common-knowledge 22／counterfactuals 2）。
- 证据 `results/az/c/i-c-b5-report-2026-12-29.md`。

### 12.3 b6 四轮回扫（切片口径收口）

- 基点：TBX 11,191、撞形 285 组、撞形记录 600。
- 余量 **1,413 行**按件分段切 5 片（sq1–sq3 carnap 三段／sq4 chaos＋church／sq5 五小件）；裁定 1,413 行全裁尽。
- 写库 **19 条全部成功**（TBX 11,191→**11,210**）；`writeplan-b6-2026-12-29.tsv` 19 行；概念层 +19（D1 15／D2 4）。
- 撞形仍 285 组、记录 600（裸行 0、未留痕组 0），两门基线无需改动。
- 交件修正 4 处（sq3／sq4 多带 `slice` 列、sq3 counts CRLF、sq5 关系目标大小写、sq3 cap 依据订正）。**注**：其中「sq3 concepts 多列」实际只裁了 adjudication，concepts 归档切片仍为 7 列——2026-12-29 复核发现（见 `results/073-review-2026-12-29.md` §13.3 P3-e）。
- 状态：`checkpoint.json` = `b6-slices-done`；c.tsv **171 件全部完成**（含复核更正 20 件陈旧「部分」）。
- **波未闭合**：池 18,467 条 `new` 未逐条 triage，按 §10.1「入队者 0 未判」不成立。
- 证据 `results/az/c/i-c-b6-report-2026-12-29.md`。

### 12.4 b3–b6 累计与缺口（2026-12-29 复核）

| 项 | b3 | b4 | b5 | b6 | 累计 |
| ---- | ---: | ---: | ---: | ---: | ---: |
| 裁定行 | 1,450 | 1,831 | 591 | 1,413 | **5,285** |
| registered（合并台账） | 322 | 238 | 38 | 19 | **617** |
| 概念行 | 322 | 238 | 38 | 19 | **617** |
| TBX 收尾 | 10,915 | 11,153 | 11,191 | 11,210 | — |
| 撞形组 | 275 | 285 | 285 | 285 | — |

- 与 `write-apply` 日志逐条比对：**registeredNotWritten 0、writtenNotRegistered 0**（617 条实写无缺无多）。
- 切片 `counts.new_registered` 合计 622，比合并台账多 5（b3 4／b4 1 跨片同键降级未同步）——处置正确、计数列未同步，见复核 §13.3 P2-a。
- 全库 c 波 registered（含 12-29 前历史批 192）去重后 **809**，唯一键 0 重复，全部在 TBX 且全部有概念行。

