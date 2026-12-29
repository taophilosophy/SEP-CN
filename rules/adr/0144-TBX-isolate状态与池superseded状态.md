# 0144. 状态机扩展：TBX `isolate` 与池 `superseded`（修订 ADR-0094 状态集合）

accepted | 2026-12-30

## 背景

073-I c 波 P0-4 池回写复核暴露两处状态语义缺口，二者都不是数据错误，而是**状态机缺位**：

1. **TBX 缺“已裁定但暂不启用”状态**。b7 跨片 cap 超限时主代理用 `sep termbase withdraw` 把 8 条已裁定可立的术语（`basic laws`、`celestial bodies`、`communicative intentions`、`empirical knowledge`、`fair equality`、`legal norms`、`mental concepts`、`welfare state`）置为 `deprecated`。但 `rules/03-terminology.md` §90–91 对 `deprecated` 的界定是**旧译名弃用**（“旧译名，保留供追溯；不得在新译文中使用”），状态机为 `candidate → current → deprecated`。这 8 条是**新立术语、从未进入任何译文**，直接落 `deprecated` 既不合定义，也跳过了 `current` 阶段；据此在 `zh/shu-yu-biao.md` 里按“弃用”对待会造成误读（读者会以为曾用过并被废弃）。同批 b6 对同类情况（cap 超限）的处置是顺延为 `deferred`（见 `results/az/c/cap-deferred-b6-2026-12-29.tsv`），两批口径不一致。

2. **池缺“裁定推翻预筛”状态**。I-c 候选项在入队前经 `termbase prescreen` 自动预筛，被判 `rejected:自动预筛-<类别>` 者留在池内不动。人审（I 组裁定）可以推翻预筛——实测两例：`zhī`（池 `rejected:E4 非术语／留池`，b3 sq5 以 `B_check` 立“知”入册）、`Martin-Löf-Chaitin Thesis`（池 `rejected:自动预筛-残渣:外语残片`，b5 sq2 以 `B_check` 立“马丁-洛夫-柴廷论题”入册）。若只把 `status` 覆盖为 `published@<date>`，池内**不留预筛被推翻的痕迹**：事后追查“为何此条曾被机判拒绝”只能回到台账，池自身看不出裁决链，违反宪法“可追溯”与“零信任”（机判结论须可复议且复议留痕）。

同时，cap 口径在 b6／b7 两批间分裂：b6 按“每轮”顺延，b7 按“超限即撤回”处置。cap=4 的原文写在 `specs/073-residual-consolidation/i-az-sweep.md` 各批记录中，但**未定义是每轮还是永久**，留下解释空间。

## 决策

### 1. TBX 新增状态 `isolate`（用户 2026-12-30 裁定）

- **语义**：“已登记、译法已定，暂时不启用”。与 `deprecated` 的区别是**从未使用**而非**弃用**；与 `candidate` 的区别是**已过裁定**而非待议。
- **状态机**：`candidate → current → isolate → deprecated` 与 `current → isolate` 两条边允许；`candidate` 不得直接进 `isolate`（须先经裁定成为 `current` 或由 `termbase set --field status` 附理由显式越级）。`isolate → current` 允许（恢复启用），须附 `--reason` 与 `--date`。
- **渲染照常**：`render.rs` 的 live 过滤**只排除 `deprecated`**，`isolate` 保留在 `zh/shu-yu-biao.md`／`zh/ren-ming-biao.md` 渲染表内，译法与 `current` 同等可用。理由：`isolate` 的译法已经过裁定、可用于译文，只是本轮未排入写库名额；把已定译法从登记册撤掉会导致译审查不到该词，比“出现一条未启用的登记”危害更大。
- **计数**：`termbase check` 的摘要中 `isolate` 单列一档，不再并入 `current`；`sep check terms` 对 `isolate` 条目**不要求首现证据**（尚未进入译文，`coverage` 核验时为预期零命中）。
- **校验集合**：`tbx.rs::validate`、`tbx_export.rs::STATUSES`、`write.rs` 的 `set` 白名单、`checks/v2.rs` 的状态校验四处同时扩为 `{candidate, current, isolate, deprecated}`；`rules/tbx-profile.json` 的 `consistency` 同步。
- **CLI**：不新增子命令。置 `isolate` 走既有 `sep termbase set --key <k> --field status --value isolate --reason <r> --date <d>`（该路径已有 reason／date 硬校验），避免再多一个动词与一套审计措辞。

### 2. 池新增状态 `superseded`（用户 2026-12-30 裁定）

- **语义**：“原判被后位裁定推翻，以新判为准”。当前唯一在用的形态是 `superseded:rejected`——预筛判 `rejected` 而人审裁定入册。
- **字段**：三条并存，保证结构化可查——
  - `status` = `superseded:rejected`（前缀标明“推翻的是哪一类原判”）；
  - `prior_status` = 原判全文（如 `rejected:自动预筛-残渣:外语残片`），原样保留，不改写；
  - `superseded_by` = 推翻它的裁定标识（本轮为 `2026-12-30（073-I registered 回写）`），与 `termbase flow` 的 `published@<date>` 写法分工：`superseded_by` 记**谁推翻**，`status` 记**推翻后的类别**。
