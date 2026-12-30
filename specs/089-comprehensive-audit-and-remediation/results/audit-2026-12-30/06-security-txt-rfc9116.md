# 专项分册（06）：`.well-known/security.txt` 根因取证、RFC 9116 合规与修复验证

## 〇、修复实施与线上验证结果（2026-12-30，主代理实测）

1. **已实施并上线**：壳仓 `taophilosophy.github.io` 修复提交 `525474da1b5ad266ff2e87a79262cfe05cb984d8` 已推送 `main`，Pages 部署工作流 run `52699535719` 全部作业（`quality_gate`、`build`、`deploy`）success。
2. **线上 HTTP 实测（curl）**：
   - `https://taophilosophy.github.io/.well-known/security.txt` → **HTTP 200**，`Content-Type: text/plain; charset=utf-8`，`Server: GitHub.com`，`Cache-Control: max-age=600`。
   - `https://taophilosophy.github.io/security.txt` → **HTTP 200**，同样 `text/plain; charset=utf-8`，内容与上一条逐字节一致。
   - 实测正文：

```text
# 站点安全报告入口（RFC 9116）。安全策略正文见本构建壳仓 SECURITY.md。
Contact: https://github.com/taophilosophy/taophilosophy.github.io/security/advisories/new
Expires: 2027-06-28T07:20:32Z
Preferred-Languages: zh, en
Canonical: https://taophilosophy.github.io/.well-known/security.txt
Canonical: https://taophilosophy.github.io/security.txt
Policy: https://github.com/taophilosophy/taophilosophy.github.io/blob/main/SECURITY.md
```

   - 实测 `/build-info.json` 返回 `{"sha":"525474da1b5ad266ff2e87a79262cfe05cb984d8","docs":"1258da7a7588a8733b87ceef90fb2ec1a669b5a6","theme":"e65d68da9660b37b62de982fc57ef5b7484ad295"}`。
3. **对照下方取证时旧值的变更**：Contact/Policy 从错误的 `thorndike-history-of-magic` 改回本壳仓；`Expires` 从硬编码 `2027-12-31` 改为每次构建 `date -u` 动态计算 now+180 天（符合 §2.5.5 “less than a year” 建议）；双路径同时 200 时按 §2.5.2/§3 同时列两条 `Canonical` 并把标准位置 `/.well-known/security.txt` 放首；`upload-pages-artifact` 配置 `include-hidden-files: true` 并前置严格点文件白名单断言（仅允许 `.well-known` 与其内 `security.txt`）防泄露敏感隐藏文件；部署 job 增加线上 curl 探针自验。
4. **主题与演示站边界处置**：主题仓 `static/security.txt` 与 `static/.well-known/security.txt` 已在实施分支删除（去除对所有下游站点的污染；Zola 复制主题 static 传 None globset 站点无法 `ignored_static` 拦截）；演示站位于共享 origin 子路径 `/zola-sep/`，按 RFC 9116 §3.1/§5.6 域级归属不再单独发布子路径 `security.txt`（其原断言 `/security.txt` 由主题 CI 测试同步移除），主题安全漏洞统一经 GitHub 仓库 `SECURITY.md` 与 Private Vulnerability Reporting 受理。旧审计中“Pages 平台不发布点目录”或“缺 `.nojekyll` 被 Pages 过滤”两种说法均已被证据推翻作废。

---

- 调查日期：2026-12-30（UTC）
- 调查方式：只读取证 + 临时目录最小复现 + 真实线上 Pages artifact 内部解包核查 + 外部 GitHub Pages 站点实测
- 受控边界：未修改任何受控仓库文件，未 push，未触发任何 workflow。所有下载、复制、构建与解包均在 `C:/Users/ykla/AppData/Local/Temp/sep-audit-20261230/agent-work/dotfiles/`（下称 `$WORK`）内完成。
- 证据基线：主题仓 `C:/Users/ykla/Documents/zola-sep` HEAD = `e65d68da9660b37b62de982fc57ef5b7484ad295`；`upload-pages-artifact` 源码 commit = `184611a949513b20f61dfa428290541c8711cfdf`（v5）；Zola CLI = `0.23.6`。

---

## 一、执行结论（TL;DR）

**既往报告“GitHub Pages 不发布点目录 / 不发布以点开头的目录”的结论不成立，必须推翻并更正表述。**

真实根因链路精确定位在 **Pages artifact 上传打包阶段**：

1. **Zola 0.23.6 完整复制 `static/.well-known/security.txt`** 到构建输出 `public/.well-known/security.txt`（使用 `walkdir` 而非 `ignore` crate，默认不跳过点开头条目）。最小站点实验与主题全新构建实验均 100% 复现两份 `security.txt` 落盘。
2. **`actions/upload-pages-artifact@v5` 默认参数 `include-hidden-files: false` 在打包 `artifact.tar` 时传入 `--exclude=.[^/]*`**，把 `public/.well-known`（连同所有点开头的隐藏文件/目录）直接从归档中剔除。
3. **线上真实 `github-pages` artifact 内部 tar 已经验证这一点**：壳仓 artifact `18195430883`（21,148 个成员）与演示站 artifact `18200613528`（376 个成员）中均 **只存在 `./security.txt`，不存在任何 `.well-known/` 条目，真实点开头路径条目数均为 0**。
4. **`actions/deploy-pages` 与 GitHub Pages CDN 本身完全支持并正常发布 `/.well-known/security.txt`**。本报告实测了 4 个直接返回 `200 OK`、`Server: GitHub.com`、`Content-Type: text/plain; charset=utf-8` 的真实 `*.github.io/.well-known/security.txt` 站点，其中包含 `build_type: "workflow"`（GitHub Actions + `deploy-pages@v5` 部署）的站点。文件根本没进 artifact，Pages 自然只能回 404。先前作者看到 `/.well-known/` 404 而 `/security.txt` 与 `/build-info.json` 200，恰恰证明“非点路径正常、点路径缺失”是上传包内容差异，而非 CDN 屏蔽点目录。

除根因外，本次审计还发现两类独立的 **RFC 9116 与职责归属缺陷**：

- **主题 `static/` 硬编码站点级 `security.txt` 污染所有使用者站点**（高严重度，针对主题生态）：实测将 `zola-sep` 作为主题挂到第三方站点且用户未自建 `static/security.txt` 时，Zola 会把主题作者的 `Contact`/`Policy`/`Canonical` 原样发布到用户站根目录 `security.txt` 和 `/.well-known/security.txt`；即便用户配置了 `ignored_static = ["security.txt", ".well-known/**"]` **也无法拦截**（Zola 复制主题 `static/` 时不传 `ignore_globset`）。发布到用户域名下的 `security.txt` 其 `Canonical` 指向 `taophilosophy.github.io/zola-sep/...`，不满足 RFC 9116 §2.5.2 的信任条件，且会把用户站漏洞报告误导给主题作者。
- **壳仓 `Canonical` 与检索 URL 错配 + Contact/Policy 指错仓库 + Expires 超出建议窗口**（中等严重度）：壳仓 `/.well-known/security.txt` 修复为可达后，文件内 `Canonical` 却只写 `.../security.txt`，按 RFC 9116 §2.5.2 从 `/.well-known/security.txt` 获取的研究者“SHOULD NOT trust”该文件。壳仓 `Contact`/`Policy` 指向 `thorndike-history-of-magic`（一个 Rust 工具/内容仓），而该仓 `SECURITY.md` 明确声明其范围是 `thorndike-core`/`sep-core` 源码而非网站；壳仓自身已有 `SECURITY.md`（明确覆盖部署壳与 Pages 部署链）且私密漏洞报告入口 `taophilosophy/taophilosophy.github.io/security/advisories/new` 实测返回 200。

---

## 二、严重度与影响范围汇总

