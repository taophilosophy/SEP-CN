# 2026-11-28／29 主干合并全量复审

* 复审日期：2026-11-29
* 复审范围：2026-11-28 00:00 +0800 起合入 `main` 的全部变更，快照 `7647d6f77`（含 PR #59 合并 `46b4f09e` 及其后提交）
* CI 口径：以 GitHub Actions 实际运行记录为准，不以本地“应该会过”代替

## 1 范围澄清

GitHub PR 列表核对：2026-11-28 至 2026-11-29 期间**没有其他已合并 PR**，唯一 PR 是 #59（本会话建立、SonarCloud 通过后合并，合并提交 `46b4f09e`）。其余变更均为主干直接提交，共 96 个提交、360 个文件。因此“已合并 PR 全量复审”按“该时间窗内全部主干合并变更”执行。

## 2 CI 实际运行证据

### 2.1 PR #59

| 项 | 结果 |
| ---- | ---- |
| 最终 head | `e21bb83f4` |
| SonarCloud Code Analysis | **pass**；check run 标题 `Quality Gate passed`，0 new issues、0 hotspots、0 duplication |
| 其他 PR 检查 | 34 项 pass，0 fail／pending |
| 合并 | `46b4f09e`，2026-11-28T21:09:55Z |
| 合并后主干 | `checks.yml` + `codeql.yml` 均 success |

### 2.2 主干 HEAD `7647d6f77`

| 工作流 | 运行 | 结论 |
| ---- | ---- | ---- |
| 仓库一致性门禁（矩阵） | `46201339555` push | success |
| CodeQL | `46201339551` push | success |
| EN 互转漂移巡检 | `46207669588` 手动 dispatch | success |
| SEP 上游目录漂移巡检 | `46207672560` 手动 dispatch | success |

HEAD 的 check runs 共 29 项，全部 `success`。

### 2.3 逐提交覆盖

对 96 个提交逐一查询 GitHub check runs：

* 85 个提交自身全部检查 success；
* 11 个提交含 cancelled／failure／无 run：4 个 failure（下表前四行）、6 个仅 CodeQL cancelled、1 个无自身 run（`1f7feead2`，随下一提交 `e5d8fa226` 的 push 检查覆盖，后者 success）。

| 提交 | 现象 | 根因 | 后续处置 | 末态 |
| ---- | ---- | ---- | ---- | ---- |
| `762dcdc63` | 单体文件大小／管线单元测试 failure | `specs/064/spec.md` 1019 行／101920 字节，超 1000 行阈值 | `c5076c153` 压缩至阈值内 | 绿 |
| `0aa618bd0` | CodeQL python failure | CodeQL autobuild 读取不存在的 `script/` | `c1979b0e0` 从 paths 去掉 `script/` | 绿 |
| `ca950922c` | 图片引用完整性 failure | 33 处悬空引用（当批资产未齐） | 后续图片补齐／路径修复 | 绿 |
| `5fa55477f` | 目录漂移巡检 failure | 仍按旧根路径读 `SUMMARY.md`，文件不存在 | `71932cb41` 修复 S16 迁移后路径 | 绿 |
| `fecb08347`、`88807e946`、`53b72a2a2`、`dd1c39f90`、`91ac6d576`、`36f190f23` | CodeQL cancelled | `cancel-in-progress: true`，被后续 push 取代 | 后续提交的 CodeQL 运行 success | 绿 |

结论：窗口内确有真实红灯，但均为“当批未收口、下一提交修复”的正常迭代；最终树与 HEAD 的实际 CI 全绿，无遗留失败。

## 3 复审通过项

1. `python tools/check_all.py`：24 项全绿。
2. `python -m unittest discover -s tools/tests`：876 tests OK（skip 2）。
3. 全部改动 JSON/NDJSON/YAML 语法：87 个数据文件 0 解析错误。
4. 16 件改动词条：`check_academic --docs ... --strict` 无硬错误；`check_pairs --gate --all` 对这些件 0 issue；`check_terms`／`check_math_zh`／`check_quotes` 全绿。
5. 45 项 pilot 修正抽查（Rugen 指派、近观高山、市川昆、神祇式、商谈原则等）均在位。
6. CodeQL 开启告警：0；`SECURITY.md` 的“0 告警”声明可复核。
7. 第三方 Action 均已固定到 commit SHA；9 个工作流 YAML 语法通过。

## 4 发现问题

### 4.1 高：habermas 任务状态与三处记录矛盾

* `tasks/h/habermas.json:29`：`state = sg-01_checked`。
* `specs/064-flow-spec-audit/results/pilot/habermas.json:4`：`state = done`。
* `specs/064-flow-spec-audit/spec.md:3` 与 `:792`：声称 11 件全部 `done`。
* 任务 steps 末条为 `sg-02` pass（2026-11-28T15:21:33Z），但状态停在 `sg-01_checked`；journal 无 reopen／状态回退事件。
* `results/pilot/recheck-2026-11-29.md` 声称“四源 0 不一致”，但未比较 `task.state`，该结论不成立。
* 判断：45 项修正后 sg-03 签字失效、需要重签是已知事实；但“sg-02 已 pass 而 state 仍是 sg-01_checked”不是合法中间态。需任务线裁定正确状态（很可能应为 `sg-02_checked` 或显式 reopen 到复审前节点），并补 journal 事件、同步 064 spec 与 pilot JSON。复审不擅自改任务状态。

### 4.2 高：已提交 JWT 与 SECURITY.md 声明冲突