- **与 `published@` 的关系**：`superseded:rejected` **不是** `published@` 的替代。一条记录可以同时是“已入册”与“曾被人审推翻预筛”——回写时写 `status = superseded:rejected`＋`superseded_by = published@2026-12-30（…）`，即“推翻原判并已入册”。`flow` 的既有逻辑只认 `status == "new"` 才转 `published@`，故 `superseded` 记录不会被 `flow` 再次改写（幂等）。
- **消费口径**：任何“待裁”判据（triage 的 `new` 计数、`i_c_b8_rebuild.js` 的入队筛选、`termbase prescreen` 的重扫）**一律不得**把 `status` 前缀为 `superseded` 者当作 `new` 重新入队；判据统一为 `!status.startsWith("superseded") && !status.startsWith("published@")`。
- **schema**：`tasks/term-pool.json` 的 `meta` 增 `status_vocabulary` 说明块，登记 `new`／`published@<date>`／`superseded:<prior-class>`／`rejected:<reason>`／`held:<reason>` 五类，防后续再自创形态。

### 3. cap=4 为每轮上限（用户 2026-12-30 裁定，另见 ADR-0145）

cap 指**每一批（一轮）每件每轮最多 4 条 `registered`**，不是件的终生上限。超限者顺延至下一批（台账 `exit` 记 `deferred`，`basis` 注“跨片 cap 超限顺延至 <下一批>”），**不得**用 `withdraw`／`deprecated` 处置。据此 b7 的 8 条由 `deprecated` 恢复为 `isolate`（见决策 1：已裁定可立、本轮未排入名额），台账 8 行 `exit` 由 `registered` 改 `deferred`。

## 后果

- 正面：`deprecated` 恢复“旧译名弃用”单一语义，登记册不再出现“从未用过却被标弃用”的条目；`isolate` 让 cap 顺延有正规承载；池的预筛推翻可追溯，机判结论可复议且复议留痕；cap 口径统一，b8+ 不再重复 b6／b7 的分歧。
- 负面：TBX 状态从 3 值扩到 4 值，`tbx-profile.json`、四处校验、`termbase check` 摘要、渲染表头注释均须同批改；`isolate` 条目在登记册中无首现证据，`coverage` 核验会产生预期内告警，须在报告里说明而非当作缺陷。
- 机检：`sep termbase check` 与 `sep check terms` 必须全绿；`cargo test` 现有 42 项 terms 测试与 termbase 系列须全过；新增“`isolate` 条目渲染照常”与“`isolate` 不要求首现”两项回归测试。
- 回退：TBX 侧把 8 条 `isolate` 一次性 `set` 回 `current`（或按需 `deprecated`）；代码侧回退四处校验集合与 `tbx-profile.json`；池侧把 `superseded:rejected` 记录还原为 `new`／原 `rejected` 并删两字段。三处互不依赖，可分别回退。

## 涉及文件

- `rules/tbx-profile.json`（`consistency` 状态集合、`change` 段）
- `sep-core/src/termbase/tbx.rs`（`validate` 状态集合）
- `sep-core/src/termbase/tbx_export.rs`（`STATUSES`）
- `sep-core/src/termbase/write.rs`（`set` 的 `status` 白名单；`withdraw` 的语义注释补“cap 超限不得用此”）
- `sep-core/src/checks/v2.rs`（状态校验集合）
- `sep-core/src/termbase/render.rs`（过滤条件注释：只排 `deprecated`，`isolate` 照常渲染）
- `sep-core/src/termbase/flow.rs`（`published@` 转换的前置条件注释：`new` 才转）
- `baseline/termbase/terms.tbx`（8 条 `deprecated` → `isolate`）
- `tasks/term-pool.json`（614 条回写；2 条 `superseded:rejected`；`meta.status_vocabulary`）
- `specs/073-residual-consolidation/i-az-sweep.md`（§10.4 新增 cap 每轮上限）
- `specs/073-residual-consolidation/results/az/c/adjudication-b7-2026-12-29.tsv`（8 行 `registered` → `deferred`）

## 更正（2026-12-30 同日记事）

本 ADR 正文叙述以 b7 报告 §8.2(b) 的“8 条超 cap”为据。同日按台账行序重算（见 `specs/073-residual-consolidation/results/az/c/i-c-b7-report-2026-12-29.md` §11），实际：

- b7 真超限为 **13 条／5 件**（carnap 5、capitalism 3、categories 2、chinese-logic-language 2、causation-physics 1），原处置只覆盖其中 7 条、漏 6 条；
- campanella 的 `celestial bodies` 属**误顺延**（campanella 原始台账仅 3 条 registered，本不超 cap），已恢复 `current`。

决策本身不变（`isolate` 语义、每轮 cap、顺延不撤回均照本 ADR）；终态为 current 11,332／isolate 7／deprecated 0／total 11,339。正文中“8 条”处保留原文以存认识过程，处置以本更正节与 b7 报告 §11 为准。
