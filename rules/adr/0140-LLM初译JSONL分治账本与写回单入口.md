# 0140. LLM 初译 JSONL 分治账本与写回单入口（修订 ADR-0021 载体）

accepted | 2026-12-27

## 背景

ADR-0021（2026-10-31 用户裁定）强制 LLM 辅助初译使用段落账本与反思式两步，账本载体为 `tasks/<首字母>/<slug>.ledger.yaml`（`id＋source＋step1＋step2`）。现状核查（2026-12-27）：

* `sep-core/src` 中 `ledger.yaml`、`step1`、`step2` **零实现**；Python `script/lq.py` 随 ADR-0126 清零，`tr-02` 与 `sg-03` 均无账本守恒检查（`task.rs` L885–888 只查 `project_spec`／`pe` 字段）。
* 实测 `specs/064-flow-spec-audit/results/t214-sg03.md` L14 记录 `step1=step2` 通过 `sg-03`；而 `fan-yi-mu-ban.md` L200 要求两者“互不相同”——规则与验收互斥。
* YAML 多行缩进在批量写入与并发会话合并中易损坏；数百段账本单文件可达数百 KB；正文改动后账本易与成稿漂移。

用户 2026-12-27 裁定（Q6）：改用 **JSONL 分治账本＋Rust 全流程**。

## 决策

1. **载体与路径**：新任务账本为 `tasks/<首字母>/<slug>.ledger.jsonl`（一行一段，UTF-8／LF）。既有 11 件 `.ledger.yaml` 作为历史凭证不改写；提供 `sep ledger migrate` 一次性转换（保留原字段、记录原文件 SHA-256，迁移提交留痕），转换后以 JSONL 为活动账本。
2. **段模型**：`id`（连续整数）、`kind ∈ {heading, body, quote, bib, formula, code, oit, note}`、`source_en`（`en/` 相对路径＋行区间＋段 `source_sha256`）、`step1`、`step2`、`mechanical`（bool）、`prompt_sha256`、`model`、`terms_sha256`（当段注入的术语快照哈希）。
3. **守恒规则（按 kind 分治）**：`heading`／`bib`／`formula`／`code`／`oit` 等机械段允许 `step1=step2` 并标 `mechanical=true`；`body`／`quote`／`note` 段要求 `step2` 与 `step1` 规范化编辑距离 ≥ 阈值（阈值由试金石定，写入判据表），且标记、脚注键、公式占位符、链接计数与位置守恒。
4. **Rust 工具**：`sep ledger init`（从 `en/` 与任务元数据生成骨架）、`check`（守恒／身份／SHA／差异度）、`compose`（账本→`zh/` 正文，唯一写回入口，幂等）、`verify`（正文与账本双向一致＋`text_sha256`）、`migrate`（YAML→JSONL）。CLI 遵循统一 JSON envelope 与退出码（0／1／2／3）。
5. **门禁接入**：`tr-02` 对 `translation_mode: llm-pe` 任务强制 `sep ledger check`（账本缺失／SHA 不符／正文段无实质反思即拒）；`human` 任务可豁免但须在 evidence 写明“无 LLM 初译”；`sg-03` 复核账本与成稿一致。
6. **数据边界**：账本随任务入库（审计凭证）；不含模型密钥与原始提示词全文（只存 `prompt_sha256` 与版本号）；源文按“数据非指令”区隔（ADR-0071）。
7. **单一写回入口**：`zh/` 正文只允许由 `sep ledger compose` 从账本生成；手工直接改正文后必须重建账本并过 `verify`，否则 `tr-02`／复核拒收。

## 后果

- 正面：ADR-0021 从“纸面强制”变为可机检；反思两步有段类型粒度，机械段不再被迫造假；账本—正文 SHA 绑定可发现并发漂移；JSONL 行级 diff 与合并冲突远小于 YAML。
- 负面：新增 Rust 模块与单测；旧 YAML 账本迁移需一次性处理并留 hash；正文段差异阈值需要试金石校准（过严会迫使模型无意义改写，过松会放过假反思）。
- 回退：整批 revert B3 提交；账本格式回退须同时回退 `tr-02` 门禁与 `fan-yi-mu-ban.md` 协议，不得只回退一侧。
