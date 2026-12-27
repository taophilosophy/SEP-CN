# Unbabel/COMET（含 XCOMET）源码研读卡

- 仓库：https://github.com/Unbabel/COMET @ `499c9e110bdb9f23b34b8c18d50350caa83dda98`
- 元数据（2026-12-27 核验）：793 stars；Python；Apache-2.0；`pushed_at` 2026-12-15；未归档；默认分支 `master`
- 类别：C17 校对与质量评估（primary）；C11 翻译方法论（cross）
- 精读级别：**精读级**

## 1 LLM 判据

`README.md:14` 说明 XCOMET 模型（XCOMET-XL 3.5B、XCOMET-XXL 10.7B）按 MQM 类型检测 minor／major／critical 错误跨度；`comet/models/__init__.py:26` 注册 `XCOMETMetric`；`comet/models/multitask/xcomet_metric.py` 为多任务评估头（评分＋错误跨度）；编码器为 XLM-R／RemBERT 等预训练大模型（`comet/encoders/xlmr.py`、`rembert.py`）。属“LLM 编码器＋多任务评估”的 LLM 质量评估实现。

## 2 结构

```text
comet/cli/score.py       命令行评分入口
comet/models/base.py     评估模型基类：加载、预测、聚合
comet/models/metrics.py  指标注册与工厂
comet/models/multitask/xcomet_metric.py  XCOMET：评分＋错误跨度
comet/encoders/          XLM-R / XL / MiniLM / RemBERT 编码器
comet/models/predict_writer.py 结果写出（含 metadata）
```

## 3 关键证据（源码行）

1. **XCOMET 输出含错误跨度**：`README.md:233-234` 示例 `model_output.metadata.error_spans`（list of list of dicts）；`README.md:249` 提示并非所有 COMET 模型都返回 metadata。
2. **模型注册表**：`comet/models/__init__.py:26`、`:38` 把 `xcomet_metric` 映射到 `XCOMETMetric`；另有 `comet/models/metrics.py` 统一指标名。
3. **MQM 三级错误**：`README.md:14` “minor, major or critical according to MQM typology”；`README.md:175` 分数 0–1 可解释，XCOMET 可分析哪些 span 属于哪级错误。
4. **可直接生成自然语言解释**：`README.md:254-257` 给出与 xTower 组合的提示词模板（“You are provided with a Source, Translation, Translation quality analysis… generate an explanation for each error and a fully correct translation”）。**这说明评估模型可作“候选错误解释器”，但不能作裁判**——与本仓库 ADR-0070 一致。
5. **训练/评分分离**：`comet/cli/score.py`、`comet/cli/train.py`、`comet/cli/compare.py` 分工明确；评分与训练不混在同一入口。
6. **编码器可替换**：`comet/encoders/{xlmr,xlmr_xl,rembert,minilm,bert}.py` 各自实现 tokenizer／模型加载；评估头与编码器解耦。
7. **结果写出器**：`comet/models/predict_writer.py` 负责把逐段分数、metadata、错误跨度落盘；便于下游做逐段审校视图。
8. **许可证与规模**：Apache-2.0，3.5B／10.7B 模型权重在 HuggingFace（README L159），本地推理需 GPU；**不适合把模型跑进 CI**，只能作为离线评估与抽样复核工具。

## 4 对齐与链接机制

无源映射；输入为 source／hypothesis（＋reference），输出为句级分数与错误跨度（span 文本偏移）。**错误跨度是文本偏移，不是源文锚点**；若要映射到译文段／源段，需我们在账本里记录 span 的段 ID 与字符偏移。

## 5 术语与一致性机制

无术语表。XCOMET 只评估“译文中哪段是错误”，不判断术语是否与登记册一致；术语一致性仍需 `sep check terms`／TBX 对照。

## 6 可借鉴点（对 SEP-CN）

- **MQM 三级错误＋span** 可作为 `rv-05`／`rv-09` 的“候选错误定位器”，但只作候选，人审终裁。
- **分数与跨度同出**：评分卡不要只有总分，必须带可定位的 span 与错误类型，便于逐条回源改。
- **编码器与评估头解耦**：未来若换模型，不改变评分卡字段与阈值。
- **不要进 CI**：10.7B 模型不可在 CI 跑；只作为离线抽检与试金石工具，结果入 `results/`，不入门禁谓词。

## 7 风险与局限

- XCOMET 训练分布与 SEP 学术中文不完全匹配；对“欧化”这类风格问题可能不敏感（它评 accuracy／fluency 的混合，不是中文语体）。
- 错误跨度是 hypothesis 文本偏移，不直接对应源文；跨段错误（漏译、错位）可能无法定位。
- 模型权重与推理成本高；不可作为每篇必跑门禁。
