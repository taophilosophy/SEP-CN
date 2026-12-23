# TOC 数据契约 v1

* 正本：`specs/079-theme-generalization/spec.md`
* 适用范围：`taophilosophy/zola-sep` 主题的侧栏/目录数据；生产方为站点构建器（如 `gitbook2zola`）或手写
* 状态：冻结（2026-12-08；2026-12-20 按 ADR-0130／specs/081 修订：空 title + key 的 i18n 解析）

## 1 文件与选择顺序

主题按当前页面的顶层目录（`doc_key`）与语言选择侧栏数据，顺序如下（高 → 低）：

| # | 文件 | 说明 |
| -- | ---- | ---- |
| 1 | `toc.doc.<doc_key>.<lang>.json` | 单书＋单语言；多语言站点首选 |
| 2 | `toc.doc.<doc_key>.json` | 单书，语言共用 |
| 3 | `toc.<lang>.json` | 全站单语言 |
| 4 | `toc.json` | 全站共用 |
| 5 | `sidebar.<lang>.json` → `sidebar.json` | 1.x 兼容路径 |
| 6 | `[extra.sep].sidebar_source` 片段 | 1.x 兼容；`nav` 片段，**2.0 起不再由本项目生产** |
| 7 | 同语言 section 树 | 零数据回退 |

`doc_key` 推导：`current_path` 去掉首尾 `/` 后取第一段；必须匹配 `^[A-Za-z0-9][A-Za-z0-9_-]*$`，否则视为空、只用全局文件。禁止把 `doc_key` 直接拼进文件路径之外的位置；禁止 `..`、`.`、空段。

`[extra.sep].nav_mode` 可强制：`auto`（默认，按上表）、`data`（只读 1–5，没有即回退 section）、`section`（只读 7）。

## 2 顶层结构

```json
{
  "version": 1,
  "book": "handbook",
  "title": "FreeBSD 中文手册",
  "groups": [ ... ]
}
```

| 字段 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `version` | integer | 是 | 固定 `1`；其它值视为不兼容，主题回退下一层 |
| `book` | string | 否 | 文档键；与文件名一致时供校验用 |
| `title` | string | 否 | 文档标题；不参与导航渲染，供校验/无障碍标签 |
| `groups` | array | 是 | 顶层分组数组，可为空（空则回退） |

## 3 节点结构

分组与条目共用节点字段；`items` 与 `children` 等价，`items` 用于顶层分组，`children` 用于嵌套。

| 字段 | 类型 | 说明 |
| ---- | ---- | ---- |
| `title` | string | 默认语言标题；渲染必需（空 title 且无 key 时不渲染；空 title 有 key 时主题按 `i18n[key]` 解析） |
| `titles` | table | `{ "<lang>": "..." }`；缺当前语言回退 `title` |
| `path` | string | Zola 站内路径，`@/...md`；用于校验与回退解析 |
| `href` | string | 预计算 URL（站内绝对或外链）；优先于 `path` |
| `key` | string | 当前页匹配键；无 `path` 时必需 |
| `keys` | array | 该节点及其后代的全部键；用于 O(1) 祖先命中 |
| `collapsed` | bool | 非活跃分组默认折叠；活跃祖先始终展开 |
| `children` / `items` | array | 子节点 |

**键的构造**：`key = <doc_key>/<相对内容路径不含 .md>`，语言无关；页面 front matter 的 `[extra].nav_key` 可覆盖。生成器必须为每个节点输出 `keys`（含自身与全部后代）；主题不再递归扫描子树求活跃。

## 4 链接安全

- `href` 只接受：`http:`、`https:`、`mailto:`、`tel:`、`/` 开头的站内绝对路径。
- 明确拒绝：`javascript:`、`data:`、`vbscript:`、`file:`、`blob:`、`about:`，以及带控制字符/换行的值。匹配大小写不敏感，先 `trim`。
- `path` 只接受 `@/` 前缀；解析后必须落在 `content/` 内（由生成器保证；主题解析失败即不渲染该节点）。
- 外链统一输出 `rel="noopener noreferrer"`，`target` 由数据 `target` 指定或默认 `_blank`。

## 5 排序与渲染

- 数组顺序即渲染顺序；生成器负责按 SUMMARY 顺序输出。
- `collapsed` 只影响非活跃分组；当前分组与祖先展开；首页可 `expand_all`。
- 空 `title` 且无 `key` 不渲染；空 `title` 有 `key` 时主题按 `i18n[key]` 解析标题（例如 `key = "extra_entries"` 表示“未列入目录的页面”，由构建器只写 key、不写本地化文案）；节点无 `href` 且无 `path` 时渲染为不可点击分组标题。
- 分隔线（SUMMARY 的 `***`/`---`）不进入 JSON；渲染层不产生空分组。生成器可将其转为 `separator: true` 的节点，主题可忽略该字段。

## 6 校验

生成器与主题两侧都必须校验：

1. `version == 1`；
2. `groups` 为数组；
3. 每个节点 `title` 非空或 `key` 存在；
4. `href` 通过 §4 白名单；
5. 同一 `(doc_key, lang)` 内 `key` 唯一；
6. `keys` 为其子树键集合的超集；
7. 文件大小上限 8 MiB（防御性）。

违反 1–5 即失败（生成器退出码 1；主题回退下一层并告警，不渲染非法节点）。

## 6.5 别名行（`——见 X — see Y`）的解析口径

SUMMARY 的别名行（ADR-0057/0060 的"无链接行"）在目录里要显示成可点击项。
目标映射**沿用 1.1 阶段的既有口径**（`tools/check_summary.py` +
`baseline/catalog.json`），不另建数据源、不做相似度打分：

| 优先级 | 规则 | 结果 |
| ---- | ---- | ---- |
| 1 | `alias_rows[].href_text` 归一化后相等（去撇号、小写、空白归一） | Found |
| 2 | 标题归一化（小写、去撇号、仅保留字母数字）后在 `alias_rows` 中**唯一**命中 | Found |
| 3 | 同上但命中多个同题条目 | **Ambiguous**：按 1.1 规则必须人工裁定，不自动链接 |
| 4 | 零命中 | **Unresolved**：保留纯文本，不产生死链 |

约束：

- 生成器必须在报告里分别输出 `aliases_found` / `aliases_ambiguous` /
  `aliases_unresolved` 三个计数；三者之和等于别名行总数（同卷内），
  不允许跨卷重复累计。
- 别名行的**卷归属**按目标 slug 首字母判定，而不是按它在 SUMMARY 中的
  分组字母：例如「偶然属性——见 essential vs. accidental properties」挂在
  `## A` 下，目标在 E 卷，该行应出现在 E 卷侧栏。
- 目标解析失败时退回所在分组字母（仅当分组标题是单个字母/数字）。
- 不得为了"提高命中率"引入模糊匹配、后缀包含、编辑距离等规则；
  1.1 判定不了的，就是 1.1 判定不了，交人工。

## 7 与 1.x 的差异

| 1.x | v1 | 处理 |
| ---- | ---- | ---- |
| `sidebar.json` 顶层 `groups` | 同 | 兼容读取，`version` 缺省按 1 处理 |
| 无 `keys` | `keys` 预计算 | 缺失时主题按 `path` 匹配并递归；生成器必须写 |
| 无 `href` | `href` 预计算 | 缺失时主题 `get_page` 解析 |
| `group.items` / `children` | 两者等价 | 兼容 |
| `titles` | 同 | 兼容 |
