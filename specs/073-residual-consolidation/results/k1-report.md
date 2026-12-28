# 073-K1 全量审计 findings 报告（2026-12-28）

- 任务：073-K1（085 承接）全量审计 findings 清单：`sep-core` 全部源码与 CI 工作流、供应链配置、规则与机器事实源一致性。
- 方法：用户 2026-12-28 当轮批准多子代理；按只读切片分 5 组并行初审（A：`checks/` a–l；B：`checks/` m–z＋`golden.rs`；C：`termbase/**` 与数据线（`compare`／`backfill`／`catalog_*`／`rebuild_catalog`／`xref`／`ledger` 等）；D：`fetch/**`、`http`、`task`、`journal*`、`progress`、`campaign`、`parser`、`cli/**` 等；E：`assembly/**`、`yuanwen/**`、`convert_extract.rs`、`.github/workflows/*.yml`、`Cargo.toml`／`deny.toml`／`rules/pipeline.json`／`rules/standards.json` 与机器事实源一致性）。主代理汇总、程序化校验 file:line 范围与文件存在性，并对 high 项抽核原文。
- 产物：`results/k1-findings.tsv`（列：id／scope／file／line／category／severity／status／evidence／recommendation；219 行）。
- 口径：每条 finding 可回源到 `file:line`；状态限定 `CONFIRMED_DEFECT`／`ACCEPTED_RISK`／`FALSE_POSITIVE`／`FIXED`。审计不修代码；修复归 K3。

## 统计

| 切片 | 范围 | 审阅文件数 | findings | high／medium／low |
| ---- | ---- | ----: | ----: | ---- |
| A | checks a–l | 27 | 30 | 2／12／16 |
| B | checks m–z＋golden | 30 | 74 | 5／40／29 |
| C | termbase 与数据线 | 35 | 57 | 6／34／17 |
| D | fetch／task／cli | 29 | 35 | 4／14／17 |
| E | assembly／yuanwen／CI 与配置 | 42 | 23 | 2／16／5 |
| **合计** | | **163**（含配置交叉） | **219** | **19／116／84** |

- 状态分布（2026-12-28 K3 收口后）：`FIXED` 206、`CONFIRMED_DEFECT` 0、`ACCEPTED_RISK` 8、`FALSE_POSITIVE` 5（K1 审计完成时为 `CONFIRMED_DEFECT` 206、`FIXED` 0；206 条全部 FIXED）。
- 复核：219 行全部通过程序化校验（文件存在、行号在文件行数内）；high 项抽核原文一致（A-01／A-02／B-34／B-62／B-64／B-72／C-01／C-02／C-12／C-13／C-15／C-40／D-01～D-04／E-01／E-02 等），其余按切片证据列为候选清单，K3 修复时逐条复核并映射到修复提交。

## 高优先 findings（19 条，摘录）

