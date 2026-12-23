# T013 X 组报告

- 会话：pc6-fork-uvwxyz-20261201 ｜ 时间：2026-12-01T12:45:18Z ｜ 来源：raw/X.json
- 范围：X 组 3 件
- 总览：3 件，候选 4，真缺陷 1／误报 3／待考 0；误报率 75.00%

## 按类型

| kind | 候选 |
| ---- | ----: |
| doubled_word | 1 |
| punct_run | 1 |
| word_digit_eq | 2 |

非 typo 告警（不计入候选率）：标题层级跳档 h2→h4 2

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| xenocrates | word_digit_eq | `sum2021` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| xenophanes | doubled_word | `are are` | 真缺陷 | — | 重复词：theirs are are blue-eyed（引文排印缺陷） |
| xenophanes | punct_run | `..` | 误报 | D | 三点省略号被截取为 ..，非缺陷 |
| xunzi | word_digit_eq | `sum2018` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
