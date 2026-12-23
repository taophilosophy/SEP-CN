# 073-C1 G29 渲染残留扫描接线

> **历史快照（2026-12-05／06，VitePress 时期）**：下文为 VitePress 站时期的接线、首跑与修复记录，页面数与链路口径均为当时状态；Zola 时期现状见文末“Zola 时期记录（2026-12-19 复核）”。

- 日期：2026-12-05
- 状态：壳仓接线完成（待壳仓提交推送）；本地红／绿实跑通过
- 依赖说明：任务书标注依赖 A3.4（CI 面）。A3.4 尚未完成；本卡只改壳仓 `deploy.yml` 的站点构建 job 与主仓 `rules/05`，不涉及主仓 CI 矩阵，故未等 A3.4。

## 1 接线

壳仓 `taophilosophy.github.io/.github/workflows/deploy.yml` 的 `build` job，在 `bun run build` 与 `bun run check` 之后、`产物检查` 与 `上传 Pages 产物` 之前新增：

```yaml
      - name: 渲染残留扫描（G29；073-C1）
        # 部署前硬门：裸 ** / 字面 [^ / ]( 链接残留 / 数学哨兵 @@M 命中即红
        working-directory: docs
        run: cargo run --locked -p sep-core -- check render-artifacts --dir "$GITHUB_WORKSPACE/public"
```

- `docs` 是 SEP-CN 子模块；`cargo run --locked -p sep-core` 用子模块内 workspace 与锁文件构建 `sep`。
- `--dir` 传绝对路径，`scan()` 的 `root.join(dir)` 对绝对路径直接采用，扫描壳仓根 `public/`。
- 失败＝退出码 1，job 红，`deploy` job 因 `needs.build.result == 'success'` 不执行，产物不发布。
- 不恢复已按 ADR-0107 废除的 `render-artifact-audit.yml`。

## 2 本地实跑工件

```text
干净目录：
sep --root <repo> check render-artifacts --dir <tmp>/clean --json
→ exit 0，pages=1，pages_with_artifacts=0，kinds={}

含残留目录（bad.html 写 **bold** / [^1] / ](x)）：
sep --root <repo> check render-artifacts --dir <tmp>/dist --json
→ exit 1，pages=2，pages_with_artifacts=1
   literal**：pages=1 total=2
   md-link](：pages=1 total=1
   raw[^：pages=1 total=1
```

同一命令在壳仓 `public/` 上的真实运行要等下一次 `deploy.yml` 构建（壳仓提交推送后由定时或手动触发）；本卡只保证命令与接线正确，不伪造站点构建产物。

## 3 rules/05 登记

- `rules/05/site.md`：新增“部署前渲染残留扫描（073-C1／G29）”条款，写明命令、硬门语义、不恢复旧工作流。
- `rules/05/tools.md`：`check_render_artifacts.py` 行标注“已迁 `sep check render-artifacts`（073-C1，2026-12-05）；部署前接线见 site.md”，保留至 T041 删除 Python。该行与 A2.1 的 tools.md 改动同文件，随 61f5dbd95（073-A2.1）入库。

## 4 验收对照

| 任务书验收 | 结果 |
| ---- | ---- |
| 工作流接线 | 壳仓 `deploy.yml` build job 新增一步（见 §1）；YAML 解析通过（jobs：sync／nothing／build／deploy） |
| 一次实跑工件 | 本地干净／残留两例（见 §2） |
| `rules/05` 有登记 | site.md（2896b90ae）＋tools.md（61f5dbd95）均已入库 |
| 不恢复已删工作流 | 未新增／未恢复 `render-artifact-audit.yml` |

## 5 复核与真实部署（2026-12-05／06）

- 首次真实触发 run `47538928334`：全量 `public/` 6,323 页中 1,933 页有残留（`raw[^` 1,916 页／2,031 处、`literal**` 78／241、`md-link](` 31／150），build 红、deploy 阻断。定性为既有渲染链残留，非接线错误。
- 用户裁定（2026-12-06）：只拦 zh/ 产物；en/ 镜像残留另报不改硬门。
- 壳仓调整（`49067e7`）：`public/zh` 硬门；`public/en` 加 `continue-on-error: true` 仅报告。
- 第二次触发 run `47552539878`：build／deploy 均 success；zh 1,938 页 **0 残留**；en 2,446 页中 1,921 页报告（`literal**` 77／239、`md-link](` 30／125、`raw[^` 1,904／2,019），不阻断。
- 后续修复与复验（2026-12-06）：
  - builder 注记剥离（壳仓 `77e2886`）使字面 `[^key]` 转换器注记不再进入产物；
  - 转换器脚注解析修复（主仓 `432bd560a`，40 件 en 重放）使 en `raw[^` 1,904→2 页（上游 note-110 等缺条）；
  - 扫描器数学剔除（主仓 `07e2039ab`）使 md-link 29→8 页、literal** 87→74 页；
  - 第五次 run `47602542421`（success）：zh 0／1,938；en 84／2,446（`literal**` 74／222、`md-link](` 8／17、`raw[^` 2／2）。

## 6 留项与风险

- 壳仓改动须单独提交并推送；推送后下一次构建才会实际执行该步。若壳仓 CI 的 cargo 冷编译时间不可接受，可改 `cargo run --locked`（debug，当前选择）或预算内加缓存，不在本卡先行优化。
- 该步依赖 `docs` 子模块已包含 `sep check render-artifacts`；该命令在 2026-12-05 前已存在，历史子模块指针也可用。
- en 镜像残留（84／2,446 页）分三类：literal** 74 页（CommonMark 粗体边界失败，需成对 HTML）、md-link 8 页（文本方括号未转义，需先保护脚注/链接）、raw[^ 2 页（上游 notes.html 缺条）。待转换器专项，不阻断；修好后把 en 步骤改回硬门。

## Zola 时期记录（2026-12-19 复核）

- **12-16 成功 run `49855217287`**（schedule，12-16 17:08 UTC）：sync／build／deploy 全绿；zh（默认语言）硬门 **0 残留**，en 镜像 **129 页**有残留仅报告（`pages_with_artifacts=129`，`continue-on-error: true`）。
- **12-16 起连续 6 次失败**：`49936973745`／`49986278194`／`50057958873`／`50167801348`／`50230572802`／`50296656380` 均败在 build 的 `sep-site-tools linkcheck public`：`pages=7392 links=869040 broken=36 ignored=3`；A1 修复中（壳仓 builder 锚点继承修正＋`tools/linkcheck-ignore.txt` 25 条上游死锚逐条留证，见 `results/linkcheck-ignore-audit-2026-12-19.tsv`）。
- **现行 G29 两步根目录扫描（2026-12-19 修复）**：壳仓 `deploy.yml` build job 在 `zola build` 与站内链接／锚点检查之后：① 中文成品硬门——`check render-artifacts --dir "$GITHUB_WORKSPACE/public" --exclude en --exclude zh`（覆盖根级 `index.html`、`404.html` 与各字母目录，修正此前逐目录循环漏根级页）；② `public/en` 镜像另跑 `check render-artifacts --dir "$GITHUB_WORKSPACE/public/en"`，`continue-on-error: true` 仅报告。主仓 `rules/05/site.md` 已同步该两步口径（当前工作树改动，待统一提交）。
