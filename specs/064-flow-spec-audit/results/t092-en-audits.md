# T092 `en_source_audit`／`en_integrity` 迁移

- 日期：2026-12-01
- 实现：`sep-core/src/checks/{en_source,en_integrity}.rs`、`sep-core/src/patch_pool.rs`
- 命令：
  - `sep check en-source [--all|slug...]`（离线面；`--net` 活体检查未迁移）
  - `sep check en-integrity [--all|slug...]`

## en_source_audit（离线）

移植：页面真实性（`</html>` 截断、页头 4000 字符内错误页/风控标记）、typo 候选（词内数字/等号、重复词、数字代字母、`pp.` 缺空格、异常标点串，前 80 条）、死链（页内锚点、站内词条 vs catalog、包内资产）、图片（src/alt）、公式（定界符配对、TeX 花括号、`\unicode`/`\char` 告警）、表格（无 `<tr>`、嵌套）、结构（标题跳档、空段落、note/fn 孤儿定义）。HTML 以 Python 文本模式口径做 CRLF→LF 归一。

验证：全库 1873 件，`--json` 完整输出（reports／hard／warn／counts）与 Python 相等（hard_total 16）；黄金 `en_source_audit`（action／habermas／digital-art，`checked_at` 为动态字段）。

## en_integrity

移植：页面真实性、引用闭包（`/entries/` 命名空间、大小写精确、跨词条入站）、补丁池消费视图（命中数失配即硬发现）、目录结构一致性（被引用∪已登记；游离件／登记残件／补抓未登记）、缺省件（fetch-audit 凭证 `missing_default`）、数学资产盘点；汇总含 site/external 计数器 Top-N。

验证：全库 1873 件完整 summary 与 Python 相等（audited 1873／clean 1873／hard_findings 0）；黄金 `en_integrity`（3 件，`ran_at` 动态）。

## 基础设施

- `patch_pool.rs`：补丁正本解析（1 减行/1 加行、头部字段）、按 slug 分组、消费视图应用与命中失配报告；`file` 为空或末段为空按 `index.html`。
- `tools/en_source_audit.py` 新增 `--json`：单文档 `{reports,slugs,hard_total,errors}`；默认 NDJSON 输出不变。
- 修复 `tools/golden/run_golden.py` 的 `_tokens`：`a[].b` 原会产生重复段导致 dynamic_fields 失效；现解析为 `a`／`[]`／`b`。

## 边界

- `en_source_audit --net`（外链活体检查、link_cache）未迁移；Rust 面明确不提供该开关。
- `--out` 落盘与 `evidence` 字段未迁移（golden 用显式 slug，不落盘）。

## 通用验证

```text
全库两工具与 Python 完整 JSON 相等（时间戳动态字段除外）
黄金 en_source_audit／en_integrity 回放通过
parity 2 项；cargo test 24 passed；clippy -D warnings -D unsafe_code
```
