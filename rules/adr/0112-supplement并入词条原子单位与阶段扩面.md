# 0112. supplement 并入词条原子单位与阶段扩面

**状态**：accepted | **日期**：2026-12-04

> 本 ADR 只改“词条单位”与“阶段职责”，不改 `html/`、不改已译正文、不写 TBX。实施任务落在 `specs/071` W8；涉及任务账与 CLI 契约的改动另立任务，不在本 ADR 直接改码。

## 背景

2026-12-04 对 `html/` 全量只读评估（`specs/071-az-term-person-sweep/bin/supplement_crosswalk.py`，产物 `results/supplement-crosswalk.{json,md}`）测得：

| 项 | 值 |
| ---- | ---- |
| 次级页文件（`index.html`／`notes.html` 之外的全部 `.html`） | 545 |
| 涉及词条包 | 245 |
| 被本包 `index.html` 直接引用（body） | 509 |
| 仅被本包 `notes.html` 或其他次级页引用（chain） | 12 |
| 被单个外部词条包引用（cross） | 17 |
| 被 ≥2 个外部词条包引用（shared） | 2 |
| 无任何入边（orphan） | 5 |
| 基名与 catalog 正式 slug 相同（namesake） | 20 |
| 盘上有、`baseline/entries.json` 的 `files[]` 未登记 | 77 |
| `zh/` 已建 supplement 文件 | 16（成篇 6／仅 H1 10） |
| `zh/` 尚缺 supplement 文件 | 529 |

两条 shared：`goedel/incompleteness-hilbert.html`（本包 `goedel` ＋ 外部 `goedel-incompleteness`、`hilbert-program`）；`set-theory/basic-set-theory.html`（本包 `set-theory` ＋ 外部 `set-theory-constructive`、`social-procedures`）。20 件 namesake 中，`abduction/peirce.html` 对正式词条 `peirce`、`descartes-works/history.html` 对 `history` 均属“同名不同物”，按包归属不构成并条理由。

现行流程的五处缺口（2026-12-04 代码核验）：

1. **1.1 不覆盖**：`fetch_catalog.py` 只解析 `contents.html`，条目粒度为 `entries/<slug>/`，次级页增删不出现在四差集。
2. **1.2.1 发现不全**：`parser.parse_entry` 只扫 `index.html` 的相对链接，chain 挂接的次级页（如 `axiom-choice/choice-and-type-theory.html`、`logic-preference/figdesc.html`）不在首轮抓取清单，靠 `fetch_audit` 闭包补抓，补抓后又不回登 `files[]`（77 件账外的主要来源）。
3. **1.2.3 无判据**：`check_yuanwen_fidelity.iter_entries` 明确排除带点文件，`convert_supplement` 的转换回归无门禁。
4. **1.3.1 建账盲区**：`compare.py` 仅以 `kind=main` 的 sha 判“无变更”。主文未变、仅次级页变时返回 `changed:false`，不建账、不置空；而 1.2.5 的 `en_delta` 会报 `text`，形成断链。
5. **任务账无范围**：任务 JSON 只有单一 `zh_doc`，`rules/04` 要求“任务范围含补充材料”无载体，导致 197 个有次级页的词条只有 16 个中文 supplement 文件。

## 候选

- **A 维持附属**：supplement 按需处理，不纳入原子。代价是上述五缺口继续存在，zh 覆盖率无法度量。
- **B 每页独立成条**：每个次级页建独立 catalog 条目与任务。代价是 catalog／SUMMARY 膨胀 545 条，且 2 件 shared 无法确定唯一归属，与“词条=上游 `entries/<slug>/`”的目录同构原则冲突（ADR-0007）。
- **C 原子化＋阶段扩面**：一个词条包为一个原子单位，次级页随原子走完全流程；跨包引用只改链接不改归属。**采纳**。

## 决策