| 编号 | 问题 | 严重度 | 影响范围 | 证据锚点 |
| --- | --- | --- | --- | --- |
| F-1 | `upload-pages-artifact` 默认 `include-hidden-files: false` 排除 `.well-known`，导致标准 RFC 9116 位置 404 | **高**（RFC 9116 §3 MUST 位置不可用） | 壳仓 `taophilosophy.github.io` 全站；主题演示站子路径 | 壳仓 `deploy.yml:260-263`；主题 `pages.yml:85-88`、`deploy-pages.yml:265-268`；真实 artifact 内 tar 无点条目 |
| F-2 | 错误结论“GitHub Pages 不发布点目录”写入 workflow 注释与 smoke 测试注释，掩盖根因并引导错误绕过 | **中**（流程性根因） | 两仓维护者与后续审计 | 壳仓 `deploy.yml:234-236`；主题 `tests/deploy-smoke.toml:100-101` |
| F-3 | 主题 `static/security.txt` 与 `static/.well-known/security.txt` 硬编码主题作者联系方式并随主题复制进所有使用者站点，且 `ignored_static` 无法拦截主题 static | **高**（跨站信任错配、报告误投） | 所有使用 `zola-sep` 主题且未手动完整覆盖两份文件的使用者站点 | `static/security.txt`、`static/.well-known/security.txt`；Zola `components/site/src/lib.rs:664-680`；临时使用者站点实测 |
| F-4 | 双路径并列时 `Canonical` 仅列 `/security.txt`，从 `/.well-known/security.txt` 获取时违反 RFC 9116 §2.5.2 Canonical 匹配建议（触发 SHOULD NOT be trusted） | **中** | 两站修复 `/.well-known/` 可达后若沿用现 `Canonical` 写法立即触发 | RFC 9116 §2.5.2；现 `security.txt` 全文 |
| F-5 | 壳仓 `Contact`/`Policy` 指向 `thorndike-history-of-magic`（其 `SECURITY.md` 范围是 Rust 内核而非网站），而非壳仓自身的 `SECURITY.md` 与 advisories | **中**（报告路由错误） | `https://taophilosophy.github.io/security.txt` | 壳仓 `deploy.yml:228,232`；两仓 `SECURITY.md` 原文对比；URL 200 实测 |
| F-6 | `Expires: 2027-12-31T00:00:00.000Z` 距当前（2026-12-30）约 365.8 天（365 天 20 小时），超过 RFC 9116 §2.5.5 “less than a year” 的 RECOMMENDED 上限；硬编码日期不会自动滚动续期 | **低-中**（RECOMMENDED 偏离 + 陈旧化风险） | 两站现有 `security.txt` | RFC 9116 §2.5.5、§5.3 |
| F-7 | 本地 smoke 只测 `/security.txt` 不测 `/.well-known/security.txt`，且 smoke 在打包前对本地 `public/` 检查，无法捕获 tar 阶段丢文件 | **中**（回归防线盲区） | 主题演示站 CI | `tests/deploy-smoke.toml:103`；`sitecmd.rs:306-322`（`check_smoke(public, ...)`） |

---

## 三、线上实时复核与一手事实确认

### 3.1 线上 HTTP 复核（curl 实测，2026-12-30 约 04:00 UTC）

| URL | 状态码 | `Server` | `Content-Type` | `Last-Modified` | 正文要点 |
| --- | --- | --- | --- | --- | --- |
| `https://taophilosophy.github.io/security.txt` | 200 | `GitHub.com` | `text/plain; charset=utf-8` | `Tue, 29 Dec 2026 23:52:24 GMT` | 390 字节；`Canonical: https://taophilosophy.github.io/security.txt`；Contact/Policy 指向 `thorndike-history-of-magic` |
| `https://taophilosophy.github.io/.well-known/security.txt` | 404 | `GitHub.com` | `text/html; charset=utf-8` | — | 站点自定义 404 页（`title` 为 404） |
| `https://taophilosophy.github.io/zola-sep/security.txt` | 200 | `GitHub.com` | `text/plain; charset=utf-8` | `Wed, 30 Dec 2026 01:36:42 GMT` | 366 字节；`Canonical: https://taophilosophy.github.io/zola-sep/security.txt` |
| `https://taophilosophy.github.io/zola-sep/.well-known/security.txt` | 404 | `GitHub.com` | `text/html; charset=utf-8` | — | 演示站 404 页 |

所有线上响应均带 `Server: GitHub.com`（未走第三方 CDN 代理），404 页面带有对应站点自身的 404 HTML（说明 Pages CDN 正常路由并返回了该站点部署包中不存在该文件时的站点级 404 回退），而不是边缘网络拦截页。

### 3.2 线上部署版本与 artifact 一一对应

- `curl -s https://taophilosophy.github.io/build-info.json`：
  `{"sha":"0221f21ba94496ef11300a31ba861a9687a16f60","docs":"7572be0a7e3472b7e6615755faaa6bf07475aaa4","theme":"8161a484715a23354b4a40059f83164cdecceb05"}`
- `curl -s https://taophilosophy.github.io/zola-sep/build-info.json`：
  `{"sha":"e65d68da9660b37b62de982fc57ef5b7484ad295","ref":"main","event":"workflow_run"}` —— 正好等于本次审计的主题 HEAD `e65d68d`。
- 壳仓最近未过期 `github-pages` artifact：`id=18195430883`，zip `size_in_bytes=371,412,838`，创建于 `2026-12-29T23:51:49Z`（与线上 `security.txt` 的 `Last-Modified 23:52:24` 吻合）。
- 演示站最近 `github-pages` artifact：`id=18200613528`，zip `size_in_bytes=10,994,792`，创建于 `2026-12-30T01:36:24Z`（与线上演示站 `security.txt` 的 `Last-Modified 01:36:42` 吻合）。

---

## 四、问题 1：Zola 0.23.6 是否复制 `static/.well-known/security.txt`？

### 4.1 源码证据：用的是 `walkdir`，不是 `ignore` crate

源码位置：`C:/Users/ykla/AppData/Local/Temp/sep-audit-20261230/upstream/zola-0.23.6`（`zola-main` 对应行代码一致）。

1. `Cargo.toml:119` 声明 `walkdir = "2"`；`components/utils/Cargo.toml:17` 依赖 `walkdir`。静态目录复制代码不依赖 `ignore` crate，也没有 `WalkBuilder`。
2. 入口 `components/site/src/lib.rs:662-683`（`copy_static_directories`）：

```rust
pub fn copy_static_directories(&self) -> Result<()> {
    // The user files will overwrite the theme files
    if let Some(ref theme) = self.config.theme {
        copy_directory(
            &self.base_path.join("themes").join(theme).join("static"),
            &self.output_path,
            false,
            None,                       // 第 669 行：主题 static 固定传 None 作 ignore_globset！
        )?;
    }
    // We're fine with missing static folders
    if self.static_path.exists() {
        copy_directory(
            &self.static_path,
            &self.output_path,
            self.config.hard_link_static,
            self.config.ignored_static_globset.as_ref(), // 第 678 行：只有站点自身 static 应用 ignored_static
        )?;
    }
    Ok(())
}
```

3. 底层遍历 `components/utils/src/fs.rs:107-140`（`copy_directory`）：

```rust
pub fn copy_directory(
    src: &Path, dest: &Path, hard_link: bool,
    ignore_globset: Option<&GlobSet>,
) -> Result<()> {
    for entry in
        WalkDir::new(src).follow_links(true).into_iter().filter_map(std::result::Result::ok)
    {
        let relative_path = entry.path().strip_prefix(src).unwrap();
        if let Some(gs) = ignore_globset
            && gs.is_match(relative_path)
        { continue; }
        // 目录则创建、文件则 copy_file，没有任何 file_name.starts_with('.') 过滤
```

`walkdir::WalkDir` 默认不跳过隐藏文件或点目录（与 Unix 工具 `find` 一致）；此处既未设置 `filter_entry`，也未检查前导点。因此 Zola 的静态复制阶段对点目录完全透明。唯一可能影响复制的是用户 `ignored_static` 配置中的 glob（且只作用于站点 `static/`，不作用于主题 `static/`）。

### 4.2 最小站点实验（实测输出）

命令参数名已通过 `zola build --help` 确认：`-o, --output-dir <OUTPUT_DIR>`（zola 0.23.6 全局根目录参数是 `zola --root <dir> build`，`zola build` 子命令自身无 `--root`）。

实验目录：`$WORK/minizola`，包含：
- `static/.well-known/security.txt`
- `static/.hidden`（点文件）
- `static/.hidden-dir/inside.txt`（点目录内普通文件）
- `static/normal.txt`、`static/normal-sub.txt`
- `content/.well-known/test.txt`、`content/.dotfile`、`content/normal-raw.txt`
- `content/hello.md`

