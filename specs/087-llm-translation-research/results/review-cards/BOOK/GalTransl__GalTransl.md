# GalTransl/GalTransl 源码研读卡

- 仓库：https://github.com/GalTransl/GalTransl @ `11dbd5d1594a042345297eeab956cef680089758`
- 元数据（2026-12-27 核验）：2,500 stars；Python；GPL-3.0；`pushed_at` 2026-12-18；未归档；默认分支 `main`
- 类别：C12 整书与公版书翻译（primary，整作/长篇）；C11 翻译方法论（cross）；C1 综合翻译（cross）
- 精读级别：**精读级**

## 1 LLM 判据

`GalTransl/Backend/AutoTranslate.py:46-49` 支持本地 Sakura 模型后端；`GalTransl/COpenAI.py`、`Agent/llm_backend.py` 对接 GPT/Claude/DeepSeek 等；`README` 标题明确“支持 GPT/Claude/Deepseek/Sakura 等大语言模型的 Galgame 自动化翻译解决方案”。

## 2 结构

```text
GalTransl/Agent/                 翻译助手 Agent：prompts、tools（cache/proofread/names/dicts）、name_table
GalTransl/Backend/               翻译后端：AutoTranslate、ForGal-json、ForNovel、GenDic、SakuraTranslate、RebuildTranslate
GalTransl/COpenAI.py             OpenAI 兼容客户端
GalTransl/transl_cache/*.json    句级缓存（原文/译文/问题/校对批注）
GalTransl/gt_output/*.json       交付产物（译后字典替换、控制符还原后）
```

**核心思路：以“句级缓存”为单一事实源，翻译、字典替换、校对、重建都围绕缓存进行；最终输出不是缓存，而是缓存经译后处理后的产物。**

## 3 关键证据（源码行）

1. **系统提示词承载完整方法论**：`Agent/prompts.py:19-130` `AGENT_SYSTEM_PROMPT` 定义流程 1–7：了解项目→字典准备（dump-name→GenDic→补漏）→试译定稿→全量翻译→进度跟进→问题处理→校对；`prompts.py:35-36` 明确不同入口（续翻/只校对/改术语）。
2. **项目规范优先于全局规范**：`prompts.py:110` “翻译规范有两份：全局规范（translation_guidelines 目录里选的那份）和项目规范（项目目录里的 `translation_guideline.md`）……两份拼在一起、项目规范在后，冲突以项目规范为准”。**这直接对应 SEP-CN 的 `translation brief`＋`style decision` 分层**。
3. **重复句先固定译法**：`prompts.py` 的“重复句检查”段（流程 2 末尾）要求启动任何模型翻译前调用 `input(action="repeats")`，把系统提示、选项、固定招呼等重复句作为词条写入 GPT 字典，category 级规律写入项目规范。**这是长篇一致性的关键工序，SEP-CN 当前流程没有**。
4. **缓存字段与最终译文优先级**：`prompts.py:280-320` `_cache_fields_section()`：缓存字段含原文/初译/校对译文/问题/批注等；明确“在最终输出中 `proofread_dst` 优先于 `pre_dst`（前者为空才用后者）”；`prompts.py:297`。**这与 ADR-0140 的 `step1/step2/reviewed` 字段设计同构**。
5. **批量问题优先、逐句重译最后**：`prompts.py:64-67` 要求先按问题类型统计、优先固定误译/术语不一致/重复残留的可批量替换；只有无法批量替换的才逐句重译；禁止机械替换正常译文、变量与控制符。**这正是 `rules/03` D1–D5 与 `rules/08` §10 的思路**。
6. **校对子代理须用户同意**：`prompts.py:69-73` 派校对子代理前必须 `ask_user` 说明剩余问题、范围、并发与 token 成本，等待明确同意；`auto_answered` 不算同意；子代理只能改自己负责的句子，字典与全局规则由主 Agent 统一处理；结果可用 `subagents(action="revert")` 撤销。**与 ADR-0034 主代理单干、用户当轮授权的原则高度一致**。
7. **校对变更可追溯**：`Agent/tools/proofread.py:1` 文件说明“Scoped proofreading edits and their durable, queryable change records”；`proofread.py:110-130` `ProofreadFixer` 读取/记录待审条目；`proofread.py:162-225` `patch` 校验只允许 `dst`／`proofread_comment` 字段并按文件提交；`proofread.py:414` 支持 `revert`。**这是“逐条身份追踪 + 可回退”的实现范本**。
8. **译名一致性靠 GPT 字典覆盖人名表**：`Agent/name_table.py:16-18` 说明翻译时用 GPT 字典同名条目覆盖 `name` 字段；`name_table.py:90-95` `_fill_names_from_gpt_dict` 与 `load_name_table`／`overlayGptDictOntoNames` 同一套规则；`name_table.py:122-145` 读取有效人名表。**术语/人名单一事实源＋装配视图的思路与 SEP-CN TBX→MD 装配一致**。
9. **本地模型后端**：`Backend/AutoTranslate.py:46-49` `_AutoSakuraTranslate(CSakuraTranslate, MultiTurnTranslate)`；`Backend/SakuraTranslate.py` 提供本地推理；说明项目支持“云 LLM＋本地 LLM”双轨。
10. **缓存与输出分离**：`prompts.py:302-304` 明确“缓存 ≠ 交付物”，最终 `gt_output` 是缓存经译后字典替换、控制符还原后的形态；验收必须读 `output`。**这条对 SEP-CN 的 `zh/` 与账本关系是直接警示**：账本与成稿必须由 compose 单入口绑定，不能把缓存当交付。

