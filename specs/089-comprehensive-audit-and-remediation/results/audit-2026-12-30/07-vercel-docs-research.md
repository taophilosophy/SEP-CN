# Vercel 官方文档研读精要与可迁移最佳实践（07）

> **定位声明（2026-12-30 用户最终裁定）**：用户明确澄清此前关于 Vercel 主站、Pages 301 跳转等回答属记错并已回退——**本项目没有 Vercel 部署，正式站与演示站均只部署在 GitHub Pages，Pages 也不改为跳转站**。本册仅作为用户要求“充分研读 Vercel 文档”的研究成果留档与通用最佳实践参考；**未在仓库新增任何 `vercel.json`、`.mjs` 或 Vercel 部署脚本**，`no-node.md` 与 ADR-0123 平台决策保持不变。以下所有英文原文与数字均摘自一手官方来源（`vercel.com/docs/...`、`https://openapi.vercel.sh/vercel.json`、官方 `vercel/vercel` 仓库源码与 OpenAPI 文档，访问日期 2026-12-30）。


## 一、执行摘要（原文结论）

| 议题 | 核心结论 | 证据级别 |
| --- | --- | --- |
| 官方 Schema 严格性 | `https://openapi.vercel.sh/vercel.json` 返回 HTTP 200，JSON Schema draft-04，顶层 `additionalProperties: false`。`rootDirectory`、`functionDefaultTimeout`、`cache`、`public` 写进 `vercel.json` **都会校验失败**（已用 Draft4Validator 实测）。`version` 若写只能为 `2`，文档已标 Legacy 并明确不应再用。 | Schema 证实 + 官方文档证实 |
| Zola 官方 preset | Vercel **有**官方 `zola` preset（slug `zola`），默认 `buildCommand: "zola build"`、`outputDirectory: "public"`、`devCommand: "zola serve --port $PORT"`，源码 `defaultVersion: '0.13.0' // Must match the build image`。若设环境变量 `ZOLA_VERSION`，`@vercel/static-build` 下载 `zola-v<版本>-x86_64-unknown-linux-gnu.tar.gz` 到 `/usr/local/bin`，**源码不做 SHA-256 校验**。生产必须显式钉版 0.23.6 并在脚本内自校验哈希。 | 源码证实 |
| 构建环境 | 当前 Build Image 基底是 **Amazon Linux 2023**（不是 Ubuntu 22.04/24.04），`dnf` 预装清单含 `tar`、`unzip`、`gzip`、`brotli`、`openssl`、`git`、`gcc` 等；**未列 Rust/cargo，也未单列 curl**。Zola 官方同时发布 `x86_64-unknown-linux-gnu.tar.gz` 与 `x86_64-unknown-linux-musl.tar.gz`；Pagefind extended 1.6.0 Linux x86_64 官方资产是 musl。下载预编译二进制 + SHA-256 校验即可零 Rust 编译、零用户 Node。 | 官方文档证实 + GitHub Release 实测 + 源码证实 |
| 构建缓存 | `vercel.json` **没有** `cache` 字段；默认 Build Cache 自动持久化 `.vercel/cache/**`（仅 pnpm 子目录例外），把工具二进制放进 `.vercel/cache/sep-tools/bin/` 即可跨构建复用。上限 **5 GB**、保留 **1 个月**；缓存键含 Git branch；新分支首次构建回退读上一次生产部署缓存；失败构建不更新缓存。 | 官方文档证实 + 源码证实 |
| 文件数/字节上限与 SEP-CN 生死线 | 文件上传型部署（CLI 非 archive、REST 逐文件上传）有 **15,000 源文件**上限、**100 MB（Hobby）/ 1 GB（Pro）源文件上传字节**上限；API 上传配额 `api-upload-free` **5,000 次/天**（Hobby）、`api-upload-paid` **40,000 次/天**（Pro）。而“构建过程中生成的输出文件”**官方写明无数量上限**（但 10 万级文件会拖慢构建，45 分钟超时）。本地 `public/` 实测 **9,632 文件、647,177,294 字节（约 647.18 MB / 617.15 MiB）**，最大单 HTML 2,567,906 字节，最大单文件 3,548,391 字节。结论：**SEP-CN 走“Vercel 从 Git 克隆并云端构建”不受 100MB/15,000 上传瓶颈限制，可完整部署；若走 CI 预构建后逐文件上传，Hobby 直接不可行（647 MB 远超 100 MB 且首传文件数超 5,000/天），Pro 需开 Pagefind `--max-fragments` 控文件数并控总字节 < 1 GB。** | 官方文档证实 + 本地实测 + 合理推断（上传口径）待实测 |
| Pagefind 文件数放大 | 本地有 **4,925 个非别名 HTML**（`zh` 2,473、`en` 2,452）与 **2,471 个 `/zh/` meta refresh 别名页**。Pagefind 默认“每页一个 fragment 文件”，且 `index/`、`filter/` 还会写多个内容寻址分块文件；若别名页也被索引，文件总数很容易突破 15,000。Pagefind **1.6.0 新增** `--max-fragments` / 环境变量 `PAGEFIND_MAX_FRAGMENTS`（每语言上限，官方明确为“托管平台限制上传文件数”而加），`sepctl site build` 虽只传 `--site`，但环境变量可被 Pagefind 直接读取，无需改主题代码。 | 本地实测 + Pagefind 官方源码/文档证实 + 合理推断（具体分块数）待实测 |
| `trailingSlash` 最大误区 | 2026 文档中 `trailingSlash` **默认值是 `undefined`，不是 `false`**！`true` 与 `false` 都用 **308** 重定向。Zola 生成 `<dir>/index.html` 且 `permalink` 带尾斜杠 `/foo/`。推荐组合：**`trailingSlash: true`，`cleanUrls` 省略或为 `false`**。此时 `/foo` 308 到 `/foo/`，`/foo/` 200 直接命中 `foo/index.html`，与 canonical/内链完全一致且无循环。若用 `trailingSlash: false`，`/foo/` 会 308 到 `/foo` 后返回 200（一般不形成无限循环，但所有 canonical/内链都多一跳 308 且最终 URL 与 canonical 字符串不一致）。另外 `trailingSlash` 规则在 `redirects` **之前**执行，`redirects.source` 必须按归一化后的路径写。 | 官方文档证实 + 源码证实（`getTransformedRoutes` 顺序、`convertTrailingSlash`）+ 静态 index 映射待线上实测 |
| 重定向 301/308 与别名规则数 | `redirects` 中 `permanent: true` 实际发 **308**（不是 301），`permanent: false` 发 **307**；要 301 须写 `statusCode: 301`（且**不能**与 `permanent` 同时写，源码 `checkRedirect` 报错，JSON Schema 本身不拦截这个互斥）。本站 2,471 个别名若逐条写进 `redirects` 会超过 `maxItems: 2048` 和每部署 **2,048 条 Route 总预算**（与 rewrites/headers 共享）。Bulk Redirects **不支持 Hobby**；Pro 仅含 **1,000 条**免费额度，2,471 条需另购 `$50/月` 起的 25,000 条容量包。**重大实测发现：2,471 个 `/zh/` 别名 100% 都是 `/zh/<p>` → `/<p>` 前缀映射**，只需 2 条 Vercel 通配规则即可全部变成真实 HTTP 308/301，静态 HTML 别名页可继续保留给 Pages。已用 Vercel 同款 `path-to-regexp@6.1.0` 与 `replaceSegments` 逻辑在 Node 中模拟验证正则与替换结果（见第 4 节，注意朴素 `:path*` 在 `strict:true` 下不匹配尾斜杠的坑）。 | 官方文档证实 + Schema 证实 + 源码证实 + Node 模拟实测 + 线上行为待预览实测 |
| CDN 缓存与 `?h=` | Vercel 静态文件默认 `Cache-Control: public, max-age=0, must-revalidate`、带弱 ETag、CDN 边缘缓存整个部署生命周期（实测官方 Zola 模板 `X-Vercel-Cache: HIT` 且 `Age` 达数十万秒）。CDN cache key 对静态文件**忽略查询字符串**（官方原文 “query strings are ignored for static files”），且 `headers.source` 只匹配 pathname 不含 query。因此 Zola `get_url(..., cachebust=true)` 的 `/css/base.css?h=<hash>` 在 Vercel 上**不会**因 `h` 不同而产生不同 CDN 缓存对象；对固定路径 CSS/JS 设 `immutable` 有风险。安全方案：HTML 与普通 CSS/JS 保持 `max-age=0, must-revalidate`；`/fonts/`、`/mathjax/` 文件名非内容哈希，给温和 TTL（如 1 天 + SWR）；只对内容哈希目录（如 Pagefind `fragment/`、`index/`、`filter/`）给 1 年 immutable。 | 官方文档证实 + 官方 Zola 演示站 HTTP 实测 + Pagefind 源码证实 |
| 安全头、CSP 与 `security.txt` | W3C CSP3 明确：多个 CSP 同时执行是**交集收紧**（任一策略阻止即阻止）；`<meta>` CSP **不支持** `frame-ancestors`、`report-uri`、`sandbox`、Report-Only。若主题 meta CSP 已开，**不要**再叠一条完整 Vercel `Content-Security-Policy` 响应头（除非两条策略完全相同且验证过）；推荐二选一：保留唯一 meta CSP + Vercel 加 `X-Frame-Options` 等非 CSP 头；或在 Vercel 关 meta CSP、只发一条完整 CSP 响应头（含 `frame-ancestors 'none'`）。Vercel 默认已发 HSTS（文档 `max-age=63072000`，实测带 `includeSubDomains; preload`）。`/.well-known/security.txt` 在 Vercel 可正常 200（实测 `vercel.com/.well-known/security.txt` 200，源码 `convertTrailingSlash` 专门豁免 `.well-known`）；且文档规定 `/.well-known` **保留，不能被 redirect 或 rewrite**，直接放文件即可，不要配 rewrite。 | W3C 标准证实 + 官方文档证实 + 源码证实 + HTTP 实测 |
| 零 Node 部署与 `no-node.md` | `vercel` CLI 是 Node 工具（官方 OIDC 文档示例就是 `npm install --global vercel@latest`），在 CI 里 `npm i -g vercel` + `vercel pull/build/deploy` **直接违背 `no-node.md` 部署禁 Node 契约**。官方 OIDC 本身支持**纯 curl 兑换**（文档给出 `curl -X POST https://api.vercel.com/login/oauth/token` + RFC 8693 参数，client_id `cl_HYyOPBNtFMfHhaUn9L4QPfTZz6TP47bp`）。纯 HTTPS（curl + Python3 stdlib 组装 JSON）部署两条合规路线：**B1（GitSource）** 质量门绿后用 REST `POST /v13/deployments` 指定 `gitSource` 精确 `sha` 让 Vercel 从 Git 克隆构建（绕开文件上传 15k/100MB/1GB 限制，但需在 Vercel 上有预编译 `sepctl` 二进制——当前主题 GitHub Release **没有任何预编译二进制资产**，这是必须先补的发布缺口）；**B2（预构建上传）** GitHub Actions 内跑完既有 `sepctl site build` 后用公开 REST `POST /v2/files` + `POST /v13/deployments` 上传已通过质量门的 `public/`（产物与 Pages 完全一致，但受源文件上传 100MB/1GB、15,000 文件、每日上传次数约束，需 Pro + `PAGEFIND_MAX_FRAGMENTS`）。 | 官方文档证实 + OpenAPI 证实 + 源码证实 + 本地 Release API 实测 |
---

