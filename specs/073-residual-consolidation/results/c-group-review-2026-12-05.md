# 073-C 组全量复核（2026-12-05）

- 范围：C1 G29、C2 G31、C3 G32；不看 B/D/E/F/G/H/I 组内容，只核 C 组自身验收与事实。
- 方法：独立复算（不以“已勾选”代验收）；干净提交实跑、无词表对照、临时副本边界测试、rv 文件结构检查。
- 裁定：四项问题均按用户 2026-12-05 推荐项处置（见 §2）。

## 1 独立复算结果

| 项 | 复算 | 结论 |
| ---- | ---- | ---- |
| C1 退出码传播 | 干净 worktree `4a51732e7` 冷编译 4m50s 后跑 `cargo run --locked -p sep-core -- check render-artifacts`，残留目录退出 1 | 通过；`cargo run` 正确传播红门 |
| C1 docs 指针可执行 | 壳仓 HEAD 的 docs gitlink＝`4a51732e7`，其中 `render_artifacts.rs` 与 `RenderArtifacts` 命令均在 | 通过 |
| C2 抑制数 | logic 无词表 candidates 33；有词表 24，suppressed 9（op=all 7＋some 2） | 通过；与报告一致 |
| C2 误抑制排查 | 无词表样本中 op=L-3/4 scope 的三条含 all，因 rule 不匹配词表未被抑制 | 通过（但旧词形口径有理论误伤，已收紧，见 §2） |
| C2 rv 版本 | measure/punct/register 的 `state/axis/*.json` 含 `false_positive_list`；logic 写 `<slug>.logic.false-positive.json` | 通过（修复后） |
| C3 多别名 | from.alias=“甲；乙”、to.alias=“甲” 合并后 to.alias=“甲；乙” | 通过（修复后） |
| C3 审计 | 临时副本 withdraw/merge 各写一行 JSON；生产 TBX/审计未动 | 通过 |
| 测试 | `cargo test -p sep-core --locked` 340 passed（新增多别名用例） | 通过 |

## 2 发现与处置（用户逐项裁定）

| # | 问题 | 裁定 | 处置 |
| ---- | ---- | ---- | ---- |
| 1 | C3 merge 把 from 整串别名当一个元素，导致“甲；甲；乙”重复 | 修：按分号拆分去重 | `write.rs` 逐个别名去重合并；`merge_dedupes_multi_alias` 回归；实跑复验 |
| 2 | C2 “逐件 rv 记录引用同一清单”未满足：rv 文件无词表版本 | 补：rv 记录写词表版本 | measure/punct/register rv 内嵌 `false_positive_list`；logic 逐句 jsonl 旁写 `*.logic.false-positive.json` |
| 3 | C2 logic 按 op＋en＋zh 词形匹配，理论上会误抑制含 all 的非目标算子 | 收紧为 op 精确匹配 | logic 只传 op；词表 v2 pattern `^(each|all|some)$`；抑制数仍 9 |
| 4 | C1 未在真实 `public/` 上跑过，deploy.yml 不随提交自动触发 | 现在手动触发一次 | 触发前先推主仓；结果见 §4 |

## 3 提交

- `f9f20403a`：词表 v2（op 精确匹配）＋四器 rv 版本字段。
- `d4ddd2ec8`：merge 多别名去重＋回归；顺带补 `AddArgs` 测试构造器新字段（F 组字段遗留，使测试可编译）。
- 证据：`results/c2-false-positives.md`、`results/c3-flow-lifecycle.md` 同步补复核小节；本文件。

## 4 C1 真实部署验证

