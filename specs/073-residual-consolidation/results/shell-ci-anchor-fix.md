# 壳站 CI 全绿与 en 锚点继承（2026-12-08）

> 来源：073 首个待办（用户 2026-12-08 指令：“先把主题壳站点 ci 跑通，不一致处在 1.1/1.2/1.3 阶段以补丁形式修改，避免改 en 原文，或者改转换工具”）。
> 结论：壳仓两条红工作流（`quality`／`站点部署`）根因查清并修复；`en/` 与 `html/` 零改动。

## 1 红灯定位

| 工作流 | 失败步骤 | 报错 | 根因 |
| ---- | ---- | ---- | ---- |
| `quality` | 构建器测试 | `math_mode_tests::dollar_in_image_alt_does_not_eat_link` FAILED | 该单测把 `Path::new("../docs")` 当仓库根，`cargo test` 的 cwd 是 `builder/`。本地因 `docs` 软链到内容仓而恰好通过；CI 的 `quality` 只检出主题子模块、不检出 docs，链接解析失败即回退纯文本，断言落空。**测试非 hermetic** |
| `站点部署` | 站内链接与锚点检查 | `pages=7389 links=185821 broken=17`，全部为“锚点不存在” | 上游 HTML 标题自带短 id（`<h4 id="KolmCompRand">`，或旧式 `<h2><a name="2">`）；`en/` 镜像按标题文字重算 slug，旧锚点全断 |

## 2 修法（三项，均在壳仓，未动内容仓派生物）

1. **`builder/src/main.rs` 单测 hermetic 化**：`dollar_in_image_alt_does_not_eat_link` 改用临时目录自建 `en/assets/.../fig2a.svg`，不再依赖 cwd。已验证把 `docs` 软链临时移走后 27＋6 项测试全通过。
2. **上游标题 id 继承**（`en` → 站点转换层）：新增 `UpstreamAnchors`／`anchor_key`／`upstream_anchors`／`attr_value`／`inline_anchor_id`；`heading_with_id` 优先消费上游 id，匹配不上再回退按文字生成 slug。对齐口径：两侧标题都剥标签/实体、只留 ASCII 字母数字、小写，左侧按 HTML 出现顺序做游标匹配。
3. **上游死锚显式豁免**：仅 1 处（见 §4），壳仓 `tools/linkcheck-ignore.txt` 增一条并写明原因与凭证。

> 未采用的路线：改 `en/` 注入 `{#id}`（触 `en/**` 千文件变动门 ADR-0120，且破坏“`en/` 忠实镜像”）；改 `yuanwen.py` 重转全库（生成物重放面过大，且锚点在站点侧才被消费）。现行修法只作用在构建产物。

## 3 验证

| 项 | 结果 |
| ---- | ---- |
| `cargo test --locked`（builder） | 27 passed ＋ 6 passed；移走 `docs` 软链后同样全绿 |
| `cargo fmt --check` | 通过 |
| `cargo clippy --all-targets -- -D warnings` | 通过 |
| `bun run build` | 成功（7,389 HTML、2,458 页索引） |
| `bun run check` | 三关全过：`sep-site.toml` ✓／`zola check` 4,858 pages 0 orphan／`linkcheck` `broken=0 ignored=1` |
| `bun run test:quality` | 9/9 通过（CSP／MathJax／搜索／导航屏／三个宽度两主题布局／axe×2／404） |
| 继承覆盖 | `public/en` 标题 id：继承上游形 **36,877**／回退 slug 形 8,054／含 CJK 136 |

对照：修前 `broken=17`，修后 `broken=0`（豁免 1，逐条有因）。

## 4 剩余的 1 处：上游自身死锚（不入站点修复）

`en/c/computational-complexity.md` L754（脚注 8）链到 `../r/recursive-functions.md#1.6`：

- 上游 `html/computational-complexity/notes.html` 原文即 `href="../recursive-functions/#1.6"`，SEP 线上同形；
- 目标页 `recursive-functions` 全页无 `1.6` 锚点：§1.6 的实际 id 是 `ChurThes`（“Church's Thesis”），而链接文字“Ackermann function”语义上应在 §1.4 `AckePeteFunc`；
- 目标二义，按“含糊先问不猜”不改锚点内容。`html/` 冻结（ADR-0062）、`en/` 忠实照录，故走站点层显式豁免并在 `baseline/en-errata/en-errata.md` §二十五 登记（缺陷定性 ③ 结构错位）。

## 5 与 073 A2.3b 的衔接

本次修的是**站点消费侧**（builder 转换层），不是转换器本身：`en/` 镜像内容一个字节没变，`yuanwen.py` 未改。A2.3b（1.2 lint 门）仍待做，且本报告为其补充两条实测已知项：

1. **en 侧跨页标题锚点共 13 处，全部依赖上游短 id**（`#KolmCompRand`、`#2` 一类，与按标题文字生成的 slug 无一相同）。lint 门若只按标题文字校验锚点会全数误报——判据须与 builder 同口径（`anchor_key`：剥标签/实体、只留 ASCII 字母数字、小写，顺序游标匹配）。
2. **另有 60 处 `notes.html#note-N`**（34 件）指向另一文件，属注释页锚点，不在本轮断链面内，但同样是“锚点目标须存在”的检查对象。
3. **来源分布**（17 处）：12 处在 `en/c/computational-complexity.md` 正文跨页 `[…](../x/y.md#Anchor)` 链接，1 处在该件脚注 8（`recursive-functions#1.6`），4 处在 `en/p/pm-notation.md` 正文表格里的原生 HTML `<a href="#VariCons">` 一类。`Related Entries` 行本身在 en 侧全部无锚点。

## 6 补记（2026-12-13）：A2.3b 本地化后新暴露的两处上游死锚

> 壳仓 `站点部署` 自 2026-12-12 22:02（UTC）起连续红灯，`linkcheck` 报 2 处“锚点不存在”（`broken=2`）。回源与现网复核均为上游自身死锚，处置同 §4：`html/`／`en/` 零改动，站点层豁免。

| 链接页 | 目标 | 上游原文 | 目标页实际锚点 |
| ---- | ---- | ---- | ---- |
| `en/p/phil-multimodallogic.appendix.md` L21 | `../l/logic-classical.md#2` | `html/phil-multimodallogic/appendix.html` L187 `href="../logic-classical/#2"` | §2 “Language” 为 `Lan`，全页无 `2` |
| `en/p/possibilism-actualism.md` L1147（note-30） | `../l/logic-classical.md#Sema` | `html/possibilism-actualism/notes.html` L355 `href="…/logic-classical/#Sema"` | §4 “Semantics” 为 `Sem`，全页无 `Sema` |

诱因：A2.3b（`80fcf762c`）按 ADR-0122 本地化 SEP 链接，死锚由“外链跳过”变为“站内校验”。处置：壳仓 `tools/linkcheck-ignore.txt` 增两条显式豁免（逐条留证）；勘误登记见 `baseline/en-errata/en-errata.md` §二十六。本地重建复现 `broken=2`，加豁免后 `broken=0 ignored=3`。
