# en 渲染残留清理交接（壳仓 → 073）

- 日期：2026-12-30
- 来源：`taophilosophy.github.io` 部署工作流（`deploy.yml`）在 `7514869` 把 en 渲染残留扫描并入硬门后，部署 run `52758869696` 的 build 作业在“渲染残留扫描（zh 与 en 硬门）”步骤失败（zh 目录 0 命中，en 目录 89 页命中）。随后壳仓 `757943e` 按用户裁定“统一降级并写明理由”恢复为：zh 硬门；en 明确为“报告，不阻断部署”并写明理由与升级条件（en 清零后删 `continue-on-error` 与“报告”后缀）；随后用户 22:11 指令“必须阻断”，壳仓 `7763bee` 将 en 一并改为硬门（保留显式 warning＋step summary），L1 清零前部署保持阻断。
- 交付对象：SEP-CN 073（L 组 L1，关联任务，不计入 124 单元）；本文件为全量清单、复算口径与验收。
- 基线：壳仓 `7514869`；主题 `8e04ec7`；`docs` 子模块（SEP-CN）`1258da7a7588a8733b87ceef90fb2ec1a669b5a6`（线上 `build-info.json` 的 `docs` 同为该提交）。
- 扫描命令（壳仓 build 作业，工作目录 `docs`）：`cargo run --locked -q -p sep-core -- check render-artifacts --dir public/en`。

## 1 汇总（与 CI 日志一致）

| 指标 | 实测 |
| ---- | ---- |
| 扫描页面 | 2,452 |
| 有残留页面 | 89 |
| `literal**` | 72 页 / 216 处 |
| `raw[^` | 13 页 / 93 处 |
| `md-link](` | 5 页 / 30 处 |
| `sentinel@@M` | 0 页 / 0 处 |

- 89 个页面为三类去重后并集：72＋13＋5−1（`k/kant-transcendental-idealism/index.html` 同时命中 `literal**` 1 处与 `raw[^` 24 处）；总命中 216＋93＋30＝339 处。
- CI 日志只输出每类前 8 页（`top`）；本清单用与 `sep-core/src/checks/render_artifacts.rs` 相同的规则（先剔 `code/pre`、`script/style`、`$…$`／`$$…$$`、HTML 标签，再解实体，统计 `**`、`[^`、`](`、`@@M`）对站点 `sitemap.xml` 中全部 2,452 个 `/en/` 页面复算，逐项总数与 CI 日志一致（2,452／89／216／93／30／0），据此得到全部 89 页清单。

## 2 全量页面清单

### 2.1 `literal**`（72 页 / 216 处）

共 72 页 / 216 处。

| 页面（相对 `public/en`） | 命中 |
| ---- | ---: |
| `p/plato-cratylus/index.html` | 14 |
| `b/bayes-theorem/index.html` | 12 |
| `t/truth-primitivist/index.html` | 10 |
| `a/adorno/index.html` | 8 |
| `d/determinism-causal/index.html` | 7 |
| `s/sophie-de-grouchy/index.html` | 7 |
| `c/church-supplementf/index.html` | 6 |
| `f/feminism-femhist-bib/index.html` | 6 |
| `n/newton/index.html` | 6 |
| `s/skepticism-content-externalism/index.html` | 6 |
| `c/church/index.html` | 5 |
| `h/hate-speech/index.html` | 5 |
| `c/consciousness-unity/index.html` | 4 |
| `d/dance/index.html` | 4 |
| `h/hobbes/index.html` | 4 |
| `i/intensional-trans-verbs/index.html` | 4 |
| `j/james-viterbo/index.html` | 4 |
| `k/knowledge-value/index.html` | 4 |
| `m/meinong/index.html` | 4 |
| `p/physicalism-supervenience/index.html` | 4 |
| `r/realism-about-metaphysics/index.html` | 4 |
| `a/al-farabi-logic/index.html` | 3 |
| `a/axiom-choice-choice-and-type-theory/index.html` | 3 |
| `a/academic-freedom/index.html` | 2 |
| `a/actualism-possibilism-ethics/index.html` | 2 |
| `a/althusser/index.html` | 2 |
| `a/arabic-islamic-religion/index.html` | 2 |
| `b/bayes-theorem-supplement/index.html` | 2 |
| `b/benjamin/index.html` | 2 |
| `c/chemistry/index.html` | 2 |
| `c/consciousness-temporal-figdesc/index.html` | 2 |
| `d/descartes-ontological/index.html` | 2 |
| `e/emilie-du-chatelet/index.html` | 2 |
| `e/epistemology-india/index.html` | 2 |
| `f/fitzralph/index.html` | 2 |
| `g/generics/index.html` | 2 |
| `g/giles/index.html` | 2 |
| `k/knowledge-how/index.html` | 2 |
| `k/korean-confucianism-supplement/index.html` | 2 |
| `l/latin-american-philosophy/index.html` | 2 |
| `l/leibniz-modal/index.html` | 2 |
| `l/linguistics/index.html` | 2 |
| `l/logic-conditionals/index.html` | 2 |
| `l/logic-many-sorted/index.html` | 2 |
| `n/natphil-ren/index.html` | 2 |
| `o/ontological-commitment/index.html` | 2 |
| `p/paradoxes-contemporary-logic/index.html` | 2 |
| `p/phenomenology-religion/index.html` | 2 |
| `p/philosophy-mexico/index.html` | 2 |
| `p/plutarch/index.html` | 2 |
| `p/polqar/index.html` | 2 |
| `r/russell-moral/index.html` | 2 |
| `s/sovereignty/index.html` | 2 |
| `t/truth-identity/index.html` | 2 |
| `w/walter-chatton/index.html` | 2 |
| `w/williams-bernard/index.html` | 2 |
| `a/arabic-islamic-language/index.html` | 1 |
| `c/consciousness-temporal/index.html` | 1 |
| `c/contractarianism-contemporary/index.html` | 1 |
| `d/double-consciousness/index.html` | 1 |
| `f/feminist-body/index.html` | 1 |
| `f/friedrich-jacobi/index.html` | 1 |
| `k/kant-transcendental-idealism/index.html` | 1 |
| `l/logic-algebraic-propositional/index.html` | 1 |
| `l/logic-propositional/index.html` | 1 |
| `n/negation/index.html` | 1 |
| `p/philo-supplement3/index.html` | 1 |
| `q/qing-philosophy/index.html` | 1 |
| `r/relativism/index.html` | 1 |
| `r/robert-kilwardby/index.html` | 1 |
| `r/rosenstock-huessy/index.html` | 1 |
| `w/wilson/index.html` | 1 |

