# andrewyng/translation-agent 源码研读卡

- 仓库：https://github.com/andrewyng/translation-agent @ `e0fc605acbb5d78cb7a58a98bc8bd8f0056df49c`
- 元数据（2026-12-27 核验）：5,825 stars；Python；MIT；`pushed_at` 2024-08-04；未归档；默认分支 `main`
- 类别：C11 翻译哲学与方法论（primary）；C1 综合翻译（cross）
- 精读级别：**精读级**（源码全文阅读，8 条以上 `file:line` 证据）

## 1 LLM 判据

`README.md:3-6` 明示三步反思式代理翻译；`src/translation_agent/utils.py:20-60` 直接调用 OpenAI Chat Completions；无本地模型路径。属“LLM 作为翻译引擎＋反思工作流”的典型实现。

## 2 源码结构与核心流程

```text
app/app.py（Gradio UI）
app/process.py（PDF/DOCX 抽取、双版 diff、编排）
src/translation_agent/__init__.py（导出 translate）
src/translation_agent/utils.py（全部核心：切块、提示词、调用、反思、改进）
tests/test_agent.py（直接打真实 API 的集成测试，无离线单测）
```

流程：`translate()`（`utils.py:635`）→ 按 token 切块（`MAX_TOKENS_PER_CHUNK = 1000`，`utils.py:14-17`）→ 每块 `initial_translation` → `reflect_on_translation` → `improve_translation` → 拼接成稿。单块路径由 `one_chunk_translate_text()` 串起三步（`utils.py:231-258`）。

## 3 关键证据（源码行）

1. **切块阈值硬编码 1000 token**：`utils.py:14-17`；`utils.py:263-281` 用 `tiktoken` 计数（`cl100k_base`）。
2. **结构化输出开关**：`utils.py:37-46` `response_format={"type":"json_object"}` 与 `json_mode`；默认温度 0.3、top_p 1（`utils.py:23-27`）。
3. **初译提示词极简**：`utils.py:82-97`，system 为 “expert linguist, specializing in translation from {source} to {target}”，user 为 “Do not provide any explanations…”，**不含术语表、不含目标语篇法、不含格式保护规则**。
4. **反思四轴**：`utils.py:117-124`（country 版）与 `utils.py:155-166`（默认版）明确 accuracy／fluency／style／terminology 四轴，要求“每条建议只针对一处”。这是 MQM 风格的轻量 rubric，但**没有目标语类型学轴（如英→中欧化、中→英 Chinglish）**。
5. **反思结果直接驱动改写**：`utils.py:175-228`，把 `<EXPERT_SUGGESTIONS>` 全文喂回模型并要求只输出新译文；无“逐条采纳/拒绝”的结构化记录，**建议是否被采纳不可追溯**。
6. **多块上下文锚定**：`utils.py:338-345` 构造 `tagged_text`：把全文所有块拼起，仅用 `<TRANSLATE_THIS>` 包裹当前块；提示词要求“可用其余部分作上下文，但只翻译标记块”（`utils.py:296-316`）。这样解决了跨块指代，但**没有文档级术语表与一致性记忆**。
7. **文档格式处理非常薄**：`app/process.py:25-46` 仅 `PyMuPDF` 取文本、`python-docx` 取段落；`app/process.py:66-88` 用 `difflib` 展示初版与终版差异，**不保留版式、公式、表格结构**。
8. **README 自认术语表未实现**：`README.md:60-61` 把 “Glossary Creation / Glossary Usage” 列为未来工作；`README.md:17` 承认 BLEU 上时好时坏、偶尔优于商业系统，属“起点”而非成熟软件。
9. **测试依赖真实 API**：`tests/test_agent.py:1-60` 直接 `openai.OpenAI(api_key=...)` 并断言真实返回；无 mock、无黄金样本，CI 不可离线复现（对比本仓库 `sep golden` 的离线性）。

## 4 对齐与链接机制

无。块由 `RecursiveCharacterTextSplitter` 切分（`utils.py` 导入自 `langchain_text_splitters`），切块边界与源文行号、段 ID 均未保存；反思与改进只回传纯文本。**无法回答“这句译文对应原文哪一行”**——这正是 `specs/088` ADR-0141 要补的源映射能力。

## 5 术语与一致性机制

无实现；仅靠 system prompt 的 “expert linguist” 与反思轴中的 terminology 提醒。`README.md:12` 建议“在提示词里塞 glossary”，但仓库没有 glossary 数据结构、注入点或校验。

## 6 可借鉴点（对 SEP-CN／魔法书）

- **反思轴与 MQM 同构**：四轴可映射到 SEP-CN 的 Accuracy／Style／Terminology，但要补 D-1…D-16 目标语轴与“逐条采纳记录”。
- **块上下文锚定**是低成本解决跨块指代的办法；SEP-CN 可用账本 `source_en` 行区间做更强锚定（整篇上下文＋段 ID），优于纯文本拼接。
- **切块阈值＋token 计数**可借鉴到 `sep ledger` 的段长预算；但不应硬编码模型 tokenizer（应可配置）。
- **反面教材**：无术语表、无格式保护、无源映射、无离线测试——恰好是 SEP-CN 既有零信任／体例／门禁体系要防的四类失败。

## 7 风险与局限

- 反思可能引入新错（improve 阶段没有“只改建议所指处”的硬约束）；无 step1 与 step2 的段级差异校验。
- 多块拼接处可能出现重复或漏译；无段落数守恒与标记计数校验。
- 依赖单一闭源 API；模型升级即行为漂移，无版本钉。
- 许可证 MIT，可参考实现，但代码质量与测试成熟度低，不宜直接移植。
