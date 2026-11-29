# T183／EP-08 学术元数据与无障碍抽样

- 日期：2026-11-29
- 范围：11 件 pilot；元数据清单 `results/t183-metadata-list.json`；无障碍抽样为**告警档**
- 边界：只出清单与抽样报告；不改词条正文、不改站点配置

## 1 元数据注入清单

`results/t183-metadata-list.json` 含 11 件的：
`citation_title`／`citation_author`／`citation_publication_date`／`citation_journal_title`／`citation_language`／`source_url`／`sha256`。

- 标题与作者取自各件 H1；日期与版次取自 `tasks/*.json` 的 `version_pin`；SHA-256 为 HTML 钉。
- 注入位置：VitePress 页面 head（按 slug 生成 `<meta name="citation_*">`）；未列入清单的词条不注入。
- 依据：Google Scholar 收录最低要求（标题／至少一位作者／URL 或 DOI）；Crossref 可加 `citation_doi`，本项目暂无 DOI。

## 2 无障碍抽样（GB/T 37668 四原则，告警档）

抽样 11 件，检查四项：替代文本、标题结构、链接文字、表格／图像语义。

| 件 | 图片 | 缺 alt | 最大标题级 | H2 数 | 空泛链接 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| habermas | 0 | 0 | H4 | 12 | 0 |
| logic-preference | 2 | 0 | H5 | 14 | 0 |
| environmental-aesthetics | 0 | 0 | H3 | 9 | 0 |
| imprecise-probabilities | 2 | 0 | H4 | 10 | 0 |
| action | 0 | 0 | H3 | 14 | 0 |
| axiom-choice | 0 | 0 | H3 | 11 | 0 |
| newton-principia | 3 | **3** | H3 | 15 | 0 |
| logic-dynamic | 2 | 0 | H3 | 9 | 0 |
| japanese-aesthetics | 33 | 0 | H3 | 15 | 0 |
| kokugaku-school | 0 | 0 | H4 | 11 | 0 |
| digital-art | 0 | 0 | H3 | 9 | 0 |

### 发现

1. **newton-principia 3 幅图无 alt**（`fig1.jpg`／`fig2.jpg`／`fig3.jpg`）：属 GB/T 37668“非文本内容提供替代”告警；建议补“图 1／2／3 + 图题”式 alt。本轮只登记，不改 done 件。
2. 其余 10 件图片 alt 齐备；japanese-aesthetics 33 幅均有中文 alt（T247 已处理）。
3. 标题结构无跳级（H1→H2→H3… 最大 H5 为 `logic-preference` 的数学子层），未见 H1 缺失。
4. 链接文字未发现“click here／here／link”式空泛文本。
5. 对比度、键盘可达性属渲染层，需站点构建后用浏览器量测；本报告不冒充已测。

## 3 结论与后续

- 元数据清单可交给站点侧实施；是否注入须另批（改 `.vitepress` 属站点会话）。
- 无障碍发现 1 项（newton-principia alt）登记为告警；修复须回炉该件（rv 链），不在本卡动文。
- 不设硬门；抽样方法与结果可复算（脚本口径见本报告表格）。
