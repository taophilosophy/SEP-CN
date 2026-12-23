# A2.2b／A2.3b（1.1／1.2 lint 门）增量报告（2026-12-12）

- 任务：073-A2.2b（1.1 lint 门）与 A2.3b（1.2 lint 门）第一增量；用户 2026-12-11 批准多子代理（只读探查），本报告为汇总后主代理落码结果。
- 状态：**部分完成**。共享 `en_lint` 模块、只读子命令、转换器内存复检已落地；两处阻断性缺陷已修；MD060、跨页锚点解析、三条 1.3 命令接线、golden／e2e 留下一增量。

## 1 本增量改动

| 项 | 内容 |
| ---- | ---- |
| 新增 | `sep-core/src/checks/en_lint.rs`：MD004（星号列表）、MD022（标题前后空行）、MD049（星号强调）、HTML 纯度（CommonMark 会吞的标签，白名单 sub/sup/br/wbr/span/img）、本地链接缺失（`](../L/slug.md)` 与 `href` 两形态，带锚点计 `anchors_unverified`）；`check.en-lint` 子命令（`--strict` 缺失也红）；`entry_slug` 主件＋补充件挂 `en_lint` 报告（dry-run 亦复检） |
| 缺陷修复 | ① `summary_sync.rs:632` `apply-add` 转换 `normalize=false`→`true`：写出的 en 件本必挂 MD004／MD060（实测 `- ` 4 行 vs 归一 `* ` 4 行）；② `normalize.rs` 有序列表强改每项 `1.` 的缺陷删除：转换器本就按 1./2./3. 输出，旧改写与 Python 及 en/ 镜像不一致 |
| 验证 | `cargo test --locked --lib` 477 passed（新增 8 例）；`clippy -D warnings -D unsafe_code` 0；`fmt --check` 0；`action --normalize` 与 `en/a/action.md` **逐字节全等**；`convert check-all --normalize` 主件全等 917→**1195**／1,875、补充 448→**472**／546 |

## 2 关键发现（子代理只读探查＋主代理复核）

1. **`rebuild_catalog` 不写 `en/`**：任务书把 `rebuild_catalog` 列为“重建受影响 en 件”的路径与代码不符；它只写 `baseline/catalog-skeleton.json`／`catalog-residual.json`。1.1 门对它是空转，已登记口径修正。
2. **`apply-add` 归一开关错误**：已修（见 §1）；修后 `apply-add` 产出与 `fetch --all` 同口径。
3. **有序列表编号缺陷**：已修；这是 `convert check-all --normalize` 约 278 件主件差异的主因。
4. **en/ 树混合态**：12-07 全量归一后，12-08／12-11 Python 回写部分件未归一；`check-all --normalize` 余 680 主件差异含引用标记、notes 链接、内层方括号转义（Rust 按 rules/01 更严）等，须全量归一决策后才能逐字节收口。
5. **HTML 纯度现值**：审计口径 216 处／52 件；其中 196 处满足 CommonMark 标签语法（会被吞，须修），20 处为字面文本（如 `<[url](…)>`、`<August 1534>`），不判违规。本增量按 CommonMark 语义收紧判据，action 原 13 处误报清零。
6. **本地链接缺失现值**：30 处／19 个目标（旧 ADR-0122 的 262／132 已过期）；基线落 `results/a2-5b-known-missing.tsv`。跨页锚点 33 处、notes 锚点 65 处（5 处为转换器自造悬空：`inline.rs:584` 对非数字引用一律加 `note-` 前缀）。
7. **`compare`／`detect-updates`／`reopen` 不写 `en/`**：1.3 门须自定义“受影响件”＝现盘 `en/<字母>/<slug>.md`＋补充件；`reopen` 仅 `--upstream-sync` 适用。

## 3 未做（下一增量）

- MD060 表格 compact＋aligned_delimiter 判据（需移植 `normalize.rs` 的 `display_width` 与分隔行对齐逻辑）。
- 跨页锚点解析：移植壳仓 `anchor_key`／`upstream_anchors`（约 150 行）＋与壳仓同源向量夹具；`notes.html#note-N` 按 §6.1 折叠校验。
- 1.3 接线：`compare`／`detect-updates`／`task reopen --upstream-sync` 的 `data.en_gate`；默认只报告、`--en-lint-gate` 硬红；compare 退出码 1 已被“有变更”占用，硬红用 3。
- 196 处纯度违规的修复（转换器 `inline.rs:835` 解码后对文本层回转义）＋受影响 46 件重生成（低于 ADR-0120 的 1000 件门槛，但仍需你批准写 en）。
- golden：MD004／MD022／MD049／MD060 与相对／绝对／归档链接用例；e2e：`compare`／`detect-updates`／`reopen` 三命令各一可红可绿用例。
- `rules/pipeline.json` 的 markdownlint 仍登记 `warn`，与 12-08 升硬门不一致，待 ADR 修正。

## 4 证据

- `cargo test --locked --lib`：477 passed。
- `sep check en-lint en/a/action.md`（修后）：issues 0／missing 0；`en/z/zhu-xi.md`：0。
- `sep convert entry action --normalize`：与盘面 178,346 字节逐字节全等。
- `sep convert check-all --normalize`：md_ok 1195／md_diff 680；supp_ok 472／supp_diff 74；errors 0。
- `results/a2-5b-known-missing.tsv`：30 处／19 目标。
