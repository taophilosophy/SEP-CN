# 判定权与规则所有权（ADR-0063，2026-11-16 用户批准）

**判官只读**：判定“是否合规”的工具不应同时具备写回能力；能写的工具只当修理工。这是 ADR-0062 立“en 冻结”后的延伸口径——可写的判定器等于可改的尺子。

**判官须复刻写盘链（ADR-0127，2026-12-18）**：判定“派生物与源是否一致”的判官必须与被判对象的写盘链**同视图、同后处理**，否则恒报假差。B3.1 往返判官（`sep assemble roundtrip`）的固定序列：①按词条设置上游 `local.js` 宏表（`html/<slug>/local.js`）；②取补丁后的 `html/<slug>/index.html` 与 `html/<slug>/notes.html`（**不在** `en/<slug>/`）；③`convert_from_parts` 期间开特殊表 HTML 与上下标 HTML（与 `convert entry --normalize` 同）；④`normalize_markdown`（ADR-0121）；⑤链接等值只比文字、不比本地化目标（ADR-0122）。此复刻属“同视图”，不是收窄判据；除已批准的表示层外仍逐字节比，禁以“判官等值”消音。引块空行规范形：列表邻接不插空行、引块尾部不落 `>`（`yuanwen::render` 尾部 `trim_end_matches('\n')`），`en` 语料按此单形刷新（ADR-0127）。

| 判定对象 | 唯一判官 | 不应承担 |
| ---- | ---- | ---- |
| `en/` 结构有效性（可解析、标签/注释配对） | `sep check en-source`＋`sep check en-integrity` | markdown 格式化工具、LaTeX |
| 补丁合法性（准入谓词＋命中计数＋勘误表双向追溯） | `sep check en-patches` | 人判“已核实” |
| 转换保真（重放等值与文字流等值） | `sep check fidelity` | 手改 `html/` |
| 中文体例（尾序、编号、H1、脚注位次） | `sep check pairs`（ADR-0063 扩硬档） | s3 人工顺带 |
| 中文格式规范（空白、列表符、围栏） | `sep check style`／`sep check quotes`（门禁）＋ markdownlint/autocorrect（CI 修复） | 判 `en/` 对错 |
| 中文引号合规 | `sep check quotes`（全库总检，直角引号＋冲突标记）＋`sep check style` curly-quotes/quote-spacing（定点） | 判 `en/` 对错 |
| 术语一致性 | `sep check terms` | — |
| 目录布局与容器 schema | `sep check layout`（ADR-0067） | 手写白名单副本、目录生成器 |
| 文档形态三件套（spec／plan／tasks） | `sep check doc-shape`（ADR-0092） | 手写三件套判定、规则头 `applies_to` |
| 目录↔上游目录账重放（contents.html／SUMMARY／mu-lu-s） | `sep check catalog-network`（specs/054） | 手改 `en/_catalog/` 快照、手改 mu-lu-s 目录行 |
| 渲染产物 | `sep check render-artifacts`＋站点构建 | — |

* **一条规则一个 owner**：新增格式或结构规则先在本表认领；同一判据不得有两个实现（现存的 `autocorrect` 与 `sep check style` 的 CJK 空格、`md-padding` 与 `sep check style` 的空隙为已知双轨，按本表收敛为“门禁判定、CI 修复”分工，判据口径以门禁为准）。
* **升门四件套登记（rules/08 §14，specs/040 F-10）**：每条门禁的机检谓词、预期命中数、幂等证明与一行回退登记于 `sep-core/src/checks/all.rs` 的 `gates()`（清单以 `sep check --list-gates` 为准）；新增门禁的 PR 须附首次全量运行的命中数实测。
* **求值视图声明与同源对照（ADR-0073，2026-11-18）**：判定器规格必须显式声明**求值视图**（原始／预处理后／补丁后／译后），且与其断言对象的消费者输入**同源**——`en/` 的判据须核对是否与 `yuanwen.convert_entry`（先补丁后解析）读同一视图。判官上线前须做**交集验证**（对修复机制至少构造一个“修复前判红、修复后转绿”样本）与**边界触发**（报告“通过”须附排除恒真的边界样本；未触边界只记“未失败”，不记“正确”）。审计失败件须**对账全部已知账**（上游勘误表／转换器缺陷账如 specs/039／合法移位白名单／待考项），无归属者才是“新发现”；归属须按证据强度分层（确证缺陷／登记待裁定／已定性他账／新发现），**“登记过”不等于“缺陷成立”**，待裁定项（如判据歧义）单列，不得并入确证项统计（doctrine 10 归属分层律）。方法论展开见 doctrine 10 号（判据与执行机制同视图原则）。
* **fixer 放行自检**（`format.yml` 三条 fix 流水）：PR 合并前须附三项机械证明——①改动行数与文件数在上限内；②同命令二次运行 **diff 为空**（幂等）；③未触及豁免区（参考文献照录、数学定界符、代码块、`en/`、`html/`）。人工核 diff 是最后一道，不是唯一一道。
* **测量效度**（扩展到“自报测量须独立复算”）：用作决策证据的计数脚本必须 ①语法感知（成对或栈解析，禁跨元素裸正则——相邻粗体的闭标号会被误当成下一个开标号）；②无隐式窗口截断（或显式声明窗口并给出覆盖率）；③关键数字有第二口径复算。判例：2026-11-16 评估中“290 件粗体内侧空格”“28 件缺出版信息”均为工具假数，实测为个位数与 0。
