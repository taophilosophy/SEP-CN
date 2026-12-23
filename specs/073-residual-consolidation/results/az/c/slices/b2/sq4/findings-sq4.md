# slice-4（b2/sq4）裁定记录与待办

- 片：073-I-c 第二批 / b2 slice-4（28 件，cap=3）
- 日期：2026-12-10
- 性质：只读裁定。写库由主代理串行执行；本目录不含版本库改动。

## 1 待回源（exit=verify，共 6 条）

| slug | key | 暂定译法 | 待补内容 |
| --- | --- | --- | --- |
| cosmological-argument | absolute explanation | 绝对解释 | 仅见于 `cosmological-argument.argument-strong`；与 complete explanation 对举，无对口中译（上一批遗留，仍不写） |
| cosmological-argument | complete explanation | 完备解释 | 「完备／完整」择一需凭证（上一批遗留，仍不写） |
| critical-phil-race | métissage | 混融 | Glissant 术语，另有「混血／族际混杂」，无对口中译 |
| common-ground-pragmatics | container view | 容器观 | 中文文献多径述「把共同基础视为可能世界集合的观点」，未定译 |
| contractarianism | tuistic preferences | 涉他偏好 | Sugden 术语（tuistic 取自拉丁 tuus），无对口中译 |
| contradiction | borderline contradictions | 边界矛盾 | 「边界／边缘」择一需凭证 |

上一批其余 4 条 verify（mapping account、group intentions、structural counterfactuals、causal relata）分别属 computation-physicalsystems、collective-responsibility、causal-models、causation-metaphysics，不在本片。

## 2 类型纠偏（候选池 type 误标）

按语义改正后登记（不改池，仅在本片列改 type）：`homogeneity principle`（person→phrase）、`opera theologica`／`expositio physicorum`（person→work）、`philosophical inquiry`（person→phrase）、`clinical equipoise`、`conversion factors`、`context set`、`transcendental self`、`fundamental mind`、`abstract machine`、`tuistic preferences`（person/italic→phrase）、`métissage`（→foreign）。`van gulick`（person）确为人名，按非术语驳回到 persons 范围。

## 3 与既有库的复用与去重（不重复登记）

1. **合并键已存在**：`rule-consequentialism` 候选为拆分形，库内已有 `Rule Consequentialism / rule-consequentialism`（规则后果主义）。V8 按精确折叠比对不报错，但**不得新建**，本片不入册。
2. **单复数/别名形已在库**：`binary sequences`→`binary sequence`（二进制序列）、`place selections`→`place selection`（位置选择）、`ml-random sequences`→`ml-random sequence`（Martin-Löf 随机序列）、`prioritarianism`→`prioritarian / prioritarianism`、`chemical bonding`→`chemical bond`（化学键）、`conscious mental state`→`conscious mental states`（意识心理状态）、`future contingents`→`future contingent event / future contingents / future contingent`（未来偶然事件）、`superior people`→`junzi`（君子）、`real number`→`real numbers`（实数）、`pos tagging`（词性标注）、`homogeneity`（同质性，本片只登 `homogeneity principle`）、`kalām`（凯拉姆，上一批已确认）。
3. **文内主键已在库**：`yijing / i ching`、`daodejing / tao te ching`、`computational linguistics`、`capability approach`、`constitutionalism`、`computer science`、`philosophy for children`、`common ground`、`indicative conditionals`、`contractarianism` 均不重登，只作 `relatedConcept` 的上位/关联目标（按库内精确大小写，如 `Yijing / I Ching`、`Constitutionalism`、`Confucianism`、`Causation`、`Dao`、`Sensation`）。

## 4 并键申请（交主代理，本片不自行并键）

1. `rule-consequentialism` 拆分形与既有合并键同指，建议走别名白名单，不新开行。
2. `necessary propositions` / `contingent proposition` 为对举的互斥两类，**不并键**、分列；`molecular species`、`text corpora` 与库内 `scientific corpus` 非同一概念，不折叠。
3. `philosophical inquiry`（哲学探究）与同件 `philosophical thinking`（哲学思维）语义相近但分属「群体探究活动」与「个体思维取向」，本片只登前者，后者留 deferred，是否并键待裁。

## 5 疑似撞形（只标疑似，交 073-D 组）

