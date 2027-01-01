# Contracts: 管线工具 CLI 接口契约

**Feature**: specs/001-sep-sync-pipeline | **Date**: 2026-10-26

全部工具为 `sep <子命令>` 形式的命令行程序（原 `tools/*.py` 已于 073 迁移／退役，ADR-0107），遵守统一约定：

* **输入**：命令行参数（词表、路径、开关）；不读 stdin 交互。
* **输出**：人读进度信息走 stderr；机器可读结果一律 JSON 走 stdout（零信任审计：每次运行的输出可存档为凭证）。
* **退出码**：`0` 成功；`1` 部分失败（详情在 stdout JSON 的 `failures[]`）；`2` 用法错误；`3` 前置条件不满足（如基线缺失、跳步）。
* **礼貌**：凡发 HTTP 请求的工具，请求间隔默认 5 秒（`--delay` 只能调大不能调小；robots 目录禁区已获用户授权绕过，但间隔约束保留）。
* **编码**：文件读写一律 UTF-8 无 BOM；stdout JSON `ensure_ascii=False`。
* **路径**：以仓库根为基准解析相对路径；Windows/Unix 兼容；可执行工具自带 sys.path 引导。
* **防丢**：JSON 落盘一律经 `common.write_json_verified()`（写后读回哈希复核）。

## fetch-entry（Rust `sep fetch entry`；Python 对件 2026-12-16 A3.1 删除） — 抓取词条包

```text
用法: sep fetch entry <slug>... [--force] [--archive-edition <ed>] [--parse-only HTML]
输出: {"fetched": [{slug, files: N, missing: [...], archive_edition, result?}], "failures": [...]}
行为: 逐词条抓取 /entries/<slug>/index.html；解析正文内对 *.html 与图片的
      相对引用，续抓 notes.html、补充材料、图片；404 记入 missing（缺省件）；
      archinfo.cgi 查询最新存档版；全部登记进 baseline/entries.json。
      双账语义（ADR-0045）：上游与原始网页钉（files[].sha256）一致 → 跳过写盘
      与登记，报告 result=unchanged；上游已变而存在未搬运分歧（divergences.json，`baseline/en-errata/`，ADR-0076）
      → 拒抓待搬运；上游真变且无分歧才写入新原始物并前移钉。
```

## fetch catalog（Rust `sep fetch catalog`；Python 对件 2026-12-11 A0.0 删除） — 目录快照

```text
用法: sep fetch catalog
输出: {"fetched_at", "entries", "aliases", "raw", "new_vs_baseline": {added, removed, renamed, alias_changed}}
行为: 抓取 contents.html 存 en/_catalog/<时间戳>-contents.html；解析出
      {slug, title, authors, alias_of, level} 全量清单存 baseline/catalog.json；
      与上次快照 diff。
```

## detect-updates（Rust `sep detect-updates`；Python 对件 2026-12-16 A3.1 删除） — 更新检测（2026-11-19 实现，T020-21）

```text
用法: sep detect-updates [--new-html <路径>] [--feed <路径>] [--months N]
                         [--archinfo] [--archinfo-max N] [--only <slug>...]
                         [--out <路径>] [--md <路径>] [--no-write]
输出: {"sources", "from_web": [{slug,title,authors,event: new|revised,date,when,changes}],
       "from_rss": [...], "from_archinfo": [{slug,baseline_edition,latest_edition,change_type,pending}],
       "queue": [{slug,action: retranslate|update,reason,sources,title,changes}]}
行为: new.html 的 [NEW]/[REVISED] 条目解析（默认 90 天窗）；sep.xml 若仍是有效 feed 则并采，
      否则 sources.feed=unavailable（2026-11-19 实测已失效，new.html 为唯一源）；
      --archinfo 抓 archinfo.cgi 与 baseline/entries.json 版次比对，冻结后未归档的修订记
      latest_edition=pending-archive；queue 合并两源写 baseline/queue.json（--no-write 不落盘）。
      只报告：不抓正文、不改内容文件（正文更新属其它步骤）。
```

## compare_versions.py — 快照比较（未实现，T024-25；已退役，现由 `sep compare` 承接）

```text
用法: 原定 `compare_versions.py <slug> [--old <快照标识>] [--new <快照标识>]`（该工具从未实现；现行命令 `sep compare <slug>... [--html PATH]`，见下方 compare 节）
输出: {"slug", "old_ref", "new_ref",
       "items": [{type: add|remove|replace|move, section, excerpt_en, zh_doc, anchor}]}
行为: 默认比较最近两轮快照；块切分+SequenceMatcher 对齐；变更清单写入
      baseline/changes/<slug>-<日期>.json；zh_doc 按 zh/SUMMARY.md 映射。
```

