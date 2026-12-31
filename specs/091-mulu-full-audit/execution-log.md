# specs/091 执行日志

## 2026-12-31 立项与基线

- 基点：`origin/main`＝`c54bfc21`（多义待审清零）；`git status` 干净；`sep sync pull` 判“本地与远端一致”。
- CI（main 最近一次）：Rust 内核、一致性矩阵、Markdown、CodeQL、Scorecard 全绿。
- `sep check --all`：33/33 通过（含 golden）。
- 工具链：`cargo build --release --locked`（本机 `x86_64-pc-windows-gnullvm`）。

## 2026-12-31 方向声明与用户裁定

- 按 `rules/08` §1 提交方向声明（见 `spec.md` §0）＋ 八项待裁问题（AskUserQuestion 两轮）。
- 用户裁定（逐条）：
  1. 「词条本身」＝中文题名＋英文原题；
  2. 「作者人名」＝目录作者栏＋人名表；
  3. 分类锚点＝PhilPapers 主锚＋交叉校验；
  4. 子代理＝批准只读切片扇出（当轮授权）；
  5. 节奏＝先报后改；
  6. 结构范围＝可改顶层结构；
  7. 新立 091 卡；
  8. 人名表可改。

## 2026-12-31 工具

- 新增 `sep-core/src/mulu_audit.rs`（Rust，禁 unsafe）：`sep catalog mulu-audit queue|verify|merge|check-ledger`。
  - `queue`：解析 `zh/mu-lu-s.md` → 分批队列 TSV（`state/091/queue-bNN.tsv`）＋机械扫描（`state/091/mech.tsv`）。
  - `verify`：校验切片产出（表头、枚举、seq 闭合、manifest）。
  - `merge`：合并切片 → 台账与变动清单。
- 切片提示词模板：`results/prompt-slice.md`。

## 子代理派发登记：sq01–sq19（2026-12-31）

- 批准原句（逐字）：“不计成本代价，联网逐条评估目前mu-lu-s对词条的分类，词条本身、作者人名的翻译是否合理（同步到summary 及有关工具链），完成无遗漏，国际学术分类标准是什么？有问题问我，我乐意回答。有变动时，逐条呈报我，力求符合国内国际主流学术研究发现。”＋当轮答复“批准只读切片扇出（推荐）”。
- 授权类型：当轮（ADR-0034／ADR-0153）。
- 切片清单：`sq01..sqNN`｜输入 `state/091/queue-bNN.tsv`｜输出 `state/091/slices/sqNN/`。
- 允许代理类型：general-purpose（只读评估，写 `state/091/slices/` 草稿）。
- 可写面：`state/091/slices/sqNN/`（仅 `audit-sqNN.tsv` 与 `manifest-sqNN.json`）。
- 禁止面：`baseline/`、`zh/`、`en/`、`html/`、`tasks/`、`journal/`、`translations/`、`specs/`、`rules/`；不提交、不推送、不再扇出。
- 并发策略：不设个数硬上限；资源自适应调度。
- 验收命令：`sep catalog mulu-audit verify state/091/slices/sqNN --input state/091/queue-bNN.tsv`。
- 退回标准：契约校验失败、依据不符、禁用通道、机械替换、越界写入、二次退回停用链路。
- 复核人：主代理。

### 派发记录（补）

- 边界快照：`state/091/boundary-before.json`（24,937 文件／1,401,398,781 字节）。
- 队列：`state/091/queue-b01.tsv` … `queue-b19.tsv`（每批 100 条，末批 77 条）；机械扫描 `state/091/mech.tsv`（280 行：pp_major_h1 255／pp_missing 15／authors_catalog 10）。
- 人名表队列：`state/091/names-queue.tsv`（315 作者）→ 拆 `names-b01..b03.tsv`（各 105）。
- 试金石：`sq01`（seq 1–100）与 `ns01`（人名表前 105）先行，人工核读后再放量。

## 2027-01-01 切分与收口

- 子代理按 20 条/片切分（94 片，`state/091/q20/q20-01..94.tsv`）；其中 91 片由子代理产出，3 片（57、58、74；57/58 多次停滞、74 被拒）由主代理自行评估补齐。
- 全量校验：`sep catalog mulu-audit verify` 94 片 0 error（修 8 片 manifest seqs 数字→字符串、1 行 evidence 令牌）。
- 合并：`sep catalog mulu-audit merge` → `results/ledger.tsv`（1877 行）、`results/changes.tsv`（258 行）；`results/names-ledger.tsv`（315 行）、`results/names-changes.tsv`（33 行）、`results/report.md`。
- 裁定：cls 1850 KEEP／11 MOVE／16 HOLD；title 1650 KEEP／211 CHANGE／16 HOLD；en 1877 KEEP；auth 1873 KEEP／4 CHANGE；人名表 282 KEEP／20 CHANGE／13 HOLD。
- 待用户批准后写回（先报后改）。

## 2027-01-01 写回（用户「继续」批准后）