执行 `zola build --output-dir $WORK/minizola-out`，输出目录全量文件（`find .`）：

```text
.
./.hidden
./.hidden-dir
./.hidden-dir/inside.txt
./.well-known
./.well-known/security.txt
./404.html
./hello
./hello/index.html
./index.html
./normal-sub.txt
./normal.txt
./robots.txt
./sitemap.xml
```

结论：
- `static/` 下的 `.well-known/security.txt`、`.hidden`、`.hidden-dir/inside.txt` **全部被复制**。
- `content/` 下的非 `.md` 文件（`test.txt`、`.dotfile`、`normal-raw.txt`）**均未出现在输出中**。源码依据：`components/site/src/lib.rs:236-239`：

  ```rust
  // skip hidden files and non md files
  if !path.is_dir() && (!file_name.ends_with(".md") || file_name.starts_with('.')) {
      continue;
  }
  ```

  即 `content/` 是 Markdown 页面源，不是原始静态文件分发目录；把文件放进 `content/.well-known/` 无法发布原始 `.txt`。

### 4.3 `content/` + `aliases` / `redirect_to` 能否替代静态文件生成？不能

- 页面渲染输出固定为 `<path>/index.html`（`components/site/src/queue.rs:321-325`）。
- Zola `aliases` 调用的 `render_alias`（`components/site/src/queue.rs:312-319`）逻辑为：`if !from.ends_with(".html") { path.push("index.html"); }`。若设置 `aliases = ["/.well-known/security.txt"]`，生成的是 `public/.well-known/security.txt/index.html`（目录+HTML 文件），URL 变成 `/.well-known/security.txt/` 且 `Content-Type` 为 `text/html`，违反 RFC 9116 §3 的路径与 `text/plain` 要求。
- 内置跳转模板 `components/templates/src/builtins/internal/alias.html` 输出的是 `<script>window.location.replace(...)</script>` 与 `<meta http-equiv="refresh">`，**不是 HTTP 301/302 响应**，也不满足 RFC 9116 §3 对 RFC 7231 重定向的描述。而 GitHub Pages 静态托管不支持自定义 HTTP 响应头与任意 301 规则（壳仓 `SECURITY.md`“已知非漏洞”亦明确记载 Pages 不支持自定义响应头）。

**因此，Zola 内建能力中用于发布精确路径 `/.well-known/security.txt`（`text/plain`）的正统方式就是站点 `static/.well-known/security.txt` 原样复制，或在 `zola build` 之后、artifact 打包之前向 `public/.well-known/security.txt` 写入文件。**

### 4.4 主题全新构建实测与 `ignored_static` 穿透验证

- 将主题 `zola.toml`、`theme.toml`、`content`、`templates`、`static` 复制到 `$WORK/theme-fresh` 后运行 `zola build -o $WORK/theme-fresh-out`（4.6s 完成，26 页 10 节）：
  - 输出存在 `security.txt`（366 字节）**和** `.well-known/security.txt`（366 字节）。
  - 输出内全部点开头条目仅为 `.` 和 `./.well-known`（无其他隐藏垃圾文件）。
- 模拟第三方用户站点 `zola.toml`（`theme = "zola-sep"`，`base_url = "https://user.github.io/"`），主题放在 `themes/zola-sep`，用户未提供 `static/security.txt`：
  - 清空输出后全新构建，用户站 `security.txt` 与 `.well-known/security.txt` 内容均为 **主题演示站的联系方式与 Canonical**。
  - 用户追加 `ignored_static = ["security.txt", ".well-known/**"]` 后重新构建，这两个文件 **依然照常生成**（因为 `components/site/src/lib.rs:669` 对主题 static 传 `None` 忽略 globset）。
  - 用户自己创建 `static/security.txt` 后：根 `security.txt` 被用户文件覆盖（符合 `lib.rs:663` 注释“The user files will overwrite the theme files”），但 **`.well-known/security.txt` 仍是主题作者的文件**——形成两份内容互相打架的 `security.txt`！

---

## 五、问题 2：`actions/upload-pages-artifact` 打包规则（源码级）

审计对象：`C:/Users/ykla/AppData/Local/Temp/sep-audit-20261230/themes-src/upload-pages-artifact`，commit `184611a9`（两站 workflow 中 SHA 钉版正是这个 commit）。

### 5.1 输入默认值（`action.yml:17-20`）

```yaml
  include-hidden-files:
    description: "Include hidden files and directories (those starting with a dot) in the artifact. Excludes .git and .github regardless."
    required: false
    default: "false"
```

### 5.2 tar 打包命令（`action.yml`）

- Linux（第 30-40 行，runner 生产部署使用的分支）：

```sh
tar \
  --dereference --hard-dereference \
  --directory "$INPUT_PATH" \
  -cvf "$RUNNER_TEMP/artifact.tar" \
  --exclude=.git \
  --exclude=.github \
  ${{ inputs.include-hidden-files != 'true' && '--exclude=.[^/]*' || '' }} \
  .
```

- macOS（第 51-58 行，`gtar`）与 Windows（第 69-77 行，`--force-local`）使用完全相同的三个 `--exclude` 表达式。
- 关键点：
  1. 默认 `include-hidden-files` 为 `"false"`，`include-hidden-files != 'true'` 成立，展开为 `--exclude=.[^/]*`。该模式匹配所有以 `.` 开头且第二个字符不是 `/` 的名称；在归档 `./` 前缀下，`./.well-known` 的整个目录分支（目录项本身被排除后其下所有文件一并被排除）都会被剔除。
  2. `--exclude=.git` 和 `--exclude=.github` 是 **无条件排除**，即使设 `include-hidden-files: true` 也不会把 `.git` 或 `.github` 放进 Pages 包。
  3. 产物经过 `actions/upload-artifact`（`action.yml:82-89`）再次打成 zip：外层 zip 内只有一个文件 `artifact.tar`。所以本地直接 `unzip -l` 只能看到 `artifact.tar`，必须解开内层 tar 才能看到站点文件。

### 5.3 历史动因（为什么默认排除点文件）

- `actions/upload-pages-artifact` **v4.0.0** release note（官方 GitHub API 获取）明确写明：
  “Potentially breaking change: hidden files (specifically dotfiles) will not be included in the artifact … by @tsusdere in PR #102”。
- PR #102（`merged_at: 2024-09-11`，标题 “ignore all hidden files when creating zip”）作者说明动因：与 `upload-artifact` 对齐，避免把构建目录里的敏感隐藏文件（如 `.env`、本地密钥文件等）意外打进 tar 发布出去。
- 官方 README 与 Marketplace 页面（`README.md:51`）均公开文档化 `include-hidden-files` 参数及默认值 `false`。
- 主流 SSG 官方文档已按此给出标准解法：例如 **SvelteKit 官方 `adapter-static` 文档**（`documentation/docs/25-build-and-deploy/50-adapter-static.md:178-183`）的 Pages workflow 示例直接写着：

  ```yaml
        uses: actions/upload-pages-artifact@v5
        with:
          path: 'build/'
          # keep dotfiles such as `static/.well-known`
          include-hidden-files: true
  ```

### 5.4 本地 tar 行为验证

在 `$WORK/minizola-out`（已确认含 `.well-known/`、`.hidden`、`.hidden-dir/`）上执行与 action 一致的参数（本机为 bsdtar，补 `--force-local`）：

```sh
tar --force-local -C "$W/minizola-out" --exclude=.git --exclude=.github '--exclude=.[^/]*' -cf artifact-sim.tar .
```

所得归档列表只有 `./`、`./404.html`、`./hello/`、`./hello/index.html`、`./index.html`、`./normal-sub.txt`、`./normal.txt`、`./robots.txt`、`./sitemap.xml` —— `.well-known` 与所有点文件全部消失，与线上 artifact 表现完全一致。

---

## 六、问题 3：真实线上 `github-pages` artifact 内部核查

由于本机无 `unzip` 且 bsdtar 不支持该 zip，采用 Python 标准库 `zipfile` + `tarfile` 直接读取嵌套归档（`zip.open('artifact.tar')` 流式扫描内层 tar，无需解压全部内容）。脚本与产物保存在 `$WORK/artifacts/`。