## 二、配置与 Schema（Schema 与源码实测）

### 1.1 官方 Schema 下载与元数据（本地实测）

- 请求 URL：`https://openapi.vercel.sh/vercel.json`（访问日期 2026-12-30）
- 实测 HTTP 状态：**200**；`url_effective` 未发生重定向变更，仍是 `https://openapi.vercel.sh/vercel.json`；响应头含 `Access-Control-Allow-Origin: *`、`Accept-Ranges: bytes`。
- 顶层元数据：
  - `title`：**不存在（None）**
  - `$schema`：`"http://json-schema.org/draft-04/schema#"`（因此校验必须显式用 Draft4，不能用默认最新 Draft）
  - `$id`：**不存在（None）**
  - `type`：`"object"`，`additionalProperties`：**`false`**（顶层写未列字段即失败）
  - `definitions`：无（`{}` 长度为 0，定义内联在各属性中）
- 顶层 `properties` 完整清单（经本地脚本 `len(schema['properties'])` 核实共 **48 个键**，按字母序）：
  `$schema`、`alias`、`build`、`buildCommand`、`builds`、`bulkRedirectsPath`、`bunVersion`、`ci`、`cleanUrls`、`crons`、`daemons`、`devCommand`、`env`、`experimentalAtproto`、`experimentalBYOC`、`experimentalEnvironmentVariables`、`experimentalServiceGroups`、`experimentalServices`、`experimentalServicesV2`、`fluid`、`framework`、`functionFailoverRegions`、`functions`、`git`、`github`、`headers`、`ignoreCommand`、`images`、`installCommand`、`manualProvisioning`、`name`、`outputDirectory`、`passiveRegions`、`proxy`、`publishContainerImages`、`redirects`、`regions`、`relatedProjects`、`rewrites`、`routes`、`schedules`、`scope`、`services`、`skipMiddlewareRequestBody`、`subscribers`、`trailingSlash`、`version`、`wildcard`。
- 配置文件互斥与格式：
  - **官方文档证实**：`https://vercel.com/docs/project-configuration`（小节 “File-based configuration”，访问 2026-12-30）原文：
### 1.2 顶层字段逐项核实

以下引用主要来自 **官方文档证实**：`https://vercel.com/docs/project-configuration/vercel-json`（页面 frontmatter `lastUpdated: 2026-10-06`，本报告下载的 Markdown 与 `Accept: text/markdown` 均核验）和 **Schema 证实** `vercel.schema.json`。
| 字段 | 类型 / Schema 约束 | 含义与默认值（官方原文与结论） |
| --- | --- | --- |
| `$schema` | `string` | Schema 描述原文：`"Ignored. Can be set to get completions, validations and documentation in some editors."` 建议写 `"https://openapi.vercel.sh/vercel.json"` 供 IDE 提示。证据：Schema 证实 + 官方文档证实。 |
| `version` | `integer`，`minimum: 2, maximum: 2`，`private: true` | 位于文档 Legacy 节。**官方文档证实**原文：`"The version property should not be used anymore."`、`"Valid values: 2."`。省略时平台按现行 v2 配置管线处理（`@vercel/client` 源码在发 REST 请求时硬编码 `resolvedOptions.version = 2`）。**建议省略**。 |
| `framework` | `["null","string"]`，`enum` 含 **`"zola"`** 与 `null`（以及 nextjs、astro、hugo 等） | **官方文档证实**：`"Type: string \| null"`，原文 `"To select \"Other\" as the Framework Preset, use null."` 它会覆盖 Dashboard Project Settings 的 Framework Preset。注意 Schema 中枚举与文档示例大小写均为小写 slug（`"zola"`，不是 `"Zola"`）。 |
| `buildCommand` | `string \| null`，`maxLength: 256` | 覆盖 Build Command。**长度上限 256 字符**意味着复杂安装/构建逻辑必须放进仓库脚本（如 `"bash tools/vercel/build.sh"`），不要塞超长内联 shell。未覆盖时的默认行为：若用框架 preset 则跑 preset 的 buildCommand；`framework: null`（Other）时 Dashboard Override 开启可填命令，留空表示跳过 Build Step（`configure-a-build`）。证据：Schema 证实 + 官方文档证实。 |
### 1.3 Vercel 官方 Zola preset 与 `ZOLA_VERSION` 二进制安装逻辑（源码核实）

**源码证实**：下载自 `vercel/vercel` `main` 分支（2026-12-30）的 `packages/frameworks/src/frameworks.ts` 第 1844–1877 行：
- `name: 'Zola'`，`slug: 'zola'`；自动检测器是 `config.toml` 文件内容包含 `base_url`（注意：本仓库使用 `zola.toml` 时，单靠这个 detector 不会命中——`detectors` 只查 `config.toml` 的 `matchContent: 'base_url'`！因此显式写 `"framework"` 或 Dashboard 选 Zola 更稳；若希望零自动检测歧义则 `framework: null` 配显式命令）。
- `settings`：
  - `installCommand`: 仅 `placeholder: 'None'`（无强制命令值）
  - `buildCommand`: `{ value: 'zola build' }`
  - `devCommand`: `{ placeholder: 'zola serve', value: 'zola serve --port $PORT' }`
  - `outputDirectory`: `{ value: 'public' }`
  - `getOutputDirName`: `async () => 'public'`
  - `defaultVersion: '0.13.0', // Must match the build image` —— **官方源码证实默认基准版本是 0.13.0，注释说明该默认版本必须与构建镜像内预装的 Zola 匹配**。所以选 `framework: "zola"` 但不设 `ZOLA_VERSION` 且自定义命令未下载 Zola 时，极有可能跑到镜像内置的 0.13.0，而不是 0.23.6（默认镜像内置版本属源码注释推断，建议在构建日志里跑 `zola --version` 实测确认）。
- `examples/zola/vercel.json` 官方示例内容只有：
  ```json
  { "env": { "ZOLA_VERSION": "0.19.1" } }
  ```
- `ZOLA_VERSION` 的实际安装代码（源码证实，`packages/static-build/src/index.ts` 第 429–465 行，`config.zeroConfig && !meta.isDev` 分支）：
  > `const url = \`https://github.com/getzola/zola/releases/download/v${ZOLA_VERSION}/zola-v${ZOLA_VERSION}-x86_64-unknown-linux-gnu.tar.gz\`; await fetchBinary(url, 'Zola', ZOLA_VERSION);`
  - 下载资产固定为 **`x86_64-unknown-linux-gnu.tar.gz`**（不是 musl，也不分 aarch64）。
### 1.4 明确废弃、遗留与已移除字段清单（2026 当前口径）

| 字段 / 语法 | 当前状态与精确出处 |
| --- | --- |
| `version` | 官方文档 Legacy 节：`"Legacy properties are still supported for backwards compatibility, but are deprecated."` 具体条目：`"The version property should not be used anymore."`（valid value 仍为 2）。建议不写。 |
| `builds` | Schema 明确 `"deprecated": true`，`maxItems: 128`。文档 `### builds` 小节原文：`"We recommend against using this property."` 两个关键副作用（官方文档证实）：① `configure-a-build` / `vercel.sh` 说明 **`"Vercel ignores dashboard build settings when vercel.json contains a legacy builds array."`**；② `vercel-json#builds` 原文：`"When at least one builds item is specified, only the outputs of the build processes will be included in the resulting deployment as a security precaution. This is why we need to allowlist static files explicitly with @vercel/static."` 所以老配置里的 `{"src":"public/**","use":"@vercel/static"}` 会切换成构建产物白名单模型，丢弃普通静态目录语义，务必移除。 |
| `handle: "filesystem"`、`important`、`override`（`routes` 子属性） | 文档 `Deprecated route properties` 小节明确列出三者为 deprecated：`handle`（用 `rewrites` 替代，rewrites 默认检查文件系统）、`important`（用 `redirects` 或 `headers`）、`override`（用 `rewrites`）。源码中 `handle` 只允许在 legacy `routes` 路由模型里作为 handler 出现，不应在新 `vercel.json` 使用。 |
| `public` | 已从 Schema 删除，文档 Error 说明**会导致部署失败**（原文见 1.2 表）。 |
### 1.5 本地 Schema 校验（真实执行结果）

- 本机初始状态：Python 3.15.3 未预装 `jsonschema`；Node v26.15.1 存在但未预装 `ajv`。按任务要求未安装任何 npm 包，改用官方 Python 包 `jsonschema` **4.26.0**（通过 `python -m pip install --target <审计临时目录>/pylibs jsonschema` 隔离安装，不触碰仓库或全局环境），显式使用 **`Draft4Validator`** 对齐 Schema 声明的 draft-04。
- 被测草稿 1 `candidate-vercel.json`（对应第 5 节无冲突安全头方案 + 第 4 节 `/zh` 两条重定向）：
  ```json
  {
    "$schema": "https://openapi.vercel.sh/vercel.json",
    "framework": null,
    "installCommand": "bash tools/vercel/install-tools.sh",
    "buildCommand": "bash tools/vercel/build.sh",
    "outputDirectory": "public",
    "cleanUrls": false,
    "trailingSlash": true,
    "git": { "deploymentEnabled": false },
    "redirects": [
      { "source": "/zh", "destination": "/", "statusCode": 308 },
      { "source": "/zh/:rest(.*)", "destination": "/:rest", "statusCode": 308 }
    ],
    "headers": [
...（长脚本片段略，完整脚本见源调研报告与临时证据目录）
  ```
