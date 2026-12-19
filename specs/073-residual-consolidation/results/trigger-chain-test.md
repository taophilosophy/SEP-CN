# 部署触发链实测与改造（2026-12-08／09）

> **历史验收快照（2026-12-08／09）**：下文为当时实测与改造验收记录；当前部署状态见 2026-12-19 复核——pipeline 机制正常，但 12-16 起因链接检查失败（linkcheck `broken=36`）待 A1 修复；建议 schedule 对失败构建在指针未变时重试／告警（**尚未实现**）。

> 用户指令（2026-12-08）：“确保主题、sep 文档内容、任一变动则触发 ci 构建（定时拉取更新本地，然后部署，现在手动逐个触发测试，制造些变动在主题或者 sep 文档）”。
> 用户裁定（2026-12-08）：**只靠定时轮询，修 schedule 失效**（不引入跨仓 token）。
> 用户补充（2026-12-09）：“子模块也使用 main，避免游离”。

## 1 实测记录

| # | 动作 | 时刻（UTC） | 结果 |
| ---- | ---- | ---- | ---- |
| 1 | 主题仓 push `TRIGGER-TEST.md`（ff26f09） | 12-08 14:20 | **壳仓无任何新运行**；手动 `sync_docs=true` 后成功拉到 ff26f09（sync→build→deploy 全绿） |
| 2 | SEP 内容仓 push `trigger-chain-test.md`（13614ffa6） | 12-08 14:40 | **壳仓无响应**；手动同步档后成功拉到 13614ffa6（全绿） |
| 3 | 观察 14:07 / 11:07 / 11:37 / 12:07 / 12:37 / 13:07 / 13:37 七拍 schedule | 12-08 上午–下午 | **全部未触发**（当时最近一次仍是 12:35 的 push） |
| 4 | 统计 `deploy.yml` 全部 59 次 schedule 运行 | 至 12-08 | 中位间隔 **8.37 小时**、最长 25.3 小时、最短 4.13 小时（日均约 3 次，配置为 48 次/天，达成率约 6%） |
| 5 | 对照组：内容仓 `catalog-drift` 的 3 次/天 cron | 18.5 天 | 实跑 34 次，日均 1.84，**达成率 61%** |
| 6 | 本地窗口轮询验证（WINDOW=4、INTERVAL=20） | 12-08 17:5x | 抓到 docs `13614ff→3545242` 与 themes `ff26f09→9ceff1e` 双指针变化，`changed=true`，子模块落 main |

## 2 结论：两个独立缺口

### 缺口 A：上游仓 push 不会触发壳仓

壳仓 `deploy.yml` 只监听壳仓自身的 `push`／`schedule`／`workflow_dispatch`。主题仓 `zola-sep` 与内容仓 `SEP-CN` 的推送**只有各自仓库的工作流会跑**，壳仓完全不知情。实测 1、2 均证实。

按用户裁定（不引入跨仓 token），这一条**接受为已知限制**：上游变动靠定时轮询发现。

### 缺口 B：高频 cron 被实质降频（且不限于高频）

实测 4 表明 30 分钟 cron 实跑约 3 次/天（达成率 6%）。实测 5 进一步表明，**3 次/天的低频 cron 也只有 61% 达成率**——降频是本账号的普遍现象，不是高频专属。

> 事实核对：我一度判断“低频 cron 从未漏拍”，实测 5 推翻了它。官方文档只记载 schedule 可能延迟／丢拍与 60 天无活动自动停用，**未承认存在降频**；59 次运行的实际间隔分布是本仓最硬的证据。

## 3 改造：低频 cron 开窗口 ＋ 窗口内自轮询

把“检查频率”从 cron 里解耦：

