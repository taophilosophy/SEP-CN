# 073 G 组独立部分全量复核（2026-12-06）

- 基点：HEAD `ff0c083a7`＋工作树 6 项并行改动（非 G 组）
- 方法：对事实源现查／复跑，不引用卡内结论；G1 逐件、G2 逐验收项
- 结论：G1 与 G2 可独立项复核**全部一致**；发现并修正 2 处文档偏差、1 处别人线模板过期、1 个新账实差异待后续

## 1 G1 复核（11 件既有译件）

### 1.1 名单

判据重跑（`zh/<节>/<slug>.md`、非点号、正文 >5 行、排除 `qian-yan`／`guan-yu`／`fang-fa-lun`）：全库 23 个 >5 行文件，字母节恰 **11 件**，行数／字节与 `supplement-recheck.md` 逐件相等（habermas 1151／205097 至 digital-art 341／76765）。

### 1.2 四件带次级页

| 词条 | 包内次级 html（现查） | zh／en 点号 | 复核结果 |
| ---- | ---- | ---- | ---- |
| japanese-aesthetics | 6 个（ginkakuji、ginkakuji-kinkakuji、late-spring、ryoanji、splashed-ink、tokyo-story） | 7／7 | 6 件 zh／en 行数与图片数全等（15/3、19/4、25/9、29/10、11/1、21/6），html `<img>` 恒多 1 为 SEP 站标；**成篇** |
| imprecise-probabilities | supplement-formal／supplement-historical | 3／3 | 2 件仍为 1 行／57 字节占位；主文 764 行 |
| axiom-choice | choice-and-type-theory、notes | 1／2 | `zh/a/axiom-choice.choice-and-type-theory.md` 不存在；en 侧存在；**缺件** |
| logic-preference | figdesc | 1／2 | `zh/l/logic-preference.figdesc.md` 不存在；主文 493／499 行仍自指“扩展说明见补充材料”；**补译裁定成立** |

### 1.3 七件签注

- 无次级 html（bundle 仅 index 或图片）：habermas、environmental-aesthetics、logic-dynamic、kokugaku-school、digital-art。
- action／newton-principia：bundle 有 `notes.html`；en 主文各 1 个 `## Notes`、zh 主文各 1 个 `## 脚注`（复核 `grep -c` 均为 1），notes 并入主文，非独立原子。
- 7 件 en／zh 点号数均为 1／1，无遗漏次级页。

**G1 结论**：与 `results/supplement-recheck.md` 一致，0 偏差；4 个待译单元现状未变（未擅自补译）。

## 2 G2 复核

| 验收项 | 复跑／现查 | 与 W8 对照 |
| ---- | ---- | ---- |
| fidelity | `sep check fidelity`：`checked=2418`、`issue_total=0`、`math_asymmetric=0` | 一致 |
| 77 件账外 | `entries.files` 77／77 在位；`sha256`／`bytes` 不符 0；kind 全 supplement；`orphan_retained=5`；缺失 0 | 与 `a5-1-report.md` 一致 |
| compare 三分支 | release 二进制已含 `--bundle`；四例重跑：主文＋补充变 exit 1／kind=main、仅补充变 exit 1／kind=supplement、shared 归属包 exit 1／kind=supplement、shared 引用包 exit 0／changed=false | 一致 |
| check_all | 27 项；复核时点 3 红，均非 G 组：① `unittest` 5 个 `test_rust_parity`（C2 的 false-positive 过滤未同步 Python oracle）；② `判据登记表一致性` ST5（`specs/060` 并行在途改动，T／q marks 源目录）；③ `目录四方重放网络` G4／G5（上游 contents 快照 `20261205T230102Z` 新增 `art-ethical-value`、`taxation`，1,873→1,875，待 intake）。`doc-size` 已绿；`流程 v2` 本轮修绿（见 §3） | 红项由复核前 2 项变为 3 项，新增项均为外部事实（并行在途／上游漂移），非 G 组回归 |

### 2.1 数字校正

- `catalog.bundle` 非 `index.html` 的 html 现查 **1,233**＝`supplement` 545＋`notes` 684＋未映射 4。W8 原文“约 688 个 notes”应为 **684**，已校正；545 口径准确。

### 2.2 新发现：4 个 notes.html 未入 entries

`html/epiphenomenalism/notes.html`、`html/geometry-19th/notes.html`、`html/logical-constants/notes.html`、`html/numenius/notes.html` 在 `catalog.bundle` 中存在，但 `entries.files[]` 无对应条目（前 3 件词条只有 `index.html`，geometry-19th 有 supplement／vita 但无 notes）。不属 A5.1 的 77 件（其清单只覆盖 supplement 类），登记为账实差异，交 A5.1 追加或 Z 组处理。

## 3 本轮顺手修复（非 G 组，但阻塞 check_all）

- **归档模板 release sha 过期**：`specs/064-flow-spec-audit/results/t174-archive-template.json` 的 release 条目指向 `tasks/h/habermas.json`，该文件在 A5.6 全量回填（`f902eef0d`）后已变；模板仍记旧 sha `653c9f41…`。重算为 `1489315b…` 后 `check_v2` 6 项全过、`check_governance` `ok=true`。
- 修复只改模板一个 sha 字段，未改任务账、未改 release 语义。

## 4 复核结论

- **G1**：100% 通过，无偏差。
- **G2 可独立项**：fidelity、77 件、compare 三项复核通过；check_all 的三项红均为外部（C2 parity、`specs/060` 并行在途、上游新增 2 词条待 intake），非 G 组。
- **G2 全收口**：仍等 C2 同步 Python oracle、上游 2 词条 intake 与 073-I 概念覆盖回传；本复核不改变“不写 W8 完成”的结论。
- 修正项：W8 的 notes 数字（688→684）、模板 sha、4 件 notes 差异登记；新增“上游 2 词条待接入”未决项。
