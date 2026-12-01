# T013 Z 组报告

- 会话：pc6-fork-uvwxyz-20261201 ｜ 时间：2026-12-01T12:45:18Z ｜ 来源：raw/Z.json
- 范围：Z 组 6 件
- 总览：6 件，候选 10，真缺陷 1／误报 9／待考 0；误报率 90.00%

## 按类型

| kind | 候选 |
| ---- | ----: |
| comma_no_space | 2 |
| doubled_word | 8 |

非 typo 告警（不计入候选率）：无引用的 note/fn 定义 1、标题层级跳档 h2→h4 5

## 逐条

| slug | kind | token | 判定 | 类 | 理由 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| zeno-elea | doubled_word | `are are` | 误报 | C | 引文中有意重复（Zeno 原文），非 typo |
| zeno-elea | doubled_word | `are are` | 误报 | C | 引文中有意重复（Zeno 原文），非 typo |
| zeno-elea | doubled_word | `are are` | 误报 | C | 引文中有意重复（Zeno 原文），非 typo |
| zeno-elea | doubled_word | `moves moves` | 误报 | C | 引文中有意重复（Zeno 原文），非 typo |
| zermelo-set-theory | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| zermelo-set-theory | comma_no_space | `a,b` | 误报 | B | 文献年份后缀列表（如 1968a,b），规范写法 |
| zhu-xi | doubled_word | `the the` | 真缺陷 | — | 重复词：the the nature（正文排印缺陷） |
| zhuangzi | doubled_word | `Wai Wai` | 误报 | C | 作者姓名自身重复（Wai Wai Chiu），非 typo |
| zhuangzi | doubled_word | `Wai Wai` | 误报 | C | 作者姓名自身重复（Wai Wai Chiu），非 typo |
| zhuangzi | doubled_word | `Wai Wai` | 误报 | C | 作者姓名自身重复（Wai Wai Chiu），非 typo |
