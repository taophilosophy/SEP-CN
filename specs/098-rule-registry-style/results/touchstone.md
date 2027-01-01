# specs/098 试金石与映射清单（2027-01-01）

## 1 `style` 本地规则 → 登记册跨表原则

| 本地规则（发射情形） | 映射 `registry_rule` | 说明 |
| ---- | ---- | ---- |
| `cjk-spacing` | `space.cjk-latin` | 中西文之间缺空格 ↔ 中文与西文、数字之间半角空格 |
| `curly-quotes`（非法字符 U+0027） | `punct.quote.ascii-single` | 英文直单引号（撇号已掩码豁免） |
| `curly-quotes`（`"`、`＂`、`｢｣`、直角引号） | `punct.quote.curly` | 引号形态（弯引号；禁直角／全角直／英文直双引号） |
| `curly-quotes`（引号不成对／右引号先到） | `punct.quote.paired` | 弯引号成对 |
| `connector-form`（半角 `~` 数值区间子模式） | `punct.connector.tilde` | 数值范围用浪纹线／一字线，不用半角 `~` |
| `connector-form`（`YYYY-YYYY 年` 子模式） | `punct.connector.hyphen-range` | 数字间短横线（起止用一字线；日期与编号除外） |
| `quote-spacing` | 不映射（无键） | 宿主偏离①要求引号与西文间加空格，与 `punct.space-near` 方向相反 |
| `no-text-fence` | 不映射（无键） | 宿主禁 `text`，与上游 `W_FENCE_LANG`（缺语言提示、允许 `text`）方向相反 |
| `no-html` | 不映射（无键） | 宿主禁一切标签，严于 `struct.html` 允许 `sub/sup/br` 白名单 |
| `italic-cjk`／`bold-spacing`／`no-asciiart` | 不映射（无键） | 登记册无对应专条 |
| `connector-form` 其余 3 条子模式（含 U+2015 或复合字符类） | 不映射（无键） | 含 U+2015 横杠，登记册无覆盖 U+2015 的单一专条，不硬绑 |

## 2 `style` 试金石（旧二进制对照新二进制，同工作树）

严格核验脚本断言：剥离 `data.registry` 与所有 `registry_rule` 后，新旧 JSON **深度相等**，退出码完全相等。

默认档三主样本（均 0 issue 干净件）：

| 文件 | 旧退出码 | 新退出码 | 旧 issues | 新 issues | 带 registry_rule 数 |
| ---- | ---: | ---: | ---: | ---: | ---: |
| `zh/a/action.md` | 0 | 0 | 0 | 0 | 0 |
| `zh/h/habermas.md` | 0 | 0 | 0 | 0 | 0 |
| `zh/i/imprecise-probabilities.md` | 0 | 0 | 0 | 0 | 0 |

`--connector-scan` 档三主样本：

| 文件 | 旧退出码 | 新退出码 | issues | warnings | 带 registry_rule 的 warnings |
| ---- | ---: | ---: | ---: | ---: | ---: |
| `zh/a/action.md` | 0 | 0 | 0 | 0 | 0 |
| `zh/h/habermas.md` | 0 | 0 | 0 | 0 | 0 |
| `zh/i/imprecise-probabilities.md` | 0 | 0 | 0 | 0 | 0 |

非空映射样本（黄金 `check_style` 所用的 4 件文件；映射留白与样例一致，warnings 恰好全落未映射子模式）：

| 文件 | 退出码 | issues | issues 中 registry_rule 分布 | warnings | 带 registry_rule 的 warnings |
| ---- | ---: | ---: | ---- | ---: | ---: |
| `zh/guan-yu/guan-yu-sep.md` | 1 | 18 | {'punct.quote.ascii-single': 1} | 1 | 0 |
| `specs/059-toc-title-normalize/results/toc-title-style-proposal-2026-11-25.md` | 1 | 17 | {'space.cjk-latin': 4} | 3 | 0 |
| `specs/042-progress-model-v2/results/global-reset-proposal-2026-11-17.md` | 1 | 6 | {} | 1 | 0 |
| `specs/043-pipeline-axioms/results/master-execution-plan-2026-11-18.md` | 1 | 22 | {'punct.quote.curly': 12} | 2 | 0 |

## 3 `prose` 三规则补全试金石

剥离 `registry` 与 `registry_rule` 后，新旧本地 `issues` 完全相等、退出码相等（默认档退出 0）。

| 文件 | 旧退出码 | 新退出码 | 旧 issues | 新 issues | 带 registry_rule 数 | 新补齐规则命中的 ID |
| ---- | ---: | ---: | ---: | ---: | ---: | ---- |
| `zh/a/action.md` | 0 | 0 | 9 | 9 | 9 | [] |
| `zh/h/habermas.md` | 0 | 0 | 138 | 138 | 138 | [] |
| `zh/i/imprecise-probabilities.md` | 0 | 0 | 7 | 7 | 7 | [] |
| `state/touchstone-prose3.md` | 0 | 0 | 3 | 3 | 3 | ['lang.existential-sentence', 'lang.plural-men', 'lang.successfully-adverb'] |

合成夹具三条问题句各命中一次：`plural-men → lang.plural-men`、`exists-there → lang.existential-sentence`、`chenggong-de → lang.successfully-adverb`；本地计数 3→3、退出码 0→0。`prose` 跨表现 **11/11 全映射**（未映射兜底行为由 `no-such-local-rule` 单测锁定）。

## 4 单测与黄金核验

* 单测：`checks::style` 29 项、`checks::prose` 12 项、`rule_registry` 2 项全部通过；跨表测试断言所有 `Some` 目标在仓库 v3.4.0 `rule-registry.json` 中存在。
* 黄金 `check_style`：`剥离 registry 与 issues[].registry_rule 后与旧期望深度相等；issue 总数 63 不变，退出码 1 不变。`（`registry` 字段的 `path`、`found=true` 一并写入期望）。