- `决定论式机遇`（deterministic chance）与库内 `objective chance`＝客观机遇：**异形不同义**（前者为决定论世界中的机遇赋值），不构成撞形。
- `侵蚀性未来`（undermining futures）与中文既有译法「自我消解的未来」：**异形同指**，若 D 组统一为后者，需连带改本条。
- `全域后果主义`（global consequentialism）与「全局后果主义／整体后果主义」：**异形同指**，建议写库前统一为「全域后果主义」（依据 SEP 中译）。
- `同质性原理`（homogeneity principle）与库内 `homogeneity`＝同质性：上位—下位关系，非撞形。

## 6 低频特批

无。本片入册 59 条 freq 均 ≥5（最低为 `constructive analysis`、`molecular species`、`resourcism`、`instituted signs`、`anti-black racism`、`philosophical inquiry` 等 freq=5），未作特批，未放宽阈值。

## 7 未决

- **consciousness（10 条队列，0 入册）**：候选（van gulick、conscious、priori、depend upon、relevant sort、conscious mental state、nonconscious items…）或为人名、或为行文片段、或已被库内 `consciousness`、`conscious mental states`、`qualia`、`phenomenal consciousness` 覆盖；余 6 条留后续批次。
- **cordemoy（2 条队列，0 入册）**：`discernement` 为法语原词，需法语哲学语境核证，暂挂（exit=deferred）；`cordemoy claims` 为引述片段，驳回。
- **children**：`philosophical thinking`（freq 9）语义与已登 `philosophical inquiry` 近，暂留 deferred。
- **chemistry**：`modern chemistry`（近代／现代化学）择一未定；`dimethyl ether` 属物质名而非术语，均未入册。
- **cosmology-theology**：`physical eschatology`（物理末世论）多译未核，留 deferred。
- 工作/著作名 4 条以 `work_line` 单列、不入概念行：`harry stottlemeier’s discovery`《哈里·斯托特迈尔的发现》、`analects`《论语》、`opera theologica`《神学著作集》、`expositio physicorum`《物理学注疏》。

## 8 口径声明

- `adjudicated`＝该件在本片写出的裁定行数（含 registered／verify／reject／work_line）；`deferred`＝queue − adjudicated，即未触及的余量，与第一批同义。逐件闭合已由校验器 V7 通过。
- `from_supplement`＝入册条目中候选标记 `from_supplement=1` 的条数，本片合计 2（undermining futures、necessary propositions）。
- `relatedConcept` 只指向 `baseline/termbase/terms.tbx` 既有键，按库内**精确大小写**书写（如 `Constitution`、`Big Bang`、`Causation`、`Sensation`、`Dao`），不指向本批新键，至多 2 条，格式统一 `上位：X；关联：Y`。
- `D_grade`：`A_direct` 记 D1，`B_check`（多译择一或需核证）记 D2。
- `anchor`：补充页专见条目记父 slug 的精确页名（`chance-randomness.basic-chance`）；其余记 slug。
- 依据中的「WebSearch 核证 2026-12-10」均指本轮实际检索（来源名写在行内：科普中国、中国胸心血管外科临床杂志、百度百科、Enshi 州中院、成都法院网、中国法学网、CNKI、aiwiki、Edgepedia、gklibrary、Springer、HyRead、台大哲学系、《超越、内在超越与超越生死》等）；未检索者写「无对口中译，待回源」。

## 9 收工自检

1. 逐件闭合：`adjudicated + deferred + missing_concept == queue`（28 件全通过；合计 queue 1007、adjudicated 75、deferred 932）。
2. `concepts` 59 行 ＝ `new_registered` 合计 59；`D_grade` 仅 D1（47）／D2（12）。
3. `subjectField` 59 条全取 `tools/data/subject-fields.json` 的 canonical 值（中国哲学 7、形而上学 5、一般科学哲学 5、物理科学哲学 5、计算与信息哲学 5、法哲学 5、政治与社会哲学 5、逻辑学与逻辑哲学 4、应用伦理学 4、近代哲学 3、数学哲学 3、规范伦理学 2、现代哲学 2、性别、种族与性哲学 2、语言哲学 1、中世纪哲学 1），自由文本 0。
4. `grade` 仅 A_direct（47）／B_check（18，含 6 条待回源）／W_work（4）／C_deferred（6）；`exit` 仅 registered（59）／verify（6）／work_line（4）／reject_fragment（4）／reject_trunc（1）／deferred（1）。
5. 自跑 `python specs/073-residual-consolidation/bin/azc_slice_validate.py --slices specs/073-residual-consolidation/results/az/c/slices/b2 sq4` → `TOTAL problems = 0`。
6. 自报：**28 件；入册 59 条；deferred（未裁定余量）932 条；待回源 6 条。未写库、未提交、未跑 audit。**
