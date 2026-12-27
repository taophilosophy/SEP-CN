# 源码研读卡：bookfere/Ebook-Translator-Calibre-Plugin（EPUB 整书翻译）

* 类别：EPUB｜Stars 2,729｜主语言 Python｜许可证 GPL-3.0（GitHub API 实测，2026-12-28）
* commit：`repos-manifest.json` 实测 SHA（2026-12-28）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/EPUB/bookfere__Ebook-Translator-Calibre-Plugin/`

## 整体构造

Calibre 电子书插件：PyQt 界面（`advanced.py`、`batch.py`、`setting.py`、`components/*`）＋可插拔翻译引擎（`engines/base.py`、`engines/openai.py`、`engines/anthropic.py` 等）＋缓存层（`cache.py`）。以 EPUB 段落为翻译单元，支持单段重译、批量全书翻译与批量书籍队列。

## 关键源码证据

* `engines/openai.py:21–58`：`ChatgptTranslate(GenAI)` 以类属性 `prompt` 为默认系统提示词，`__init__` 读取用户配置覆盖；`get_prompt()`（L73–83）替换 `<tlang>`／`<slang>` 占位，并在启用占位符保护时追加“保留匹配某模式的占位符”的指令（L81–83）。
* `engines/openai.py:92–106`：`get_body()` 组装 `system`＋用户消息；`get_result()` 从响应抽取译文；`_parse_stream()`（L138）支持流式增量。
* `engines/openai.py:186–295`：`ChatgptBatchTranslate` 走 OpenAI Batch API：`upload(paragraphs)`（L224）→ `create(file_id)`（L277）→ `check(batch_id)`（L288）→ `retrieve(output_file_id)`（L258）→ `delete(file_id)`（L250），适合整书长文本低成本翻译。
* `advanced.py:203,1219,1236`：`translate_paragraphs`、`translate_all_paragraphs`、`translate_selected_paragraph` 三段入口，支持全书与选中段落两种粒度。
* `setting.py:502–504,658–663,1023–1024`：可编辑提示词框（随引擎切换占位文本与温度范围）与独立的 Translation Glossary 配置组。

## 对本项目的可借鉴点

1. **占位符保护进系统提示词**：与 `fan-yi-mu-ban.md` 的 `[[MATH]]`／`[[FN]]`／`[[LINK]]` 占位契约同思路；可在 ST1 提示词中显式列出占位符模式并要求原样返回。
2. **单段重译＋全书批处理双入口**：对应魔法书按章／按页锚重译与 SEP-CN 按段重做；缓存键应绑定 `source_sha256＋prompt_sha256＋terms_sha256`（借鉴其 `cache.py`，但本项目须再加账本 `id` 与正文哈希）。
3. **Batch API 分治思路**：可把 JSONL 账本中机械段直通、正文段批量送 LLM，降低成本且保留逐段可追溯性。

## 局限

EPUB 专用，未处理扫描 PDF 页锚、原书脚注与学术引文核证；术语表为字符串替换式，缺少概念级冲突判定与回源校验。
