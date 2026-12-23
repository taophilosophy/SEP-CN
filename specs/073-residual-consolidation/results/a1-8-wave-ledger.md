# A1.8 27 波次台账骨架：执行证据

> **2026-12-18 复核注记**：上表 1,873 为 2026-12-04 完成时点快照。2026-12-09 I0 重钉（`de9616392`）接入上游新增 `art-ethical-value`、`taxation` 两件后，现盘 27 文件共 **1,875** 行（`a` 161、`t` 70），见 `results/az/p0-preflight-2026-12-09.md`；本报告保留原始 1,873 快照数据。

- 日期：2026-12-04
- 任务：073-A1.8（源 071-T008）
- 状态：完成（27 个 TSV 建齐；1,873 行主件；模板可用；空表不等于完成）
- 产物目录：`specs/073-residual-consolidation/results/az/`
- 生成器：`specs/073-residual-consolidation/bin/a1_wave_ledger.py`（SHA-256 `5b0e7c538dfb4b45a182d2d7f768566dbd7553cc1e8cb2d712e5396eac8bd3b7`）

## 命令

```
python specs/073-residual-consolidation/bin/a1_wave_ledger.py
```

## 输出（退出码 0）

```
out: C:\Users\ykla\Documents\SEP-CN\specs/073-residual-consolidation/results/az
  1: 1
  a: 160
  b: 63
  c: 171
  d: 92
  e: 99
  f: 96
  g: 49
  h: 61
  i: 76
  j: 38
  k: 36
  l: 144
  m: 139
  n: 50
  o: 21
  p: 164
  q: 33
  r: 85
  s: 160
  t: 69
  u: 4
  v: 15
  w: 36
  x: 3
  y: 2
  z: 6
files: 27
rows: 1873
excluded dotted secondary pages: 16
expected 1873: OK
```

## 口径与对账

- 单位：`zh/<节>/*.md` 主件；文件名含点号者为次级页，排除（实测 16 件，与 071 §1.1／i-az-sweep §4 的“主件 1,873＋点号 16”一致）。
- 不读 `zh/SUMMARY.md`：其中含别名与占位母行，不是词条单位（055 追加节口径）。
- 逐节行数与 `specs/073-residual-consolidation/i-az-sweep.md` §4 波次表**逐节全等**（如 c=171、p=164、a=160、l=144、1=1）。
- 总行数 1,873 与 071 §1.1 的主件数一致，差异为 0；27 个文件共 1,900 行＝27 行表头＋1,873 行数据（`wc -l` 合计）。
- `source_words`：`en/<节>/<slug>.md` 的空白分隔 token 数；主件均有英文对应文件（缺失 0），故骨架内 0 值只可能来自空文件，本批无。
- `title`：该件首个 `# ` 行全文（含中英题与作者括注）；1,873 件均有 H1，无空标题。

## 表头与行形态

每个 TSV 表头固定九列：

```
slug	title	source_words	candidates	new_registered	missing_concept	from_supplement	status	evidence
```

数据行示例（`a.tsv`）：

```
abduction	溯因 Abduction (Igor Douven)	11655	0	0	0	0	待执行
```

`candidates`／`new_registered`／`missing_concept`／`from_supplement` 骨架置 0，`status=待执行`，`evidence` 留空；由各波回填，**空表不等于完成**。

## 幂等

连续运行两次，27 个文件合并 SHA-256 均为 `aa69c2fef8c44af332a2771b3f5d2bd680d42dd8a08be46226a0a470a8766a26`（逐字节相同）。

## 备注

- 生成器只读 `zh/` 与 `en/`，只写 `results/az/`；不触碰 TBX、登记表与正文。
- 27 波顺序以节名文件承载；执行顺序（c→p→a→…）由 `i-az-sweep.md` §4 规定，不写进入文件名，避免骨架与执行顺序耦合。
- 后续每波可在同目录增 `adjudication.tsv`／`concepts.tsv`／`gates.log` 等（i-az-sweep §7），本骨架不预建空子目录。