- 被测草稿 2 `candidate-header-csp-vercel.json`：在草稿 1 的第一条 headers 中追加 `Content-Security-Policy`（值见第 5.3 节方案 B），用于“Vercel 响应头承载唯一 CSP”场景。
- 实测结果（完整 JSON 存于 `schema-validation-results.json`）：
| 测试实例 | Draft4 校验结果 | 说明 |
| --- | --- | --- |
| `candidate-base` | **VALID（0 错误）** | 通过官方最新 Schema |
| `candidate-header-csp` | **VALID（0 错误）** | 含 CSP 响应头版本同样通过 |
| 顶层加 `rootDirectory` | FAIL：`Additional properties are not allowed ('rootDirectory' was unexpected)` | 证明不能写进 `vercel.json` |
| 顶层加 `functionDefaultTimeout` | FAIL：同上（`functionDefaultTimeout` unexpected） | 只能用 `functions.<glob>.maxDuration` 或项目 API |
| 顶层加 `cache`（数组或对象均测） | FAIL：`Additional properties are not allowed ('cache' was unexpected)` | `vercel.json` 无缓存目录声明字段 |
| 顶层加 `public: true` | FAIL：`public` unexpected | 已移除字段 |
| `version: 3` | FAIL：`3 is greater than the maximum of 2` | 只能省略或写 2 |
| `redirects` 放到 2,050 条 | FAIL（超出 `maxItems: 2048`） | 数组本身硬上限 2,048 |
---

## 三、构建环境、预编译二进制与缓存

### 2.1 Build Image OS、架构、glibc 与预装工具

**官方文档证实**：`https://vercel.com/docs/builds/build-image`（请求 `.../docs/builds/build-image/build-image` 亦返回同一页 Markdown，frontmatter `url` 为前者，`lastUpdated: 2026-12-15`）。
- 基础 OS 原文：
  > “The build image uses Amazon Linux 2023 as its base image.”
  本地测试基底示例原文命令：`docker run --rm -it public.ecr.aws/amazonlinux/amazonlinux:2023.11.20260509.0 sh`。文档同时说明 **Vercel 不提供完整构建镜像本身**（`"Vercel does not provide the build image itself"`），所以本地用 AL2023 只能近似测试。
- **不是 Ubuntu**：2026 当前文档明确是 Amazon Linux 2023，不是 Ubuntu 22.04 或 24.04。
- CPU 架构：Build Image 文档正文未单列 `arm64` 支持表；但 **源码证实** `static-build/src/index.ts` 安装 Zola 的 URL 硬编码 `x86_64-unknown-linux-gnu.tar.gz`，且本报告采用的 Zola、Pagefind、拟发布的 `sepctl` 预编译 Linux x86_64 资产均面向 x86_64。**合理推断待实测**：常规 Build 机器为 x86_64；可在构建脚本里加 `uname -m` 断言（非 `x86_64` 直接失败，不静默下错架构）。
- glibc 版本：Build Image 官方文档页**没有给出具体 glibc 版本号**（只列了预装 `glibc-devel`、`gcc` 等 dnf 包）。Amazon Linux 2023 发行版基线本身是 glibc 2.34 系列（属 AWS 上游事实，非 Vercel 文档原文，标注为外部上游参考），具体容器内版本应以构建日志 `ldd --version` 实测为准。
  - **规避 glibc 风险的最佳做法**：Zola 直接用官方 musl 静态目标资产 `zola-v0.23.6-x86_64-unknown-linux-musl.tar.gz`（若实测 `ldd`/运行正常；官方也提供 gnu 版，AL2023 glibc 天然兼容 gnu 版）；Pagefind extended Linux x86_64 官方本来就只发 **musl** 资产，静态 musl 二进制不依赖宿主 glibc 小版本。
### 2.2 Zola 0.23.6 与 Pagefind extended 官方 Release 资产核验（GitHub API 实测）

1. **Zola v0.23.6**（`gh api repos/getzola/zola/releases/tags/v0.23.6`，访问 2026-12-30）：官方发布 Linux 资产含 **gnu 和 musl 两种**，且 GitHub API 资产 `digest` 字段直接给出官方 SHA-256：
| 资产名 | 大小（字节） | GitHub API `digest`（SHA-256） |
| --- | --- | --- |
| `zola-v0.23.6-x86_64-unknown-linux-gnu.tar.gz` | 16,482,712 | `8f5132b3522412d04e395e0b25f6d68613ad272a873e54a2b3ebf664873024a4` |
| `zola-v0.23.6-x86_64-unknown-linux-musl.tar.gz` | 16,332,829 | `7d77a4220a4f699cba2fc0e0c7859f780e887e269159ad4fab90e11ea16c906f` |
| `zola-v0.23.6-aarch64-unknown-linux-gnu.tar.gz` | 15,510,431 | `266448fffbf7c7004ca399d0e76dd699541771096d8a42aede98cebe2a029d02` |
   下载 URL 模式：`https://github.com/getzola/zola/releases/download/v0.23.6/<资产名>`。
   **本地补充实测（官方 tarball 哈希验证通过后提取计算）**：下载 `x86_64-unknown-linux-musl.tar.gz` 用上面的 SHA-256 校验通过（`sha256sum -c` 输出 OK）并解压后，`file` 确认其中 `zola` 二进制为 `ELF 64-bit LSB executable, x86-64, ... statically linked, stripped`（**纯静态链接，不依赖宿主 glibc**，在 AL2023 上天然兼容）；二进制文件大小 48,784,064 字节，其二进制自身的 SHA-256 为 **`60b349d5e9b4a67b00a12f908a89092ff830fc39d291fd1c82ccf42e78a48c2a`**。压缩包内除 `zola` 外还含 `LICENSE`、`LICENSE-MIT`、`artifacts/` 等文件，因此推荐先解压到独立 staging 目录再只 `install` 单个二进制到 bin 目录（官方 Vercel `fetchBinary` 直接往 `/usr/local/bin` 解 tar 会把杂项目录一起带进去）。下面脚本对“压缩包”和“缓存二进制本身”分别钉两个不同哈希，避免把压缩包哈希误当二进制哈希。
   - 最新正式版（非 prerelease/draft）为 **`v1.6.0`**。
   - 因此：
### 2.3 `sepctl site build` 到底做了什么（为什么不能简单用 `zola build && pagefind` 替代）

**本地源码证实**（`tools/sepctl/src/cmd/sitecmd.rs` 第 203–270 行、`action.yml` 第 72–86 行）：
1. 前置准备：内容源准备（从 GitBook 源到 `content` 暂存等）、语言完整性检查（`--skip-language-check` 可跳过，生产不建议跳）。
2. `ensure_alias_template`：向站点 `templates/internal/alias.html` 写入脚手架（若不存在），注释说明裸别名页缺 `noindex` 与 canonical，脚手架补齐后再渲染（Zola 内置 `internal/alias.html` 按精确名注册，主题覆盖无效）。
3. 执行 `zola build`（若传 `--minify` 则加 `--minify`；若传 `--base-url` 则加 `--base-url <url>` 透传给 Zola）。
4. `purge_build_only_assets(&public)`：**在 Pagefind 之前删除** `toc.*.json`、`sidebar*.json` 等仅供构建期 `load_data` 读取的数据文件。
5. 执行 `pagefind --site public`（找不到 `pagefind` 时仅打 warn，不失败！所以必须保证 Pagefind 在 PATH 且索引确实生成，QA 门禁要检查 `public/pagefind` 非空）。`sepctl` 这里只传 `--site`，没有传 `--max-fragments`，但可用 Pagefind 官方环境变量 `PAGEFIND_MAX_FRAGMENTS` 从外部约束。
6. `eager_first_image`：将正文首图改 `loading="eager"`。
7. 若 `--check`：执行 `linkcheck_full`（会校验 `base_url` 子路径前缀一致性）与 `tests/deploy-smoke.toml` 烟雾断言，失败即返回非零退出码阻断部署。
`sepctl site build` 的 CLI 参数（源码 clap 定义核实）：`--root`（默认 `.`）、`--source`、`--content-out`（默认 `content`）、`--static-out`（默认 `static`）、`--site`、`--minify`、`--base-url <URL>`、`--skip-pagefind`、`--check`、`--skip-language-check`。
同时实测本机 Zola 0.23.6 CLI（`zola --version` 输出 `zola 0.23.6`，`zola build --help` 原文）：
```
Usage: zola.exe build [OPTIONS]
Options:
  -u, --base-url <BASE_URL>      Force the base URL to be that value (defaults to the one in the config file)
  -o, --output-dir <OUTPUT_DIR>  Outputs the generated site in the given path (by default 'public' dir in project root)
  -f, --force                    Force building the site even if output directory is non-empty
      --drafts                   Include drafts when loading the site
      --minify                   Minify generated HTML files
```
- `--base-url`（短参 `-u`）拼写确凿，且说明明确 `"Force the base URL to be that value"`（覆盖配置文件 `base_url`）。
### 2.4 安全下载与校验脚本模式（零 Rust 编译、零 Node，缓存友好）