- 首次触发：run `47538928334`（`gh workflow run deploy.yml`，默认 `sync_docs=true`）。build 的红项为“渲染残留扫描（G29；073-C1）”：全量 `public/` 6,323 页中 1,933 页有残留——`raw[^` 1,916 页／2,031 处、`literal**` 78 页／241 处、`md-link](` 31 页／150 处、`@@M` 0。deploy 被阻断。
- 定性：不是接线错误，是门禁第一次照出长期存在的渲染链残留（`raw[^` 为主，ADR-0019 原注“待镜像脚注修复后纳入”）。
- 用户裁定（2026-12-06）：**只拦 zh/ 产物**；en/ 镜像残留另报不改硬门。
- 壳仓调整：`deploy.yml` 拆两步——`public/zh` 硬门；`public/en` 加 `continue-on-error: true` 仅报告。提交 `49067e7`。
- 第二次触发：run `47552539878`。build 与 deploy 均 success；zh 硬门 1,938 页 **0 残留**；en 报告 2,446 页中 1,921 页（`literal**` 77／239、`md-link](` 30／125、`raw[^` 1,904／2,019），不阻断。
- 结论：C1 接线与真实红/绿均已完成验证；zh 成品门当前绿，en 镜像残留转入后续渲染链修复任务。

## 5 en 镜像残留治理（2026-12-06）

- 第二次真实构建的 1,921 页 en 残留拆分为：字面 `[^key]` 转换器注记 1,878 页（builder 注记剥离提交 `77e2886` 晚于该次构建）、note 定义缺失 28 页、数学 `](`／`**` 误报若干。
- 脚注解析修复（`sep-core/src/yuanwen/notes.rs`）：支持主件 `<a name href="index.html#note-…">`、supplement `<a name/id href="…">`、`div name="note-*"`、`div id="supplement-*"`、`*-noteN` 变体，以及 marks 段内 supplement 回链切分；修复后重放 40 件 en（`432bd560a`），全库 I2 fidelity 2,420 件 issue 0。
- 扫描器精度（`checks/render_artifacts.rs`）：扫描前剔除 `$…$`／`$$…$$` 数学公式，md-link 29→8 页、literal 87→74 页（`07e2039ab`）。
- 第五次部署 run `47602542421`（success）：zh 1,938 页 **0 残留**；en 2,446 页中 84 页——`literal**` 74／222、`md-link](` 8／17、`raw[^` 2／2。
- 上游缺口：`logic-deontic/notes.html` 只到 note-109，正文引用 `note-110` 无定义；另一处同类。en 忠实保留悬空，登记不修。

## 6 遗留风险与不裁项

- **F 组未提交改动使主树 clippy 红**：`write.rs:259` if-collapse、`termbase/mod.rs:27` 与 `lib.rs:569` large-enum-variant，均为 F 组 quotation/Rewrite 新代码；不属 C 组，未代改。
- **measure 词表条目全库 0 命中**：M-6 跨纪元条目保留为判例登记，不伪造命中；若长期零命中，由后续复核决定删留。
- **merge 不重写概念层/外部引用**：当前 `terms.tbx` 无 `relatedConcept` 字段，`baseline/term-concepts.md` 未引用实跑键；若未来概念层以键为引用，须另立任务处理。
- **C1 部署时长**：`cargo run` 在壳仓 build job 冷编译约 5 分钟（壳仓 builder 是独立 crate，target 不共享）；deploy 超时 60 分钟，当前可接受，未加缓存。
- **en 镜像残留待修**：最新构建 2,446 页中 84 页有残留（`literal**` 74／222、`md-link](` 8／17、`raw[^` 2／2）。literal 为 CommonMark 粗体边界失败（内容以标点开头/结尾且外侧紧邻字母），需转换器成对改用 HTML 标签；md-link 为文本方括号 `[x](y)` 未转义，修复须先保护脚注与生成链接；raw[^ 为上游 notes.html 缺条。当前只报告不阻断。
- **withdraw 不校验“未用”**：命令只执行置 deprecated，是否“未用”由调用方依据 `first_seen` 核销清单人工判定，`--reason` 必填；不代替内容裁定。

## 7 验收结论

C1／C2／C3 的任务书验收项在修复后均满足：工作流接线＋真实触发（§4）、四器共用词表＋版本引用、两子命令＋审计＋回归。C 组自身无未解释红项；外部红项（F 组未提交改动）已点名，不并入 C 组计数。