- mu-lu-s 写回：题名改定 211 条；作者栏补人 4 条；MOVE 11 条（迁移到目标节；迁出后变空的「##### 庞加莱」节删除）。
- 题名微调 1 条：1573 `set-theory-constructive` 写回用「集合论：构造性与直觉主义的 ZF 理论」（原建议「…的 ZF」——`gen-en-summary` 按最后一个汉字切英文段，会把「ZF Set Theory…」截错；加「理论」后英文段恢复正确）。
- 同步：zh/SUMMARY.md 同改；zh 词条 H1 215 件（211 题名＋4 作者）；`en/SUMMARY-en.md` 重生成（`sep check gen-en-summary`，4 处作者变更）；`baseline/mulu-map.json` 重建（`sep catalog build-mulu`）。
- 人名表：20 条 CHANGE 走 `sep termbase set --kind persons --field target/source_ref`，`sep termbase render --kind persons` 重渲染（4,960 条）。
- 门禁：`sep check --all` 33/33 通过（含 golden）；`sep check mulu` 0 硬错；`sep check toc-titles` 0；`sep check summary` 0。

## 2027-01-01 复核（写回后）

- 复核范围：题名/作者栏三处同步（mu-lu-s / SUMMARY / H1）经 `sep check mulu`（title_diff 空）与 `sep check summary`（h1_mismatch 空）确认；11 条 MOVE 落点逐条对账：10 条与 `cls_target` 吻合，1 条（1626 `wesley-salmon`）落入子节「逻辑经验主义与先驱」而非 H3 级，已移至 `### 科学哲学史与学派` 标题下直属条目位。
- 复核发现：91 条别名行（SUMMARY 的 `——见<中文目标题>` 段）仍引用旧题名；按边界规则（旧题名须在目标段末尾或以 `：`/`:` 界）更新 79 行，其余 12 行为左侧索引词、保持不动。首轮尝试（82 行）误伤「公民人文主义」「公民权利」「诡辩家理查德」三处，已回退重做。
- 节注一处：「不可解命题、诡辩。」→「不可解命题、诡辩题。」。
- 复检：`sep check --all` 33/33；`catalog-network` G1–G5 ok；`gen-en-summary` 无需再生成。

## 2027-01-01 HOLD 复核与改判（重新按英文全文＋联网＋旧据）

- 用户指令（原话）：“禁止依靠术语表改summary，必须复核结合实际英语全文才能改。全部复核SUMMARY 占位行和改名节。联网复核，同时查以前的根据。”已回滚当时未提交的 `zh/mu-lu-s.md` 半成品改动。
- 复核范围与三方证据：SUMMARY 侧全部拟改项（8 题名、1 占位母行、2 别名、4 改名节）逐条对 `en/` 全文＋联网（权威中译、学术用法、工具书）＋旧据（specs/001/005/016/056/057、术语表 source_ref、库内别名行）；另对 179 条占位母行全量筛查（70 与术语表一致、99 术语表未收、10 条不同；10 条逐条判读，7 条语境分工不动）。
- 复核结论（与初报差异）：
  - 题名 7 改（确认）：361 围绕天赋性的历史争议、505 艾米莉·伊丽莎白·康斯坦丝·琼斯、599 亚历山大的斐洛、1032 天赋性与当代认知理论、1033 天赋性与语言、1159 过程有神论、1450 欧陆女性主义。
  - 改判 1 条（撤回）：1751 保留“先天性特征与后天获得性特征的区别”（英文全文为生物学 innate/acquired 语境；056 旧据 innate≠hereditary）；节名“先天后天与进化认识论”保留。
  - 占位母行 3 条：先天 innateness→天赋性 innateness；演绎 demonstration→证明 demonstration（库内别名行“证明——见中世纪的证明理论 demonstration”与子题“中世纪的证明理论”一致；亚里士多德 apodeixis 中译证明）；信息处理 information processing→信息加工 information processing（子题“信息加工与热力学熵”、术语表审定“信息加工”）。
  - 别名 2 行：见天赋性：天赋性与语言；见过程有神论 process — see process theism。
  - 改名节 4 处：先天性→天赋性；过程神学→过程有神论；19 世纪先驱→18—19 世纪先驱；拉丁美洲哲学→拉丁美洲与拉丁裔哲学（新增 H3 拉丁裔哲学迁入 771）。新节 3：拜占庭新柏拉图主义、北美哲学、拉丁裔哲学。
- 写回（用户“全部批准”后）：`zh/mu-lu-s.md` 16 条 MOVE、7 题名、4 节改名、3 新节；`zh/SUMMARY.md` 同改＋占位行 3＋别名 2；H1 同步 7 件（`sep check summary --sync-headers`）；`baseline/mulu-map.json` 重建（`sep catalog build-mulu`）；术语表 persons 20 条（13 HOLD＋7 题名连带）与 terms 1 条（continental philosophy 主形改“欧陆哲学（亦作“大陆哲学”）”），render 两表（persons 4,960／terms 11,339）。
- 门禁：`sep check --all` 33/33 通过（含 golden 60.6 s）；`sep check summary --headers` hard 0；`sep check mulu` title_diff／empty_sections 空、hard_errors 0；`gen-en-summary --check` up_to_date。
- 写回后核对：mu-lu-s 链接 1877 进=1877 出；16 条落点逐条核对与目标节一致；7 件 H1 与 SUMMARY 题名一致。
