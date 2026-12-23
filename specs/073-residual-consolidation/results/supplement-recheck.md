# 073-G1 11 件既有译件重评（supplement 原子核验）

- 日期：2026-12-05
- 基点：HEAD `7308200b1`；`sep sync pull` 报本地与远端一致
- 执行：主会话（ADR-0034 主代理单干）
- 上游：源 071-T070；ADR-0112（supplement 原子化）；A5.2 `catalog.bundle` 正本、A5.3 包内全量发现、A5.4 点号保真（均已完成）
- 结论文件：本文件；下一步消费方为 073-G2／073-Z4

## 1 口径与名单

**判据**：`zh/<节>/<slug>.md` 目录主件（排除 `<slug>.<base>.md` 点号文件与 `qian-yan`／`guan-yu`／`fang-fa-lun` 非词条目录），正文超过 5 行者即“既有译件”。现查恰为 **11 件**，与 071 规格 §1.1 的“zh 下有正文的词条 11”一致。

| # | 词条 | zh 主文行数 | 字节 | 包内次级 html | 类型 |
| ---: | ---- | ----: | ----: | ---- | ---- |
| 1 | habermas | 1,151 | 205,097 | — | 无 supplement |
| 2 | action | 1,115 | 167,600 | `notes.html` | notes 并入主文 |
| 3 | environmental-aesthetics | 961 | 137,948 | — | 无 supplement |
| 4 | logic-preference | 806 | 79,731 | `figdesc.html` | 缺件（figdesc） |
| 5 | imprecise-probabilities | 764 | 106,797 | `supplement-formal.html`、`supplement-historical.html` | 占位待译 |
| 6 | axiom-choice | 620 | 68,002 | `choice-and-type-theory.html` | 缺件 |
| 7 | logic-dynamic | 571 | 58,896 | —（仅 `model1.png`／`model2.png`） | 无 supplement |
| 8 | newton-principia | 536 | 135,009 | `notes.html` | notes 并入主文 |
| 9 | kokugaku-school | 430 | 56,165 | — | 无 supplement |
| 10 | japanese-aesthetics | 345 | 59,074 | 6 个次级 html | 已成篇 |
| 11 | digital-art | 341 | 76,765 | — | 无 supplement |

**核验源**：`baseline/catalog.json` 的 `bundle`（A5.2 正本，逐件文件＋sha256）、`en/<节>/<slug>.*.md` 点号文件、`zh/<节>/<slug>.*.md` 点号文件、`html/<slug>/` 包目录四方互核；不以“目录里没看见”代结论。

## 2 四件带次级页的处置

### 2.1 japanese-aesthetics — 签原子完成

包内 6 个次级 html 与 zh／en 的 6 个点号文件一一对应，逐件行数与内容图片数全等：

| 次级页 | zh 行数 | en 行数 | zh 图片 | en 图片 | html `<img>` |
| ---- | ----: | ----: | ----: | ----: | ----: |
| ginkakuji | 15 | 15 | 3 | 3 | 4 |
| ginkakuji-kinkakuji | 19 | 19 | 4 | 4 | 5 |
| late-spring | 25 | 25 | 9 | 9 | 10 |
| ryoanji | 29 | 29 | 10 | 10 | 11 |
| splashed-ink | 11 | 11 | 1 | 1 | 2 |
| tokyo-story | 21 | 21 | 6 | 6 | 7 |

html 恒多 1 个 `<img>` 为 SEP 站标 `symbols/sep-man-red.png`，非内容图片；扣除后三向相等。6 件均含 H1、来源引块、“#### 补充材料”节、图片序列与版权声明（`© Graham Parkes`／公有领域等）。**结论：6／6 成篇，签原子完成。**

### 2.2 imprecise-probabilities — 2 件占位，列待译

主文 764 行成篇；`zh/i/imprecise-probabilities.supplement-formal.md` 与 `.supplement-historical.md` 各 1 行、57 字节，仅 H1（“形式附录”“历史附录”），无正文。en 侧两份源文均存在。**结论：2 件占位待译，登记为待译单元 1、2。**

### 2.3 axiom-choice — 缺 1 件，列待译

主文 620 行成篇；`choice-and-type-theory.html` 在 `catalog.bundle` 与 `en/a/axiom-choice.choice-and-type-theory.md` 均有，`zh/a/` 无对应点号文件。**结论：缺 `choice-and-type-theory`，登记为待译单元 3。**

### 2.4 logic-preference — figdesc 定性：补译

主文 806 行成篇；`figdesc.html` 在 bundle 与 `en/l/logic-preference.figdesc.md` 均有，zh 缺。中文主文图注（`zh/l/logic-preference.md:493`、`:499`）已保留指向补充材料的自指：“图 A 的扩展说明见补充材料”“图 B 的扩展说明见补充材料”。figdesc 内容为两张交换图（`figxy1.svg`／`figxy2.svg`）的完整长描述，含四顶点与箭头的逐项说明及公式（`⟨ℬ,<⟩`、`∥A`、`♯A` 等），不是装饰性替代文本。

