# 073-C1 G29 渲染残留扫描接线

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

## 5 留项与风险

- 壳仓改动须单独提交并推送；推送后下一次构建才会实际执行该步。若壳仓 CI 的 cargo 冷编译时间不可接受，可改 `cargo run --locked`（debug，当前选择）或预算内加缓存，不在本卡先行优化。
- 该步依赖 `docs` 子模块已包含 `sep check render-artifacts`；该命令在 2026-12-05 前已存在，历史子模块指针也可用。