* `specs/008-terminology-campaign/results/queries/termonline-all/belief.json` 的 401 `raw` 含一枚 JWT（`exp=2026-12-25`，服务端已判无效）与账号标识 username；用户 2026-11-29 确认 username 不是手机号。
* `.github/SECURITY.md:23` 原称“仓库不存储令牌、密码或私钥”，与事实不符。
* 本复审分支已：将该文件 HEAD 版本脱敏（保留 `note` 说明）、修正 SECURITY.md；按用户 2026-11-29 裁定**不重写 git 历史**，只需在术语在线使该会话失效。

### 4.3 中：065／067 缺 `plan.md`，违反 ADR-0092

* `tools/check_doc_shape.py` 对当前树报 2 个 `triple-incomplete`：`specs/065-lean-formalization`、`specs/067-logic-scope-audit` 均有 `tasks.md` 而无 `plan.md`。
* 两卡均创建于 ADR-0092（2026-11-28）之后；检查器未入 `check_all`，故 CI 未拦。
* 本复审分支已补两份 `plan.md`（065 为归档补建并注明不新增事实；067 为实施计划），`check_doc_shape` 复算 0 issue。

### 4.4 中：`term_audit.py` 仍读旧根路径，静默审阅 0 行

* `tools/term_audit.py:36-37` 指向仓库根 `shu-yu-biao.md`／`ren-ming-biao.md`；ADR-0009 后实际在 `zh/`。
* 实测默认运行输出“审阅 0 行（术语 0 + 人名 0）”，仍写一份空报告；对术语线是静默失效。
* 本复审分支已改为 `zh/` 并补默认路径存在性测试；实测读取 14221 行（术语 9243＋人名 4978）。

### 4.5 中：`check_tables_images.py` 默认扫 0 文件，且图片基座判据过期

* `tools/check_tables_images.py:175-186` 的 `iter_zh()` 扫描根级单字母目录；当前条目在 `zh/<letter>/`，实测 `scan: 0 个文件`。
* `ROOT_TABLES` 指向根级登记册，实际在 `zh/`。
* `img-base` 只接受 `../assets/`；当前 `zh/<letter>/` 条目到根资产是 `../../assets/`，一旦修好扫描会把全库图片判违规。
* 新增的 T273 测试只覆盖临时目录 `../assets/`，未覆盖真实布局，锁定了过期契约。
* 本复审分支已修：扫描 `zh/`、登记册改 `zh/`、允许 `../../assets/` 并靠 `img-resolve` 校验实际存在；实测 1890 文件、硬项 0。新增两项回归。

### 4.6 中：`rules/layout.json` 新增 3 个根条目未走 ADR，且与既有规则冲突

* `1f7feead2` 在 `rules/layout.json` 新增 `.mimosa`、`.screenshots`、`CLAUDE-SECURITY-SMOKE`，并同步 `rules/01` 表；无对应 ADR。
* ADR-0023 明确曾在清理中删除 `.screenshots/`；`tools/clean.py:32` 仍把 `.screenshots` 列为 `JUNK_DIRS`。登记为根白名单与清理门禁互相矛盾。
* `CLAUDE-SECURITY-SMOKE` 在仓库内无任何脚本／文档引用，当前也不存在该目录，属一次性冒烟残留。
* 建议：删除 `.screenshots` 与 `CLAUDE-SECURITY-SMOKE` 登记；`.mimosa` 若确需根级运行态，补立 ADR 并按 ADR-0023 登记。复审未擅自改治理条目。

### 4.7 中：TBX 样本把日语/汉语源术语标为 `xml:lang="en"`

* `baseline/termbase-sample.tbx:27/39/63`：`阿闍梨`、`天照`、`現し世` 等日语词条被标为英文。
* `tools/term_tbx.py:246` 对所有非空“原文”列硬编码 `xml:lang="en"`；两登记册的原文列包含日语、梵语、阿拉伯语、德语等。
* 当前只是 10 条迁移样本，全量迁移前须补源语言字段或按登记来源判定语言；否则 TBX 语言声明失真。建议在 ADR-0094 后续批次处理，不阻塞本窗口。

### 4.8 低：术语表 `sōla` 应为 `sāla`

* `zh/shu-yu-biao.md:7856`：`sōla | 沙羅 | 沙罗`；梵语 sal 树通行为 `sāla`／`śāla`。
* `fixes-2026-11-28.md` §4 已发现并留待术语线，尚未处理。建议按术语登记流程修正原文列并留凭证。

### 4.9 低：067 辖域规则删除“非”否定形态，试金石百分比前后不一致

* `tools/logic_audit.py:74` 的 `ZH_NEG` 已不含独立 `非`；`非所有 A 都是 B` 这类常见否定辖域不会被初筛。
* `specs/067-logic-scope-audit/results/t001-scope-rule.md` 候选率写 0.36%，后文作废线处写 0.41%，同一文内不一致。
* 均为启发式／文档小问题，建议下一批修正；不影响当前门禁。

### 4.10 低：064 spec 贴近阈值

* `specs/064-flow-spec-audit/spec.md`：997 行／100437 字节，阈值 1000 行／102400 字节；下一次增补很可能触红，建议提前拆节或把执行记录迁 `results/`。

## 5 结论

* **CI 实际跑通**：PR #59 的 SonarCloud Quality Gate 与全部检查通过后合并；主干 HEAD 的 checks／CodeQL 与两项巡检均实际运行且 success；窗口内红灯均有后续修复，无遗留失败。
* **复审通过的部分**：16 件改动词条的结构、术语、学术规范、配对、数学与门禁均绿；876 项测试通过；无开启 CodeQL 告警。
* **需要处置的部分**：4.1（habermas 状态）与 4.2（令牌轮换／历史）为上线级事项；4.3–4.5 已在本复审分支修复；4.6、4.7 需治理／术语线裁定；4.8–4.10 为低优先收尾。