| 站点 | Artifact ID | 内层 `artifact.tar` 成员总数 | 含 `security.txt` 的成员 | 含 `well-known` 的成员 | 真实点开头路径成员数 |
| --- | --- | --- | --- | --- | --- |
| 壳仓 | `18195430883` | 21,148 | `['./security.txt']`（390 字节） | `[]` | **0** |
| 演示站 | `18200613528` | 376 | `['./security.txt']` | `[]` | **0** |

（注：核查时点路径使用正确过滤，排除了 tar 根目录项 `.` 与 `./` 的误判。）

内层 tar 中 `./security.txt` 的正文逐字节提取如下：

壳仓（390 字节，与线上 `/security.txt` 逐字一致）：
```text
# 站点安全报告入口（RFC 9116）。安全策略正文见书籍仓 SECURITY.md。
Contact: https://github.com/taophilosophy/thorndike-history-of-magic/security/advisories/new
Expires: 2027-12-31T00:00:00.000Z
Preferred-Languages: zh, en
Canonical: https://taophilosophy.github.io/security.txt
Policy: https://github.com/taophilosophy/thorndike-history-of-magic/blob/main/SECURITY.md
```

演示站（366 字节，与线上 `/zola-sep/security.txt` 逐字一致）：
```text
# 演示站安全报告入口（RFC 9116）。安全策略正文见主题仓 SECURITY.md。
Contact: https://github.com/taophilosophy/zola-sep/security/advisories/new
Expires: 2027-12-31T00:00:00.000Z
Preferred-Languages: zh, en
Canonical: https://taophilosophy.github.io/zola-sep/security.txt
Policy: https://github.com/taophilosophy/zola-sep/blob/main/SECURITY.md
```

**定责结论**：`.well-known/security.txt` 丢失发生在 **`actions/upload-pages-artifact` 的 tar 打包环节**（由 `--exclude=.[^/]*` 主动剔除），不是 Zola 复制阶段丢失，也不是 `deploy-pages` 解压阶段或 Pages CDN 拒绝发布。因为 tar 中连其他正常生成的非点文件（如 `build-info.json`、HTML/CSS/字体）都完整存在（21,148 / 376 个成员），唯独所有点开头条目被精确清零，这是 `--exclude` 过滤器独一无二的指纹。

---

## 七、问题 4：GitHub Pages 平台能力实测与既往结论纠偏

### 7.1 实测 4 个部署在 GitHub Pages 上的真实 `/.well-known/security.txt`

先确认平台归属：所有下列响应均直接由 GitHub Pages 边缘服务返回（响应头 `Server: GitHub.com` 且带 `X-GitHub-Request-Id`），并通过 GitHub REST API `repos/{repo}/pages` 核查了 Pages 站点配置。

| # | 请求 URL（全部直接 `200 OK`） | 响应头关键值 | GitHub Pages API 元数据 | 正文合规性抽查 |
| --- | --- | --- | --- | --- |
| 1 | `https://antoniopaya22.github.io/.well-known/security.txt` | `Server: GitHub.com`<br>`Content-Type: text/plain; charset=utf-8` | 仓库 `antoniopaya22/antoniopaya22.github.io`；**`build_type: "workflow"`**（GitHub Actions 部署）；workflow 使用 `actions/deploy-pages@v5`（手动 tar + `upload-artifact` 绕过了默认排除） | `Canonical: https://antoniopaya22.github.io/.well-known/security.txt`（自指匹配）；`Expires: 2027-10-13T00:00:00.000Z` |
| 2 | `https://montrealai.github.io/.well-known/security.txt` | `Server: GitHub.com`<br>`Content-Type: text/plain; charset=utf-8` | 仓库 `MontrealAI/MontrealAI.github.io`；`build_type: "legacy"`；仓库根目录有 `.nojekyll`（跳过 Jekyll 处理直接发布分支） | `Contact: mailto:info@montreal.ai`；`Canonical` 自指匹配；`Expires: 2027-08-04T00:00:00Z` |
| 3 | `https://waluigibsod.github.io/.well-known/security.txt` | `Server: GitHub.com`<br>`Content-Type: text/plain; charset=utf-8` | 仓库 `WaluigiBSOD/waluigibsod.github.io`；`build_type: "legacy"`；有 `.nojekyll` | 含 Contact、Preferred-Languages、Canonical 等字段 |
| 4 | `https://ikkun1913.github.io/.well-known/security.txt` | `Server: GitHub.com`<br>`Content-Type: text/plain; charset=utf-8` | 仓库 `Ikkun1913/Ikkun1913.github.io`；`build_type: "legacy"`（无 `.nojekyll`） | `Canonical` 同时列出 `https://ikkun1913.github.io/.well-known/security.txt` 与自定义域名 `https://ikkun19.f5.si/.well-known/security.txt` 两条（多 Canonical 真实用例） |

其中第 1 个案例（`build_type: "workflow"` + `deploy-pages@v5`）直接证明：**只要 `artifact.tar` 里有 `.well-known/security.txt`，GitHub Actions 模式的 Pages 部署链路（`deploy-pages` → Pages 存储/CDN）就会原样发布并以 `200 text/plain` 返回，没有任何 CDN 层点目录拦截。** 第 2、3 个 `.nojekyll` 案例同样证明 Pages CDN 对点路径无特殊屏蔽。

### 7.2 为什么“Pages 不发布点目录”的误解会广泛流传（概念精确区分）

“GitHub Pages 不发布点目录”是把三个不同层面的机制混为一谈：

1. **Legacy 分支模式下的 Jekyll 构建过滤（真实存在，但与 Actions Pages 无关）**：
   GitHub Pages 若采用 `build_type: legacy` 从分支发布且未放置 `.nojekyll`，默认走 Jekyll 构建。Jekyll 默认不处理/不输出以 `.`、`_`、`#` 开头或 `~` 结尾的文件目录（GitHub 社区讨论 #22592 及 Jekyll 官方文档均说明此行为，解法是根目录放空文件 `.nojekyll` 或在 `_config.yml` 加 `include: [.well-known]`）。
   **但两站均使用 `actions/upload-pages-artifact` + `actions/deploy-pages`（`build_type: workflow`），部署链路根本不经过 Jekyll。** 在 `public/` 里放 `.nojekyll` 既不必要，而且在默认 tar 规则下 `.nojekyll` 自己（以点开头的文件）也会被 `--exclude=.[^/]*` 删掉！
2. **`upload-pages-artifact` 上传打包过滤（本次真凶）**：v4+ 默认 `include-hidden-files: false` 剔除点文件，这是 GitHub Actions 上传动作的安全默认，不是 Pages 托管平台的发布限制。
3. **Pages CDN 服务能力（完全支持）**：RFC 8615（Well-Known URIs）与 RFC 9116 的标准路径就是 `/.well-known/`，GitHub Pages 长期承载 ACME `/.well-known/acme-challenge/` 证书校验、Bluesky `/.well-known/atproto-did` 以及上表中的 `security.txt`；Pages CDN 不会拦截点目录。

**精确纠正表述**：不是“Pages CDN 拒绝提供点目录”，也不是“Zola 跳过隐藏目录”，而是 **“`actions/upload-pages-artifact` 在默认配置下于打包 tar 阶段排除了所有以点开头的文件和目录（含 `.well-known`），导致文件从未进入 Pages 部署包”**。

---

## 八、问题 5：RFC 9116 合规逐字段与职责审计

RFC 原文来源：`https://www.rfc-editor.org/rfc/rfc9116.txt`（已下载至 `$WORK/rfc9116.txt` 逐行核对），`Expires` 日期格式引用 `https://www.rfc-editor.org/rfc/rfc3339.txt`。

先校正题述中两处章节号（以 RFC 9116 原文目录与正文为准）：
- `Expires` 字段定义在 **§2.5.5**（§2.3 是 Digital Signature；§2.4 是 Extensibility）。
- 文件位置与 `/security.txt` 历史路径规则在 **§3 “Location of the security.txt File”**（不是 §5.1；§5.1 是 Security Considerations 下的 “Compromised Files and Incident Response”）。

### 8.1 格式与传输层要求

