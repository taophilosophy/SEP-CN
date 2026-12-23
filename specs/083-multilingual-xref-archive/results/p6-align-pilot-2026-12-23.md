# 083 P6 试点：段落级 0 信任对齐与术语／人名提取（2026-12-23）

> 依据：用户 2026-12-23 指令（原文链接非必要、083 并入整体校对流程、0 信任、段落为单位、先查中文译本质量再交叉校对、独立结构化存储、复用至 073 术语表／人名表）。
> 归属：083 为 073 子任务（`specs/073-.../ren-wu-shu-073.md` §13）；流程定义见 083 `spec.md` §11。

## 1 方法与数据

- 底本：`en/<letter>/<slug>.md`，按 `##`／`###` 节切分，节内按空行切段；`p_id = <slug>#s<节>.p<段>`。
- 译本：`baseline/xref/texts/zh-Hans/<slug>--<item_id>.md`，先剥 `sep-xref` 头与来源行；有节标题者按标题切节，无节标题者按全文段序比例映射（`p_id = <slug>#d.p<段>`）。
- 对齐：节按顺序；节内若中文段数少于英文段数，按比例把多个英文段并入一个中文段，记 `mapping=merged`；不做段落级语义对齐（不声称逐句对应）。
- 质量：仅用可复算的启发式指标——`len_ratio=zh_chars/en_chars`（中文常态 0.15–1.2）、整节缺失、段数不符、未译英文长串（≥25 字母连续串）、无节标题。全部标 `open`，须人工复判，不得直接改 `zh/`。
- 词条：从中文正文抽取「中文（English）」括注为 term、拉丁文人名串为 person、节标题为 toc；与 TBX 的冲突一律 `unchecked`，交 073 队列。

## 2 首批试点（3 条中文 admitted）

| 条目 | 对齐段 | merged | 低置信 | 质量标记 | 词条候选 |
| ---- | ----: | ----: | ----: | ----: | ----: |
| `weixin-cn__moral-dilemmas`（道德困境） | 75 | 18 | 44 | 56 | 93 |
| `weixin-cn__concepts`（概念，无节标题） | 129 | — | — | 1 | 81 |
| `zzzx__legitimacy`（政治正当性） | 306 | 20 | 233 | 252 | 571 |
| **合计** | **510** | 38 | 277 | **388** | **747** |

质量标记分布：`possible-addition` 247、`possible-omission` 108、`paragraph-count` 29、`section-missing` 2（legitimacy 的参考文献／补充节未译）、`section-extra` 1、`no-zh-headings` 1（concepts 译本无节标题）。

## 3 首批可读结论（待人工复核，不作定论）

1. **节标题缺失**：`concepts` 译本无「1./2./3.」节标题，仅靠正文分段；交叉校对时无法按节定位，须先补目录/节标题，否则只能全文段序参照。
2. **整节未译**：`legitimacy` 有 2 节在中文译本中整体缺失（对应英文参考文献/补充部分），属 🔴 级结构缺口，须优先核对是否为译者省略。
3. **段数不符普遍**：三条均有 `paragraph-count` 差异，中文常把英文 2–3 段合为 1 段；`merged` 38 处属常态，但需逐处核对合段是否漏句。
4. **术语/人名候选**：747 条候选中以括注术语为主（如「证成（justification）」「公意（general will）」类），人名以拉丁串抽取为主，须与 `terms.tbx`、`persons.tbx` 比对后才能判冲突。

## 4 产出与复算

- `baseline/xref/align/align.jsonl`：510 行，`sep-cn-xref-align/1`；字段见 `baseline/xref/align/README.md`。
- `baseline/xref/align/quality.jsonl`：388 行，`sep-cn-xref-quality/1`；全部 `status=open`。
- `baseline/xref/align/lex.jsonl`：747 行，`sep-cn-xref-lex/1`；`conflict_tbx` 全为 `unchecked`／`na`。
- 复算：`sha256` 逐行记录 `en_sha256`／`zh_sha256`；可用脚本重算比对。`sep check xref` 不受影响（align 目录不在 xref 门禁范围内），仍 0 违规。

## 5 下一步（待批准后执行）

1. 把 `lex.jsonl` 与 `terms.tbx`／`persons.tbx` 做机器比对，产 `conflict` 清单交 073 写队列（只提案，不写库）。
2. 对 388 条质量标记按 🔴→🟡 人工复判，`confirmed` 者进入 083 校对记录，形成「可改进点」清单。
3. 扩展试点到其余 27 条中文 admitted（含 `moral-responsibility` 日译仅作结构参照，不参与中文质量判定）。
4. 为 align/quality/lex 增加幂等重放脚本与门禁（当前由 `sep check xref` 外置，暂不纳入 `--all`）。

## 6 边界声明

- 未改 `zh/`、`zh/SUMMARY.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`，未写 TBX。
- 非中文译本（葡 SIF、日 早稻田、俄 等）不翻译，不参与中文质量判定。
- 本报告与 JSONL 均为**启发式候选**，不构成对任何译本的质量定论。
