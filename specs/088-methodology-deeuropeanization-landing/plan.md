# 088 实施计划

## 批次与顺序

| 批次 | 内容 | 验收 |
| ---- | ---- | ---- |
| B1 | 规格、ADR 框架与基线证据归档（本卡＋0139 系列 ADR 占号） | `sep check doc-shape`／`doc-size` 绿；ADR 索引登记 |
| B2 | `specs/005/fan-yi-mu-ban.md` 全面重写＋提示词集（step1/step2/二校/六轴） | 模板无 Python 调用；路径／尾序／pubinfo／译者注释全部 canonical；提示词集含 D-1…D-16 轴 |
| B3 | `sep ledger` 四子命令＋`grammar` 门禁强校验＋`prose` 盲区修复＋`task` 接入 | `cargo test/clippy/deny/fmt` 绿；≥12 新单测；`sep check --all` 与 golden 绿 |
| B4 | 试金石 ≥3 件＋11 篇存量分批回炉 | 逐轴 verdict 留痕；误报白名单版本化；正文 diff 可回溯 |
| B5 | skill 三处同步（GitHub、`~/.zcode`、`~/.workbuddy-ai`、SEP-CN 参考目录） | 官方 `skills-ref` 0 错；自带校验 0 错；三处文件哈希一致 |
| B6 | 魔法书仓再基线＋覆盖层 ADR＋书籍版提示词与页锚映射 | `thorndike check repo`／termbase／markdownlint／cargo 全绿；ADR 适配注齐全 |
| B7 | 全量门禁、推送、远端 CI 复核 | `sep check --all` 绿；`git log origin/main..main` 空；CI 绿 |

## 依赖

- B1 先占 ADR 号与规格号（并行会话风险）；B2 可与 B3 并行（不同文件面）；B3 完成后再做 B4；B5 依赖 B2/B3 结论；B6 依赖 B3 的 `sep-core` 最终形态；B7 最后。

## 试金石前置

- 先用当前 HEAD 二进制跑三件试金石基线（旧 `prose`／旧 `grammar gate`／旧 `academic` 语体留痕），存档 JSON；B4 用新二进制复跑并对照，误报／新增命中逐条定性。

## 回退

- 每批单独提交；Rust 改动若 golden 出现非预期差异，按批 `git revert` 并保留失败证据；ADR 只追加，不删除；已推送的批次回退用 revert 提交，不改写历史。