- `cron: "17 0,6,12,18 * * *"`（每日 4 拍，错开整点与内容仓的 01/09/17 点定时）。
- 定时档开 **320 分钟**窗口（4 × 320 分钟 ≈ 21.3 小时覆盖；受 GitHub 托管 runner 单作业 **6 小时上限**约束，不能更长），窗口内每 5 分钟一拍 `git ls-remote`（廉价，不拉对象）。
- 指针一变立即 `submodule update` 并 `changed=true` 退出，进入 build／deploy——**不等满窗口**。
- push／手动档 `WINDOW=0`，只查一次，行为与改造前完全一致。

实现：`tools/poll-upstream.sh`（新增）＋ `deploy.yml` 的 `sync` 作业。

### 并发隔离（关键，别退回）

`sync` 定时档会连续占用并发槽 5 小时以上。若与 build／deploy 同处 `pages` 组，**push 触发的构建会被堵在门外最长 5 小时**。故：

- `sync` → 独立组 `poll-upstream`，`cancel-in-progress: true`（新拍直接接管，不叠跑）。
- `build`／`deploy` → 组 `pages`，`cancel-in-progress: false`（发布必须串行）。

### 子模块留在 main（用户 2026-12-09 要求）

`submodule update --remote` 默认把子模块检出到 detached HEAD。`pin_to_main()` 在更新后：

1. `fetch origin main`；
2. 用 `merge-base --is-ancestor main origin/main` 判本地 main 是否真含未推送提交（**不能比 `origin/main..main`**：刚 update 时跟踪引用可能未刷新，会误报“领先”）；
3. 真领先 → 只告警、保留现状（不切断并行会话的在途工作）；
4. 否则 `checkout main` ＋ `merge --ff-only origin/main`。

## 4 已知限制（如实记录）

1. **上游 push 到站上更新最坏延迟约 5–10 小时**：cron 达成率约 60% 时，4 拍/天的窗口可能漏 1–2 拍。这比改造前的中位 8.37 小时持平或更好，但不是准实时。要准实时只能走跨仓 `workflow_dispatch`（需 PAT，用户本轮已排除）。
2. **窗口内轮询消耗 Actions 分钟**：每拍 4 × 320 分钟 × 约 64 次 ls-remote。公开仓 Actions 免费额度不按分钟计费，实际成本是并发槽占用（已隔离）。
3. **6 小时作业上限**是硬约束，窗口不可能再拉长；要覆盖 24 小时需更多拍或更短窗口，二者都是 cron 达成率的函数。
4. 本文件与 `TRIGGER-TEST.md`（主题仓探针，已删）都是实测载荷，不承载规则。

## 5 验收

| 项 | 结果 |
| ---- | ---- |
| push 档两条 CI（quality／部署） | 改造后连跑两次，全绿 |
| 手动同步档（`sync_docs=true`） | 两次全绿，成功前移 docs 与 themes 指针 |
| 窗口轮询抓变动 | 本地 WINDOW=4 实测抓到双指针变化，`changed=true` |
| 子模块分支 | update 后落 `main` 并快进（本地领先时告警不动） |
| 探针清理 | 主题仓 `TRIGGER-TEST.md` 已删（9ceff1e） |
| 脚本语法 | `bash -n` 通过；YAML 结构经 `yaml.safe_load` 校验 |

## 2026-12-19 复核注记

- 本节不改写上文 2026-12-08／09 历史验收快照。
- **机制现状**：定时 `schedule` 仍按时触发（12-16 17:08 run `49855217287` 成功：sync／build／deploy 全绿，zh 0 残留、en 129 页仅报告）；但 **12-16 23:59 起连续 6 次 schedule 运行失败**，均败在 build 的 `sep-site-tools linkcheck public`（`pages=7392 links=869040 broken=36 ignored=3`），待 A1 修复（壳仓工作树补锚点继承与 25 条上游死锚留证豁免，见 `results/linkcheck-ignore-audit-2026-12-19.tsv`）。
- **建议（尚未实现）**：`schedule` 在指针未变但上次构建失败时应重试构建并显式告警，避免“无变更即空跑”长期掩盖失败；当前 `deploy.yml` 未实现该重试／告警逻辑。
