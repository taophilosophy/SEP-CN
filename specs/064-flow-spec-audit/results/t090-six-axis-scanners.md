# T090 六轴判据迁移（q1／q3／q5／q6 扫描器）

- 日期：2026-11-30
- 实现：`sep-core/src/axis.rs`（共享底座）＋ `checks/{cite,grammar,measure,punct,prose}.rs`
- 命令：`sep audit cite|grammar|measure|punct [--all|路径...] [--init] [--gate] [--check-hash] [--out PATH]`

## 底座修复（先决）

`tools/axis_lib.target_paths()` 仍按 ADR-0009 前根布局 glob（`<letter>/*.md`），全库 `--all` 实际返回 0 件（假干净）。已改为 `zh/<letter>/*.md`，全库目标 11 件（ADR-0081 置空后仅存完整词条）。Python 与 Rust 同步采用新口径。

## 移植要点

1. **axis 底座**：保护域掩码（围栏代码、HTML 注释、行内代码、数学、URL、参考文献节；等字符数空白）、正文行与散句抽取、直引候选、语种判定（字符域优先＋拉丁特征词）、目标枚举。围栏正则补 `(?m)`（Rust 的 `^` 默认不按行）；`read_doc` 保持 Python `common.read_text` 的「原样读取」语义（不做实体解码）。
2. **q1 cite**：引块/行内直引抽取、引文级门槛（中文 ≥6 字或西文 ≥12 字符且 ≥3 词）、清单 `state/axis/<slug>.cite.json` 合并（按 hash 保留人工字段）、C-1–C-7 门禁与 hash 守恒。
3. **q3 grammar**：check_prose 十一条反欧化规则（`prose.rs`）、G-1/G-5/G-7 混用句式、日源词三分类（`tools/data/ja-loanwords.json`），`--init`/`--gate` 处置校验。
4. **q5 measure**：单位表＋错形表＋免空格集（`tools/data/units.json` 覆盖）、M-1/M-2/M-4/M-5/M-6、量值清单与范围记录。
5. **q6 punct**：P-5/P-7/P-8/P-9/P-11/P-13/P-14/P-15/P-18/P-20，配对/方向/省略号/连接号/半角标点，`punct-rules.json` 的 clause 与 hard 集。
6. **并发**：逐件 rayon 并行；输出按目标序；JSON schema 与 Python 完全一致。

## 验证（全库 `--all`）

| 审计 | Python issues | Rust issues | 完整 JSON |
| ---- | ---- | ---- | ---- |
| grammar | 399 | 399 | 相等（含 11 件 by_rule／samples） |
| cite | 0 | 0 | 相等（541 条直引，quote_level 与 by_lang 相等） |
| measure | 52 | 52 | 相等 |
| punct | 219 | 219 | 相等 |

- `--gate`／`--check-hash`：cite 17 项 problems、7 项 hash 守恒问题，Rust 与 Python 逐条相等；grammar 9／measure 5／punct 1 项 problems 相等（`--init --gate` 同流程）。
- 黄金案例：`cite_audit`／`grammar_audit`／`measure_audit`／`punct_audit` 四项录制并回放通过。
- parity tests 4 项；`cargo test`；`clippy -D warnings -D unsafe_code` 通过。

## 说明

- `--init` 的 `added` 计数依赖既有 state 文件；同起点语义逐行移植，未单独构造空目录对拍（state/ 为运行态、不入库）。
- q2（逻辑）／q4（语域）无独立扫描器，其门禁在 T093 的 q 链编排中按轴映射处理。
