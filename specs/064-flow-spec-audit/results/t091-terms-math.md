# T091 `check_terms`／`check_math_zh` 迁移

- 日期：2026-12-01
- 实现：`sep-core/src/checks/{terms,math_zh}.rs`；命令
  - `sep check terms [--registry PATH] [--registry2 PATH]`
  - `sep check math-zh [--strict] [路径…]`

## 底座修复

- `tools/check_math_zh.iter_targets()` 与 `check_terms` 的默认目标仍按 ADR-0009 前根布局；`check_math_zh` 已改为 `zh/<letter>/*.md`（原「全库 0 件」假干净消除）。
- `check_math_zh` 新增 `--json`：`{files,total,fails,issues:[{path,line,code,message}]}`；默认人读输出与退出码不变。
- `check_terms` 新增 `--json` 门禁视图：`{registry_rows,person_rows,parse_warnings,hard,warnings,orig_missing,dangling,exit}`；支持 `--registry/--registry2` 注入。

## check_math_zh（C1–C10）

逐条移植：公式跨度扫描（含转义与空行断句）、文本命令配平遮蔽、C1 SEP 宏（两数据表）、C2 内侧空白（含 LaTeX 强制空格收尾豁免）、C3 不可见字符、C4 `%`／`#`、C5 文本命令外汉字、C6 裸 `$`、C7 货币 `$`、C8 英文连接语、C9 散文 `\(`、C10 孤立希腊字母（告警）。围栏按行配对（无反向引用）。

验证：`zh` 全库 4 条、`en/a` 438 条，Rust 与 Python 完整 JSON 相等；黄金 `check_math_zh`（0）／`check_math_zh_en`（1）。

## check_terms（门禁面）

移植范围：
1. 两表解析（六列／八列／旧五、四列兼容）与解析告警；
2. 自洽检查：废弃链断裂、重复行、译法列混入 slug（硬）；缺裁定日期、同键异译分立（告警）；
3. 非英语术语缺原文提醒（NFD 折叠、引号折叠、小语种词表 340 条、编者括注白名单）；
4. 术语首现悬空（裸 slug／`letter/slug`／`.supplement`／括注 ASCII 词条名）。

边界（未迁移，保持 Python 人读模式）：`--docs` 正文核销、`--ledger`／`--check-ledger`、审定配对／标准库配对／引证库名告警（依赖 specs/058 索引与 `term_pairing.py`）、人名缺项／人名首现报表。上述均为生成侧或依赖外部索引的 advisory，不参与门禁退出码（当前语料中相关计数为 0）。

验证：
- 全库：`registry_rows 9243`／`person_rows 4978`／`hard 0`／`warnings 132`（全部为非英语缺原文提醒），Rust 与 Python 完整 JSON 相等；
- fixture `tools/golden/fixtures/registry-errors.md`：7 行、hard 3（重复／废弃链／slug 混入）、告警 3、悬空 3，输出顺序亦相等；退出码 1；
- 黄金 `check_terms`（0）／`check_terms_fixture`（1）。

## 通用验证

```text
cargo test；clippy -D warnings -D unsafe_code；fmt
parity：math_zh 2 项＋terms 2 项
```

## 兼容性

- `check_math_zh --json` 与 `check_terms --json` 为新增模式；原人读输出、写报表行为与退出码不变。
- `check_terms` 门禁 JSON 的 `warnings` 只含自洽告警＋缺原文提醒；生成侧报表不计入，避免把 advisory 混入门禁集合。