安全原则（对照 OWASP / 供应链安全通用规范与项目 `site-build` 既有钉值实践）：
- `set -euo pipefail`，任何下载、HTTP、SHA-256 或解压失败立即中止；**绝不使用 `curl ... | sh`**。
- 版本与 SHA-256 成对钉死；curl 加 `-f`（HTTP ≥400 视为失败）和 `--proto '=https' --proto-redir '=https'`、`--tlsv1.2`，避免降级 HTTP 重定向。
- 先下载到 `*.part` 临时文件，**校验压缩包 SHA-256 通过后才解压**到独立 staging 目录，再 `install -m 0755` 指定二进制到目标 bin 目录（避免恶意 tar 路径穿越直接覆盖任意路径）。
- 工具放 `.vercel/cache/sep-tools/bin`：该目录命中 Vercel 默认 Build Cache 持久化规则（见 2.5 节）。即使工具已缓存，**每次构建仍对缓存二进制文件本身重算 SHA-256 比对钉死的“二进制自身 SHA-256”**（解压后的 `zola` 二进制约 48.8 MB，重算哈希不到一秒），不一致即重新下载并先校验压缩包哈希再解压，杜绝缓存污染后静默执行。
- `installCommand` 与 `buildCommand` 是两次独立 shell 调用，`install` 脚本里的 `export PATH=...` 不会自动传给 `build.sh`，所以 **`build.sh` 开头必须再次 `export PATH="$ROOT/.vercel/cache/sep-tools/bin:$PATH"`**，并校验 `command -v zola`、`zola --version`、`pagefind --version`。
- 不往 `/usr/local/bin` 写（避免非 root 权限差异，也避免与 Vercel `ZOLA_VERSION` 预装行为打架），全部放仓库内 `.vercel/cache/sep-tools/bin`。
参考 `tools/vercel/install-tools.sh`（示意脚本，资产名按实际发布物调整；下面钉值已核实）：
```bash
#!/usr/bin/env bash
set -euo pipefail

ROOT="$(pwd)"
CACHE="$ROOT/.vercel/cache/sep-tools"
BIN_DIR="$CACHE/bin"
DL_DIR="$CACHE/downloads"
STAGE="$CACHE/stage"
mkdir -p "$BIN_DIR" "$DL_DIR" "$STAGE"

ZOLA_VERSION="0.23.6"
ZOLA_TRIPLE="x86_64-unknown-linux-musl"   # 静态链接二进制（file 已验证 statically linked），与宿主 glibc 解耦
ZOLA_TGZ_SHA256="7d77a4220a4f699cba2fc0e0c7859f780e887e269159ad4fab90e11ea16c906f"
ZOLA_BIN_SHA256="60b349d5e9b4a67b00a12f908a89092ff830fc39d291fd1c82ccf42e78a48c2a"
...（长脚本片段略，完整脚本见源调研报告与临时证据目录）
```
参考 `tools/vercel/build.sh`（Vercel 云端 Git 构建场景，配合预编译 `sepctl`）：
```bash
#!/usr/bin/env bash
set -euo pipefail
ROOT="$(pwd)"
export PATH="$ROOT/.vercel/cache/sep-tools/bin:$PATH"
# Pagefind 1.6.0 官方环境变量：限制每种语言 fragment 文件数上限（见 3.3 节出处）
export PAGEFIND_MAX_FRAGMENTS="${PAGEFIND_MAX_FRAGMENTS:-1000}"

[ "$(zola --version)" = "zola 0.23.6" ]
[ "$(uname -m)" = "x86_64" ]

# base_url 策略：生产用显式正式域名；预览用 https://${VERCEL_URL}/（VERCEL_URL 无 https:// 前缀）
if [ "${VERCEL_ENV:-preview}" = "production" ]; then
  BASE_URL="${SEP_PRODUCTION_BASE_URL:?set SEP_PRODUCTION_BASE_URL or site base_url}"
else
...（长脚本片段略，完整脚本见源调研报告与临时证据目录）
```
> 若 `sepctl` 在 Vercel 上只负责编排而你希望减少一次链接检查时间：部署侧 `build.sh` 可对已通过 GitHub `quality_gate` 的 commit 省略 `--check`（因为同一 commit 内容已由 GitHub Actions 全量检查），保留 Zola `--minify` 构建、构建期数据清理、Pagefind 与产物断言。**不要**绕过 `purge_build_only_assets` 与 `eager_first_image` 直接裸跑 `zola build`，否则会改变最终产物并与 Pages 产物不一致。
### 2.5 构建缓存（Build Cache）精确规则与项目适配

**官方文档证实**（`https://vercel.com/docs/deployments/troubleshoot-a-build#caching-process`，小节 `Understanding Build cache` / `What is cached` / `Caching process` / `Managing Build cache`）：
- **默认缓存内容**（相对仓库根）：
  - Builder output：`@vercel/node` builder 缓存 `**/{node_modules,.yarn/cache}/**`；框架 preset 追加特定目录（Next `.next/cache/**`、Eleventy `.cache/**` 等；**表格里没有 Zola 专属输出目录条目**）。**`@vercel/static` builder 不贡献缓存**（原文：`"The @vercel/static builder contributes nothing to the cache."`）。
  - `.vercel/builders` 下全部内容。
  - **`.vercel/cache` 下所有文件（除 pnpm 缓存目录特殊裁剪外）**：原文 `"Files under .vercel/cache, except pnpm's cache directory. Files that tools write here persist across builds."`
  - **`.vercel/output` 永不被缓存**：原文 `"Anything under .vercel/output is never cached. Restoring it would make the next deployment appear prebuilt."`
- **如何自定义缓存目录**：`vercel.json` **没有 `cache` 顶层字段**（本地 Draft4 实测写 `cache` 报 `Additional properties are not allowed`）。`VERCEL_CACHE_DIR` 也未在任何已下载官方文档中找到，**不要依赖该变量**。正确做法就是把自定义工具下载缓存、工具 bin、增量数据放到 **`.vercel/cache/<项目自定义子目录>`**（例如本报告的 `.vercel/cache/sep-tools/`）。Build Output API 的 `.vercel/output/config.json` 虽有 `cache?: string[]` 字段（`build-output-api/configuration` 文档），但文档明确注明它只在 Vercel 从源码构建时相关，`"it is not relevant when building locally or when creating a Deployment from prebuilt build artifacts"`。
### 2.6 构建资源与平台配额限制（官方数字）

**官方文档证实**：`https://vercel.com/docs/limits` 与 `https://vercel.com/docs/builds/managing-builds#build-machines`、`https://vercel.com/docs/limits/fair-use-guidelines`（均于 2026-12-30 下载 Markdown 原文核对）：
- 构建超时（Build Step 最大时长）：Hobby / Pro / Enterprise 均 **45 分钟**。原文：`"The maximum duration of the Build Step is 45 minutes. When the limit is reached, the Build Step will be interrupted and the Deployment will fail."`
- 构建机器资源与磁盘：
| 机型 | vCPU | 内存 | 磁盘 | 可用套餐 |
| --- | --- | --- | --- | --- |
| Basic | 2 | 8 GB | 64 GB | Hobby 固定只能 Basic；付费套餐也可选 |
| Standard | 4 | 8 GB | 64 GB | Pro/Enterprise |
| Enhanced | 8 | 16 GB | 64 GB | Pro/Enterprise |
| Turbo | 30 | 60 GB | 64 GB | Pro/Enterprise |
| Elastic | 4–30 | 8–60 GB | 64 GB | 新 Pro/Enterprise 默认机型，按近期构建时长自动伸缩 |
  磁盘 64 GB 也出现在 Limits General limits 表（Hobby/Pro/Enterprise 全为 64 GB）。对 SEP-CN：输出未压缩约 650–800 MB，源码 clone 远小于输出，64 GB 磁盘完全充裕；内存 8 GB（Basic）跑 Zola + Pagefind extended 属**合理推断可行、需实测峰值 RSS**。
- 并发构建与每日/每小时部署数：
  - Concurrent Deployments：Hobby **1**，Pro **Up to 500\***（需 On-Demand Concurrent Builds 等规则，fair-use 表注明按需并发公平使用上限 500/团队）；Enterprise Custom。
  - Deployments Created per Day：Hobby **100**、Pro **6,000**、Enterprise Custom（OpenAPI/限流表另列 Enterprise 24,000/天的 API rate limit 项）。
- **带宽 / Fast Data Transfer 与 Edge Requests**：
---

## 四、静态站点规模与输出限制生死线

### 3.1 官方 Limits 精确原文与适用口径

**官方文档证实**（`https://vercel.com/docs/limits`）：
1. **源文件数量上限（CLI 上传）**，小节 `## Files` 原文：
   > “The maximum number of files that can be uploaded when creating a CLI Deployment is `15,000` for source files. If you upload more files than the limit, Vercel rejects the request and does not create the deployment. To deploy more files, use the `--archive=tgz` option.”
2. **构建产生的输出文件数量**，同小节紧接着一段原文：
   > “Although there is no upper limit for output files created during a build, you can expect longer build times as a result of having many thousands of output files (100,000 or more, for example). If the build time exceeds 45 minutes then the build will fail.”
   - 也就是说：**云端从 Git 源码构建时，输出静态文件数没有 15,000 上限**；15,000 限制针对的是“上传源文件创建 Deployment”的上传动作（CLI/文件上传路径）。
3. **源文件上传总大小**，小节 `## Static file uploads` 原文：
   > “When using the CLI to deploy, the maximum size of the source files that can be uploaded is limited to 100 MB for Hobby and 1 GB for Pro. If the size of the source files exceeds this limit, the deployment will fail.”
   - General limits 表同样列：`Static File uploads` Hobby `100 MB`、Pro `1 GB`、Enterprise `N/A`。
4. **路由规则数（与文件数完全不同，极易混淆）**，小节 `## Routes created per deployment`：
   - 总上限 `Routes created per Deployment`：Hobby **2,048**、Pro **2,048**、Enterprise Custom。
5. **最大单文件大小 / 最大部署总大小**：
   - `api-upload-paid`：**40,000 次 / 86,400 秒（Pro）**
### 3.2 本地 `public/` 只读实测结果

统计路径：`C:/Users/ykla/Documents/taophilosophy.github.io/public`（只读 `os.walk`/`getsize` 与内容前缀扫描，未修改任何文件；2026-12-30 实测）。
- **总文件数：9,632**；**总字节数：647,177,294 字节**（647.18 MB 十进制，617.15 MiB 二进制，`du -sh` 约 637M）。
- 按扩展名分组（数量与字节）：
| 扩展名 | 文件数 | 总字节（约） | 备注 |
| --- | ---: | ---: | --- |
| `.html` | 7,396 | 501,755,585（501.76 MB） | 含 2,471 个 `/zh/` 别名 HTML |
| `.png` | 732 | 44,426,666 | 插图/截图 |
| `.svg` | 588 | 20,804,779 | 矢量图 |
| `.jpg` | 378 | 38,115,054 | 最大单文件也是 jpg（见下） |
| `.gif` | 139 | 2,642,132 | |
| `.json` | 133 | 18,651,991 | 其中根目录 **115 个 `toc.*.json` 合计 14,383,911 字节**（CI 明确清除对象）；MathJax 语言 json 等其余约 18 个 |
| `.woff2` | 114 | 5,593,492 | `fonts/` 目录 115 文件共 5,597,793 字节（含 1 个 OFL.txt） |
| `.js` | 66 | 13,392,966 | 含 MathJax `tex-svg.js`（1.85 MB）等 |
| `.xml` | 60 | 1,259,964 | sitemap 等 |
| `.css` | 10 | 236,856 | |
| `.jpeg` / `.ico` / `.txt` / `.toml` / `.xsl` / `.mjs` / `.mts` | 20（合计） | 约 239 KB | `.toml` 4 个残留源数据文件也在产物里，建议顺带检查 `ignored_content`/`static` 来源 |
- 其他关键实测数：
  - **最大单 HTML**：`shu-yu-biao/index.html` = **2,567,906 字节**（2.57 MB）；第二大 `ren-ming-biao/index.html` = 1,691,257 字节。都不大，HTTP 静态托管毫无压力（远低于被误引的 10MB Function 缓存阈值）。
  - **最大单文件**：`en/assets/della-porta/illustration.jpg` = **3,548,391 字节**（3.55 MB）。
  - **Pagefind 分块文件命名与压缩（Pagefind 官方源码证实，`pagefind/src/output/mod.rs`）**：
    - `pagefind.<hash>.pf_meta`（gzip 压缩）
### 3.3 全量生产产物（CI 口径 + Pagefind）推算与上限对比

