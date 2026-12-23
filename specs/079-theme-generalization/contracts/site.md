# 站点身份契约

* 正本：`specs/079-theme-generalization/spec.md`
* 适用：`zola-sep` 主题读取的站点身份文件
* 状态：冻结（2026-12-08；2026-12-20 按 ADR-0130／specs/081 修订：site.toml 首选名落地、language_labels、build 表）

## 1 文件名与回退

主题按顺序尝试，取第一个存在的：

1. `site.toml`（规范名，2.x 起）
2. `sep-site.toml`（1.x 兼容名）
3. 无文件：品牌回退 `config.title`，副标题/描述回退 `config.description`，导航为空

两者同时存在时 `site.toml` 优先，并在构建时告警（同一身份不应有两份版本）。

读取方式：Zola `load_data(path="site.toml", required=false)`，按文件 mtime 缓存。文件必须是 TOML 表。

## 2 顶层键

| 键 | 类型 | 必填 | 说明 |
| ---- | ---- | ---- | ---- |
| `github` | string | 否 | 仓库 URL；仅用于页脚/图标链接 |
| `license` | string | 否 | 许可名称；页脚显示 |
| `logo` | string | 否 | `static/` 内路径或绝对 URL |
| `logo_dark` | string | 否 | 与 `logo` 同时存在时按明暗切换 |
| `logo_alt` | string | 否 | logo 替代文本；缺省用品牌 |
| `og_image` | string | 否 | 站点级分享图 |
| `edit_base` | string | 否 | 编辑链接前缀；页面需 `[extra].source` 或 `relative_path` |
| `brand` | table | 否 | 本地化品牌 |
| `tagline` | table | 否 | 本地化副标题 |
| `description` | table | 否 | 本地化描述 |
| `language_labels` | table | 否 | 语言码 → 该语言自称（如 `zh = "简体中文"`）；缺省回退 i18n `lang_<code>`，再缺回退语言码 |
| `build` | table | 否 | 站点构建器显示文案（主题不消费；构建器 `--site` 读取）：`summary_title`/`home_fallback_title`/`supplement_suffix`/`date_formats`（本地化表）与 `reference_note_marker`（字符串） |
| `nav` | array | 否 | 顶部导航 |
| `analytics` | table | 否 | 可选统计配置 |

本地化字段写法：`{ zh = "...", en = "..." }`；缺当前语言回退 `default_language`，再缺回退单值字符串。

## 3 导航节点

| 键 | 说明 |
| ---- | ---- |
| `key` | 翻译键兜底；用于 `i18n` 词典查找 |
| `text` | 单值文本 |
| `labels` | 本地化表；优先于 `text` |
| `path` | `@/...md`；与 `url` 二选一 |
| `url` | 站内绝对或外链；与 `path` 二选一 |
| `langs` | 只在列出的语言渲染 |
| `target` | `_blank`／`_self`／… |
| `active_match` | 正则；匹配 `current_path` 时高亮 |
| `items` | 子项数组；有则渲染为下拉/手风琴 |

约束：

- 每项至少 `path`、`url` 或 `items` 之一；`path` 与 `url` 不得同时出现。
- `labels`/`text`/`key` 至少一项；否则不渲染。
- `url` 通过 TOC 契约 §4 的 scheme 白名单；`javascript:`/`data:`/`vbscript:`/`file:` 拒绝。
- 找不到目标页面时该节点不渲染（不产生死链）。

## 4 校验

`sepctl check-site` 校验：未知键、类型、二选一、scheme、语言码白名单、本地化表非空；`language_labels` 必须是非空字符串表，`build` 键必须在白名单（`summary_title`/`home_fallback_title`/`supplement_suffix`/`date_formats`/`reference_note_marker`）内。未显式给路径时默认 `site.toml`，缺失回退 `sep-site.toml`；两者并存时告警并按 `site.toml` 校验。违规退出码 1，并给出诊断。

主题侧对缺失/非法字段一律回退，不中断构建；只有模板注入 CSS 变量的文案受“不得含双引号/反斜杠/换行”约束（沿用 1.x 规则，现由 `sepctl i18n` 校验）。