| RFC 条款 | 原文要求（摘要/引文） | 两站现状审计 |
| --- | --- | --- |
| §3 位置 | “organizations MUST place the security.txt file under the `/.well-known/` path … as per [RFC8615]”。历史兼容：“a security.txt file might be placed at the top-level path or redirect … to the security.txt file under the `/.well-known/` path. **If a security.txt file is present in both locations, the one in the `/.well-known/` path MUST be used.**” | 标准位置 `/.well-known/security.txt` 当前 **404（MUST 级不合规）**。根路径 `/security.txt` 作为 legacy 位置本身允许，但不能替代 `/.well-known/`。 |
| §3 Content-Type 与编码 | “It MUST have a Content-Type of `text/plain` with the default charset parameter set to `utf-8`”；§4 必须 UTF-8 Net-Unicode | 线上 `/security.txt` 实测 `Content-Type: text/plain; charset=utf-8`，UTF-8 编码，**合规**。 |
| §2.2 行尾 | CRLF 或 LF 均可 | 文件使用 LF，**合规**。 |
| §2.5 / §4 ABNF 字段重复 | `Contact` 必须至少 1 个、可多个；`Expires` 必须恰好 1 个；`Preferred-Languages` 最多 1 个；`Canonical`、`Policy` 等可选字段在 `*line` 中允许出现（`can-field` 无排他限制），§2.5.2 官方示例即列出两行 `Canonical`。 | 两站文件均只有 1 个 `Expires`、1 个 `Preferred-Languages`、1 个 `Contact`、1 个 `Canonical`、1 个 `Policy`；字段顺序符合 ABNF `unsigned` 产生式（`Contact` 在 `Expires` 前，`Preferred-Languages` 后的字段落在 `*line` 内）。**ABNF 结构合规**。 |
| §2.5.2 / §2.5.3 / §2.5.7 URI 规则 | `Contact` 值必须是 RFC 3986 URI（邮箱用 `mailto:`、电话用 `tel:`、网页 `https://`）；web URI 的 `Canonical`、`Contact`、`Policy` MUST 以 `https://` 开头。 | 两站 Contact/Policy/Canonical 均为合法 `https://` URI。四个 GitHub URL（两个 advisories/new 与两个 SECURITY.md blob）实测 HTTP 状态均为 **200**。未提供 `mailto:` 不算违规（https 网页报告入口合规且 200）。 |
| `Expires` 格式（§2.5.5 + RFC 3339 §5.6） | §2.5.5 要求遵循 RFC 3339；RFC 3339 §5.6 ABNF：<br>`date-time = full-date "T" full-time`<br>`full-time = partial-time time-offset`<br>`partial-time = time-hour ":" time-minute ":" time-second [time-secfrac]`<br>`time-secfrac = "." 1*DIGIT`<br>`time-offset = "Z" / time-numoffset` | **`.000Z` 完全合规**。`time-secfrac` 是 `"." 1*DIGIT`，允许任意位小数（`.000` 合法）；RFC 5234 下双引号字面量默认大小写不敏感（RFC 9116 自己示例还写了小写 `z`：`2021-12-31T18:37:07z`）。毫秒 `.000` 不违反 RFC 9116 ABNF。 |

### 8.2 `Expires` 时长问题（RFC 9116 §2.5.5 与 §5.3）

§2.5.5 原文：
> “It is RECOMMENDED that the value of this field be less than a year into the future to avoid staleness.”

- 精确措辞是 **“less than a year into the future”（距今小于一年）**，级别为 **RECOMMENDED**（不是 MUST NOT，也不是“SHOULD NOT be more than a year”的字面表述）。
- 当前时间 `2026-12-30T04:00Z` 到 `2027-12-31T00:00:00.000Z` 相隔 **365 天 20 小时（约 365.83 天，超过一年窗口）**，确实略超 `< 1 year` 的 RECOMMENDED 建议。这不是 MUST 级违规，但既然写动态生成，就没有理由踩线。
- 更大的实际风险是 **硬编码过期时间 + §5.3 陈旧条款**。§5.3 原文：
  > “Not having a `security.txt` file may be preferable to having stale information in this file. Organizations must use the `Expires` field (see Section 2.5.5) to indicate to researchers when the data in the file is no longer valid.”
  固定写死 `2027-12-31` 意味着到期后文件立即变成无效数据且不会自动续期。壳仓 `deploy.yml` 在定时档若上游子模块无变化会跳过 build（`changes_made == 'false'`），不能指望它每天自然刷新 `Expires`。建议在生成时动态计算 `Expires = 构建时间 + 180 天`（远小于一年，且能容忍长时间无提交的静默期），并设到期前告警。

### 8.3 `Canonical` 与双路径并存问题（RFC 9116 §2.5.2 与 §3）

§2.5.2 原文关键段：
> “If this field appears within a `security.txt` file and the URI used to retrieve that file is not listed within any canonical fields, then the contents of the file **SHOULD NOT be trusted**.”
> 且官方示例同时列出两条 `Canonical`（`https://www.example.com/.well-known/security.txt` 与 `https://someserver.example.com/.well-known/security.txt`），证明 **RFC 允许出现多个 `Canonical` 字段**。

由此得出当前配置与修复后配置的精确判定：
1. **现状**：只有 `/security.txt` 可达，其 `Canonical` 等于自身 URL，单看这一路径自洽。但标准位置 `/.well-known/security.txt` 404，RFC §3 MUST 不达标。
2. **陷阱**：若仅给 `upload-pages-artifact` 加上 `include-hidden-files: true`，让现有文件原样在 `/.well-known/security.txt` 和 `/security.txt` 同时 200：
   - 两份文件都写着 `Canonical: https://.../security.txt`（或演示站的 `/zola-sep/security.txt`）。
   - 从标准位置 `/.well-known/security.txt` 检索时，检索 URL **没有出现在 `Canonical` 列表里**，触发 §2.5.2 的 **SHOULD NOT be trusted**。安全扫描器与 RFC 校验工具会据此判定文件不可信。
3. **合规的双路径写法**（若决定保留 `/security.txt` 作 legacy 兼容）：
   两个路径返回完全相同的 `text/plain` 内容，文件内列出 **两条 `Canonical`**：
   ```text
   Canonical: https://taophilosophy.github.io/.well-known/security.txt
   Canonical: https://taophilosophy.github.io/security.txt
   ```
   这样无论从哪个 URL 获取，检索 URI 都在 `Canonical` 列表中，不触发“SHOULD NOT be trusted”；而遵循 §3 规则的客户端会优先采用 `/.well-known/security.txt` 的语义地位。
4. **更纯粹的标准优先方案**（推荐壳仓采用）：只发布 `/.well-known/security.txt`（或让 `/security.txt` 作为同内容副本保留但 Canonical 同样双列）。若追求极简与零歧义，**仅发布 `/.well-known/security.txt` 并以它为唯一 `Canonical`** 最干净，成本仅为老书签/老工具若硬编码 `/security.txt` 会 404（RFC 9116 2021 年发布至今已逾 5 年，`/.well-known/` 早已是强制标准位置）。鉴于 `/security.txt` 已上线数日且有 smoke 测试依赖，过渡期建议“双路径同内容 + 双 Canonical”或“双路径同内容 + Canonical 首条标准路径、次条根路径”，并在 smoke 中锁定两条路径。

### 8.4 域范围（Scope）与子路径演示站的特殊问题（RFC 9116 §3、§3.1、§5.6）

- §3.1：“A `security.txt` file **MUST only apply to the domain or IP address in the URI used to retrieve it**, not to any of its subdomains or parent domains.”
- §5.6 Multi-User Environments：“Organizations should reserve the `security.txt` namespace at the root to ensure no third party can create a page with the `security.txt` AND `/.well-known/security.txt` names.”

