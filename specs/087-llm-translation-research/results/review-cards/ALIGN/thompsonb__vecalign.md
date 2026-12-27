# 源码研读卡：thompsonb/vecalign（向量句对齐）

* 类别：ALIGN｜Stars 204｜主语言 Python｜许可证 Apache-2.0（GitHub API 实测，2026-12-28）
* commit：`repos-manifest.json` 实测 SHA（2026-12-28）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/ALIGN/thompsonb__vecalign/`

## 整体构造

基于多语夹带句嵌入（LASER）＋动态规划的句子级平行文本对齐器：预处理与重叠窗口嵌入（`dp_utils.py`）→ 相似度打分（`score.py`）→ 动态规划求最优 (n,m) 对齐类型（`vecalign.py`、`overlap.py`）。核心思想是把“文本对齐”化为“带重叠的文档嵌入＋DP 对齐”。

## 关键源码证据

* `vecalign/dp_utils.py:33–49`：`preprocess_line`、`yield_overlaps`、`read_in_embeddings`，把按行文本与逐行向量读入并按重叠窗口组织。
* `vecalign/dp_utils.py:79–122`：`make_doc_embedding(sent2line, line_embeddings, lines, num_overlaps)` 将细粒度行向量按重叠窗口合成为文档级嵌入；`layer()` 处理层级组合。
* `vecalign/dp_utils.py:172–212`：`Percentile` 惩罚校准（`percentile_frac_to_del_penalty`）与 `make_alignment_types(max_alignment_size)`：枚举满足 `x+y <= max_alignment_size` 的 (x,y) 对齐类型（L204–212），支持 1:1、1:2、2:1 等非等长句段对应。
* `vecalign/dp_utils.py:134–156`：`read_alignments`／`print_alignments` 读写标准对齐文件格式（含 Bleualign 兼容说明）。

## 对本项目的可借鉴点

1. **旁路源映射（ADR-0141）的算法基础**：SEP-CN 禁止在 `zh/` 加跨语 HTML 注释槽位键，段落对应必须存外部账本；vecalign 的 (n,m) 对齐类型与重叠窗口可用于长段拆合后的多对多对应，弥补纯逐段 `source_en.lines` 在拆句／合句时的不足。
2. **惩罚项显式校准**：`Percentile` 把删除／插入惩罚按相似度分布标定，可启发 JSONL 账本“双版差异阈值”与“对齐置信度”字段的设计，避免固定阈值跨语域失效。
3. **魔法书页锚对齐预演**：`<!-- p.N -->`→`[^pgN]` 是严格 1:1 页界映射，不需要 DP；但在 `en/` 转写段落与 `zh/` 译文段落因排版合并／拆分而错位时，可用重叠窗口＋DP 作只读校验候选，不替代人工判定。

## 局限

依赖外部句嵌入模型与平行语料，非 LLM 原生；输出为行级 (n,m) 对齐，不含标记、脚注与公式守恒；不能单独作为译文质量裁判。
