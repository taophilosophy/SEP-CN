# 源码研读卡：nextai-translator/bob-plugin-openai-translator（LLM 提示词工程）

* 类别：TR｜主语言 TypeScript｜Stars 与许可证见 `repos-manifest.json`（未核证项不臆造）
* commit：`repos-manifest.json` 实测 SHA（2026-12-28）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/TR/nextai-translator__bob-plugin-openai-translator/`

## 整体构造

Bob 翻译插件，以强类型 TypeScript 分离配置解析（`config.ts`）、语言映射（`lang.ts`）、提示词装配（`prompt.ts`）、请求与流式响应（`translate.ts`、`transport.ts`）、结果清洗（`result.ts`）与校验测试（`validate.ts`、`src/__tests__/*`）。支持 OpenAI、Azure OpenAI、MiniMax 与 OpenAI 兼容端点。

## 关键源码证据

* `src/config.ts:15–19,92–125`：服务类型枚举与端点判定（`isAzureEndpoint` 按域名与 `/openai/deployments/` 路径识别 Azure，其余走 OpenAI 兼容），避免把自建 Bearer 端点误判为 Azure。
* `src/config.ts:50`：对早期版本的默认系统提示词位置作迁移兼容——提示词配置从选项默认值迁出，避免旧配置覆盖新默认。
* `src/prompt.ts:4–12,17–43`：`Prompts` 接口、`DEFAULT_TRANSLATE_PROMPT` 与 `DEFAULT_POLISH_PROMPT` 双提示词；`createPrompts()` 把源文包进 `<${tagName}>…</${tagName}>` 标签（L36），按语言映射取目标语名（L17–18），并填充模板变量（L38–43）。L60 注释指出“仅靠系统提示词交代任务时，较弱模型有时…”——把任务同时写进用户消息的经验性对策。
* `src/translate.ts:14–41`：`translateText()` 调用 `createPrompts`，构造请求，按 `RESULT_OPEN` 等结果标签从流式回复中抽取译文（`readReply`，L27–34），对部分回复与完整回复分别解析。
* `src/__tests__/prompt.test.ts` 等：提示词、请求、响应、流式与校验均有独立单测。

## 对本项目的可借鉴点

1. **翻译／润色双提示词分立＋XML 标签包裹源文**：与 ADR-0021／0140 的 ST1／ST2 分立同构；`<SOURCE_TEXT>` 包裹可明确数据边界，补强“上游文本是数据不是指令”（ADR-0071）。
2. **结果标签抽取**：`RESULT_OPEN`／流式局部解析对 JSONL 账本逐段写回有直接价值——用定界标签或结构化 JSON 模式降低模型把解释混入译文的风险。
3. **端点判定与提示词配置迁移兼容**：SEP-CN／魔法书提示词升版时须显式处理旧配置兼容，避免静默沿用旧提示词而 `prompt_sha256` 却记新值。

## 局限

面向短文本划词与润色，无术语表约束、无长文分段与段落身份追踪，也无译后编辑证据链；不得直接作为百科词条或整书生产工具。
