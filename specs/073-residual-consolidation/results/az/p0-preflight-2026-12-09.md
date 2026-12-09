# 073-I0 重钉（2026-12-09，上游同步后）

- 结论：A0 七条继续成立；基准已按 2026-12-09 上游同步后的树重钉，I-c 可开工。
- 触发：2026-12-09 上游目录＋全量 html 同步（32 件真变更、2 件新词条 intake），见 `specs/001-sep-sync-pipeline/results/sync-2026-12-09.md`。
- 写库批准：沿用 2026-12-05 A0 签注“批准写库”；写库单线程，按波次提交。

## 1 新基准钉

| 项 | 2026-12-05 A0 钉 | 2026-12-09 重钉 |
| ---- | ---- | ---- |
| HEAD | `24df55652` | `2d8414dbb` |
| `terms.tbx` SHA-256 | `88e1138b…` | `9c61a567…` |
| `persons.tbx` SHA-256 | `74994496…` | `fa882171…` |
| `term-pool.json` SHA-256 | `0fa2aac0…` | `0fa2aac0…`（未变） |
| `en/` 树对象 | `4d0c6ae8…` | `82dcbcaa…` |
| `html/` 树对象 | `630a1a95…` | `58cff6a1…` |
| 词条数 | 1,873 | **1,875** |
| rustc | 1.100.1 | 1.100.1 |

漂移解释：

- `terms.tbx`：D 组 22 条规范句、2 组并键与概念行写入（2026-12-06）。
- `persons.tbx`：并行会话写入 `fa882171`（2026-12-05/06，非本轮）。
- `en/`／`html/`：ADR-0122 Related Entries 本地链接、ADR-0121 en 归一化、32 件上游真变更与 `art-ethical-value`／`taxation` 两件 intake；`html/` 无手改，冻结按新钉成立。
- 32 件上游变更中 31 件 `cleared`（账本不迁移），`kokugaku-school` 仅 pubinfo 日期机械对齐（未清空译文）；P-004 因上游已修退役。

## 2 A0 条件复核

| 条件 | 状态 | 证据 |
| ---- | ---- | ---- |
| A1 全部（A1.1–A1.10） | 完成 | `results/handoff-gate-074.md`、`results/a1-*` |
| A2.7 `term_harvest` | 完成 | `results/a2-7-report.md`；全库 parity 2,420/2,420 |
| A5.2–A5.4、A5.7 | 完成 | `results/a5-2..a5-7` |
| 命令面可用 | 绿 | 2026-12-09 实跑 `check terms`、`term-concepts --strict`、`fidelity --gate`、`termbase render --check`、`termbase check --idempotent` |
| 写冲突清零 | 是 | 无锁；`terms.tbx`／`persons.tbx`／`term-pool.json` 工作树未改 |
| 用户批准 | 是 | 2026-12-05 A0 签注“批准写库” |

## 3 27 波台账更新

- 原台账 1,873 行；新增 `art-ethical-value`（a）与 `taxation`（t）两行，`results/az/a.tsv` 160→161、`t.tsv` 69→70，总 1,875。
- 其余 25 节件数不变；I-c 仍为 171 件。
- 两件新行 status=`待执行`，source_words 取 `en/` 主文词数（25,334／13,816）。

## 4 开工判据

- I-c 171 件：源侧抽取 → 三源对账 → 逐条裁定 → 概念行 → manifest＋单线程写库 → 四跑门禁。
- 写前再核 `terms.tbx`／`persons.tbx`／池 SHA 与本文件一致；不一致即停并重钉。
- 每波 manifest 落 `tasks/manifests/<日期>-az<节>.json`；四跑绿或逐条登记。
