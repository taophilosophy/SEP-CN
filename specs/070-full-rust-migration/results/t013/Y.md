# T013 Y 组报告

- 会话：pc6-fork-uvwxyz-20261201 ｜ 时间：2026-12-01T12:45:18Z ｜ 来源：raw/Y.json
- 范围：Y 组 2 件
- 总览：2 件，候选 2，真缺陷 1／误报 1／待考 0；误报率 50.00%

## 按类型

| kind | 候选 |
| ---- | ----: |
| pp_no_space | 1 |
| word_digit_eq | 1 |

非 typo 告警（不计入候选率）：无引用的 note/fn 定义 1、标题层级跳档 h2→h4 1

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| yogacara | word_digit_eq | `win2022` | 误报 | A | 存档 URL 片段，非正文文字（rules/11 §5.3 A） |
| yorck | pp_no_space | `pp.2` | 真缺陷 | — | pp. 后缺半角空格（纯排版格式层；en-errata 先例） |
