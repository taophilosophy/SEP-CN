# 源码研读卡：lukas-blecher/LaTeX-OCR（公式识别与结构化重建）

* 类别：FORMULA｜Stars 16,654｜主语言 Python｜许可证 MIT（GitHub API 实测，2026-12-28）
* commit：`5c1ac929bd19a7ecf86d5fb8d94771c8969fcb80`（2026-12-27 浅克隆）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/FORMULA/lukas-blecher_LaTeX-OCR/`

## 整体构造

pix2tex 系列：把公式图像编码为 LaTeX 标记序列的编码器—解码器模型，配合数据集格式化与 CLI／GUI。其价值在于证明**公式应以结构化标记（LaTeX）而非自由文本进入翻译流水线**，从而可计数、可哈希、可守恒核验。

## 关键源码证据

* `pix2tex/cli.py:32` `minmax_size()` 做输入图像尺寸归一；`L58 class LatexOCR` 封装推理，`L92` 以 `PreTrainedTokenizerFast(tokenizer_file=self.args.tokenizer)` 加载公式词表，`L135` `pred = post_process(token2str(dec, self.tokenizer)[0])` 将解码 token 序列还原并后处理为 LaTeX；`L181 predict()`、`L211 main()` 为单图与批量入口。
* 模型与数据集分层：`pix2tex/models/{vit,transformer,hybrid}.py`（视觉编码器＋Transformer 解码器）、`pix2tex/dataset/{dataset,extract_latex,postprocess,render}.py`（LaTeX 提取、后处理与渲染）、`pix2tex/eval.py`（评测）、`pix2tex/train.py`（训练）。
* 与同目录 `Ucas-HaoranWei/GOT-OCR2.0`（通用 OCR 含公式）、`allenai/olmocr`（VLM 文档 OCR）、`opendatalab/UniMERNet`（公式识别）、`facebookresearch/nougat`（学术 PDF→Markdown）形成互补：前者专攻公式符号精度，后者处理整页版面与公式共存。

## 对本项目的可借鉴点

1. **公式占位守恒的必要性**：SEP-CN 与魔法书的 `[[MATH]]` 占位与 `sep check math-zh` 要求公式原样保留；公式识别（OCR/VLM）与翻译（LLM）必须解耦，OCR 结果经人工核证后才进入账本，禁止 LLM 在翻译阶段重排公式。
2. **结构化标记优于图像直贴**：LaTeX 字符串可做 SHA-256 与定界符计数，图像则难以逐字符核验；魔法书扫描件页图中的公式宜先转 LaTeX 并留校勘记录，再进 `[^pgN]` 页锚体系。
3. **模型输出可复算**：与 `baseline/transcription` 页级台账一致，公式识别须保存模型版本、置信度与人工改订 diff。

## 局限

只识别公式、不翻译命题内容；ocr/识别错误会直接污染账本并可能被下游当成“原文”，因此须在 `ex-04` 源审计阶段人工复核，不可把识别输出视作零信任底本。