用官方 CI 构建逻辑校准本地实测数（依据壳仓 `deploy.yml` 与主题 `sitecmd.rs`）：
1. **无 Pagefind 基线（CI 清洁后）**：
   - 文件数：本地 9,632 − 根目录 115 个 `toc.*.json` + `build-info.json` 1 个 + `security.txt`（根与 `.well-known/` 两份）2 个 ≈ **9,520 个文件**（另可能有 `.toml` 等少量静态文件，量级不变）。
   - 未压缩字节：647,177,294 − 14,383,911 ≈ **632,793,383 字节（约 632.79 MB / 603.45 MiB）**。
2. **Pagefind 文件数放大估算**：
   - 本地非别名 HTML 实测 **4,925** 个：按 `<html lang>` 分组为 **`zh` 2,473 个、`en` 2,452 个**（两个语言各有约 2,450 个正文/列表页）。另有 **2,471 个 `/zh/` 别名页**（Pagefind 是否收录取决于页面内 `data-pagefind-ignore` / 配置 `glob` 排除；本地 Pagefind 源码 parser 未检出跳过 meta refresh 的逻辑，因此**不能假设 Pagefind 会自动跳过 meta refresh 别名页**，稳妥按可能被收录估算）。
   - Pagefind 官方配置文档 `https://pagefind.app/docs/config-options/#max-fragments`（仓库源 `docs/content/docs/config-options.md` 原文）：
     > “By default Pagefind outputs one fragment file per page.” / “Limits the number of files Pagefind writes by bundling multiple page fragments into shared files. Useful for hosting providers that limit the number of files in a deployment. This limit applies per language, so a multilingual site can contain up to `max_fragments` files for each language that Pagefind indexes.”
   - **不封顶时**：`.pf_fragment` 数量约等于被索引页数：
     - 若只索引非别名页：约 **4,925** 个 `.pf_fragment`；
     - 若 2,471 个 `/zh/` 别名页也被索引：约 **7,396** 个 `.pf_fragment`。
     - 加上基线约 9,520 个非 Pagefind 文件，**总文件数估算**：
### 3.4 最终判定：SEP-CN 能否直接部署到 Vercel？瓶颈与裁剪建议

- **结论 A（首选零裁剪路线）—— 走 Vercel 云端从 Git 构建（Git 集成或 REST `gitSource`）**：
  - 构建输入来自 Vercel 的 `git clone`，**不经过“源文件上传 15,000 文件 / 100 MB / 1 GB”这条上传限制**；输出走“构建产生的输出文件”（官方明确**数量无硬上限**，只受 **45 分钟 Build Step 超时**约束）。
  - 最大单 HTML 2.57 MB、最大文件 3.55 MB，均非常安全；静态文件本身不占 2,048 Routes 预算。
  - 唯一需要实测的资源指标是 **Zola + Pagefind extended 索引全量 SEP-CN 的实际耗时与内存峰值**（必须在 45 分钟内、8 GB 内存内完成；按静态站点常规规模属合理推断可在几分钟内完成，但 SEP-CN 有超长聚合页 `shu-yu-biao` 2.57 MB 与 4,925 个正文页，建议先跑预览构建记录 Build Step 时长与 Pagefind 日志再下结论）。
  - **此路线下不需要为了 Vercel 裁剪正文、删除 `/en/` 或删除别名页**（保留 `/zh/` HTML 别名页作为兜底也完全不影响文件上传限制，因为根本不走上限上传）。唯一必须解决的是构建链：Vercel 上要预编译 `sepctl` 二进制（零 cargo），或者采用下面的预构建上传路线。
- **结论 B —— 走 GitHub Actions 预构建 + REST `/v2/files` 逐文件上传（或 CLI 非 archive 上传）**：
  - **Hobby 计划：不能直接部署全量 SEP-CN**。三条独立死线都会触发：① 源文件字节 ~633–763 MB > **100 MB**（即便压缩也 >100 MB）；② 非 archive 文件数（开 Pagefind 后）可能接近或超过 **15,000**；③ 首次全量逐文件上传请求数远超 **`api-upload-free` 5,000 次/天**（即使 9,520 个文件也接近 2 天配额，且第 6 节所述 `missing_files` 去重只能减少后续部署上传量，首次部署必须先传这些字节）。**这不是“删几个别名页”能救回来的**（别名页总共才 0.99 MB，删了省不了字节），本质是 HTML 总字节超 Hobby 源上传额度。Hobby 若只想用文件上传放演示小站（如主题演示站 `zola-sep`，需另测其产物字节数——演示站内容少得多，很可能满足 100 MB 与 15,000 文件限制，可单独实测）才适合走文件上传。
  - **Pro 计划：可以部署，但必须做构建/上传治理而非删正文**：
    1. 保持 Pro（1 GB 源上传、40,000 uploads/天、15,000 文件上限）。
    3. 上传前硬断言：**文件数 < 14,000（留安全余量）且文件字节总和 < 950 MB**（留 Pro 1 GB 安全余量），超限直接红，绝不带病上传。
---

## 五、URL 路由、trailingSlash、cleanUrls 与重定向

### 4.1 官方状态码、`source` 匹配与路由执行顺序

- `trailingSlash`（官方文档证实，`https://vercel.com/docs/project-configuration/vercel-json#trailingslash`，frontmatter 确认 `Default Value: undefined`）：
  - `true` 原文：`"When trailingSlash: true, visiting a path that does not end with a forward slash will respond with a 308 status code and redirect to the path with a trailing slash."` 示例 `/about` → `/about/`。补充原文：`"However, paths with a file extension will not redirect to a trailing slash. For example, the /about/styles.css path will not redirect, but the /about/styles path will redirect to /about/styles/."`
  - `false` 原文：`"When trailingSlash: false, visiting a path that ends with a forward slash will respond with a 308 status code and redirect to the path without the trailing slash."` 示例 `/about/` → `/about`（308）。**不是 307，是 308**（Schema description 与文档一致）。
  - `undefined` 原文：`"When trailingSlash: undefined, visiting a path with or without a trailing slash will not redirect."` 子项：
    - `"Static files serve the same content for /about and /about/."`
    - `"The source patterns in rewrites, redirects, and headers match only the exact path. For example, /blog/:slug does not match /blog/hello/."`
    - 官方评价：`"This is not recommended because it could lead to search engines indexing two different pages with duplicate content."`
  1. `cleanUrls` 转换规则（若字段非 undefined；`cleanUrls:false` 返回空数组）；
### 4.2 对 Zola 目录式 URL 的组合矩阵与“308 循环”结论

Zola 默认目录式页面结构为 `public/foo/index.html`，`page.permalink` 与 canonical 形如 `https://<host>/foo/`（带尾斜杠），站内链接与 sitemap 也是 `/foo/`。SEP-CN 本地 `public` 里的实际结构正是如此（7,396 个 HTML 绝大多数是 `<dir>/index.html`）。
| `trailingSlash` / `cleanUrls` 组合 | `/foo` 行为 | `/foo/` 行为 | 是否无限 308 循环 | 与 Zola canonical `/foo/` 一致性 |
| --- | --- | --- | --- | --- |
| `trailingSlash: true`（`cleanUrls` 省略或 `false`） | 308 → `/foo/` | 200 直接返回 `foo/index.html` | **否** | **完全一致（推荐）**：内链/sitemap/canonical 全部 `/foo/` 直达 200 |
| `trailingSlash` 省略（`undefined`） | 200（按文档静态文件行为直接提供同一内容） | 200 | 否 | canonical 字符串一致、无内链跳转；但 `/foo` 与 `/foo/` 双 URL 都可访问（依赖 canonical 标签去重，官方不推荐） |
| `trailingSlash: false`（`cleanUrls` 省略或 `false`） | 200 返回 `foo/index.html`（静态目录 index 映射） | 308 → `/foo` | **一般不循环**（`/foo/`→`/foo`，`/foo` 200） | **不一致**：Zola canonical 是 `/foo/`，实际最终 URL 是 `/foo`；站内每条 `/foo/` 内链都被 308 一跳 |
| `cleanUrls: true` + `trailingSlash: true` | `/foo` → 308 `/foo/`；`/foo.html` → 308 `/foo/`（`cleanUrls` 规则） | 200 | 否 | `/foo/` 一致，但引入了本项目用不到的 `.html` 转换规则 |
| `cleanUrls: true` + `trailingSlash: false` | `/foo` 200（目录 index） | 308 → `/foo` | 否 | canonical `/foo/` 与实际 URL 错位，同上 |
**结论与证据级别说明**：
1. **精确推荐配置（与 Zola canonical/内链一致且无循环）**：
   ```json
   { "trailingSlash": true, "cleanUrls": false }
   ```
3. **两个边角坑（源码证实 + 本地实测）**：
### 4.3 `redirects` 字段精确语义（301 vs 308、`has`、通配符、query）

**官方文档证实**（`https://vercel.com/docs/project-configuration/vercel-json#redirects` 与 `https://vercel.com/docs/routing/redirects/configuration-redirects`）：
- `permanent`：boolean，文档表注明默认 `true`；**`true` → HTTP 308**，**`false` → HTTP 307**。Schema description 原文：`"When true, the status code is 308. When false the status code is 307."` 源码 `convertRedirects` 默认参数 `defaultStatus = 308`，未指定 `permanent`/`statusCode` 时也走 308。**很多开发者以为 `permanent: true` 是 301，实测官方定义明确是 308。**
- `statusCode`：文档示例 `{ "source": "/user", "destination": "/api/user", "statusCode": 301 }` 给出真正的 **301 Moved Permanently**。文档允许用于需要 307/308 之外的场景；路由总览页明确列出的 URL redirect 码为 **301、302、307、308**（`https://vercel.com/docs/routing` 原文 `"with an HTTP status code (301, 302, 307, or 308)"`；`routing/redirects#redirect-status-codes` 逐项列出 307/302/308/301）。Schema 层面为 integer 100..999，互斥约束由源码 `checkRedirect` 强制：`permanent` 和 `statusCode` **不能同时定义**。
- `source` 语法：`path-to-regexp`（Vercel 内部锁定 `path-to-regexp@6.1.0` 主匹配器，源码 `package.json` 核实），`sourceToRegex` 调用参数为 `{ strict: true, sensitive: true, delimiter: '/' }`：
  - 支持段参数 `:slug`、多段通配 `:path*`、自定义正则参数如官方示例 `"/:path((?!uk/).*)"`、官方示例也直接用 `"/(.*)"`；
  - `strict: true` 意味着**尾斜杠是匹配的一部分**，不是随便可省（这正是下面别名规则的坑）；
- query 透传规则（`configuration-redirects` 文档原文）：
### 4.4 别名页实测、重定向上限与“2 条规则替代 2,471 页”方案


### 4.5 面向未来的通用别名策略（非纯前缀映射的站点怎么办）

