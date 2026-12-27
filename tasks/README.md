# 任务目录

本目录存放 **文档任务** （Doc Task）的状态记录：每个待译/待更新/重译的中文词条文档一条记录。流程规则见 `rules/04-translation-workflow.md`；本 README 只定义记录格式与操作方式。

## 存储约定

* 一词条一文件：`tasks/<slug 首字母>/<slug>.json`，slug 为 SEP 词条标识（如 `tasks/a/alcmaeon.json`）。
* 例外：`tasks/term-candidates.json` 为 **术语候选清单** （词汇表复核流程的中间记录，无 slug/state），不属于文档任务；`sep progress` 统计时自动跳过。
* 例外：`tasks/manifests/<日期>-batch<N>.json` 为 **批量裁定 manifest**（rules/03 分档裁定节：顶层 JSON 数组，逐条人工译法清单，登记工具消费；2026-11-15 散页折叠收编），不属于词条任务；
* 例外：`tasks/term-pool.json` 为 **术语工作池** 数据文件（`sep termbase harvest`、`sep termbase flow` 按固定路径读取），非任务记录，不迁移。
* 例外：`tasks/ci-hui-biao.json` 为 **词汇表维护任务** （kind=glossary-maintenance），历史路径曾被 fang-fa-lun 文档引用（该目录已退役，见 rules/reference/），豁免字母目录规则（2026-11-13 随发布表并网收官，ADR-0036，留档）；例行任务（kind=daily-check，zh_doc 为空）同属非词条任务，`sep progress` 与 `sep check academic` 按此豁免、不计入词条状态机（2026-11-04 登记，D22）。
* 翻译账本：`tasks/<slug 首字母>/<slug>.ledger.jsonl`（LLM 辅助初译的段落账本，ADR-0021／0140；字段与守恒见 `specs/005-translation-campaign/fan-yi-mu-ban.md` §5.5–§5.6）。由执行会话随初译创建并入库；`sep ledger init|check|compose|verify` 为唯一读写入口，`sep task`、`sep progress` 按 `*.json` 寻址，不读取账本。
* 文件由 `sep task` 创建与推进，**不要手改状态字段**；`evidence` 等叙述字段可由执行会话补写。
* 任务开工前，`evidence` 首条写方向声明（意图复述、目标/非目标、验收判据）；缺失视为未立项（`rules/08-intent-first.md`，宪法 VII）。
* 记录入库（git 分发），与 `baseline/entries.json` 的版本钉互为凭证。

## 记录 schema

| 字段 | 类型 | 说明 |
| ---- | ---- | ---- |
| `slug` | string | SEP 词条标识，同文件名 |
| `kind` | string | `retranslate`（重译；`update` 已删，上游修订走同链，ADR-0068 W5） |
| `zh_doc` | string | 中文文档路径，如 `a/alcmaeon.md` |
| `state` | string | 状态机当前节点（见下） |
| `steps` | array | 每步一条：`step` / `status` / `actor` / `at`（ISO 8601）/ `evidence` |
| `blockers` | array | 阻塞说明；blocked 状态独立于 state |
| `created_at` | string | 任务创建时间 |
| `version_pin` | object | 英文源版本钉：`pubinfo_date` + `archive_edition` + `sha256` |
| `project_spec` | object | ISO 11669 三类 16 字段（ADR-0093）；进 `tr-02` 前机检 |
| `competences` | object | actor→`qualification`／`experience`／`domain`／`training`（ADR-0093） |
| `translation_mode` | string | `human` 或 `llm-pe` |
| `ledger_required` | bool | 为 true 时 `tr-02` 必须通过 `sep ledger verify`（ADR-0140）；新建 LLM 初译任务用 `sep task create --ledger` 置 true |
| `pe` | object | `llm-pe` 的 `level`／`system`／`disclosure` |

## 状态机