## 4 对齐与链接机制

- 句级：`transl_cache/*.json` 每条含 `pre_src`／`post_src`／`pre_dst`／`proofread_dst`／`name`／`problem` 等字段（`prompts.py:280-320`、`proofread.py:32-33`），句与文件、index 绑定；`input(action="read")` 可按 index 区间读取原文。
- 文件级：`files` 选择器支持具体文件名、`*`、glob、regex、`select:has_problem` 等（`prompts.py:72`）。
- **无页级/坐标级映射**（这是文本游戏/小说项目，不需要 PDF 版面）；但句级身份与变更记录足以支撑“译文—原文逐句对应”。**对 SEP-CN 的启示：段级 ID＋文件路径＋行区间即可满足学术文本的对应需求，不必强行引入 bbox**。

## 5 术语与一致性机制

- 三层：全局规范、项目规范（覆盖全局）、GPT 字典（人名/术语/固定句）；`dictionary.useGPTDictInName` 控制字典覆盖人名表。
- GenDic 自动生成初始字典 + 人工补漏；重复句固定译法；`problems` 按类型统计驱动批量修复；校对批注与变更记录可回退。
- **这比 SEP-CN 现有的“TBX 登记 + `sep check terms`”多了“重复句预固定、项目规范注入、问题类型统计、变更可回退”四件工程化能力**，值得吸收。

## 6 可借鉴点（对 SEP-CN／魔法书）

- **句级缓存为单一事实源＋输出为派生视图**：与 ADR-0140 的 JSONL 账本＋compose 单入口几乎一一对应；可直接借用字段命名（`source/step1/step2/reviewed/problems/comment`）。
- **项目规范覆盖全局规范**：与 SEP-CN `project_spec`＋`rules/02` 的关系一致，但 GalTransl 明确“项目规范在后、冲突以项目为准”，可作为 `fan-yi-mu-ban` 提示词拼装顺序的依据。
- **重复句预固定**：SEP-CN 词条内重复短语、魔法书卷内固定术语/引文，可在初译前先入术语表或“固定句表”，减少逐句漂移。
- **问题类型统计驱动批量修复**：对应 `rv-05`／`rv-09` 的“先统计、再逐类处置”，避免逐句盲改。
- **校对子代理须用户同意＋变更可回退**：与 ADR-0034、ADR-0039 的返工防线一致；可作为未来若开放子代理时的合规范本。
- **警告**：GPL-3.0，代码不可直接并入 BSD-2-Clause 仓库；仅借鉴流程与字段设计。

## 7 风险与局限

- 面向 Galgame/轻小说文本，**不含版式、公式、脚注、引文**；不能直接用于 SEP-CN 学术词条或魔法书扫描书。
- Agent 流程复杂、工具面广，提示词与工具描述非常长；小项目照搬会过度工程化。
- 自动字典（GenDic）仍可能引入错误译名；必须有人审与登记，不能把自动字典当事实源。
- GPL-3.0 许可与 SEP-CN BSD-2-Clause 不兼容，禁止复制代码。