主题层不应为 Vercel 或 Pages 任一方写死规则，而应提供一份**声明式重定向元数据导出**（例如主题根据站点内容/别名配置导出机器可读 JSON 列表 `[{ "from": "/zh/...", "to": "/..." }]`，只记录相对路径对，不带域名、`base_url` 或平台语法）：
- Pages / 无 HTTP 重定向能力平台：继续由 Zola `aliases` 输出 meta refresh HTML（或主题 `internal/alias.html` 脚手架增强 noindex/canonical）。
- Vercel 平台适配器（站点壳仓或 `sepctl` 生成步骤）读取同一份声明 JSON：
  - 优先把**可归并的公共前缀**编译成少量 `path-to-regexp` 规则（每条规则在构建时用钉版 `path-to-regexp` 或 Rust 等价测试用例自检尾斜杠行为）；
  - 剩余零散映射填入 `redirects` 数组，**硬预算控制**：`len(redirects) + len(rewrites) + len(headers) <= 2048 - 安全余量(建议预留至少 100 条给框架/系统)`，且数组本身 ≤ 2,048；
  - 放不下的长尾别名**保留 HTML meta refresh 页兜底**，或站点明确选择 Pro/Bulk（考虑 1,000 免费额度与费用）后再生成 Bulk JSONL（`statusCode` 显式写 308，不依赖默认 307）。这样既向后兼容，又绝不让规则数悄悄撑爆部署。
---

## 六、HTTP 响应头、安全头、缓存键与 security.txt

### 5.1 `headers` 配置能力与系统头限制

- **官方文档证实**（`https://vercel.com/docs/project-configuration/vercel-json#headers`）：
  - `source` 匹配 pathname（excluding querystring），语法与路由同源（path-to-regexp，示例支持 `"/service-worker.js"`、`"/(.*)"`、`"/:path*"`）。
  - `headers` 是非空 `key`/`value` 数组（Schema 内层 maxItems 1024，value maxLength 32768）。
  - 支持 `has` 和 `missing`（type 为 `header`/`cookie`/`host`/`query`；`type:"query"` 的示例官方有给出：`"has": [{ "type": "query", "key": "authorized" }]`）。因为 `source` 不能匹配 query，想按 query 参数设置条件头**理论上**可用 `has` query 条件（`vercel dev` 下 `has` 不生效）。
  - `headers` 规则默认连续生效（无需 `continue`，源码 `convertHeaders` 固定写 `continue: true`），在文件系统阶段之前挂载。
- **不能覆盖/不应覆盖的系统头**：官方 `vercel-json` 的 `headers` 小节**没有公布一张“禁止设置响应头黑名单”表**（核实原文后确认不存在此列表，不能凭空编造黑名单字段名）。合理的工程红线（部分官方文档 + 合理推断）：
  - **不要**试图手工设置或覆盖由 HTTP 服务器按响应实体计算的 `Content-Length`、`Transfer-Encoding`（CSP 文档在转换响应示例中也专门提醒变换响应体时要移除旧的 `Content-Length`、`Content-Encoding`、`ETag`）。
  - **不要**覆盖 Vercel 平台标识/路由诊断头 `X-Vercel-Id`、`X-Matched-Path`、`X-Vercel-Cache` 等；`headers/response-headers` 文档对 `server: Vercel` 的描述是 `"This header can be overridden by other proxies (e.g., Cloudflare)."`（只承诺其他代理可覆盖，未承诺用户 `headers` 覆盖有效）。
### 5.2 Vercel 静态文件默认缓存、ETag 与跨部署命中（含线上交叉实测）

**官方文档证实**：
- 默认 `Cache-Control`（`https://vercel.com/docs/caching/cache-control-headers#default-cache-control-value`）原文：
  > “The default value is `cache-control: public, max-age=0, must-revalidate` which instructs both the CDN and the browser not to cache.”
  （该小节标题上下文主要面向 Function 响应，但静态文件同样适用下条静态缓存机制，且下方线上实测证实静态 HTML 返回的就是这个值。）
- 静态文件自动缓存（`https://vercel.com/docs/caching/cdn-cache#static-files-caching`）原文：
  > “Static files are automatically cached on Vercel's global network for the lifetime of the deployment after the first request.”
  > “If a static file is unchanged, the cached value can persist across deployments due to the hash used in the filename”
  同时文档指出不可变静态资产目录 `/_next/static/immutable/` 与 `/_vercel/immutable/` 由 Vercel 自动以 `Cache-Control: public, max-age=31536000, immutable` 提供（内容是内容寻址哈希路径）——普通 Zola 输出不在这些目录下，**不会**自动获得 immutable 头。
- `s-maxage` 消费行为：只设 `Cache-Control` 含 `s-maxage` 时，Vercel 代理消费并从发给浏览器的头里剥掉 `s-maxage`（静态 HTML 默认回 `public, max-age=0, must-revalidate`）；也可使用 `CDN-Cache-Control` 或 `Vercel-CDN-Cache-Control` 分离 CDN 与浏览器 TTL（优先级 `Vercel-CDN-Cache-Control` > `CDN-Cache-Control` > `Cache-Control`）。**对纯静态文件无需引入 `s-maxage`**：Vercel 已对静态文件做部署期边缘缓存。
**线上 HTTP 实测交叉验证（2026-12-30，只读 `curl -sSI`）**：对官方 Zola preset 指向的官方演示站 `https://zola-template.vercel.app/` 与 `/blog/first/`（`frameworks.ts` 中 `demo` 字段）发 HEAD 请求，均返回：
### 5.3 `?h=` cachebust 与 CDN cache key 交叉验证（关键防坑）