## extract（Rust `sep convert extract`；Python 对件 2026-12-16 A3.1 删除） — 正文提取

```text
用法: sep convert extract <slug>... [--to <输出路径>]
输出: {"results": [{slug, source, sha256_in, sha256_out, blocks, out, at}]}
行为: 从原始 HTML 提取带节号结构的纯文本（块序列），写入 en/<slug>.txt；
      提取结果可由原始物重算复核（同哈希输入必得同哈希输出）。
```

## task（Rust `sep task`；Python 对件 2026-12-15 A3.1 删除） — 文档任务状态机

```text
用法: sep task <命令> <slug> [参数]
命令: show <slug>                          查任务状态
      create <slug> --kind retranslate [--zh-doc <路径>] [--from <change 文件>]
                                            # kind 仅 retranslate：update 死序列已删（ADR-0068 W5），
                                            # 上游修订件用 --from 引变更清单建账（先按 ADR-0151 分级；T6 全量置空时
                                            # done 件走 reopen 后接 clear、在途件走 reopen --upstream-sync 后接 clear，
                                            # ADR-0050/0051/0151、ADR-0162）
      advance <slug> --step s0|draft|s1|s2|s24|s25|s3|r1|r2|r3|done --actor <名> --evidence <引用> [--unblock]
                                            # r3 须加 --mandate <用户指定记录>（终审会话用户指定，ADR-0054；
                                            # 缺失即拒，未指定时条目停 r2_reviewed、不进行 R3）
      source-audit <slug> --actor <名> --evidence <引用>   # 在途/done 存量源审计补课（ADR-0052；追加 s0 记录、状态不迁移）
      revert-state <slug> --to s2.5_checked|s2.4_termchecked --reason <因> --actor <名>   # 受控回退（源态 s2.5_checked 及其后；ADR-0043，ADR-0063 扩目标态/源态）
      clear <slug>                         清空正文置 cleared（gate: 基线哈希复算）
      block <slug> --reason <文>
      reopen <slug> --actor <名> --reason <原因> [--upstream-sync] [--en-lint-gate]
                                            # done→pending 返工打回（ADR-0033；旧 steps 留史）；
                                            # 现行 Rust CLI 不设 --clear 旗标（传 --clear 报 E_USAGE、exit 2）；
                                            # 原 --clear 语义（ADR-0050 reopen→clear）由顺序执行
                                            # reopen --reason <因> 再 sep task clear <slug> 等价实现（后者要求 pending
                                            # 并复算基线 gate，置空仅留 H1、state→cleared）；
                                            # 上游 T6 全量重译按 ADR-0151 分级触发，T1–T5 不置空（ADR-0162）；
                                            # --upstream-sync 在途件（drafted…r3_reviewed）绕过“仅 done”
                                            # 打回（ADR-0051 R3 四闸：显式声明+凭证+blocked 拒+状态限定；
                                            # 无 flag 维持仅 done；pending/cleared/done 不适用）
      revise <slug> --tier T3|T4|T5 --scope <节锚/段 id/链接行> --reason <因> --evidence <证> --actor <名>
                                            # 局部修订登记（ADR-0151 T3 链接／T4 字词／T5 段节）：
                                            # 追加 task.revisions[] 与 journal {"type":"revise"} 事件；
                                            # 不改 state、不重走 r 链；pending/cleared 无正文拒
输出: 操作后的任务 JSON 全文
行为: 任务文件 tasks/<首字母>/<slug>.json；状态迁移合法性由本工具校验，
      禁止跳步（上游修订件（--from 建账）的 s0/s1/s2/s24/s25 证据约定以
      changes: 开头引用变更清单；
      s0 挂 sep check en-integrity＋sep check en-source（ADR-0052）、s24 挂 sep check terms --docs、
      s25 挂 sep check math-zh 默认档，ADR-0040/0043；进 s3 前历史须有 s0 记录；
      r3 须 --mandate 用户指定终审会话（ADR-0054，缺失即拒，step 留 mandate 字段））；
      blocked 任务冻结一切转移，仅 --unblock 可解。
```

## check style（Rust `sep check style`；Python 对件 2026-12-15 A3.1 删除） — 体例检查

```text
用法: sep check style <路径>... | sep check style --all
输出: {"files": N, "issues": [{path, line, rule, detail}]}
规则: curly-quotes（弯引号成对/方向/禁直引号直角引号日式半角引号，词内撇号豁免）、
      bold-spacing（**两侧空格，段首块首与中文标点例外）、cjk-spacing（中西文间空格）、
      no-html（HTML 标签残留）、no-text-fence（text 语言标注）、no-asciiart（xref:/link: 残留）。
行为: 只读检查；围栏代码块与行内代码豁免；退出码 1 = 有 issue，2 = 显式路径缺失或用法冲突，3 = IO/空集数据错误。
      --all（ADR-0161／089 SEP-012）：扫描 zh/<单字符字母或数字>/** 词条集合（与 pairs --all 同收集器，
      排除生成物与非词条目录），已接入 sep check --all 与 CI 门禁矩阵（门键 style；pairs 门仍只跑 pairs）；
      --all 与显式路径互斥，与 --connector-scan 不组合（connector-scan 保持告警预检不进 CI）。
```

