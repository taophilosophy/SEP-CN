# 英文条目样式渲染逐篇目复核（2026-12-07）

## 范围与方法

- **范围**：`en/` 全部 2,420 个已翻译条目页（`public/en/<letter>/<slug>/index.html`）。
- **方法**：全量静态扫描（Python，逐文件解析产物 HTML）＋ 抽样 CDP 实测。
  扫描项：正文容器与标题、脚注引用/定义配对、References 回链锚点、图片资产存在性、
  Related Entries 指向、界面中文残留（属性与文本节点分开）、双重转义、公式上下标、
  未转换脚注标记、空正文。
- **判据**：以“产物 HTML 中该有的结构缺失或不该有的原文标记残留”为异常；
  minify 省略 `</article>`/`</p>` 与正文合法中文（术语、引文）不计。

## 结论总表

| 项 | 命中 | 定性 | 处置 |
| ---- | ---- | ---- | ---- |
| 顶栏“首页”与“分类目录”基线差 2px | 全站 | 已修（主题 0.4.2 `8c904d6`） | 已推送 |
| 英文参考文献无气泡/无返回原文 | 全站 | 已修（builder `5c369dd`＋主题 `720e58b`） | 已推送，抽样实测通过 |
| 英文页 References 回链 `aria-label` 为中文“返回正文引用” | 1,800 页 | 缺陷（本次引入） | 已修 `703e69d`（改 `Back to reference`），待重建验证 |
| 公式内 `_{}` 被误转 HTML `<sub>` | 51 页 | 旧构建产物缺陷 | 并行会话工作区已加 MathMode 状态机（未提交）；当前源码单测通过，重跑 content 后 `algebra` 已恢复正常；待其提交后重建消除 |
| 未转换脚注标记 `[^note-*]` 残留 | 3 页 | 旧产物疑点（`heidegger-other-beginning`、`kokugaku-school`、`logic-deontic-supplement`） | 当前 content 残缺（见下），待重建复核 |
| References 回链无对应锚点 | 24 页 | 设计边界：文献只在 supplement 页被引用，主页无 `fr-<key>-1` | `footnotes.js` 运行时移除无效回链，不死链；低严重度，可后续按跨页锚点处理 |
| 图片资产缺失 | 1 页 | 误报：文件名含 `+`（`frege-R+xy.jpg`）被安全路径白名单拒绝 | 无需处置 |
| 正文嵌套 `<p>` | 2,177 页 | 误报：Zola minify 省略可选闭合 `</p>` | 无需处置 |
| 英文正文含中文 | 1,738 页 | 误报：命中回链 `aria-label`；修正检测后与上表第 3 项同源 | 随第 3 项修复 |
| 空正文页 | 95 页 | 误报：minify 省略 `</article>` 致提取失败 | 无需处置 |

## 抽样实测（CDP，`en/a/abduction`）

- 77 个脚注引用 → 65 个 littlefoot 按钮；点击弹出文献气泡，气泡内含 `↩`。
- 点击气泡 `↩`：hash=`#fnref:1`、scrollY 3472、目标 top 80（回到引用处）。
- 点击 References 列表 `↩`：hash=`#fr-achinstein-2001-1`，目标进入视口。
- 1280px 顶栏四项 top=0、文本 top 22.5（修前 2/4 与 24.5/26.5）。

## 构建状态与遗留

- 本轮复核所用 `public/` 为 2026-12-07 一次完整构建（4,329 页、0 错误），
  其 builder 尚未包含并行会话的 MathMode 修复，故 51 页公式畸形为**旧产物**问题。
- 最后一次 `build:content` 被中断，`content/` 目前只写到 `c` 字母（en 447/2,420），
  **站点重建前必须先完整重跑 `bun run build:content`**；否则 en 页面会大面积缺失。
- 重建后建议复跑同一扫描脚本（`script/tmp-render-audit.json` 口径），预期：
  `cjk_ui_attr` 归零、`supsub_raw` 归零、`raw_footnote_marker` 仅剩待复核 3 页。