| ID | 位置 | 类别 | 摘要 |
| ---- | ---- | ---- | ---- |
| A-01 | `checks/fidelity.rs:888` | 假绿 | baseline 缺失／损坏时 `load_baseline` 回退空表，`no-baseline` 被排除在 blocking 外，fidelity 门静默绿 |
| A-02 | `checks/en_lint.rs:624` | 门禁不一致 | `lint_slugs` 的 failed 未计 `anchors_missing`，而 run 的 pass 计；reopen／compare 前置门可被断锚穿过 |
| B-01 | `checks/math.rs:126-135` | 假绿 | 读 `baseline/entries.json` 失败／非法返回 EXIT_OK 且 checked=0 |
| B-34 | `checks/render_artifacts.rs:59` | 硬编码／假绿 | 默认目录仍为已删除的 `.vitepress/dist`，目录不存在时 pages=0 判绿 |
| B-62 | `checks/term_pool.rs:54-59` | 假绿 | `term-pool.json` 非法 JSON 被 `unwrap_or(Null)` 吞掉，candidates 为空后 I1／I2 通过 |
| B-64 | `checks/terms.rs:211-216,1010-1023` | 假绿 | 登记册缺失时 `parse_registry` 返回空 rows，hard 为空仍 EXIT_OK |
| B-72 | `golden.rs:280-292` | 递归守卫缺口 | 只按精确串查 `--root` 与 argv[0]/argv[1]，`--root=/x` 或 `check --quiet --all` 可绕过 |
| C-01 | `backfill.rs:20-52` | 单一事实源不一致 | rv-01 声明 errata_check 但 eval_node 从不执行，仍记 pass |
| C-02 | `termbase/extract.rs:510-512` | 可触达 panic | `check --idempotent` 差异窗口按字节 ±40 切片，中文 TBX 可落在字符边界内 panic |
| C-12 | `termbase/prescreen.rs:205,311-316` | 数据丢失 | pool JSON 损坏回退 null，非 dry-run 仍写回覆盖 `tasks/term-pool.json` |
| C-13 | `termbase/harvest.rs:289-296,452-455` | 数据丢失 | pool 读取失败回退空池，`--write` 覆盖历史候选／裁定账 |
| C-15 | `termbase/flow.rs:300-306` | 吞错 | 三处 `fs::write` 忽略错误仍返回 wrote=true／EXIT_OK |
| C-40 | `compare.rs:617` | 假变更 | `--html` 不存在被当空文本，旧文全判 removed 并写 changes |
| D-01 | `fetch/entry.rs:37` | 账本一致性 | `BaselineState::load` 读失败回退空账，随后 upsert 只写当前词条覆盖全量钉账 |
| D-02 | `fetch.rs:528` | 假成功 | 解析空结果可覆盖 catalog，写盘失败仍 EXIT_OK，旧基线不可读丢失 bundle |
| D-03 | `phase12.rs:794` | 契约不一致 | `--no-write` 仍默认调用 fetch 并改写 html／entries／en／日志 |
| D-04 | `phase12.rs:893` | 假绿 | ok 忽略 fetch／patch／rebuild-b3 退出码，失败仍 ok:true |
| E-01 | `assembly/codec.rs:323` | 非原子写盘 | 先覆盖字典再写池、均非原子且不校验 dict_sha256；中断留下新字典配旧池 |
| E-02 | `.github/workflows/en-roundtrip.yml:129` | CI 假绿 | `roundtrip-drift` 后 `|| true` 且 jq 失败被 echo 吞掉，changed 空时静默通过 |

## 分类口径与去向

- **K3 第一批进展（2026-12-28）**：7 个文件所有权互不重叠的修复切片子代理修复 33 条（high 19 全清；medium 11；low 3），新增 56 个回归测试；“修前红、修后绿”与验证记录见 `results/k3-fixes.md`。
- **K3 第二批进展（2026-12-28）**：7 个文件所有权切片处理 medium 104 条，修复 103 条（其中 3 条 blocked 经主代理跨文件接线收口：B-61、E-15、E-14），C-18 因与 D7 判例表口径冲突回退待裁；新增 144 个回归测试；同轮完成 B-63 prescreen manifest 回填、C-01 历史重算、A-05 骨架迁移、A-09 嵌套 `.mimosa` 候选。
- **K3 第三批进展（2026-12-28）**：7 个文件所有权切片处理 low 69 条，全部关闭（68 fixed＋B-08 already_fixed）；新增 90 个回归测试；主代理跨文件收口 D-30（fetch referenced_assets 改用 parser）、D-28（en_integrity 消费 PatchPool.errors）、A-23（divergence 字符安全截断）、A-25 同步、E-16/E-20/E-23 文档、A-15 与 fetch_audit 黄金基准。总计 `FIXED` 205 条，仅余 `CONFIRMED_DEFECT` 1 条（C-18 待裁）；K3 未收口。
- **K3 收口（2026-12-28 C-18）**：用户选定“改义重建 D3/D7”：`relations` ① 改中文译名主形口径（265 组），原 27 组原文形判例归档，重建 D3 判例表 265 行并逐组落 TBX 规范句（249 次 `source_ref` 写库）；D7 门禁 `D3_EXPECTED=265`、`real_repo_d7_closure` 通过；撞形记录基线 579／未留痕 0；K1 206／206 全部 FIXED，K3 完成。
- `CONFIRMED_DEFECT`：代码证据与触发路径明确（原 206 条，现 0 条）；K3 已逐条“修前红、修后绿”修复并附回归测试（C-18 经用户裁定按改义重建收口，见 `results/d3-rebuild-2026-12-28.md`）。
- `ACCEPTED_RISK`（8 条）：模块注释／文档已声明的已知风险（如 net_guard DNS 重绑定窗口、golden 超时无法中断等），保留为风险登记。
- `FALSE_POSITIVE`（5 条）：初筛怀疑经核对不成立（如已带长度守卫的切片、ASCII 定界符安全），不修。
- 与 K1 验收口径对应：逐条可回源 `file:line`、四态定性、无“只报数量不给出处”条目；证据文件 `results/k1-findings.tsv`。