## audit baseline（Rust `sep audit baseline`；Python 对件 2026-12-15 A3.1 删除） — 基线审计

```text
用法: sep audit baseline [slug...]
输出: {"audited": N, "hash_ok": N, "hash_fail": [...], "missing_files": [...]}
行为: 对 baseline/entries.json 登记的每件抓取物复算 SHA-256 并核对文件存在；
      宪法门 I 的机器实现——sep task clear 的强制 gate 依赖本工具。
```

## convert（Rust `sep convert entry`／`sep convert all`／`sep convert summary`；Python 对件 `yuanwen.py` 待删） — 原文 Markdown 镜像（演示轮 2 新增）

```text
用法: sep convert entry <slug> [--write]      # 单词条转换（默认 dry-run）
      sep convert all [--write]               # 全库转换（原 --all-baselined）
      sep convert summary [--write]           # en/SUMMARY.md 镜像（原 --summary）
输出: {"converted": [{slug, md, cite_markers, cite_defs, supplements, notes}],
       "failures": [...], "summary_links_rewritten": N}
行为: html/<slug>/index.html（不可变快照）→ en/<letter>/<slug>.md 确定性转换
      （ADR-0007 上游同构：html/<slug>/ 与中文侧、上游 entries/<slug>/ 逐字符镜像）；
      脚注/补充材料（en/<letter>/<slug>.<x>.md）/图片（上游同名，随镜像入 en/）；
      参考文献转引用注释（[^key]）；
      `sep convert summary` 重建 en/SUMMARY.md（两侧相对路径逐字符一致，直接拷贝）；
      转换登记（md 哈希+源哈希）写入 baseline/entries.json。
      数学保真（2026-10-27 裁定）：跨块 \(…\)/\[…\] 公式整体保护不腰斩；
      公式内部原样保留，仅定界符统一 $…$/$$…$$、空白折叠；
      表格单元格内数学竖线用 &#124; 保义；notes.html 裸公式段不过滤。
      ADR-0049 转换层并入（2026-11-15）：行内孤立希腊字母（非 C 嫌疑
      Δ/μ/Ω/Σ/Λ）转斜体文字；\[…\] 之外的裸排显示环境补 $$ 包裹；
      SEP 宏保真保留（展开按 C1 家法在翻译期执行）。
```

## fetch-all（Rust `sep fetch`；Python 对件 2026-12-16 A3.1 删除） — 全量抓取+镜像驱动（2026-10-27 新增）

```text
用法: sep fetch [--config A|B] [--limit N] [--only slug...]
                                [--resume] [--no-convert]
输出: stderr 进度；stdout JSON {total, fetched, converted, failures, elapsed_s}
行为: 对 baseline/catalog.json 全部非别名词条并发抓取+转换；
      配置 A=16路×5秒、B=64路×10秒（用户指定，实测均未触发限流，默认 B）；
      --resume 跳过原始物已齐全词条（断点续跑）；逐条留痕
      script/fetch-all-log.jsonl，每 25 条写检查点 script/fetch-all-status.json。
```

## math（Rust `sep check math`；Python 对件 2026-12-14 A3.1 删除） — 数学保真门禁（2026-10-27 新增）

```text
用法: sep check math [slug...]
输出: {"checked": N, "formulas": N, "missing": [{slug, kind, excerpt}], "unbalanced": [...]}
行为: 对基线中已转换词条，核验原始 HTML（正文+notes）每条公式内容在产物 md
      中原样存在（实体解码、空白归一后比对）；占位符残留与正文行内 $ 失衡
      一并报告。退出码 1 = 有失真。
```

## compare（Rust `sep compare`；Python 对件 2026-12-16 A3.1 删除） — 段落级变更比较（US-3，2026-10-27 实现落地）

```text
用法: sep compare <slug>... [--html PATH]
输出: {"results": [{slug, changed, sections_changed, changes: [{type, anchor, title,
       excerpt, zh_doc, zh_section, zh_line}], compared_at, new_snapshot}]}
行为: 抓取英文源最新快照到 script/tmp/compare-<slug>.html（礼貌 5 秒，不覆盖 en/ 基线），
      与原始网页字节比较（ADR-0045：本地件与原始钉一致直接用；有批准分歧经
      baseline/en-errata/divergences.json 回溯 base_commit 的 git 原始字节）；节级拆分（h2 锚 id + 标题，首 h2 前为导言伪节）；
      节级 added/removed/moved + modified 节内段落级 diff（difflib，附原文摘录）；
      每条变更映射 baseline.zh_doc 的 md 文档与 `## 节标题` 行号；
      英文源与原始网页钉一致（files[].sha256 相同）时报"无变更"；
      无 zh_doc 者标注"待建任务/待译名登记"。