```text
retranslate: pending → cleared → ex-04_checked（源审计）→ tr-02_checked（初译）
             → tr-03_checked（一校）→ tr-04_checked（二校）→ rv-01_checked（术语与体例）
             → rv-02_checked（审计已译）→ rv-03_checked（引文）→ rv-04_checked（逻辑）
             → rv-05_checked（语法）→ rv-06_checked（语域）→ rv-07_checked（计量）
             → rv-08_checked（标点）→ rv-09_checked（体例）→ sg-01_checked → sg-02_checked
             → sg-03_checked（终审，用户指定）→ done
```

* 六道与前置环节（`ex-04_checked` 源审计，ADR-0052；`rv-01_checked` 术语与体例、`rv-02_checked` 审计已译，ADR-0040/0043）的对应与各步合格凭证：见 `rules/04-translation-workflow.md`；旧短名 `s0|s1|s2|s24|s25|s3|r1|r2|r3` 仅作输入别名（`rules/naming.json`）。
* **禁止跳步**；`blocked` 标志独立于状态，解除用 `advance --unblock`。
* ex-04（ADR-0052）：advance 自动挂 `en_integrity`＋`en_source`（硬错误拦）；进 rv-09 前任务历史必须有 ex-04 记录；在途/done 存量补课用 `source-audit` 子命令（追加记录，状态不迁移）。
* sg-03 终审（ADR-0054）：仅用户显式指定的会话执行——`advance --step sg-03` 必须带 `--mandate <用户指定记录>`（缺失即拒，step 留 `mandate` 字段）；未指定时条目停 sg-02_checked、done 冻结。

## 操作（`sep task`）

```sh
sep task create <slug> --kind retranslate                    # 建重译任务（前置：基线已登记；zh-doc 可自动定位）
sep task create <slug> --kind retranslate --ledger           # 新建 LLM 初译任务：启用 JSONL 账本门禁（ADR-0140）
sep task create <slug> --kind retranslate --from <变更清单.json>   # 上游修订建账（--from 指向 baseline/changes/ 下清单；update kind 已删，ADR-0068 W5）
sep task show <slug>                                          # 查看当前状态与步骤
sep task reopen <slug> --actor <执行者> --reason <原因>        # done 任务返工打回 pending（旧 steps 保留为历史）
sep task clear <slug>                                         # 清空既有正文（retranslate 专用，前置：基线可信）
sep task advance <slug> --step ex-04|tr-02|tr-03|tr-04|rv-01|rv-02|rv-03|rv-04|rv-05|rv-06|rv-07|rv-08|rv-09|sg-01|sg-02|sg-03|done --actor <执行者> --evidence <凭证说明>
sep task advance <slug> --step sg-03 --actor <执行者> --evidence <凭证说明> --mandate "<用户指定记录>"   # 终审：仅用户显式指定的会话（ADR-0054）
sep task source-audit <slug> --actor <执行者> --evidence <凭证说明>   # 在途/done 存量补课（ADR-0052，状态不迁移）
sep task advance <slug> --step "" --unblock --evidence <解除说明>        # 解除阻塞（--step 为 CLI 必填位，unblock 分支忽略其值）
sep task block <slug> --reason <原因>                          # 标记阻塞
sep task revert-state <slug> --to rv-02_checked|rv-01_checked --reason <因>   # 受控回退（ADR-0043／0063）
```

### 翻译账本（`sep ledger`，ADR-0140）

```sh
sep ledger init <slug> --actor <执行者>        # 从 en/ 与任务元数据生成 JSONL 骨架
sep ledger check <slug>                        # 守恒、段身份、双侧 SHA、双版差异、占位符
sep ledger compose <slug> --actor <执行者>     # 唯一写回入口：账本 → zh/（幂等，二次空 diff）
sep ledger verify <slug>                      # 账本 ↔ 正文双向一致与 text_sha256
sep ledger migrate <slug>                     # 旧 YAML 账本一次性迁移（保留原字段与旧 SHA）
```

退出码同 `sep task`；未过 `check` 的账本禁止 `compose`；`compose` 后必须 `verify` 再进 `tr-02`。

* 退出码：0 成功；1 任务不存在；2 用法错误；3 前置条件不满足。
* CLI 契约细节见 `specs/001-sep-sync-pipeline/contracts/cli.md`。