对两站架构的直接推论：
1. `https://taophilosophy.github.io/`（用户 Pages 根域，由壳仓部署）和 `https://taophilosophy.github.io/zola-sep/`（项目 Pages 子路径，由主题演示 workflow 部署）**共享同一个 origin（`taophilosophy.github.io`）**。
2. RFC 8615 的 `/.well-known/security.txt` 是 **origin 根级路径**。壳仓拥有根 `/.well-known/security.txt` 与根 `/security.txt` 是完全正当且唯一的标准归属。壳仓文件中 `security.txt` 按 §3.1 只对 `taophilosophy.github.io` 域负责（同时可涵盖其下产品/服务）。
3. 演示站的 `/zola-sep/.well-known/security.txt` 或 `/zola-sep/security.txt` **不是 RFC 8615 定义的 origin well-known 位置**。为一个子路径单独发布 `Canonical` 指向子路径的 `security.txt`，在严格 RFC 语义下地位模糊；而且一旦根域 `/.well-known/security.txt` 由壳仓正确发布，整个 `taophilosophy.github.io` 域（含 `/zola-sep/` 演示页）的漏洞报告入口已由根文件统一声明。
4. 演示站如果出于测试/独立仓库策略目的仍要保留一份 `security.txt`，必须：
   - 不能放进主题通用 `static/` 影响所有用户；
   - `Canonical` 必须与其真实可达 URL 完全一致（不能 `/.well-known/` 404 却只写根路径）；
   - 明确它只是演示站自身的辅助文件，权威域级 `/.well-known/security.txt` 归壳仓所有。
   **更干净的建议是：演示站不再单独发布站点级 `security.txt`（主题代码漏洞报告走 GitHub 原生的 `zola-sep/SECURITY.md` 与 Security Advisories，GitHub 仓库 Security 标签页已原生展示）；若保留演示站 `security.txt` 仅为验证流水线，则按站点自身 base_url 生成匹配 Canonical，或仅在本地构建产物 smoke 中验证生成逻辑。**

### 8.5 `Contact` / `Policy` 职责归属审计

1. **壳站（`taophilosophy.github.io`）**：
   - 当前指向 `https://github.com/taophilosophy/thorndike-history-of-magic/security/advisories/new` 与 `.../blob/main/SECURITY.md`。
   - 核查 `thorndike-history-of-magic/SECURITY.md` 原文：支持范围与报告对象写的是“受影响的组件（`thorndike-core`／`sep-core` 源码、GitHub Actions 工作流或依赖）”、“Rust 工具链”，是 **Rust 工具/内容内核仓的安全策略**，不是网站部署壳策略。
   - 核查壳仓自身 `SECURITY.md`：开篇明确“本仓是 SEP-CN 阅读站的部署壳……部署与质量工作流、站点配置”，且包含网站信任边界、CI 权限、Pages 部署链说明；其 `security/advisories/new` 实测 **200**（已开启私密漏洞报告）。
   - **结论**：壳站 `Contact` 应改为 `https://github.com/taophilosophy/taophilosophy.github.io/security/advisories/new`，`Policy` 应改为 `https://github.com/taophilosophy/taophilosophy.github.io/blob/main/SECURITY.md`（二者均实测 200，且归属一致）。原 `thorndike-history-of-magic` 入口可作为补充（若确实希望内容数据问题也路由过去），但主 `Contact` 与 `Policy` 必须与站点资产所有者一致。若希望引导未登录 GitHub 的研究者，可补充 `mailto:` 安全邮箱（当前未提供公开安全邮箱，不应编造）。

2. **主题演示站（`zola-sep`）**：
   - 文件里的 `Contact`/`Policy` 指向 `taophilosophy/zola-sep`（主题代码仓）本身与主题代码职责一致；**问题不在于它指向了 zola-sep 仓库，而在于这份写着“演示站”的文件被放进主题 `static/` 分发给了全世界所有主题使用者**。
   - 主题 `SECURITY.md` 明确支持 3.x/2.x 主题版本的安全报告，与网站页面漏洞报告是两回事。主题把这份文件硬编码进 `static/` 属于 **把“主题仓自身的安全入口”误当成“任意使用者的站点安全入口”**。

3. **主题 `static/` 污染使用者的危害总结（已在第四节实测复现）**：
   - 使用者未覆盖时：使用者域名发布主题作者的 `Contact`/`Policy`/`Canonical`。
   - 使用者只覆盖 `static/security.txt` 时：根路径是用户的，`/.well-known/security.txt` 仍是主题作者的，且根文件内容若 `Canonical` 只写自己，访问 `/.well-known/` 还拿到主题作者的 Canonical，彻底混乱。
   - 用户用 `ignored_static` 无法屏蔽主题 static（Zola `lib.rs:669` 传 `None`）。
   - 同时 `sitecmd.rs:238` 的 `purge_build_only_assets` 只清理 `toc.*.json`/`sidebar*.json`，不会清理 `security.txt`，因此 `sepctl site build` 也不会帮忙移除主题带来的这两个文件。

---

## 九、根因链路图（文字版）

### 9.1 当前线上真实链路（404 成因）

```text
主题仓 static/.well-known/security.txt (commit fa12175 引入)
  + static/security.txt (commit 8161a48 引入，Canonical 写根路径)
  │  [Zola 0.23.6 copy_static_directories: WalkDir 不滤点目录 —— 正常复制]
  ▼
构建机 public/.well-known/security.txt   ✅ 存在于构建产物目录
构建机 public/security.txt               ✅ 存在于构建产物目录（主题 static 自带或壳仓 deploy.yml 再写一次）
  │
  │  [壳仓 deploy.yml:225-238 与主题 pages.yml:85-88 / deploy-pages.yml:265-268
  │    调用 upload-pages-artifact@184611a9 (v5)，未传 include-hidden-files]
  │  参数默认 include-hidden-files = "false" (action.yml:17-20)
  │  tar 命令追加 --exclude=.[^/]* (action.yml:39)
  ▼
外层 zip → 内层 artifact.tar
  ├─ ./security.txt                      ✅ 被打进 tar（非点文件）
  ├─ ./build-info.json 等 21k/376 个文件   ✅ 正常打进 tar
  └─ ./.well-known/ 及全部点文件           ❌ 在 tar 打包瞬间被 --exclude 整枝剔除
  │  [actions/upload-artifact 打 zip；actions/deploy-pages@v5 下载并原样部署该 tar]
  ▼
GitHub Pages 存储与 CDN（实测无点目录屏蔽能力）
  ├─ GET /security.txt                   → 200 text/plain（包里有）
  ├─ GET /.well-known/security.txt       → 404 站点自定义页（包里根本没有此文件）
  └─ GET /build-info.json                → 200（包里有；先前作者把它当“包已上线”证据，
                                            却未意识到 404 的文件不在包里，误判为平台屏蔽点目录）
```

### 9.2 既往结论错误在哪里

```text
观测：/.well-known/security.txt 返回 404，/security.txt 返回 200
  │
  ├─ 正确推理路径（本次采用）：
  │    下载 Pages artifact → 解开内层 artifact.tar → 发现 .well-known 不在包内
  │    → 查 Zola 源码与最小构建：public/.well-known 存在
  │    → 查 upload-pages-artifact action.yml：tar --exclude=.[^/]* 默认开启
  │    → 查 Pages 平台：其他 Actions Pages 站点 /.well-known/security.txt 实测 200 + server: GitHub.com
  │    ⇒ 根因在 upload-pages-artifact 默认打包参数
  │
  └─ 先前错误推理路径：
       只看线上状态码（.well-known 404 vs build-info.json 200）
       → 未检查 artifact 内部清单，也未做带对照的 Zola 构建验证
       → 把“Jekyll 分支构建默认忽略点目录”的旧经验/上传动作默认排除规则，错误归结为“Pages 平台不发布点目录”
       → 反向用根路径 /security.txt 绕过，并把错误结论固化进 deploy.yml:234 与 tests/deploy-smoke.toml:100 注释，
          同时 smoke 只断言 /security.txt，形成“测试绿灯 → 标准位置继续 404”的自锁闭环
```

---

## 十、最小且符合 RFC 9116 + Zola 内建能力的修复方案

设计原则：
- **站点级安全联系信息归站点所有者所有**；主题 `static/` 绝不放站点级 `security.txt`。
- **以 RFC 9116 §3 强制位置 `/.well-known/security.txt` 为主 Canonical**。
- **最小改动与可回退**：分“立即可上线的最小 CI 修复”与“中长期结构化生成”两步；任何一步均可通过还原单文件/单行配置回退。
- **注意 `include-hidden-files: true` 的安全副作用**：开启后 `public/` 下所有点文件（除 `.git`、`.github` 外）都会进入公开包，因此必须配套“点条目白名单断言”防止意外暴露隐藏文件。

### 10.1 壳仓 `taophilosophy/taophilosophy.github.io` 修复（优先级最高，直接恢复域级标准位置）