### 2.2 `raw[^`（13 页 / 93 处）

共 13 页 / 93 处。

| 页面（相对 `public/en`） | 命中 |
| ---- | ---: |
| `c/computational-complexity/index.html` | 36 |
| `k/kant-transcendental-idealism/index.html` | 24 |
| `c/common-knowledge/index.html` | 12 |
| `b/branching-time/index.html` | 6 |
| `k/kokugaku-school/index.html` | 4 |
| `e/equivme/index.html` | 3 |
| `s/socrates/index.html` | 2 |
| `c/common-knowledge-rubinsteinsproof/index.html` | 1 |
| `h/heidegger-other-beginning/index.html` | 1 |
| `j/johann-herbart/index.html` | 1 |
| `n/natorp/index.html` | 1 |
| `n/naturalism-mathematics/index.html` | 1 |
| `p/pm-notation/index.html` | 1 |

### 2.3 `md-link](`（5 页 / 30 处）

共 5 页 / 30 处。

| 页面（相对 `public/en`） | 命中 |
| ---- | ---: |
| `t/trinity/index.html` | 22 |
| `a/ambiguity/index.html` | 4 |
| `g/genotype-phenotype/index.html` | 2 |
| `e/emotion/index.html` | 1 |
| `e/epistemology-visual-thinking/index.html` | 1 |

### 2.4 `sentinel@@M`（0 页 / 0 处）

无命中。

## 3 修复边界与验收

- 边界：缺陷属 SEP-CN `en/` 镜像及其转换／补丁／勘误链（`html/` 为原始钉，禁止改字与格式，ADR-0062；`en/` 修改遵循 ADR-0045／0062／0120 及写回前置门）；本任务不改壳仓部署链，不改 `zh/` 正文。
- 验收：
  1. 修复后新部署产物 `public/en` 跑上述扫描命令退出 0，输出 `pages_with_artifacts = 0`（`kinds` 为空）。
  2. 复核不引入新残留（`literal**`／`raw[^`／`md-link](`／`sentinel@@M` 均为 0），并记录修复提交与重生成范围。
  3. 壳仓已把 en 设为硬门（`7763bee`）；L1 清零并新部署扫描退出 0 后，部署恢复成功（无需再改门禁口径）。
- 告警与阻断要求（2026-12-30 用户指令“以后 en、zh 类似错误必须显式告警”“必须阻断”）：壳仓 `deploy.yml`（提交 `7763bee`）已将 zh、en 同时设为硬门——任一目录命中残留或扫描器异常时均输出 GitHub Actions `warning`（标题含语言与命中信息）并写入 step summary（命中页数、分类合计），随后以非零退出阻断部署；不再使用 `continue-on-error` 静默通过。因此 L1 清零前壳仓部署保持失败，清零并新部署扫描退出 0 后恢复。
- 证据落盘：修复报告与复算结果放 `specs/073-residual-consolidation/results/`（命名沿用 073 约定），并在 `execution-log` 登记。

## 4 清零完成（2026-12-31）

- SEP-CN `0e2de2f0` 修复转换器/扫描器根因并重建 46 件 en 镜像；主题 `8235855`、`7382f6e`
  修复 `wrap_math` 跨段吞正文与脚注可达性裁剪；官方扫描器复算
  `pages=2452, pages_with_artifacts=0, kinds={}`。
- 壳仓 `8234d1c`（`docs=109927d6`、`themes/zola-sep=7382f6e`）部署 run `52825255184`
  success，线上 `build-info.json` 三提交一致；en 硬门保持开启，未放宽口径。
