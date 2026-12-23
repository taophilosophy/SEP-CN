# T033 `check_render_artifacts` 迁移证据（2026-12-02）

- 范围：`tools/check_render_artifacts.py` → `sep check render-artifacts --dir <dist>`
- 结论：四类残留计数、`code`／`pre`／`script`／`style` 排除、HTML 实体反解均与 Python 同逻辑；T033 其余工具待迁。

## 逻辑

- 默认目录 `.vitepress/dist`，递归收集 `*.html`。
- 先剔除 `<code>`／`<pre>`／`<script>`／`<style>` 内容，再剥标签、`html.unescape`。
- 计数四类：`**`、`[^`、`](`、`@@M`；按类别汇总 pages／total／top 8；有残留退出 1。

## 样例

`script/tmp/dist-test/a.html`（正文四类各一；code／pre／script 内重复）：

```json
{
  "pages": 1,
  "pages_with_artifacts": 1,
  "kinds": {
    "literal**": {"pages": 1, "total": 1},
    "md-link](": {"pages": 1, "total": 1},
    "raw[^": {"pages": 1, "total": 1},
    "sentinel@@M": {"pages": 1, "total": 1}
  }
}
```

退出码 1；`code`／`pre`／`script` 内字面量未计入。

## 检查

- `cargo test`：107 passed（单元）＋4 passed（golden）。
- `cargo clippy --all-targets -- -D warnings -D unsafe_code`：通过。
