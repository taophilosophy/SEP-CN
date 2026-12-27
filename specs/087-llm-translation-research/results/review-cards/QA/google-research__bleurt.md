# 源码研读卡：google-research/bleurt（神经译文质量评估）

* 类别：QA｜Stars 792｜主语言 Python｜许可证 Apache-2.0（GitHub API 实测，2026-12-28）
* commit：`cebe7e6f996b`（2026-12-28 浅克隆，完整 SHA 见 `repos-manifest.json`）
* 源码：`C:/Users/ykla/.cache/llm-tr-research/repos/QA/google-research__bleurt/`

## 整体构造

参考式神经度量：把（reference, candidate）句对编码并回归出分数（WMT 指标传统）。模块包括检查点读取（`checkpoint.py`）、句对编码（`encoding.py`）、打分（`score.py`、`score_files.py`）与微调（`finetune.py`）。与同目录的 `Unbabel/COMET`（xCOMET 的 MQM 错误跨度）构成“分数型／跨度型”两类评估范式对照。

## 关键源码证据

* `bleurt/encoding.py:57–107`：`encode_example(reference, candidate, tokenizer, max_seq_length)` 与 `serialize_example`：显式处理超长句对截断（`_truncate_seq_pair`，L45），说明参考式度量对长段落须分段。
* `bleurt/encoding.py:181–205`：`encode_batch`、`encode_and_serialize`：批量编码与 TFRecord 序列化，支持可复算离线评估。
* `bleurt/checkpoint.py:30,82,133`：`get_bleurt_params_from_flags_or_ckpt`、`read_bleurt_config`、`finalize_bleurt_checkpoint`：模型版本与参数从检查点显式读出，避免度量漂移。
* `bleurt/finetune.py:48,109`：`run_finetuning_pipeline` 与 `main`：领域适配微调入口。

## 对本项目的可借鉴点

1. **度量版本钉检查点**：`read_bleurt_config` 对应 SEP-CN 的“标准版本钉＋可复算”，任何质量分的跨批次比较都必须绑定模型检查点，否则分数不可比。
2. **分数型与跨度型分工**：BLEURT 给整体分，COMET/xCOMET 给错误跨度与 MQM 等级；SEP-CN 的七维错误分类与 ADR-0139 逐轴 verdict 属于跨度型（可定位、可处置），BLEURT 类分数只能作批次趋势参考，不能替代逐条人审放行。
3. **长文本截断显式化**：`_truncate_seq_pair` 提醒——百科长段与专著长句不能整段喂给参考式度量，须先按句／段对齐再评，否则末端内容被静默截断。

## 局限

需人工参考译文（不能用于无参考的源→译文直接核证）；细粒度错误定位弱于 xCOMET；分数不可直接映射为 SEP-CN 的 Critical／Major／Minor 阈值。
