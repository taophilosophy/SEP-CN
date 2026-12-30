# 主题实现点三分法判定总表（11）

本表对主题及其构建工具链的实现点逐项给出三分法判定（**复用内建能力**／**最佳实践**／**hack 或错误假设**）、Zola 机制依据、处置决定与向后兼容说明。
共 **57** 个实现点。

| # | 实现点 | 所在文件/机制 | 三分法判定 | Zola 依据与证据 | 处置决定 | 向后兼容说明 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | theme.toml [extra] 默认表 | theme.toml [extra.sep] | 复用内建能力 | Zola 在站点设 theme 时递归合并 theme.toml extra（config/mod.rs:308-325/423-448） | 保留并修正注释适用范围（演示站自身不设 theme 不合并） | 站点已写 [extra.sep] 键不受影响 |
| 2 | 模板 sep-defaults 双默认回退 | templates/partials/sep-defaults.html | 最佳实践 | theme.toml 对不设 theme 的演示站不生效，需模板回退；26 标量默认与 theme.toml 零漂移有门禁守 | 保留双默认与 theme-contract 同步校验；新增选项两边同值同步 | 旧键默认值不变 |
| 3 | Tera 组件 @lang 声明 | 模板组件 @lang | 复用内建能力 | Tera 2 官方隐式参数契约，声明后组件内 get_section 等按当前语言（Zola 文档推荐） | 保留；隐式参数补默认值避免正文直接调用报错 | 无 |
| 4 | 自造 static/sep-i18n 词典 load_data 读取 | static/sep-i18n/*.toml | hack | 词典被当静态文件公开复制到所有使用者 public/sep-i18n（Zola 对主题 static 传 None globset，ignored_static 拦不住） | 迁移默认词典到 theme.toml [extra.sep.i18n_defaults]，从主题 static 删除 | 保留站点旧 static/sep-i18n 兼容读取回退 |
| 5 | 词典四层覆盖合并（默认/站点文件/预设/extra.sep.i18n） | templates/partials/i18n*.html、util.html | 最佳实践 | Zola 原生 trans 不读 i18n/ 目录且缺键硬失败无回退，自管按键合并比 linkita 整文件覆盖稳 | 统一单一合并 helper，四层顺序固定，anchor-link/404 弹窗不再绕开覆盖 | [extra.sep.i18n.<lang>] 最高优先覆盖语义不变 |
| 6 | 原生 i18n 配置 [translations] + trans | （未使用，备选） | 复用内建能力（受限） | 只读配置 translations，无插值/复数/回退，缺键即崩 | 不迁移，保持自管合并层 | 无 |
| 7 | 站点身份 [extra.sep.site] 首选＋site.toml/sep-site.toml 回退 | templates/base.html、head-assets.html | 最佳实践（修复后） | 多源配置合理；原实现非空即整表替换导致丢 site.toml 的 brand/analytics 与 head-assets 直读丢图标属 bug | 改为逐字段深合并＋统一合并 site helper，sep-site.toml 标 deprecated 回退 | site.toml 与旧字段保留兼容 |
| 8 | brand 单值字符串兼容 | 站点身份 helper | hack（原报错） | 原只接受表导致字符串 brand 构建报错，违背注释说明 | 规范化字符串为可用品牌值不报错 | 兼容字符串与表两种写法 |
| 9 | TOC v1 JSON 契约驱动左侧栏 | partials/sidebar*.html、toc v1 JSON | 最佳实践（自研契约） | 通用文档树超 Zola 原生两层 section 能力；契约可机器校验 | 保留契约，增加读取站点根 data/ 候选路径优先 | 旧 static/content/根路径候选全部保留 |
| 10 | TOC JSON 双写 static+content 再事后 purge | sepctl-site、zola.toml ignored_* | hack | 依赖 ignored glob 写对与事后删文件防泄漏，漏配即公开（已实测裸 zola build 泄 115 个 JSON） | 迁往站点根非发布 data/ 目录（load_data 可读且永不发布）；壳仓 zola.toml 已补 ignored_static 防御 | 旧 builder 写旧路径时模板回退可读；purge 对旧产物幂等 |
| 11 | 主题级 templates/internal/alias.html 覆盖内建 | templates/internal/alias.html | hack（无效死文件） | 主题模板进 theme/templates 命名空间，永不覆盖内建 internal/alias.html | 删除主题死文件并在文档提供站点级模板与用法 | 站点级覆盖不受主题删除影响 |
| 12 | 站点级 templates/internal/alias.html 覆盖 | 壳仓 templates/internal/alias.html | 最佳实践 | Zola 后加载站点模板原始名覆盖内建（线上已验证含 noindex+canonical+refresh） | 壳仓保留；避免手拼丢锚点 | 无 |
| 13 | Zola aliases 生成 HTML 跳转页 | Zola 内建 aliases | 复用内建能力 | 内建跳转机制；仅 HTML 跳转非 HTTP 301，内建页无 canonical/noindex | 用于内容页别名；URL 与 canonical 按各平台语义说明 | URL 结构不变 |
| 14 | Zola build_search_index 用于中文 | （已关闭） | 错误假设（若启用） | 官方预编译未启用 indexing-zh feature，中文开 elasticlunr 直接报 not supported | 保持 false 用 Pagefind；注释改为准确说明 jieba feature 门控 | 无 |
| 15 | Pagefind extended 中文分词搜索 | scripts.html、search.html/js | 最佳实践 | 中文分词正确、无需自建 SSG feature；懒加载 dialog＋textContent 防 XSS 领先 16 主题 | 保留；补 hover/focus 模块预热 Promise | 搜索快捷键与 DOM 类不变 |
| 16 | self-hosted MathJax 按需加载与字体 | math.js、static/mathjax | 复用内建 MathJax 配置＋自研按需（最佳实践） | 数学定界符避免代码块内公式、本地化脚本免 CDN SRI 问题 | 保留按需检测；MathJax 入口加 SRI 属性支持 | 默认 math 开关行为不变 |
| 17 | 主题 static 重资产 23.18MB 无条件下发 | static/mathjax（17.58MB）＋static/fonts（5.6MB） | hack/平台机制权衡 | Zola 复制主题 static 不看 math 开关且不受站点 ignored_static 管 | 向后兼容保留 static 位置；修 theme.toml 体积注释（6.3MB→17.58MB）并提供构建裁剪建议，长期出主版本资产包 | 默认资产路径不变避免老站 math 破图 |
| 18 | Zola compile_sass=false 与 CSS 方案 | static/css/*.css、zola.toml | 复用内建能力（合理配置） | 引擎规则为 compile_sass=false 时主题 sass/ 仍编译；本主题无 sass/ 目录零开销 | 保留纯预编译 CSS 架构；修正 zola.toml 注释表述 | 无 |
| 19 | giallo 语法高亮 style=class 双主题 CSS | head-assets.html、tokens/components.css | 复用内建能力（最佳实践） | Zola 产 giallo-light/dark.css，主题 CSS 类映射 dark mode 闭环正确 | 保留并给 giallo CSS 链接加 cachebust=true（按配置分支防单 theme 缺文件） | 样式类名 .z-l-*/.z-d-* 不变 |
| 20 | lazy_async_image = true | zola.toml [markdown] | 复用内建能力 | 对 Markdown 图片同时注 loading=lazy 与 decoding=async（markdown.rs:500-505） | 保留并修正注释说明只管 Markdown 图片不管原生 HTML img | 无 |
| 21 | 组件 image lazy 与尺寸/响应式 srcset | templates/components/content.html | 复用内建能力（组件最佳实践） | get_image_metadata 补宽高减少 CLS，组件不与 lazy_async_image 重复叠加 | 修重复 sizes、figure 透传、大写远端 scheme、widths 取 max、colocated 资产匹配 | 公开参数名向后兼容，aria_label 文档对齐 |
| 22 | 原生 HTML <img> 的 loading/宽高缺失 | SEP-CN 正文 9519 个原生 img | 错误假设（以为 lazy_async_image 全覆盖） | lazy_async_image 不作用于 HTML <img>（7586 个无 loading，9515 缺宽高） | 在 builder/后处理补齐非首图 loading=decoding（首图保留 eager＋fetchpriority），记录后续项 | 不改正文源 Markdown |
| 23 | bottom_footnotes 脚注＋footnotes.js 气泡 | Zola [markdown] bottom_footnotes＋footnotes.js | hack 隐式契约部分需解耦（JS 本体属渐进增强） | 原 footnotes.js 二次引用 seen 提前 return 后删原定义造成死锚点与跳号；跨仓靠 fr-<key>-1 硬拼 | 修重复引用 DOM 与编号连续性；兼容真实 href=#fn-<key> 不依赖假锚点 | 保留 .footnote-reference/littlefoot 外观类名 |
| 24 | builder 文献回链用 href=# 骗过 linkcheck | sepctl-site 回链输出 | hack | 假 href=# 逃避 linkcheck 外链检查但无 JS 时跳到页顶 | 改为真实锚点 href=#fn-<key>＋data-key 增强，linkcheck 真实可达 | class/data-key 钩子保留 |
| 25 | builder wrap_math 自写正文数学扫描 | sepctl-site wrap_math | hack（实现缺陷需修） | 启发式扫描跨段未闭合 $$ 吞正文、改缩进代码/HTML 属性/注释、与非闭合状态机分裂 | 按块边界与代码/注释/属性状态机保护重写，未闭合不跨段 | 正常 $...$ 与 $$...$$ 渲染结果保持一致 |
| 26 | escape_prose_tildes 防 GFM 删除线 | sepctl-site | 最佳实践（适配性） | 保护 SEP 正文波浪号不被 pulldown-cmark GFM 误作 del，避开代码与既有 math | 保留并验证不误伤行内代码 | 正文视觉输出不变 |
| 27 | builder References 段落迁移与文献判定 | sepctl-site | hack（硬编码规则混普通脚注） | 把普通 [^1] 数字脚注搬走删引用并撕裂多行续行；硬编码标题中英文字面 | 数字/note-/pg 键不当文献搬；缩进续行整体处理；标题表集中可配 | SEP 文献段默认行为保持兼容 |
| 28 | meta CSP 分档（csp/csp_extra） | templates/partials/csp.html | 最佳实践（修复拼接后） | Pages 无自定义响应头，meta CSP 是静态宿主主要 CSP 手段 | 修 form-action 与 csp_extra 间分号缺失；meta charset 放最前 1024 字节内 | csp=true 档位默认收紧度不变 |
| 29 | csp=true 与默认 lightbox（medium-zoom） | csp.html、zoom.js、medium-zoom.min.js | 错误假设（冲突未处理） | medium-zoom 注入内联 style 被 style-src self 拦截致浮层样式失效 | 提取等价样式到外部 CSS 并消除对注入 style 依赖，或明确 style-src 档位说明 | 默认 lightbox 开关与视觉不变 |
| 30 | SRI integrity 静态脚本与样式 | scripts.html、head-assets.html、analytics.html | 复用内建能力（get_hash 最佳实践） | get_hash(sha_type=384) 与发布字节一致；线上 131 处抽样 0 不匹配 | 补 analytics.js 与动态入口脚本 integrity；保持 integrity=true 默认 | 第三方 vendor 字节不改 SRI 不破 |
| 31 | 动态脚本宣称无法加 SRI 的注释 | reference.md 等 | 错误假设 | JS 创建 script 元素同样可设 script.integrity 与 crossOrigin（已知本地文件字节） | 给 littlefoot 等入口补 SRI；MathJax 内部动态子组件边界如实说明 | 默认开 integrity 更安全 |
| 32 | cachebust=true 查询指纹（?h=） | get_url(path=..., cachebust=true) | 复用内建能力 | SHA-256 前 20 hex 加 ?h=；Pages max-age=600 下穿透浏览器缓存有效且旧 hash 不 404 | 用于本地 CSS/JS；不加在 og:image/feed/canonical/sitemap；补 giallo CSS | URL 路径不变仅 query |
| 33 | get_url(path) 替代手写根路径拼接 | 模板与组件 URL | 复用内建能力（最佳实践） | 子路径 base_url（如 /zola-sep/）下手写 /css/... 会断链，get_url 正确处理前缀 | 全部内部资源/feed/侧栏链接走 get_url 或 page.permalink | 子路径与根路径部署均兼容 |
| 34 | page.translations 用于 hreflang 与语言切换 | head.html、header.html | 复用内建能力（最佳实践） | page.translations 含同页各语言翻译与自身；比字符串 replace URL 可靠（tabi 实测 259 死链） | 保留自引用与 x-default；sep-cn 原文链接用精确 lang 匹配排除自身 | 无 |
| 35 | og:locale 与第三语言回退 | base.html | hack（抄默认语言） | 第三语言无词典时把 og:locale 继承成默认语言（zh_CN）串味 | 按当前语言码合理映射 og:locale，词典回退主标签不串 locale | zh/en 默认输出不变 |
| 36 | sitemap.xml 模板覆盖排除 stub/noindex/hidden | templates/sitemap.xml | 复用内建覆盖能力（最佳实践） | Zola 允许主题/站点覆盖 sitemap.xml；排除项减少无效收录 | 保留覆盖并给 xml-stylesheet 加开关 | sitemap URL 集合不变 |
| 37 | 主题自带 static/sitemap.xsl 进下游根目录 | static/sitemap.xsl | hack（跨站污染/硬编码中文） | 主题 static 无条件下发且 XSL 写死 lang=zh | 修正样式表语言处理并加引用开关；长期可随非发布资产配置 | 默认行为保持兼容可关 |
| 38 | Zola robots.txt 内建模板 | Zola generate_robots_txt | 复用内建能力 | get_url(sitemap.xml) 子路径拼接实测正确无双斜杠 | 保留 | 无 |
| 39 | 单根 404.html＋静态列出全部语言 | templates/404.html、error.html | 最佳实践（适配平台规则） | Zola 只生成根 404.html 且 GitHub Pages 子路径也只服务根 404 | 保留多语言静态入口；通用模式去卷册词 | URL 与模板名不变 |
| 40 | feed 配置（generate_feeds/feed_limit） | zola.toml、README front matter、atom.xml | 复用内建能力（注释错误需订正） | 顶层只并入默认语言；feed_limit 全层级生效；不自动产 RSS | 修正注释；builder 少给空分区开 feed；模板 alternate 按 lang 并补合法 updated | feed 路径 atom.xml 不变 |
| 41 | 内建 sitemap 无 hreflang xhtml:link | Zola sitemap | 复用内建能力（已知局限） | 内建 sitemap 单扁平 urlset 无 xhtml 命名空间 | head 内 hreflang 已足够，不硬改 sitemap schema | 无 |
| 42 | skip_content_templating 跳过示例代码 Tera 求值 | zola.toml、文档 | 复用内建能力（配置用法） | glob 数组匹配相对 content 的 file.relative；只跳 Tera 仍过 Markdown | 在文档中给准确 glob 示例（**/*.md 或目录 glob） | 默认不改开关 |
| 43 | ignored_content 与 ignored_static glob 语法 | zola.toml | 复用内建能力（正确写法） | ignored_content 匹配完整文件系统路径须 **/；ignored_static 匹配相对 static 路径 | 演示站与壳站配置均写 **/ 前缀并补裸 toc.json/authors.json | 无 |
| 44 | sep-defaults / theme-contract 契约门禁（E01/E18 等） | tools/sepctl-core/src/theme_contract.rs | 最佳实践（自研契约校验） | 补偿 Zola 不检查 theme.toml min_version/键集一致性的空白 | 保留并随新键同步更新白名单（主代理统一合并 Z3 patch） | 只收紧非法用法，合法旧配置放行 |
| 45 | E17 开关体积表门禁与 weights 双倍计数 | sepctl weights、weights.rs | 错误假设（度量 bug 守门） | weights.rs 同时把 get_url 与 get_hash 的同一 path 计两次致表虚高约 2 倍，E17 在守错表 | 修 weights 去重（get_hash 非额外资源加载）后跑 --update-docs 刷新 reference.md | 度量口径更准确后表数值变化属纠偏 |
| 46 | assets-sync 静态引用存在性门禁 | sepctl assets-sync | 最佳实践 | 补 Zola get_url 对不存在文件不报错静默产 404 链接的盲区 | 保留并在加 giallo cachebust 后确认其识别规则 | 无 |
| 47 | TOC attach 与 gitbook 树构建 clone 节点 | sepctl-site toc.rs/gitbook.rs | hack（实现缺陷） | clone 进树原节点压栈致嵌套子项写入脱树副本全部丢失；全局 TOC 分组 children 空 | 改真实树可变引用/索引栈，分组 children 不跳过 | 修正后嵌套结构恢复正确 |
| 48 | CJK 文件名 slug_component 塌缩 untitled 静默覆盖 | sepctl-site slug | hack（严重缺陷） | 哲学/甲.md 与 哲学/乙.md 落同一 untitled.md 只留一篇，URL 与 path 不符 | 保留 Unicode 安全文件名并做目标路径碰撞检测，冲突显式报错非零退出 | 英文 ASCII 文件名 slug 结果不变 |
| 49 | builder 清空整个 content/ 与 static/ 重建 | sepctl-site staging | hack | 连带删站点自有静态文件和 Zola 持久图片缓存 static/processed_images | 改为按上次生成清单精准清理陈旧生成物，绝不清空 static/processed_images | 常规构建生成页仍保持幂等 |
| 50 | builder 硬写 layout=wide/WIDE_PAGES/特定 slug/语言对 | sepctl-site | hack（站点知识混入通用 builder） | 写死 zh/en、entries.json、mu-lu-s、ren-ming-biao、WIDE_PAGES 等 SEP 事实 | 集中为 BuildConfig 可配置字段（默认值兼容 SEP 预设），从配置 [build] 表读取 | 默认配置下 SEP-CN 输出完全不变 |
| 51 | BuildConfig 配置探测顺序与 site.toml 遮蔽 | sepctl-site 配置读取 | 错误假设（注释与代码相反） | 注释顺序与代码相反且 site.toml 存在即遮蔽 zola.toml [build] | 逐字段深合并并固定文档一致的优先级顺序 | 壳仓现有配置样例做兼容测试 |
| 52 | ensure_alias_template 往站点源码写模板 | sepctl-site | hack（污染源工作树） | 在站点 templates/ 永久写入且永不更新，与主题版本脱节 | 用非破坏临时 work 目录或仅缺失时生成带版本标记；配 --work-dir/--output-dir | 默认不覆盖用户已有自定义模板 |
| 53 | poll-upstream pin_to_main 分叉回切与游离 HEAD | 壳仓 tools/poll-upstream.sh | hack（已修复） | force-push 分叉切回旧 main 吞掉 diff；新克隆无本地 main 留游离 HEAD | 已改 pin_to_upstream 通过三场景沙盒（525474d） | 已上线生效 |
| 54 | quality.yml 与 deploy.yml 重复全量构建 | 壳仓 CI | hack（低效资源浪费） | 一次 push 9 次全站渲染/7 次 Pagefind 且测的是未压缩临时产物 | 已改 quality.yml push 忽略 main、缓存限受信 main push（525474d） | 质量前置仍在 deploy 内执行 |
| 55 | cache-enabled 默认 true 与非 main 可写共享缓存 | site-build action、quality.yml | hack（缓存投毒风险） | CodeQL cache-poisoning 告警依据；注释声称跳过但实际默认 true | action 内按受信 push main step if 限定＋调用方显式传参（Z4 分支已改） | 受信 main push 仍正常用缓存 |
| 56 | CI 只跑手勾 cargo test 不进门禁 | gates.toml、ci.yml | hack（门禁形同虚设） | 376 条测试只靠 PR 模板手勾，flaky 测试也长期未被发现 | gates.toml 加 cargo test 门禁＋clippy browser feature（bde6cd5）；修 server 测试超时 flaky | CI 门禁总数变 22，常量同步更新 |
| 57 | Rust clean/atomic_file 统一原子写与 junction 保护 | SEP-CN sep-core | 最佳实践（工程规范落地） | fs::rename 原子替换、create_new 唯一临时名、symlink/reparse 跳过与 canonical 防线符合安全工程 | 已合并 SEP-CN（18df1a36） | JSON 旧键保留＋新 R6.3 键双写 |
