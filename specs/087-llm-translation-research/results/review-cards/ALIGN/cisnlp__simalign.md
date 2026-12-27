# 源码研读卡：cisnlp/simalign（词级与句级对齐）

* 类别：ALIGN｜主语言 Python｜Stars／许可证见 `repos-manifest.json`（未核证项不臆造）
* commit：`ca1932a3655e`（2026-12-28 浅克隆，完整 SHA 见 `repos-manifest.json`）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/ALIGN/cisnlp__simalign/`

## 整体构造

基于多语 BERT 静态嵌入的平行语料词级／句级对齐：嵌入提取（`simalign.py:26–58`）→ 相似度矩阵与位置畸变（`L111–148`）→ 迭代最大权重匹配（`L160–192`）。`matching_methods` 参数支持 `mai`（matching、averaged、iterative）组合。

## 关键源码证据

* `simalign/simalign.py:26`：`Embedding` 类默认 `bert-base-multilingual-cased`、CPU、第 8 层；`L58 get_embed_list()` 批量抽取句嵌入。
* `simalign/simalign.py:75`：`Simalign` 初始化 `token_type="bpe"`、`distortion=0.0`、`matching_methods="mai"`、`layer=8`：明确把位置畸变与三种匹配策略参数化。
* `simalign/simalign.py:93–111`：`get_max_weight_match(sim)` 与 `get_similarity(X, Y)`：最大权重匹配与归一化相似度；`L115 average_embeds_over_words` 将 BPE 子词聚合回词级。
* `simalign/simalign.py:141–160`：`get_alignment_matrix`、`apply_distortion`（按距离衰减）、`iter_max`（每词取最多 2 个候选）；`L192 get_word_aligns()` 输出词对齐字典。

## 对本项目的可借鉴点

1. **位置畸变与多候选对齐**：词序差异大的语言对（英→中倒装、长定语重排）需要距离惩罚，不能只取最大相似度；`iter_max` 保留最多 2 个候选的“候选而不定案”思路，契合机检为筛、人审为判（ADR-0070）。
2. **句嵌入＋词对齐双层**：SEP-CN 段落级 `source_en.lines` 是粗粒度，遇到句内重组时可用词级对齐作为只读辅助证据，核验命题与论元是否错位。
3. **令牌聚合回词／段**：对应 `[[MATH]]`／`[[FN]]` 占位符在子词切分后如何还原到原文位置，是构建可复算源映射的实现细节参考。

## 局限

静态 BERT 嵌入不生成译文、不判断语义等价；不能替代 LLM 或人审；对古籍、高度术语化文本与跨页脚注需项目级校准。