壳仓 `static/` 受 `.gitignore` 与只读子模块约束，且壳仓 `deploy.yml` 已经在构建后写 `public/.well-known/security.txt`（第 225-233 行）——**保留这个构建后写入方式完全正确，无需改放 static**。只需改四处：

1. **开启上传隐藏文件白名单能力**：`deploy.yml:260-263` 改为：
   ```yaml
      - name: 上传 Pages 产物
        uses: actions/upload-pages-artifact@184611a949513b20f61dfa428290541c8711cfdf # v5
        with:
          path: public
          include-hidden-files: true
   ```
2. **修正 `security.txt` 内容与 `Expires` 动态计算**（替换 `deploy.yml:225-238` 的固定 EOF 块）：
   - `Contact` 主入口改为壳仓 advisories：`https://github.com/taophilosophy/taophilosophy.github.io/security/advisories/new`
   - `Policy` 改为壳仓策略：`https://github.com/taophilosophy/taophilosophy.github.io/blob/main/SECURITY.md`
     （如确认内容问题希望统一收在内容仓，也可保留内容仓 advisories 作为第二条 `Contact:`，置于壳仓 Contact 之后——RFC §2.5.3 允许按优先级多个 Contact。）
   - `Expires` 在 CI 用 `date -u -d '+180 days' +%Y-%m-%dT%H:%M:%SZ` 生成（无小数秒的 RFC 3339 UTC 格式最简洁通用，`< 1 year` 且随每次部署滚动续期）。
   - `Canonical` 写法：推荐 **主 Canonical 指向 `https://taophilosophy.github.io/.well-known/security.txt`**；若继续 `cp` 出 `/security.txt` 作 legacy 兼容副本，则列出两条 Canonical（首条 `/.well-known/security.txt`，次条 `/security.txt`），确保从任一 URL 获取都不触发 §2.5.2 “SHOULD NOT be trusted”。若决定彻底回归单一标准位置，则删除 `cp public/.well-known/security.txt public/security.txt` 并只保留 `Canonical: https://taophilosophy.github.io/.well-known/security.txt`。
   - 保持注释 UTF-8、`text/plain`，不需要在文件头写带缩进的空格。

3. **配套安全护栏：上传前点条目白名单断言**（放在上传步骤之前，避免 `include-hidden-files: true` 意外公开其他隐藏文件）：
   ```bash
   # 在 public/ 顶层只允许 .well-known 一个点开头条目，且目录内只允许 security.txt
   unexpected_top=$(find public -mindepth 1 -maxdepth 1 -name '.*' ! -name '.well-known' -print)
   unexpected_inner=$(find public/.well-known -mindepth 1 ! -name 'security.txt' -print)
   if [ -n "$unexpected_top" ] || [ -n "$unexpected_inner" ]; then
     echo "::error::public 下出现非预期隐藏条目，拒绝打包"
     printf '%s\n' "$unexpected_top" "$unexpected_inner"
     exit 1
   fi
   ```
   （若将来 Zola/主题新增其他合法 `.well-known` 用途或 `security.txt` 签名文件 `security.txt.asc`——RFC 9116 §2.3 签名版本——再把精确白名单同步加进去即可。）

4. **防回归断言（同时覆盖本地构建后、artifact 内、线上 URL 三层）**：
   - 构建后本地断言（已有 `test -s public/.well-known/security.txt`，保留）。
   - 上传后核对 artifact（可在 CI 中检查 `upload-pages-artifact` 输出或在部署 job 后加线上探针 job）：部署完成后 `curl --fail --max-time 30 https://taophilosophy.github.io/.well-known/security.txt` 并 grep 校验 `Canonical: https://taophilosophy.github.io/.well-known/security.txt`，非 200 立即报警（注意 CDN `Cache-Control: max-age=600` 缓存，部署初期如命中旧 404 缓存可重试或稍后复验；GitHub 部署完成后边缘缓存会随新版本刷新，建议重试间隔 10s、最多 6 次）。

**回退方案**：若上线后发现 `public/` 其他隐藏文件白名单误判或意外文件风险，立即将 `include-hidden-files` 改回 `false` 或还原 workflow commit —— 回退只影响 `/.well-known/security.txt`（回到现状 404），不会影响现有 `/security.txt`（因为 `/security.txt` 是非点文件，单独落盘不受 tar 点排除影响）。这正是壳仓当前 `/security.txt` 作为安全回退兜底的价值：**在过渡期内保留 `/security.txt` 双写完全无害且提供回退保险**，只要 Canonical 列表包含两条 URL 即可。

### 10.2 主题仓 `zola-sep` 修复（清除污染，明确主题与站点边界）

1. **删除两个文件**：`static/security.txt` 与 `static/.well-known/security.txt`。
   - 依据：主题 `static/` 会无差别合并进所有用户站点，且 `ignored_static` 拦不住主题 static。站点级 `security.txt` 绝不能由主题静态资源携带。
   - 测试更新：同步修改 `tests/deploy-smoke.toml:99-104`，删掉错误的“GitHub Pages 不发布点目录”注释与硬编码演示站 Canonical 断言；或改为只测站点配置开启时生成的文件（见下）。

2. **主题演示站自身是否发布 `security.txt` 的选择**：
   - **推荐（最符合 RFC 9116 域范围）**：演示站部署在共享用户域 `taophilosophy.github.io` 的 `/zola-sep/` 子路径下，RFC 9116 §3/§3.1 的域级标准位置 `https://taophilosophy.github.io/.well-known/security.txt` 已由壳仓统一提供并覆盖该 origin。主题演示站本身**可以不发布** `/zola-sep/security.txt`（避免共享 origin 下出现多个看似声明站点级安全政策的文件）；主题漏洞报告通过 GitHub 原生的 `https://github.com/taophilosophy/zola-sep/SECURITY.md` 与仓库 Security Advisories 提供（这本来就是 `Policy`/`Contact` 指向的页面，浏览器直接可访问，无需依赖非标准子路径 `security.txt`）。
   - **若团队希望保留演示站 `security.txt` 作为独立入口或冒烟测试样本**：不要放回主题 `static/`，而是由站点配置/部署层生成，并保证 `Canonical` 与实际服务 URL 完全一致（若演示站确实在 `https://taophilosophy.github.io/zola-sep/.well-known/security.txt` 提供，则 `Canonical` 必须写这个完整 URL 而不能只写 `/zola-sep/security.txt`；或同时列出两条可达 URL）。同时 README 注明这只是演示子路径文件，非 origin 级 well-known。演示站 workflow `pages.yml` 与 `deploy-pages.yml` 在用到 `upload-pages-artifact` 时也需加 `include-hidden-files: true`。

### 10.3 从中长期看：如何“从站点配置而非硬编码生成”（结合 Zola 内建能力与主题现有 `sepctl`）

需要先说明一个事实边界（基于 Zola 0.23.6 源码核查）：
- **Zola 自身没有内建 `security_txt` 配置项**（`components/config/src/config/` 中无相关字段），也不能通过 `zola.toml` 直接把字符串写成任意扩展名的输出文件；Zola 模板渲染只产出 `index.html` 或固定命名的 feeds/sitemap/robots，页面 `aliases` 也只产出 HTML 跳转目录页。
- Zola 原生内建机制只有两种：
  1. **站点仓库自带 `static/.well-known/security.txt`**（站点自己的 `static/` 优先级高于主题 `static/`）；
  2. **构建后处理写入 `public/.well-known/security.txt`**（在 `zola build` 之后、Pages 上传之前）。
- 主题本身已经有一条强制经过的构建管线：**复合 action `./.github/actions/site-build` → `cargo run ... -p sepctl -- site build`**，其实现在 `tools/sepctl/src/cmd/sitecmd.rs`：
  - 第 218-228 行执行 `zola build`；
  - 第 238 行执行 `purge_build_only_assets(&public)`；
  - 随后 Pagefind、`eager_first_image`，最后第 267 行 `if check { run_checks(&root, &public, base_url) }`（内部含本地 `tests/deploy-smoke.toml` 断言，`sitecmd.rs:307` 调用 `check_smoke(public, &smoke)` 直接对本地 `public` 目录检查）。

因此最优雅、单一事实源且不硬编码的方案是：

