# specs/097 — 密度基线两条存量清零与未舍入判定

- 编号：`specs/097-density-baseline-clearance`；立项日期：2027-01-01
- 状态：**本地验收通过**（远端 CI 结论以推送后 GitHub Actions 复核记录为准）
- 承办：主代理（隔离工作树实施，未派生子代理）
- 上位：宪法、`rules/08-intent-first.md`、`rules/02-style.md`、`rules/04-translation-workflow.md`、`tasks/README.md`、ADR-0033、ADR-0054、ADR-0103、ADR-0160、ADR-0164

## 0 方向声明（`rules/08` §1）

| 字段 | 内容 |
| ---- | ---- |
| 意图复述 | 用户 2027-01-01：“暂不推进073，先解决其他问题”——落实原执行结果遗留事项 1（`axiom-choice` 的“一个”与 `japanese-aesthetics` 的破折号两条密度硬门基线存量整改并从基线移除），同时修复复核发现的密度判定舍入精度漏洞。 |
| 目标 | ① 两篇按 `rules/02` 回源语义整改至远低于 6.0/千 N 单位；② `rules/density-baseline.json` 两条全部移除（`entries=[]`），全量 `sep check density --all` 的 `violations` 与 `baseline_suppressed` 均为空；③ 阈值与棘轮比较改用未舍入原始比值；④ 任务 `state` 与 `steps` 不动，`evidence` 按授权补记；⑤ 逐处前后对照与机检凭证落盘。 |
| 非目标 | 不推进 073 任何任务与 `zh/PROGRESS.md`；不改 `en/`、`html/`、术语 TBX；不机械全局替换“一个”或破折号；不自签 `sg-03` 终审、不伪造第二人审或六轴补课记录；不改变阈值 6.0 或最小 `units` 500。 |
| 验收判据 | ① 两篇 `yige_per_1000` 与 `per_1000` 均 `< 6.0`（实测 0.48 与 2.09）；② `sep check density --all` 退出 0 且 `files_scanned=2423`、`violations=[]`、`baseline_suppressed=[]`；③ 两篇定点 `style`、`pairs --gate`、`terms --docs`、`math-zh --strict`、`academic --strict` 与 `taskfile --strict`、`pairs --gate --all` 全部退出 0；④ 任务 JSON `state` 仍为 `done` 且 `steps` 序列化逐字节不变；⑤ 未舍入反例单测通过（`12000/1999` 判错、`12000/2000` 放行）。 |
| 作废条件 | 发现任一句改写改变原命题或数学量词语义（∃ 变唯一、保留条件丢失）；发现全局机械替换痕迹；门禁或基线未清零即声称清零；擅改 `state` 或 `steps`；删除合法起止一字线。 |
| 约束与代价 | 受并发会话占用主工作区影响，全部工作在隔离工作树与独立构建目录进行；两篇仅主代理单审，无第二人独立通读，局限显式记录；不补跑与任务无关的六轴引文/逻辑骨架清单。 |
| 适用规范基线 | GB/T 15834-2011 §4.10（破折号）、GB/T 19682-2005（差错处置参考）、ISO 5060:2024（Style/Linguistic 维度参考，不认证）；`rules/02`、`rules/04`、`tasks/README.md`、ADR-0033/0054/0103/0160。 |

## 1 流程选择依据（为什么不走 reopen／revert-state 全链）

* `sep task reopen` 会把 `done` 置为 `pending`，`pairs --gate` 对 `pending` 一律 fail-closed；随后 `task clear` 会把正文抹成 H1（全量重译，非本次目标）。
* `revert-state` 目标点仅 `rv-01`／`rv-02`，再 `advance` 须依次经过 `rv-03`–`rv-08` 六轴 `axis_gate`（实测两词条在未建六轴报告时需补约数百处引文全字段清单与散句骨架），与“清理两条密度硬门”目的错位。
* `tasks/README.md` 明文允许补写 `evidence` 等叙述字段且不手改状态字段；结合 ADR-0054“已 done 件维持 done”与 ADR-0103 单审偏离登记，采用**正文回源精修＋顶层 `evidence` 补记＋规格结果留证**路径，状态保持 `done` 且所有机检不变量满足。

## 2 结果文件

* [results/axiom-choice-yige.md](results/axiom-choice-yige.md)：逐处回源改写对照与机检凭证。
* [results/japanese-aesthetics-dash.md](results/japanese-aesthetics-dash.md)：逐处回源整句重译对照与机检凭证。

## 3 回退

* 代码精度回退与基线空数组保留见 ADR-0164 四件套；正文如需复查以本规格结果表逐处反向核对，禁止机械全局回滚。
