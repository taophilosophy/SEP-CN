# shibing624/pycorrector 源码研读卡

- 仓库：https://github.com/shibing624/pycorrector @ `fc8aa56c336276fbd8cdd3a49eef505dc67b8a6e`
- 元数据（2026-12-27 核验）：6,551 stars；Python；Apache-2.0；`pushed_at` 2026-07-25；未归档；默认分支 `master`
- 类别：C9 多语与混语拼写检查（primary）；C17 校对（cross）
- 精读级别：**精读级**

## 1 LLM 判据

`README.md:48-52` 记录 v1.0–v1.1.2 引入 ChatGLM3／LLaMA2／Qwen2.5／Qwen3 纠错模型；`README.md:103-106` 给出 ChatGLM3-6B-CSC、Qwen2.5-1.5B/7B、Qwen3-4B 的 F1／精度指标；`pycorrector/gpt/gpt_corrector.py:19-96` 提供 LLM 批量纠错接口；`pycorrector/gpt/gpt_model.py` 负责模型加载与生成。

## 2 结构

```text
pycorrector/corrector.py          统一 Corrector（规则＋统计＋深度模型）
pycorrector/detector.py           错误检测（Kenlm／规则／MacBERT 等）
pycorrector/gpt/gpt_corrector.py  LLM 纠错（ChatGLM/Qwen）
pycorrector/macbert/              MacBERT4CSC
pycorrector/ernie_csc/            ERNIE-CSC
pycorrector/seq2seq/、t5/、mucgec_bart/、nasgec_bart/
pycorrector/en_spell_corrector.py 英文拼写
pycorrector/confusion_corrector.py 混淆集纠错
```

## 3 关键证据（源码行）

1. **LLM 纠错的 system prompt 极简**：`gpt/gpt_corrector.py:34` “你是一个中文文本纠错助手。请根据用户提供的原始文本，生成纠正后的文本。”——**没有错误类型约束、没有保留专名/术语约束、没有“只改错字”约束**；长文按长度切句（L60-66），可能把跨句错误切断。
2. **批量纠错接口**：`gpt_corrector.py:37-96` `correct_batch()`，支持 `max_length`、`batch_size`、`prompt_template_name`、`prefix_prompt`、`system_prompt`；返回 `{'source','target','errors':[(error_word, correct_word, position)]}`（L45-52）。**输出是“改后全文＋错误三元组”，不是差异 diff**；若模型整句改写，无法区分“纠错”与“重写”。
3. **统一纠错入口**：`corrector.py:29` `Corrector(Detector)`；`corrector.py:259` `correct()`、`:320` `correct_batch()`；`detector.py:480` `detect()`。规则、统计、深度模型共用检测接口，便于切换后端。
4. **模型谱系**：`README.md:141` 列出 kenlm／macbert／seq2seq／ernie_csc／T5／deepcontext／GPT(Qwen/ChatGLM)；`README.md:103-106` 给出不同模型的中文纠错指标（Qwen3-4B F1 0.8521，ChatGLM3-6B 0.4538）。
5. **英文拼写单独实现**：`pycorrector/en_spell_corrector.py` 处理英文拼写，与中文 CSC 分离；**没有混语（中英混排）统一纠错策略**，需要调用方按语言分段。
6. **许可证 Apache-2.0**，可用于参考；但模型权重多为 HuggingFace 下载，推理依赖 GPU/transformers，**不在 CI 运行**。

## 4 对齐与链接机制

无。纠错在句级完成，`position` 是字符位置（error word 的起点），不是段 ID；长句切分后丢弃了原文行号，无法回指源段。若要在 SEP-CN 用，必须在我们的账本里按段送审、按段回填，不能整篇送 pycorrector。

## 5 术语与一致性机制

- **无术语表保护**：LLM 可能把术语改成常用词（例如把登记译名改成同义常用词），而系统 prompt 未禁止。
- **无“改动最小化”约束**：模型可能重写整句，导致与 step1 差异过大、引入新错。
- **这正是 SEP-CN 要用“只改指定错误＋术语锁定＋diff 阈值”替代通用纠错器的原因**。

## 6 可借鉴点（对 SEP-CN）

- **按句切分＋长度上限**可借鉴到 `sep ledger` 的段长预算；但必须保留段 ID 与源行区间。
- **错误三元组 `(error, correction, position)`** 可作为 `rv-09` 的候选错误结构；需扩展为“段 ID＋字符 offset＋错误类型＋理由”。
- **多后端可切换**（规则／统计／LLM）便于离线与在线两档；但本项目应把 LLM 限定为候选生成器，规则与既有门禁作初筛。
- **反面教材**：system prompt 不锁术语、不锁“只改错字”，直接用于学术译文会引入风格漂移。

## 7 风险与局限

- 中文 CSC 模型主要针对错别字/语法错误，**不针对欧化、翻译腔、术语漂移**；不能替代 SEP-CN 的 D-1…D-16 语义核对。
- LLM 纠错可能“越改越顺但越错”（hallucination correction）；必须回源核对。
- 依赖 GPU 与模型下载；CI 不可用，只能本地抽检。
