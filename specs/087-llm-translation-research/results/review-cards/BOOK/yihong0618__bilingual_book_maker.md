# 源码研读卡：yihong0618/bilingual_book_maker（整书翻译）

* 类别：BOOK｜Stars 10,008｜主语言 Python｜许可证 MIT（GitHub API 实测，2026-12-28）
*  commit：`d5bc8e8fe1df5e6ae4135891ff4c11ca611d7e72`（2026-12-27 浅克隆）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/BOOK/yihong0618_bilingual_book_maker/`

## 整体构造

以 `book_maker/` 包组织整书翻译：CLI 参数与类型校验（`cli.py`）→ 书籍格式分类（EPUB／TXT／PDF／Markdown）与分段（`classifier.py`）→ 术语锁定与冲突检测（`glossary.py`）→ 提示词文件解析（`prompt_file.py`／`prompt_options.py`）→ 模型端点适配（`endpoints.py`／`provider_loader.py`／`codex_client.py`）→ 重试与敏感信息脱敏（`request_retry.py`／`redaction.py`）→ 双语对照输出（`files.py`）。

## 关键源码证据

* `book_maker/glossary.py:1–16`：术语表双重消费者——用户跨书维护的 `--glossary`／`--terminology` 文件与 `--glossary-auto` 自动抽取译法；明确“只把在待译单元中实际出现的术语注入提示词”，且因前缀缓存失效，变动术语块只能放在尾部新鲜消息中。这是对提示词缓存与术语注入成本的真实工程权衡。
* `book_maker/glossary.py:41–43`：词边界匹配不用 `\w` 或纯拉丁类，避免中文词边界与混排误命中（例：“这个AI模型”）；`GlossaryEntry`（L55–65）与 `GlossaryConflict`（L67–75）把“同词两译”**报告而不自动裁决**，符合人审终裁原则。
* `book_maker/markdown_spans.py:1`：把行内代码与数学识别为“非散文片段”，保护标记不被模型改写。
* `book_maker/prompt_file.py:1–17,110–172`：PromptDown 块式 `.md` 提示词文件解析（含可选 Style 段），使提示词可版本化、可外部编辑。
* `book_maker/redaction.py:18,45`：日志与请求中的地址脱敏（`MASK = "<redacted>"`），防止敏感信息外泄。
* `book_maker/cli.py:241–271`：`--glossary`／`--terminology` 同义双名、`GlossaryPath` 显式报错、`--glossary-auto` 开关；批量 token 上限与批大小均可显式限流（L283、L314、L324）。

## 对本项目的可借鉴点

1. **术语注入只含当前段命中词＋尾部新鲜消息**：比“全量术语表注入”更省 token 且不破坏提示词前缀缓存；SEP-CN 的 `terms_sha256` 快照与 German/魔法书提示词注入可借鉴“按段命中筛选＋冲突只报告不裁决”。
2. **冲突报告不自动裁决**：与 SEP-CN 术语一致性“差异先定性 D1–D5、禁机械替换”同构，可直接作为 JSONL 账本 `review.issues` 的候选类型。
3. **Markdown 非散文片段保护与 `.md` 提示词文件**：对应 SEP-CN 的 `[[MATH]]`／`[[FN]]` 占位与 `fan-yi-mu-ban.md` 提示词版本化；术语与提示词哈希可与 `prompt_sha256`／`terms_sha256` 对齐。

## 局限

面向通俗整书与多模型 API，未实现学术脚注双向守恒、原书页锚与参考文献核证；并行与断点策略以书籍文件为单位，不能直接满足百科词条级逐段哈希绑定。
