# 073-I AZ 条目遍历与术语／人名抽取（原 074 并入）

- 归属：`specs/073-residual-consolidation` I 组；原 `specs/074-az-sweep-execution` 于 2026-12-04 并入本组并销号。
- 前置：`073-A0` 签门。未签只可只读试跑，不得写 TBX／登记册。
- 执行方：可由用户指定的其他模型／会话执行；任务归属仍为 073，回传交 073-Z4／Z5／Z7。
- 历史正本：原 074 的 spec／任务书／plan；本文件取其执行面，冲突以 073 任务书与用户裁定为准。

## 1 目标与边界

- 27 波遍历 1,873 件目录主件；抽取源为词条原子全量（主文＋同目录 `<slug>.<base>.md` 次级页）。
- 三源对账（候选／TBX／池）；逐条裁定；概念行随波生成；人名收口；每波 manifest＋四跑；最终回传。
- 不做：翻译正文、改 `zh/`／`en/`／`html/`、迁工具、改 CI、删 Python、W3 关系、W5 L1／L3／L4／L5、W6 引文、W8 既有译件重评（这些属 073 B–H）。
- 不把整句引文登记为术语；Q／Q-T 交 073-F。不重裁 DC-1／2／3、T050、shared 归属；未裁标阻塞。
- 禁子代理（ADR-0034）；写库单线程；并行只到 manifest。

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
| 目录主件 | `zh/<letter>/<slug>.md` | 遍历单位；只读；1,873 件 |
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
| 073-I-p | `p` | 164 | 2 | 073-I-e | `e` | 99 | 15 |
| 073-I-a | `a` | 161 | 3 | 073-I-g | `g` | 49 | 16 |
| 073-I-s | `s` | 160 | 4 | 073-I-j | `j` | 38 | 17 |
| 073-I-l | `l` | 144 | 5 | 073-I-k | `k` | 36 | 18 |
| 073-I-m | `m` | 139 | 6 | 073-I-w | `w` | 36 | 19 |
| 073-I-f | `f` | 96 | 7 | 073-I-q | `q` | 33 | 20 |
| 073-I-d | `d` | 92 | 8 | 073-I-o | `o` | 21 | 21 |
| 073-I-r | `r` | 85 | 9 | 073-I-v | `v` | 15 | 22 |
| 073-I-i | `i` | 76 | 10 | 073-I-z | `z` | 6 | 23 |
| 073-I-t | `t` | 70 | 11 | 073-I-u | `u` | 4 | 24 |
| 073-I-b | `b` | 63 | 12 | 073-I-x | `x` | 3 | 25 |
| 073-I-h | `h` | 61 | 13 | 073-I-y | `y` | 2 | 26 |
| — | — | — | — | 073-I-1 | `1` | 1 | 27 |
| — | — | — | — | — | 合计 | 1,875 | — |

> 2026-12-09 上游同步后重钉：`art-ethical-value`（a）与 `taxation`（t）两件 intake，总数 1,873→1,875；新基准与漂移见 `results/az/p0-preflight-2026-12-09.md`，其余 25 节件数不变，I-c 仍 171 件。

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
| 波次 TSV | `results/az/<节>.tsv` | slug／标题／源侧词数／候选数／新登记／缺概念／from_supplement／状态／凭证；1,873 行总 |
| 裁定 TSV | `results/az/<节>/adjudication.tsv` | key／type／freq／docs／档／译法／依据／出口 |
| 概念 TSV | `results/az/<节>/concepts.tsv` | key／definition／subjectField／relatedConcept／D 级／锚点 |
| 人名 TSV | `results/az/<节>/persons.tsv` | name／译法／籍属／生卒／依据／状态 |
| manifest | `tasks/manifests/<日期>-az<节>.json` | 波次／节／slug／新增／改字段／formerId／依据／日期／owner／门禁 |
| 门禁日志 | `results/az/<节>/gates.log` | 四跑命令、退出码、摘要 |
| checkpoint | `results/az/<节>/checkpoint.json` | 波次／件数／候选／新增／缺概念／未决／门禁／日期／token |
| 回传 | `results/az-handback.md` | 27 波计数／1,873 行／9,244 概念／5,484 锚点／545 原子／人名／未决／索引 |

## 8 Token 控制与停止条件

- 一波一批；不把全库正文装进上下文；已签波只读 TSV／manifest。
- 单波候选 >2,000 行按 slug 段子批次；子批次也写 checkpoint；单波 token 超预期 2 倍即停。
- 停止条件：A0 未签／基准漂移；写库冲突；锚点失败 >10%；概念 D3 >20% 或空壳 >0；人名终态下降；三源差 >1% 无解释；门禁红无法归因；需改判据／受控域／抽取源。
- 红则停手，回 073-A 或请用户裁；不自行降级。

## 9 验收

- 27／27 波；1,873／1,873 行；缺件列原因。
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

### 10.2 并行授权（2026-12-10 当轮授权；2026-12-27 起常设，ADR-0136）

- **常设授权**（用户 2026-12-26 裁定，ADR-0136）：073-I 组的只读裁定切片可由主代理滚动多个子代理，**范围只限 073-I**；073 关闭（Z8）即失效，用户可当面撤销。2026-12-10 的当轮授权是本链路的首次试金石，已被常设授权取代。
- 边界：子代理**只读裁定**，产出 TSV／manifest 草稿，落 `results/az/<节>/slices/sq<N>/`；**写库仍单线程由主代理执行**，子代理产物是待核草稿、不是登记，主代理逐条核对后才进写队列；子代理不得再扇出、不得写 `baseline/`／`zh/`／`en/`／`html/`／`tasks/`／`journal/`、不得调用 `sep termbase` 写命令、不得提交。
- **整片退回**：核对发现依据与实际检索不符、使用禁用通道（CNKI 翻译助手）、机械替换译法或越界写入，该片整片退回重做并记 `execution-log`；同一子代理二次退回即停用该链路。
- 契约：`results/az/c/slices/BRIEF.md`（本批共用，含硬边界、判据、输出列定义）。
- 定位：本批为并行链路的**试金石**（ADR-0039／`rules/08` §10），首批 30 件；验过后按 39 件／片扩量。

### 10.3 档位口径（本批起，不追溯历史）

- `A_direct`：学界通行直译且依据可指既有 zh 译／权威辞书，无需联网核证。
- `B_check`：需联网核证、多译法择一或存疑后定，依据须留检索日期与来源名。
- 存量 204 条均记 `A_direct` 而依据含“Tavily 核证”，属档位口径不一致；**本批起按上表执行，存量重定归 Z7 复算，不追溯改写历史登记**。