1. **在站点 `zola.toml` 的 `[extra.sep.site]` 下新增可选配置表 `[extra.sep.site.security]`**（与现有站点身份 `[extra.sep.site]`、`[extra.sep.site.brand]` 同一命名空间，见壳仓 `zola.toml:103` 与主题 `zola.toml` `[extra.sep.site]`）：

   ```toml
   # 站点 zola.toml（由站点所有者显式声明，主题不预置默认值）
   [extra.sep.site.security]
   enabled = true
   # 报告入口：必填非空数组，支持 mailto: 或 https:，按优先级排序
   contact = [
     "https://github.com/taophilosophy/taophilosophy.github.io/security/advisories/new",
     # "mailto:security@example.com",
   ]
   # 漏洞披露策略 URL（https://）
   policy = "https://github.com/taophilosophy/taophilosophy.github.io/blob/main/SECURITY.md"
   # 首选自然语言（RFC 5646 tag 列表，缺省 ["en"] 或按站点 default_language 推导）
   preferred_languages = ["zh", "en"]
   # 过期窗口天数：建议 180，校验范围 1..364（强制 < 1 年，满足 RFC §2.5.5）
   expires_days = 180
   # 是否额外输出 legacy 根路径 /security.txt（默认 true 兼容过渡；Canonical 自动双列）
   legacy_root_copy = true
   # 可选：覆盖 Canonical 完整列表（如自定义域名同时服务同一 security.txt 时；缺省由生效 base_url 自动推导）
   # canonical = ["https://example.com/.well-known/security.txt"]
   ```

2. **`sepctl site build` 在 `zola build` 成功后（紧接 `purge_build_only_assets` 之后、Pagefind 与 `run_checks` 之前）生成文件**：
   - 若 `[extra.sep.site.security]` 不存在或 `enabled = false`：**不生成、不覆盖站点自带 `static/security.txt`**，但建议在 `run_checks` 或独立 lint 中检查是否检测到“主题遗留或 Canonical 与 base_url 不匹配”的情况并给出提示（向后兼容：默认不开启就不改变老用户构建产物，只有显式配置才生成；同时通过删除主题 `static/security.txt` 消除被动污染）。
   - 生成时以站点生效 `base_url`（优先 `sepctl` 的 `--base-url` 覆盖参数，其次 `zola.toml` `base_url`，与 `sitecmd.rs:281-283` 取 base_url 的现有逻辑完全一致）推导 `Canonical`：
     - `base_url = https://example.com/` → `Canonical: https://example.com/.well-known/security.txt`（若 `legacy_root_copy = true` 再列 `Canonical: https://example.com/security.txt`）。
   - `Expires` 用构建时刻 UTC + `expires_days` 天格式化 RFC 3339（`YYYY-MM-DDTHH:MM:SSZ`），无需外部依赖（项目已有时间处理 crate 或纯标准库 civil 日期换算即可），杜绝过期不滚动。
   - 字段值安全：复用主题已有的 `sitecheck`/`check-site` URL scheme 与字符校验（`SECURITY.md` 已提到 `sitecheck` 拒绝控制字符与首尾空白、限制 `allowed_schemes` 为 `https`/`mailto` 等），防止 TOML 配置值注入换行伪造 `security.txt` 字段。
   - 写盘位置：`public/.well-known/security.txt`；`legacy_root_copy = true` 时同字节写 `public/security.txt`。若站点自带了 `static/security.txt`（用户手动维护），**用户文件优先，sepctl 默认不覆盖**（或检测冲突并报 warning），遵循 Zola “user static 覆盖 theme static”的惯例。
   - 同步在 `run_checks` 的 smoke 中，当 `security.enabled = true` 时自动追加内置断言：
     - `/.well-known/security.txt` 存在，含 `Contact:`、`Expires:` 且所有 `Canonical` 至少有一条包含请求目标路径；
     - 若 `legacy_root_copy = true`，再断言 `/security.txt` 存在且内容字节一致。

3. **站点仓库侧配套**：站点使用主题的 `site-build` 构建后，只需在 `upload-pages-artifact` 步骤加 `include-hidden-files: true` 并加“public 点条目白名单断言”（壳仓照第 10.1 节做；使用标准 `site-build` 的通用站点也可把 `include-hidden-files` 写进主题文档的标准 Pages 模板里，`site init` 生成 workflow 时同步带上）。这样无论站点走不走 GitHub Actions（本地 `zola build` 后 nginx、Netlify、Cloudflare Pages 等）都能正确发布 `/.well-known/security.txt`——这也是“生成在 `public/`（`sepctl site build`）优于只在 GitHub workflow 里写死 heredoc”的关键优势：**非 GitHub 部署也能拿到同一份配置生成的 RFC 9116 文件，且 `base_url` 天然支持任意自定义域名，不会把域名写死在某个 workflow 里。**

4. **向后兼容与回退矩阵**：

| 场景 | 行为设计 | 回退方式 |
| --- | --- | --- |
| 老用户未升级主题，直接升级到新 `sepctl` | 主题 `static/` 已无 `security.txt`；用户若未配 `[extra.sep.site.security]` 则不生成，不再泄漏主题联系方式。若用户已自建 `static/security.txt` 或 `static/.well-known/security.txt`，Zola 照常复制，完全不干预 | 用户无感；若用户原依赖主题静态文件（本身即 bug），显式补自己的 `static/` 文件即可 |
| 新配置开启后构建产物部署在非 GitHub 平台 | `public/.well-known/security.txt` 由构建器落盘，nginx/Netlify 等原样发布，无需特殊参数 | 配置改 `enabled = false` 或删掉配置表即不再生成 |
| 新配置开启后部署在 GitHub Pages | 必须确保上传步骤 `include-hidden-files: true`（`site init` 模板、主题文档示例、`pages.yml`、`deploy-pages.yml`、壳仓 `deploy.yml` 全部同步更新） | workflow 单行还原；站点 `static/` 手动放文件不受 `enabled` 影响 |
| `Expires` 即将到期但长期未重新部署 | 配置 `expires_days` 默认 180；`sepctl site-metrics` 或 `check-site` 可顺带检查本地/线上 `Expires` 剩余天数 < 14 天给出警告 | 手动重新触发一次 workflow_dispatch（壳仓手动档 `sync_docs=false` 也可按当前指针重放构建，从而刷新 `Expires`） |

---

## 十一、复现命令与证据文件索引

本次审计所有可复现脚本与下载证据均保存在 `$WORK`（即 `C:/Users/ykla/AppData/Local/Temp/sep-audit-20261230/agent-work/dotfiles/`）：

- `rfc9116.txt`、`rfc3339.txt`：RFC 官方原文缓存。
- `minizola/`、`minizola-out/`：最小 Zola 站点与构建输出（含 `.well-known/security.txt`、`.hidden`、`.hidden-dir/inside.txt`）。
- `theme-fresh/`、`theme-fresh-out/`：主题隔离复制后的全新构建（`zola build` 同时产出 `security.txt` 与 `.well-known/security.txt`）。
- `usersite/`、`usersite-out/`、`usersite-out2/`：模拟第三方主题使用者的构建测试（证明 `static` 污染与 `ignored_static` 无法拦截主题 static）。
- `artifacts/demo/demo-artifact.zip`：演示站真实 artifact `18200613528`；`artifacts/shell/shell-artifact.zip`：壳仓真实 artifact `18195430883`（约 371 MB）。

核心复核命令（可直接重跑）：

```bash
# 1. 复核线上状态码与响应头
curl -sI https://taophilosophy.github.io/.well-known/security.txt
curl -s https://taophilosophy.github.io/build-info.json

# 2. 下载并列出真实 Pages artifact 内层 tar 中的 security.txt / 点路径
gh api repos/taophilosophy/taophilosophy.github.io/actions/artifacts/18195430883/zip > shell-artifact.zip
python - <<'PY'
import zipfile, tarfile
z = zipfile.ZipFile('shell-artifact.zip')
with z.open('artifact.tar') as f:
    t = tarfile.open(fileobj=f, mode='r|')
    for m in t:
        if 'security.txt' in m.name or 'well-known' in m.name:
            print(m.name, m.size)
PY

# 3. 验证 upload-pages-artifact tar 排除参数效果（在 public 目录上）
tar --force-local -C public --exclude=.git --exclude=.github '--exclude=.[^/]*' -cf artifact.tar .
tar -tf artifact.tar | grep -E 'security\.txt|well-known'
```