**裁定：补译。** 理由：① ADR-0112 把包内次级页绑为词条原子，figdesc 是 bundle 成员；② 主文自指“见补充材料”，缺件使该指针无落点；③ 长描述承载图的结构信息与公式，判“随主文图注”会丢失内容且与主文自指矛盾。登记为待译单元 4。备选“随主文图注”不成立的理由已记录，不再复议。

## 3 七件“无 supplement”签注

| 词条 | bundle 内次级条目 | en 点号 | 签注 |
| ---- | ---- | ---- | ---- |
| habermas | 无（仅 `index.html`） | 无 | 无 supplement |
| action | `notes.html` | 无 | 无独立 supplement：`notes.html` 为原文脚注承载，en 转换后并入主文 `## Notes（原文脚注）`（`en/a/action.md:471`），中文主文已落地为 `## 脚注`（`zh/a/action.md:469`，`[^note-1]` 至 `[^note-5]` 齐备），不是独立原子 |
| environmental-aesthetics | 无（仅 `index.html`） | 无 | 无 supplement |
| logic-dynamic | 无 html 次级页（`model1.png`／`model2.png` 为主文图片） | 无 | 无 supplement |
| newton-principia | `notes.html`；`fig1–3.jpg` | 无 | 无独立 supplement：`notes.html` 同 action，en 主文 `## Notes（原文脚注）`（`en/n/newton-principia.md:344`），中文主文脚注已落地；fig1–3.jpg 为主文图片 |
| kokugaku-school | 无（仅 `index.html`） | 无 | 无 supplement |
| digital-art | 无（仅 `index.html`） | 无 | 无 supplement |

`notes.html` 的定性依据：它承载主文尾注定义而非补充论文；转换链把注文并入主文脚注节，产出无独立 `<slug>.notes.md`，故不计入 supplement 原子。此定性写入本表，供 Z4 复核。

## 4 待译登记（4 单元，交翻译线，不在 G1 执行）

| # | 中文目标文件 | 源 | 现状 |
| ---: | ---- | ---- | ---- |
| 1 | `zh/i/imprecise-probabilities.supplement-formal.md` | `en/i/imprecise-probabilities.supplement-formal.md` | 仅 H1 占位 |
| 2 | `zh/i/imprecise-probabilities.supplement-historical.md` | 同名 en 文件 | 仅 H1 占位 |
| 3 | `zh/a/axiom-choice.choice-and-type-theory.md` | `en/a/axiom-choice.choice-and-type-theory.md` | 缺文件 |
| 4 | `zh/l/logic-preference.figdesc.md` | `en/l/logic-preference.figdesc.md` | 缺文件；已裁补译 |

依 071 §0.2 非目标，G1 只出结论与登记，不批量补译；补译随词条重译按原子自然覆盖，单独立项另批。

## 5 验收对照

| 验收项 | 结果 |
| ---- | ---- |
| 11 件 0 未判 | 11／11 有结论（§1 表） |
| 4 件处置明确 | japanese-aesthetics 签完成；imprecise-probabilities 2 件待译；axiom-choice 缺件待译；logic-preference figdesc 裁补译 |
| 7 件有“无 supplement”签注 | 7／7（§3 表；action／newton 的 notes.html 另行定性，不冒充“无次级文件”） |
| figdesc 有裁定 | 补译，理由三条（§2.4） |
| 不以“没看见”代确认 | 11 件均列 bundle 清单与 en／zh 点号对照 |

## 6 复算命令

```bash
# 名单：字母节目录主件、非点号、正文 >5 行
python -c "import os;rows=[(open(os.path.join('zh',l,n),'rb').read().count(b'\n'),os.path.join('zh',l,n)) for l in os.listdir('zh') if os.path.isdir(os.path.join('zh',l)) for n in os.listdir(os.path.join('zh',l)) if n.endswith('.md') and '.' not in n[:-3]];print(sorted([r for r in rows if r[0]>5],reverse=True))"

# 包内清单：catalog.bundle（正本）
python -c "import json;d=json.load(open('baseline/catalog.json'));print({i['slug']:[b['file'] for b in i['bundle']] for i in d['items'] if i['slug'] in {'habermas','action','environmental-aesthetics','logic-preference','imprecise-probabilities','axiom-choice','logic-dynamic','newton-principia','kokugaku-school','japanese-aesthetics','digital-art'}})"

# japanese 六件三向对照（行数／图片数）
for b in ginkakuji ginkakuji-kinkakuji late-spring ryoanji splashed-ink tokyo-story; do
  printf "%-24s zh=%s/%s en=%s/%s html_img=%s\n" "$b" \
    "$(wc -l < zh/j/japanese-aesthetics.$b.md)" "$(grep -c '!\[' zh/j/japanese-aesthetics.$b.md)" \
    "$(wc -l < en/j/japanese-aesthetics.$b.md)" "$(grep -c '!\[' en/j/japanese-aesthetics.$b.md)" \
    "$(grep -o '<img' html/japanese-aesthetics/$b.html | wc -l)"
done
```