退出码: 0 无变更/成功；1 有变更（管线感知）；2 用法/抓取失败。
单元测试: sep-core/src/compare.rs（Rust；Python 对件已删）。
```

## 职责权属（防矛盾依赖，2026-10-27 依赖审查）

| 职责 | 唯一入口 | 备注 |
| --- | --- | --- |
| 新词条接入（intake） | `sep catalog summary-add` | 建桩 + SUMMARY 字母序插入 + baseline.zh_doc + en 转换，一条命令闭环 |
| 批量骨架补建 | 已退役（073-A3.1，retire） | 一次性重建工具，不再使用；单词条接入走 `sep catalog summary-add` |
| 词条包抓取与登记 | `sep fetch entry`（Rust） | baseline 唯一抓取登记方 |
| 包内资产补齐 | `sep fetch audit`（Rust） | 只补缺件，**不写 baseline**（审计 JSON 即凭证，哈希由下次 fetch_entry 收敛） |
| 英文镜像深度复核 | `sep check en-integrity`（Rust） | 只读审计，不补抓不落盘 en/ 以外文件；逐词条凭证 JSON（specs/001-sep-sync-pipeline/en-integrity-full.json）；游离件、大小写错名、截断页为硬发现 |
| 变更检测→比较 | `sep fetch catalog` → `sep compare` | compare 对有变更条目产出持久变更文件 specs/001-sep-sync-pipeline/compare/<slug>.json，作 update 任务 changes: 证据 |
| en/ 冻结、上游真变与核验 | `sep check divergence`（register / carry / unregister / verify / patch / list）；补丁池 `baseline/en-patches/`（一补丁一文件 `<id>.patch`＋`INDEX.json` 生成物）＋`sep check en-patches`（Rust） | **ADR-0062**：`en/` 与原始钉逐字节一致，文字层与格式层变动一律禁止；文字缺陷入全局勘误表（`baseline/en-errata/en-errata.md`，ADR-0076）＋中文译注，格式问题入补丁池由转换层应用（`find/replace/expect` 命中计数硬校验）。分歧账（ADR-0045）只用于**上游真变**：`carry <path> --new <快照>` 三方合并自动随迁（hunk 相交退出码 3 转人工，`--merged` 复跑；解决件=纯上游则自动注销留 tombstone），随迁即归档新上游快照（results/upstream-snapshots/）并前移原始钉；未登记静默改动由 verify 门禁红灯 |
| 补丁池离线校验 | `sep check en-patches`（Rust） | 逐条校验补丁在当前 `html/` 上的命中计数等于 `expect`（上游漂移→失配即报）；转换层（`tools/yuanwen.py` 与 Rust `yuanwen::patches`）同源校验，失配即该件转换硬失败 |
| 全量回源 sha 核对 | `sep drift-scan`（Rust） | 只读审计：1872 词条 live index.html 对原始钉核对（并发豁免配置 64路×10s，留痕 http-log）；报告落盘 results/drift-scan-<ts>.json；真漂移清单供 `sep compare`/update 任务消费；不写 en/ 不动台账 |
| 任务状态机 | `sep task`（Rust） | s0 挂 sep check en-integrity＋sep check en-source（ADR-0052）；s3/r3 挂 sep check academic --strict＋sep check math-zh --strict；r3 须 --mandate 用户指定终审会话（ADR-0054，缺失即拒）；s24 挂 sep check terms＋sep check pairs --gate＋sep check style（ADR-0063 双轴）、s25 挂 sep check math-zh（默认档）＋sep check style（specs/028 O1，ADR-0040/0043）；update 任务 s0/s1/s2/s24/s25 证据必须 changes: 开头；进 s3 前历史须有 s0 记录；revert-state 受控回退（合法前驱由 ORDER 单一事实源推导，specs/040） |
| 登记册解析/折叠原语 | `register_lib.py`（specs/033） | 两登记册键折叠（A/B/C 三口径）、行解析与 A–Z 分节的唯一实现；check_terms/registry_azsort/term_* 为消费方，禁本地副本；口径增删须走 specs/033 §4.5 并全消费方复验 |
| H1 同步 | `sep check summary --sync-headers`（本地）；CI 只读校验 | 本地只读 SUMMARY；别名行不覆盖条目标题；远端不写回（ADR-0024） |
