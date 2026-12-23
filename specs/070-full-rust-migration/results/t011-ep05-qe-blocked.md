# T011 EP-05 QE 分流试点：环境核验与阻塞冻结（070-1）

- 日期：2026-12-01
- 范围：CometKiwi／XCOMET 环境核验、样本冻结、分流方案冻结
- 结论：**环境不可用，试点阻塞**；不伪造分流率，不安装重型依赖
- **后续（2026-12-04）**：用户决定注销 EP-05，不再执行；本文件保留为历史阻塞记录，样本与方案冻结状态不变。

## 1 环境核验（可复现）

| 项 | 结果 |
| ---- | ---- |
| Python | 3.15.2（`C:\Program Files\Python315`） |
| 平台 | Windows-11-10.0.26300-SP0 |
| pip | 26.3 |
| `torch` | **ModuleNotFoundError** |
| `transformers` | **ModuleNotFoundError** |
| `comet` / `cometkiwi` / `xcomet` | **ModuleNotFoundError** |
| `nvidia-smi` | 不存在；未检测到可用 CUDA 工具链 |

核验命令：`python -c "import torch, transformers, comet"` 与 `python -m pip list | grep -iE 'comet|torch|transformers'`。未执行任何安装：CometKiwi／XCOMET 依赖 PyTorch 与模型权重（GB 级），且需用户批准算力与磁盘预算；本任务不擅自安装。

## 2 冻结样本

`results/t011-qe-sample.json`（schema `sep-cn-t011-qe-sample/1`）：

- 11 件 pilot：214,140 字，45 条人工 Minor；含 `slug`／字数／人工分／人工问题数。
- 与 T010 的评分卡样本同源，便于后续对照。
- 冻结后不得替换样本；若需换样本，另立新版本并说明理由。

## 3 冻结方案

| 项 | 方案 |
| ---- | ---- |
| 模型 | CometKiwi（reference-free QE）与 XCOMET（reference-based／QE 变体），版本号运行前写入报告 |
| 输入 | `en/` 源段＋`zh/<letter>/<slug>.md` 译文段；按 H2 抽样段对齐 |
| 对照 | 人工 sg-01／sg-02 问题单（45 Minor／0 Major／0 Critical）为基准 |
| 指标 | 分流精确率／召回率、误分流率（应审未审／不应审误审）、每件成本（秒／元）、阈值敏感性 |
| 判据所有权 | 人工结论仍是裁判；QE 只产候选；LLM-judge 只产候选，不得裁判 |
| 输出 | `results/t011-qe-report.md`＋机读 JSON；失败也须记录命令、版本、退出码 |

## 4 解除阻塞条件

1. 用户批准安装 `comet`／PyTorch 与模型权重，或提供可调用的 QE 服务；
2. 明确算力（CPU／GPU）与时间预算；
3. 版本与权重哈希写入运行记录，再按 §3 执行。

本记录原为“未满足前保持阻塞”；**2026-12-04 用户已注销 EP-05**，上述条件不再触发执行。历史纪律不变：不得用其他模型分数冒充 CometKiwi／XCOMET 结果，不得填“估计误分流率”。

## 5 验收对照

| 验收项 | 结果 |
| ---- | ---- |
| 环境核验 | 完成；依赖缺失，详见 §1 |
| 样本冻结 | `results/t011-qe-sample.json`，11 件／214,140 字 |
| 方案冻结 | §3；模型、输入、指标、判据所有权齐全 |
| 明确阻塞记录 | 本文件；未伪造对照报告或分流率 |