1. **原子单位定义**：一个词条原子＝`index.html` ＋ `notes.html`（存在时）＋ 该包目录内全部次级 `.html`（supplement／appendix／figdesc／proofs／bib 等）及其图片、脚本资产。slug 为唯一标识；次级页**不单独建条、不入 SUMMARY、不单独建任务、不设独立阶段号**。`zh` 侧对应 `<slug>.md` ＋ `<slug>.<base>.md` 平铺（ADR-0009 不变）。
2. **归属以物理包为准**：次级页归属其所在 `html/<slug>/` 目录。跨包引用（17 件 cross）不改归属、不复制文件，引用方保留跨包链接；shared 2 件仍归原包，引用方按“引用他包补充材料”处理，翻译与置空只由归属包发起。namesake 20 件不因基名与正式 slug 相同而并条或改名。
3. **孤儿与残件**：无入边的 5 件（`aristotle-de-motu/figdesc.html`、`aristotle-psychology/suppl1–4.html`）标 `orphan_retained`：留在包内、不入翻译范围、不删除（ADR-0062 冻结）；若属图注（`figdesc`）且主文图片依赖，随主文图注处理，不单列任务。
4. **发现口径改为包内全量**：1.2.1 的抓取清单＝`index.html` 直链 ∪ `notes.html` 引用 ∪ 包内已有文件 ∪ 闭包补抓结果；chain 12 件必须进清单。首轮抓取后即回登 `files[]`，闭包补抓件同步补登，消除账外件。
5. **1.1 增包内清单**：`baseline/catalog.json` 的条目增 `bundle`（包内文件名与 sha256 的有序清单），由 1.1.1 抓取半段落账；1.1.2 复核半段增“目录条目 ↔ bundle ↔ 盘面”三向差集，次级页增删在 1.1 报告可见。新字段增量添加，不改既有字段语义；不新立阶段号，职责寄于 1.1.1／1.1.2。
6. **1.2.3 扩面**：转换保真判据覆盖点号文件，映射规则 `html/<slug>/<base>.html → yuanwen` 等价物 `en/<letter>/<slug>.<base>.md`；判据沿用 I2／I3，不新造不变量。
7. **1.3.1 建账分支**：`compare` 在主件 sha 未变时，按 `bundle` 内次级页 sha 差异判 `supplement-changed`；命中者按原子条目建账（整件 `reopen --clear` 或按变更基名 `reopen --upstream-sync`），交人工选择，不自动整件置空。共享件（shared）只由归属包建账，引用包不重复建账。
8. **阶段覆盖义务**：
   - 1.1：包内清单与三向差集；
   - 1.2.1／1.2.2／1.2.3：全量抓取、全量转换、全量保真；
   - 1.3.1／1.3.3：原子建账、全页面源审计；
   - 2.1：术语与人名抽取源为原子全量 md（含点号文件）；波次台账增 `from_supplement` 列；
   - 2.2／2.3：初译与准确性校以原子为单位，主文与次级页同任务、同批、同判据；2.3 的逐节核销须覆盖每个次级页；
   - 3.x／4.x：审校与验收按原子签字，任一次级页仍为 H1 占位即原子未完成。
9. **任务账结构**：任务 JSON 增 `zh_docs`（数组，主文在首）与 `scope_files`（原子内 en 侧文件清单）；`zh_doc` 保留为主文兼容字段。完成判据＝`zh_docs` 全部非骨架，不以主文单独完成放行。契约修订（`task_ops`、`specs/001` CLI）另立任务，先出兼容层再切换。
10. **既有翻译重评**：`zh/` 现有 11 件有正文的词条全部复核。带次级页的 4 件按原子补齐：`japanese-aesthetics`（6 件已成篇，签原子完成）、`imprecise-probabilities`（2 件仅 H1，补译）、`axiom-choice`（缺 `choice-and-type-theory`，补译）、`logic-preference`（`figdesc` 判随图注或补译）。其余 7 件（`action`、`digital-art`、`environmental-aesthetics`、`habermas`、`kokugaku-school`、`logic-dynamic`、`newton-principia`）经包内清单确认无次级页后，各签“无 supplement”结论；不以“没看见”代替确认。
11. **量与顺序**：529 件缺件不单列翻译战役，随词条重译按原子自然覆盖；已译 4 件优先补齐。术语人名抽取在 071 W1／W4 内扩源，不新增波次。与 070 的 TBX 写回串行，不并行共树写同一批文件。

## 后果

- 正面：词条单位与上游目录同构；1.1 可见次级页漂移；1.3.1 盲区闭合；zh 覆盖率可度量（当前 16/545，成篇 6）；术语人名不再漏抽次级页。
- 负面：545 件进入抽取与翻译范围，工作量与锚点重建量上升；`catalog.json` 增字段需迁移与回归；`compare` 与保真判据改动须补测试；77 件账外件补登会产生一次钉账批量变更。
- 风险：shared 2 件的引用包若各自补译，会出现同一英文页两份译文；本 ADR 以“只由归属包建账”阻断，需在任务生成时校验。`figdesc` 是否属“译”存在解释空间，按“随主文图注”从宽处理，不单独计件。
- 回退：`bundle` 为增量字段，移除即回旧态；`zh_docs` 可回落 `zh_doc`；compare 分支可用开关关闭；次级页翻译可逐件撤回，不影响主文。

## 实施顺序（071 W8）

1. T062 交叉评估固化（已完成，脚本与结果入库）；
2. T063 账外 77 件补登与 `bundle` 字段设计评审；
3. T064 1.1.1／1.1.2 增包内清单与三向差集；
4. T065 1.2.1 发现口径改包内全量＋回登；
5. T066 1.2.3 保真扩面与回归样本（≥3 件：body／chain／shared 各一）；
6. T067 1.3.1 compare 分支与建账出口；
7. T068 任务账 `zh_docs`／`scope_files` 兼容层；
8. T069 术语人名抽取扩源与 `from_supplement` 台账；
9. T070 已译 4 件补齐与 7 件“无 supplement”确认；
10. T071 全量回归与收口报告。

## 不改变的事

- `html/` 冻结（ADR-0062）；`en/` 为忠实镜像；格式补丁仍按 `file` 限定。
- 词条命名与 SUMMARY 形态（ADR-0009）；次级页不进目录。
- 术语、人名的既有终态裁定（ADR-0091、`specs/013`）；本 ADR 只扩抽取来源，不翻终态。
- 阶段号派生性与禁写入（ADR-0097）；本 ADR 不新增阶段号。
