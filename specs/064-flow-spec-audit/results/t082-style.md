# T082 `check_style` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/style.rs`；命令 `sep check style [--connector-scan] <路径>...`
- 依赖：`fancy-regex = 0.11.0`（T080 审计的 17 处 lookaround 原式保留）

## 范围与规则

主检查（拦退出码）：`curly-quotes`／`quote-spacing`／`bold-spacing`／`cjk-spacing`／`no-html`／`no-text-fence`／`no-asciiart`／`italic-cjk`；
告警（`--connector-scan`，不拦）：`connector-form`（GB/T 15834-2011 §4.13 数字区间连接号）。

逐行移植 `tools/check_style.py`：反引号分段、围栏状态机、参考文献节豁免（含汉字行照常检查）、脚注定义行豁免、图片行豁免、数学定界符与脚注键/链接目标遮蔽、ayn/hamza 撇号遮蔽、Python `str.splitlines()` 切分面。

## 实现要点

1. **lookaround**：`fancy-regex` 执行原式（后顾/前瞻/否定式），避免手写改写在边界上与 Python 漂移。
2. **等长遮蔽**：脚注键、链接目标、指称括号按字符数填 `\x00`；连接号检查的 URL/数学跨度按 Python `sub("\x00")` 单字符替换。
3. **CPython 语义细节**：`quote-spacing` 的 `rfind` 无命中按 -1 参与距离比较；非法引号字符按 `repr(char)` 选择引号形态（`'` → `"'"`）。
4. **字符安全切窗**：命中前后取字符而非字节，避免 CJK 中间截断 panic。
5. **并行**：逐文件 rayon 并行、按输入序收集；目录展开排序，输出顺序稳定。

## 验证

```text
全 zh（1917 件，--connector-scan）：
  issues   1854 vs 1854，集合差异 0
  warnings 4341 vs 4341，集合差异 0
  （逐条 path/line/rule/detail 比较；规则分布：curly-quotes 668／cjk-spacing 636／
    no-html 212／quote-spacing 214／bold-spacing 113／italic-cjk 11）
黄金案例 check_style（4 件，含 connector 告警）：Rust data == Python expected
耗时：Python 7.39 s／Rust 3.06 s（本机全 zh）
cargo test；clippy -D warnings -D unsafe_code；parity test_style_parity
```

## 兼容性改动

`tools/check_style.py` 输出路径统一为 POSIX 形态（`os.sep` → `/`），与 T062 的 `check_pairs.py` 同口径；Windows 下原先输出反斜杠，集合比对会误判为不同路径。