**官方文档证实**：`https://vercel.com/docs/caching/cdn-cache/purge#cache-keys` 小节 `Cache keys` 原文：
> “Each request to Vercel's CDN has a cache key derived from the following:
> - The request method (such as GET, POST, etc)
> - The request URL (query strings are ignored for static files)
> - The host domain
> - The unique deployment URL
> - The scheme (whether it's https or http)”
`Cache keys` 下方还写明：`"Cache keys are not configurable."`
由此得出精确结论（官方文档证实 + 合理推断）：
1. **对静态文件，Vercel CDN 缓存键忽略 query string**。Zola `get_url(path='css/base.css', cachebust=true)` 产出的 `/css/base.css?h=<hash>`：
   - 改变 `?h=` **不会**在 Vercel CDN 上创建新的静态文件缓存条目（`/css/base.css?h=A` 与 `/css/base.css?h=B` 在 CDN 是**同一个缓存键**）。
   - 它**也不会损害**正确性到“跨部署永远拿到旧 CSS”的程度，因为缓存键里还有**每次部署唯一的 deployment URL** 以及 `max-age=0, must-revalidate`：新部署产生新 deployment URL 缓存键，且静态文件按部署生命周期缓存；浏览器端每次 `must-revalidate` 带 ETag 校验，文件未变时走缓存/304，变了就拉新文件。
   - 因此 `?h=` 在 Vercel 上的真实效果是：**对 CDN 层基本不起“按版本分键”的作用；对浏览器本地 HTTP 缓存层，query 仍参与浏览器 URL 键区分，但受 `max-age=0` 约束仍需每次 revalidate**。也就是说 `?h=` 在 Vercel 上没有发挥出像“文件名带 hash + immutable”那样的 1 年免回源效果。
2. **为什么不能对 `/css/:path*` 或 `/css/base.css` 直接写 `max-age=31536000, immutable`**：
   - `headers.source` 明确 **excluding querystring**，普通 source 规则**无法只匹配“带 `?h=` 的请求”**——只要写了 `/css/base.css` 规则，带指纹的 `?h=abc` 和**不带指纹的裸 `/css/base.css`** 都会被打上 `immutable` 一年缓存头。
### 5.4 推荐安全响应头全集与 CSP 冲突规避（含 W3C 标准原文证据）


### 5.5 `.well-known/security.txt` 与点开头的目录/文件

结论先行：**在 Vercel 上把 `security.txt` 放在 `public/.well-known/security.txt` 就能直接 200 访问，不需要也不能用 rewrite 去映射它。**
- **官方文档证实**：
  - `https://vercel.com/docs/routing/redirects/configuration-redirects#limits` 与 `https://vercel.com/docs/routing/rewrites` 均有一句明确声明（原文跨行排版，合并引述）：
    > “The /.well-known path is reserved and cannot be redirected or rewritten.”
    这意味着：**不要给 `/.well-known` 写 `rewrites` 或 `redirects` 规则**（保留给平台/验证用途）；文件本身作为静态文件直接服务不受影响。
  - Vercel CLI 默认忽略列表（`builds/build-features#ignored-files-and-folders`）包含 `.git`、`.gitmodules`、`.env.local`、`.env.*.local` 等（文档明确说明这份列表**只与 Vercel CLI 上传相关**）；其中 `.cache`、`.vercel` 被忽略，但**没有**把 `.well-known` 列入忽略列表。CLI 单文件部署隐藏文件时会提示确认，脚本里传 `--yes`（`cli/deploy` 文档原文：“Hidden files require confirmation because the deployment serves the file publicly. In scripts, pass `--yes` to confirm explicitly.”）。对 Git 克隆构建和直接文件上传，放在输出目录 `public/.well-known/security.txt` 的文件会正常作为静态文件输出。
- **源码证实**：`convertTrailingSlash(true)` 的第一条规则就是 `{ src: '^/\\.well-known(?:/.*)?$' }` 空操作放行，专门防止尾斜杠策略干扰 `/.well-known` 下的 ACME / security.txt 路径。
- **线上 HTTP 实测（2026-12-30）**：请求 `https://vercel.com/.well-known/security.txt`（Vercel 官方站点，托管在 Vercel 上）返回：
  - HTTP **200 OK**
  - `Content-Type: text/plain; charset=utf-8`
  - `Content-Disposition: inline; filename="security.txt"`
  - `Cache-Control: public, max-age=0, must-revalidate`
---

## 七、子模块、预览 URL 与零 Node 部署路线

### 6.1 Vercel 对 Git submodule 的支持与指针语义

**官方文档证实**（`https://vercel.com/docs/builds/build-features#git-submodules`）原文：
> “On Vercel, you can deploy Git submodules with a Git provider as long as the submodule is publicly accessible through the HTTP protocol. Git submodules that are private or requested over SSH will fail during the Build step.”
- **公开 HTTP(S) 子模块可用；私有子模块或 SSH URL 子模块会在 Build 阶段失败**。官方这页**没有**给出“私有子模块在 Vercel 里配置 token 即可自动检出”的内建说明；私有子模块需要改用公开镜像、在构建脚本里自行用带权限的 token 通过 HTTPS clone 到指定钉版 commit，或改为 CI 构建（私有子模块在 GitHub Actions 里用 `actions/checkout` 配 `token` 检出，`submodules: true`）。注意绝不能把私有子模块 token 写进 `.gitmodules` 提交入库。
- 本项目壳仓 `.gitmodules` 实测内容（只读）：
  - `docs` → `https://github.com/taophilosophy/SEP-CN.git`（`branch = main`）
  - `themes/zola-sep` → `https://github.com/taophilosophy/zola-sep`（`branch = main`）
  两个都是 `https://github.com/...` 公共仓库地址，满足 Vercel 的公开 HTTP 子模块条件。
- **浅克隆与子模块检出细节**：
  - 主仓库默认 `git clone --depth=10`（`configure-a-build` / `builds` 官方原文）。
  - **官方文档未写明**：子模块是否浅克隆、克隆深度数值、是否显式运行 `git submodule update --init --recursive`、私有子模块认证开关、嵌套子模块递归行为（核实 `build-features` 与 `git-settings` 全文后确认这些细节没有文档承诺，不能编造）。
  - **强制校验建议**：在 Vercel `build.sh` 开头放一段自检，若子模块目录为空或 SHA 与 `git ls-tree HEAD docs themes/zola-sep` 记录的 gitlink 不一致就立即失败，输出 `git submodule status` 供日志追溯：
    ```bash
    git submodule status || true
    for sub in docs themes/zola-sep; do
      want=$(git ls-tree HEAD "$sub" | awk '{print $3}')
      got=$(git -C "$sub" rev-parse HEAD 2>/dev/null || echo MISSING)
      [ -n "$want" ] && [ "$got" = "$want" ] || { echo "submodule $sub mismatch: $got != $want"; exit 1; }
    done
    ```
### 6.2 Monorepo / Root Directory / `deploymentEnabled` 细节

- `Root Directory` 不在 `vercel.json`（已实测 Schema 拒绝），在 Dashboard **Settings → Build and Deployment → Root Directory** 或 REST `projectSettings.rootDirectory` 设置。默认是仓库根目录；默认构建可访问 Root Directory 之外文件（`..`），关闭 **Include files outside the root directory in the Build Step** 后不可访问。若本项目在 Vercel 的 Root Directory 设为子目录（例如壳仓放在某子目录），则该目录才是 `vercel.json` 与 `package.json` 探测的根；本项目推荐保持 **Root Directory = 仓库根**，`outputDirectory = "public"`。
- `git.deploymentEnabled` 结构核实（Schema + `git-configuration` 文档一致）：
  - boolean（默认 `true`）；或 minimatch 分支映射对象（value 为 boolean）。支持 `"internal-*": false` 通配。
  - **多规则命中只要有一条 `true` 就部署**（例：`{"experiment-*": false, "*-dev": true}` 对 `experiment-my-branch-dev` 会部署）。
  - 全关写 `false`；只放行 `main` 可写 `{"*": false, "main": true}`；但若要严格“质量门后再部署”，单放行 `main` 也不够（`main` push 本身仍会先于 QA 完成触发），所以本项目质量门优先场景推荐**直接 `false`**，由 CI 显式调用 REST 部署。
  - `git.skipUnaffectedProjects`：Schema 中为 `private: true` 对象（`ignorePaths` glob 数组 maxItems 64，只支持 `*`、`**`、`?`，不支持 extglob/大括号），Monorepo 跳过不受影响项目用；单站点不需要。
- 壳仓根目录实测没有 `package.json`（但有本地残留的 `node_modules/` 目录）；在云端 Git 克隆时 `node_modules/` 不在 Git 仓库内（且默认被忽略），不会上传。仍应显式设置 `installCommand` 为自定义脚本或 `""`，消除 Vercel 自动包管理器安装行为。
### 6.3 多环境 URL 变量、Deployment Protection 与预览防收录

**前提开关（官方文档证实）**：`https://vercel.com/docs/environment-variables/system-environment-variables` 说明要自动注入这些系统变量，需在 **Project → Settings → Environment Variables** 勾选 **Enable access to System Environment Variables**（步骤 3：`"Select the Enable access to System Environment Variables checkbox."`）。未开启时不要假设 `VERCEL_URL` 等变量一定存在，`build.sh` 要写成缺变量即明确报错的 `${VAR:?...}` 形式。
下表均引自同一官方页（原文确认 **`VERCEL_URL` 不含协议头**）：
| 变量 | 取值形态 | 确切含义与注意点（官方原文短引） |
| --- | --- | --- |
| `VERCEL` | `1` | 指示系统环境变量已暴露给部署。 |
| `VERCEL_ENV` | `production` / `preview` / `development` | `"The environment that the app is deployed and running on."` 注意自定义环境（Custom Environments）下 `VERCEL_ENV` 仍返回 `preview`，要用 `VERCEL_TARGET_ENV` 读取自定义环境名（`configure-a-build` 与 `system-environment-variables` 一致）。 |
| `VERCEL_URL` | 如 `my-site-abc123-org.vercel.app`（不含 `https://`） | `"The domain name of the generated deployment URL. Example: *.vercel.app. The value does not include the protocol scheme https://."` 用于拼 URL 必须自己加 `https://`。 |
| `VERCEL_PROJECT_PRODUCTION_URL` | 项目最短生产自定义域或 `*.vercel.app`（不含 `https://`） | `"We select the shortest production custom domain, or vercel.app domain if no custom domain is available. Note, that this is always set, even in preview deployments."` 适合在预览页里放“查看正式站”链接或正式 OG 链接，**不适合作为预览构建的 `base_url`**（否则预览 HTML 里的 canonical/资源 URL 全指到正式站）。 |
  文档列出的自动携带范围：
  ```json
  {
    "$schema": "https://openapi.vercel.sh/vercel.json",
    "headers": [
      {
        "source": "/(.*)",
        "has": [{ "type": "host", "value": "staging\\.example\\.com" }],
        "headers": [{ "key": "X-Robots-Tag", "value": "noindex" }]
      }
    ]
  }
  ```
### 6.4 Zola `base_url` / canonical / sitemap / feed 的最佳实践

1. **已核实的 CLI 覆盖链路**：
   - Zola 0.23.6 `zola build --base-url <URL>`（或 `-u <URL>`）强制覆盖配置里的 `base_url`（`zola build --help` 实测原文 `"Force the base URL to be that value"`）。
   - 主题 `sepctl site build --base-url <URL>` 已支持 `--base-url` 参数并原样透传为 `zola.args(["--base-url", url])`（本地 `sitecmd.rs` 第 222–224 行核实），同时把同一个 `base_url` 传给后续 `linkcheck_full` 做链接前缀校验。
   - 主题 `.github/actions/site-build` composite action 的 `base-url` input 正是为此设计（`action.yml` 第 13–16 行注释：“GitHub Actions 传 configure-pages 解析出的部署地址”），证明生产部署用 `--base-url` 覆盖是主题已验证的标准路径，不是 hack。
   - 两个站点仓库当前配置值实测：
     - 主题演示站 `zola-sep/zola.toml`：`base_url = "https://taophilosophy.github.io/zola-sep/"`（带 `/zola-sep/` 子路径）。
     - SEP-CN 壳仓 `taophilosophy.github.io/zola.toml`：`base_url = "https://taophilosophy.github.io/"`（根路径）。
2. **为什么预览环境的 `base_url` 必须设为“当前预览自身可访问的源”**：
   - Zola 的 `get_url(...)`、页面 `permalink` / `current_url` 都由 `config.base_url` 派生；主题 `templates/partials/head.html` 实测 canonical 与自引用 hreflang 用的是 `{{ current_url | default(value=config.base_url) }}`（它来自 `base_url` 拼出的页面 URL），其它语言 hreflang 用 `t.permalink`。
3. **演示站与生产站在 Vercel 上的 `base_url`**：
   - 若 Vercel 部署挂在根域名 `https://<vercel-domain>/` 下：两个站都应把构建 `base_url` 设为 `https://<vercel-domain>/`（根路径结尾斜杠），**不要**把演示站 Pages 的 `/zola-sep/` 子路径原样搬过去（除非 Vercel 域名路径规划就是挂在 `/zola-sep/` 下，那需额外路由映射，不推荐自找复杂度）。
### 6.5 GitHub Actions 集成 vs Vercel Git 集成：`vercel` CLI 的 Node 契约冲突


### 6.6 认证方式：长期 `VERCEL_TOKEN` vs 官方 OIDC Trusted Federation

- **长期 Access Token（`VERCEL_TOKEN`）用于纯 REST**：
  - **官方文档证实**：`https://vercel.com/docs/rest-api#authentication` 原文：`"Vercel Access Tokens are required to authenticate and use the Vercel API. Include the token in the Authorization header: Authorization: Bearer <TOKEN>"`（团队资源加 query `?teamId=team_...` 或 `?slug=...`）。用 `curl` 或 Python `urllib` 携带 `Authorization: Bearer` 即可，**完全不依赖 Vercel CLI**。
  - 优缺点：兼容所有 REST 端点、简单稳定、适合长期无人值守；缺点是密钥长期有效，需妥善存 GitHub Actions Secrets（不要 echo、不要放 URL query、不要写进仓库或 `vercel.json` 的 `env` 明文里），定期轮换，并确认 token 所属团队/权限最小（创建限定范围的 token 若账号套餐支持）。
- **官方 OIDC Trusted Federation：确认支持 GitHub Actions，且有官方纯 curl 兑换方式（官方文档证实）**：
  - 官方文档入口：`https://vercel.com/docs/oidc`、`https://vercel.com/docs/oidc/policies`、`https://vercel.com/docs/cli/oidc`（最后更新 2026-12-14）。
  - 机制是 **Workload Identity Federation (WIF)**：GitHub Actions job 开启 `permissions: id-token: write` 后向 GitHub OIDC provider（issuer `https://token.actions.githubusercontent.com`）取 OIDC token，再通过 RFC 8693 Token Exchange 在 Vercel 端点 `POST https://api.vercel.com/login/oauth/token` 换短期 Vercel access token，不需存长期 secret；泄露也只能用很短时间。
  - 两种方式：
    2. **官方文档直接给出的纯 `curl` 兑换**（`cli/oidc` 页 `#### curl` 小节原文逐字提取，含官方 client_id）：
       ```bash
       export VERCEL_TOKEN=$(curl -sS -f -X POST https://api.vercel.com/login/oauth/token \
         --data "grant_type=urn:ietf:params:oauth:grant-type:token-exchange" \
         --data "client_id=cl_HYyOPBNtFMfHhaUn9L4QPfTZz6TP47bp" \
         --data "subject_token_type=urn:ietf:params:oauth:token-type:id_token" \
         --data "requested_token_type=urn:ietf:params:oauth:token-type:access_token" \
         --data-urlencode "team_id_or_slug=$VERCEL_ORG_ID" \
         --data-urlencode "subject_token=$OIDC_TOKEN" \
         | jq -r '.access_token')
       ```
  - 关键限制与注意点（全部有官方原文依据）：
---

## 八、职责边界与解耦方案

### 7.1 GitHub Pages 保留正式 canonical 源时，Vercel 的角色选择

原则（官方 `https://vercel.com/docs/routing/redirects` “Choose a canonical production domain” 节背书）：同一内容同时可从 `*.vercel.app` 与自定义/正式域访问时，选唯一 preferred 正式域；不要把所有页的 canonical 粗暴指到首页；正式域重定向应**按 host 精确匹配**，避免把预览 URL 也重定向掉或造成目标回环（官方原文示例用 `"source": "/:path*"` 配 `"has": [{ "type": "host", "value": "your-project\\.vercel\\.app" }]`、`"destination": "https://www.example.com/:path*"`、`"permanent": true`，文档说明 query 参数默认会透传）。
按角色给出完整配置差异矩阵：
| 角色定位 | 构建 `base_url`（传 `--base-url`） | `<link rel="canonical">` / hreflang / sitemap / feed | robots 与索引策略 | CSP / 安全头策略 | `redirects` 策略 |
| --- | --- | --- | --- | --- | --- |
| **角色 R1a（最推荐现阶段）：Pages 仍是唯一正式生产站；Vercel 只做预览 QA / 内部预发** | `https://${VERCEL_URL}/`（预览部署自身源；`VERCEL_URL` 无 https://，自行加 `https://` 与尾 `/`） | 自引用预览 URL（`current_url`/`permalink` 天然自洽，CSS/JS/搜索资源全部测本部署资产） | 预览域 Vercel 默认带 `X-Robots-Tag: noindex`（无需重复设置，可在 CI `curl -I` 断言存在）；若部署在绑定分支的自定义 staging 域或 `*.vercel.app` 默认生产域，加 `has: host` 的 `X-Robots-Tag: noindex` 规则；`robots.txt` 不要 Disallow 预览抓取（否则爬虫读不到 noindex） | 方案 A：保留主题 meta CSP（若站点开 `csp=true`）+ Vercel 非 CSP 安全头（`X-Frame-Options: DENY` 等）；或方案 B（站点 `csp=false`）单条 header CSP | 相对目标路径的 `/zh` 别名重定向（见 4.4，目的路径以 `/` 开头，自动留在当前预览域，**不要**在预览重定向里硬编码 Pages 正式域名，否则测别名会跳到 Pages 旧站） |
**为什么优先推荐 R1a（必要时叠加 R1b）而不是直接平行 200 镜像**：
### 7.2 主题层应该提供什么、不应该提供什么（严格职责边界）

任务约束：“凡可由主题提供的能力一律解耦为主题选项，避免部署站点自行 hack”，同时保持向后兼容、`zola build` 零依赖（使用者契约）、构建工具链禁 Node/Bun。
### 7.3 推荐落地架构（分阶段、可验证、Pages 始终在线）

**推荐总体架构（当前阶段最稳）**：
1. **GitHub Pages 保持正式 canonical 源不动**：继续走壳仓 `deploy.yml`（`sync` → `quality_gate` → `build` → Pages `deploy`），`base_url` 保持各站原值（SEP-CN `https://taophilosophy.github.io/`，演示 `https://taophilosophy.github.io/zola-sep/`），`X-Robots-Tag` 正式 Pages 不加 `noindex`。验证 Pages 的既有门禁（`actions/upload-pages-artifact` + `actions/deploy-pages`、`github-pages` 环境 URL 检查）原样保留。
2. **新增一个独立的“Vercel 镜像/预览部署” CI job**（与 Pages job 解耦，不互相阻塞；Vercel 初期失败只报红/告警，绝不影响已健康的 Pages 正式站），放在 `quality_gate` 成功之后（若走 B2 预构建上传则与 Pages 共享同一个 `build` job 产出的 `public/` artifact，做到“同一产物发两平台”）：
   - **若选 B1（Git 源码在 Vercel 云端构建）**：
     - 前置补齐 `sepctl` 预编译 Linux 二进制发布资产。
     - 站点壳仓根目录提交自己维护的 `vercel.json`（由本报告 Schema 验证通过的模板改，域名通过环境变量或构建参数注入）与站点自有 `tools/vercel/install-tools.sh`、`tools/vercel/build.sh`（纯 bash，下载钉版校验二进制到 `.vercel/cache/sep-tools/bin`）。
     - `vercel.json` 设 `framework: null`、`installCommand`/`buildCommand` 指向上述脚本、`outputDirectory: "public"`、`trailingSlash: true`、`cleanUrls: false`、`git.deploymentEnabled: false`，加 2 条 `/zh` HTTP redirect 和非冲突安全头（按是否开 meta CSP 选 5.4 方案 A 或 B）。
     - GitHub Actions 门禁绿后，用纯 `curl`（配 Access Token 或纯 curl OIDC 兑换）调 `POST /v13/deployments` 传精确 `gitSource.sha`（预览 `target` 省略，正式镜像按角色 R1b/R3 传 `target:"production"`）并轮询 `readyState == READY` 后跑线上 smoke `curl` 断言。
       - 用 Python 把本报告验证过的静态路由 `vercel.json` 在 B2 模式下改为：
### 7.4 上线前必做实测清单（把报告中标注“合理推断待实测”的项清零）

按顺序在**独立的 Vercel 测试项目**（不要直接连正式生产域）验证：
1. **预览 `vercel.json` Schema 与静态映射实测**：
   - `curl -I` 检查：`/`（200）、`/about`（308 → `/about/`）、`/about/`（200）、`/sitemap.xml`（200，不因 `trailingSlash:true` 变斜杠）、`/css/base.css`（200）、`/zh/`（308 → `/`）、`/zh/a/abduction/`（308 → `/a/abduction/`）、`/zh`（记录几跳，确认无循环，用 `curl -sIL --max-redirs 10` 验证最终 200）。
   - 检查 `redirects` 是否真的先于 `public/zh/.../index.html` 静态文件生效（用 `curl -s` 不加 `-L` 确认状态码是 308 而非 200）。
   - 若别名规则未来有改动，把修改后的 `source`/`destination` 代入本地 `path-to-regexp@6.1.0` 复现脚本（本报告已存脚本模式）先跑正则/替换断言，再上线测。
2. **构建链实测（若走 B1）**：看构建日志确认 `zola --version` = `0.23.6`、`pagefind` 为 extended 1.6.0（检查中文分词索引非空、`public/pagefind` 存在）、`git submodule status` 指针与 `git ls-tree` 一致；记录 Build Step 总耗时（必须远小于 45 分钟）、内存峰值、`.vercel/cache/sep-tools` 在第二次构建是否命中缓存（日志显示二进制 SHA-256 校验直接通过、未重新下载）。
3. **B2 预构建上传实测（若走 B2）**：验证 `projectSettings.buildCommand: ""` + `outputDirectory: "public"` + 上传 `vercel.json` 组合确实跳过云端构建、提供 `public/` 内容、应用 `vercel.json` 的 `redirects` 与 `headers`；观察首次全量 POST `/v13/deployments` 返回的 `missing_files` 错误码/字段结构（OpenAPI 文档未细写 error 体内嵌位置，以实际 JSON 响应校准 Python 解析器）；记录首次与第二次增量上传的字节数、请求数、耗时以及是否触发 429/`Retry-After`；验证 `security.txt` 在 `/.well-known/security.txt` 返回 200 且 Content-Type 为文本（`X-Content-Type-Options: nosniff` 下浏览器/工具不误判 MIME）。
---

## 九、可迁移到 GitHub Pages 与 `zola-sep` 主题的通用最佳实践（本轮落地或建议清单）

1. **RFC 9116 `.well-known` 投递与滚动续期**：点目录受宿主/上传链配置影响（如 `upload-pages-artifact` 默认排除点文件），部署前应做产物白名单断言、部署后做 HTTP 200＋`text/plain`＋`Expires`（<1 年滚动值）＋`Canonical` 自洽探针。**本轮已在 Pages 生产站落地并实测 200。**
2. **缓存键与指纹匹配**：`?h=` 查询串指纹在忽略 query 的 CDN 上不产生边缘缓存分键（靠部署 URL 隔离），但在浏览器缓存键与 GitHub Pages 上有效；对**文件名本身含内容哈希**的资源才适合 `Cache-Control: ... immutable`。不可给固定路径 CSS/JS 盲目设一年 `immutable`。
3. **单一 CSP 事实源、避免多策略交集锁死**：同一页面同时下发两条 CSP（header＋meta）会取交集。开启 meta CSP 时不要再叠加一份不兼容的 header CSP；meta 不支持 `frame-ancestors`，纯静态 GitHub Pages 无自定义响应头时点击劫持防护受限，应在安全文档如实说明边界而非宣称已防 frame 嵌入。
4. **重定向源单一事实源**：内容里的别名/旧路径先记录为机器可读数据，由部署层决定产出 HTML meta 跳转页（GitHub Pages 支持，且 Google 将 0 秒 meta refresh 归入永久重定向信号）还是平台 301/308 规则（受平台规则条数上限约束）。Zola 的 `aliases` 与 `redirect_to` 只生成 HTML 页，不是 HTTP 301。
5. **预览/fork 构建的 canonical 隔离**：非正式域名构建若固定写死正式 `base_url`，页面里的 canonical 与绝对资源链接会指向正式站而非预览部署本身；使用 `zola build --base-url`（0.23.6 无 `--config` flag，`--root` 是全局参数）或在模板提供可配置 `canonical_base_url`（默认空、向后兼容）分离站点实际资产源与对外 canonical 源。
6. **子模块指针真实性与钉版核验**：拉取上游子模块后必须核对 `git ls-tree` gitlink 与工作树 `rev-parse HEAD` 一致，处理非快进分叉时不把工作树切回旧分支吞掉 diff（本轮已在 `poll-upstream.sh` 修复并沙盒验证）。
7. **构建缓存信任边界**：共享可变缓存（Rust target／工具缓存）只允许受信分支 push 写入；手动触发、PR、`workflow_run` 或自选 ref 构建要么只读要么跳过缓存（本轮在主题 `site-build` 与壳仓 `quality.yml` 已收紧）。
8. **第三方二进制零脚本安装必须钉版＋SHA-256 校验**：禁止未校验 `curl | sh`、禁止用上游内建无 SHA 校验的自动下载绕过项目版本钉版；下载包先验 tarball 哈希再解包，工具缓存每次用二进制自身哈希复核。
9. **规则与资源配额预算内做设计**：任何路由/规则平台都有硬上限（如 2,048 Routes/部署、日上传配额），批量重定向或大产物不能简单按文件数铺陈规则，优先保留声明式数据＋原生静态结构兼容。
