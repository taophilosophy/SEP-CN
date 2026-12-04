# A1.7 强制门实战：执行证据

- 日期：2026-12-04（初测）；2026-12-04 至 2026-12-05 复验（跨零点）
- 任务：073-A1.7（源 071-T007）
- 状态：**完成；模板修复后复验通过（见 §0），§5 的假绿问题已关闭**
- 结论：初测在表头完整的工作树里反例退出码 1、10 条全过，但发现按 render 原样运行时门恒绿。主代理修复 `terms.tpl.md` A 节表头后，复验用真实 render 产物直接跑临时树：10 条全过退出码 0，第 11 条反例退出码 1 且 `missing` 仅列它；生产树解析器活性探针也确认不再是表头假绿。

## 0 复验（2026-12-04 至 2026-12-05，模板修复后）

**修复内容**：主代理已把 `baseline/termbase/terms.tpl.md` 的 A 节表头＋分隔行移到 `## A` 之后、首个 `@@ROW` 之前（模板 L16）；并已 `termbase render` 重渲染 `zh/shu-yu-biao.md`。复验确认产物 L14 `## A`、L16 即表头，`termbase render --kind terms --check` 返回 `up_to_date=true`、`entries=9244`、退出码 0。

**二进制漂移与冻结**：首轮复验用 `4af43b…`；测试期间主代理重建为 `528bd8…`。为排除并发重建漂移，把该二进制复制为冻结副本（复制前后源与副本哈希一致，`sep --version` 正常），用 **528bd8** 冻结副本重跑生产检查与 10＋1 全链；结果与首轮一致。收尾时主代理继续重建（观察到 `2f2e9f…` → `3d5f41…`）：用 2f2e9f 复跑解析器活性探针（缺概念行退出 1、补概念行退出 0），用 3d5f41 复跑生产 check（退出 0），结果均同。全链结果以冻结 528bd8 为准，下表临时树哈希取自该轮。

**复验环境与 SHA-256**：

| 项 | SHA-256 |
| ---- | ---- |
| `sep.exe` 首轮复验（`sep 0.1.0`，2026-12-04 22:22 构建） | `4af43b4630eae023313a4fe4a3a9ded10d9d8cec980e4beea22587da9baa30a8` |
| `sep.exe` 最终冻结副本（最终复跑） | `528bd835c147c76c4ad9647980054793ff6e7dca412363d1607166ee9ce31e66` |
| `sep.exe` 报告时点构建（仅生产 check） | `3d5f41a961e3acb6b88271a06b267c458331d20f5b93ca8f194c07493e886060` |
| 主树 `baseline/termbase/terms.tpl.md` | `f3cb6469da85742469eeb9b1e5c48bc1389da40e2e86637e893bb9c69f7eba34` |
| 主树 `zh/shu-yu-biao.md`（重渲染后） | `be66a51747e9b1c32ce308946a7ba47ba0b413546c10d25917f0de15b627d4e8` |
| 主树 `baseline/termbase/terms.tbx` | `88e1138b6cee75b46d0fc6f857864e504312ae3da253284aaa3b507467fef8cf` |
| 主树 `baseline/term-concepts.md` | `d86f5165f6459d02879a79b78cad064242df93ed7a7f723c83760831b9a4c148` |
| 临时树 `terms.tbx`（11 条 add 后） | `937fe038e2b9aacc584647e59f9e3ebbc6228ed1617d1df9d7b92a2237c0a949` |
| 临时树 `zh/shu-yu-biao.md`（11 条 render 后） | `290b04d7ee1a52491f203ce83ccc4dca63bf485e405e4365b225cd0b55818fa0` |
| 临时树 `baseline/term-concepts.md`（10 条概念行后） | `5238f967dc8f89602fd3de992bef41b2cb59401585968acc77cbbaf196236c29` |
| 临时树 `terms.tpl.md`（与主树同） | `f3cb6469da85742469eeb9b1e5c48bc1389da40e2e86637e893bb9c69f7eba34` |

### 0.1 生产树：真实解析，不再是表头假绿

命令与输出（摘要；完整 JSON 与退出码见 `frozen-prod-*.txt`，首轮 `reverify-prod-*.txt` 同值）：

```
sep.exe check term-concepts --strict
{"since":"2026-12-01","strict":true,"missing":[],"missing_count":0}   EXIT=0

sep.exe check term-concepts --strict --since 2026-12-04
{"since":"2026-12-04","strict":true,"missing":[],"missing_count":0}   EXIT=0
```

**`missing_count=0` 的含义**：生产 `zh/shu-yu-biao.md` 有 9,244 条数据行（另 26 个分节重复表头行不计），其中 `裁定日期 >= 2026-12-01` 的为 **0 条**。故 0 表示“没有新登记需要检查”，**不等于**存量 9,244 条概念层完整；存量按 ADR-0094 随遍历补齐、不批量回填。

**解析器活性探针**（只读主树，副本在临时目录）：复制生产 registry，追加一行 `a1probe-live-01`（`2026-12-04`，无概念行），用 `--registry <临时副本>` 跑门：

```
{"since":"2026-12-04","strict":true,"missing":[["a1probe-live-01","2026-12-04"]],"missing_count":1}   EXIT=1
```

随后在临时概念副本补该键的概念行，同一命令返回 `missing_count=0`、退出码 0（日志 `frozen-probe-missing.txt`／`frozen-probe-good.txt`，使用收尾构建 `2f2e9f…`；首轮 `4af43b…` 同值）。证明当前 `rows()` 真实读取数据行并按 `键`／`裁定日期` 关联概念层，表头假绿不再复现。

### 0.2 临时树全链（真实 render 产物，无需手工补表头）

临时树 `C:/Users/ykla/AppData/Local/Temp/sep073-a17-final`（冻结副本轮；首轮 `…-reverify` 同流程同结果），内容为当前主树最小副本（`baseline/termbase/*`、`baseline/term-concepts.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`）。

1. 10 条 `termbase add`（键 `a1gate-01..10`，六项必填＋`--definition`／`--subject-field`）全部 `EXIT=0`，TBX 9,244→9,254，`counts_match=true`（`frozen-adds-10.txt`）。
2. `termbase render --kind terms`：`EXIT=0`，`entries=9254`（`frozen-render-10.txt`）。
3. 临时概念层追加 10 行（定义＋学科域非空），`check term-concepts --strict --since 2026-12-04`：

```
{"since":"2026-12-04","strict":true,"missing":[],"missing_count":0}   EXIT=0
```

4. 第 11 条 `a1gate-11`（不补概念行）：`termbase add` `EXIT=0`（9,255）、`render` `EXIT=0`，同一门禁：

```
{"since":"2026-12-04","strict":true,"missing":[["a1gate-11","2026-12-04"]],"missing_count":1}   EXIT=1
```

5. 隔离复核：取 10 行 registry 副本并删去 `a1gate-10` 的概念行，门禁 `EXIT=1`，`missing` 仅列 `a1gate-10`（`frozen-check-10-minus-one-isolated.txt`），证明 10 条全过不是“看不见行”的假绿。

**结论**：A1.7 验收判据在当前生产形态下复现——反例退出码 1，10 条全过；主树 TBX／概念层未写，临时树与冻结副本用后已删。

## 1 环境与隔离

| 项 | 值 |
| ---- | ---- |
| 命令 | `sep-core/target/debug/sep.exe`（`sep 0.1.0`） |
| 二进制 SHA-256 | `0fb9a67ed912554d2579bb294c5aabcd44290020e5a25804e41f978eebf2279b`（初测时；复验见 §0） |
| 工具链 | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| 工作树 | 临时目录 `C:/Users/ykla/AppData/Local/Temp/sep073-a17-live`（树 A）与 `…/sep073-a17-live-b`（树 B，正式序列） |
| 临时树内容 | `baseline/termbase/*`（terms.tbx／persons.tbx／两模板／profile）、`baseline/term-concepts.md`、`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` |
| 主树保护 | 所有写命令均带 `--root <临时树>`；主树 `baseline/termbase/terms.tbx`、`zh/shu-yu-biao.md`、`baseline/term-concepts.md` 运行前后 SHA-256 全等（见 §4） |
| 参数确认 | 先跑 `sep.exe termbase add --help` 与 `sep.exe check term-concepts --help`：前者支持 `--root`／`--kind`／六项必填及 `--definition`／`--subject-field`；后者支持 `--root`／`--registry`／`--concepts`／`--since`／`--strict` |

树 B 正式序列（可复现）：

```
mkdir -p <tmp>/baseline/termbase <tmp>/zh
cp baseline/termbase/* <tmp>/baseline/termbase/
cp baseline/term-concepts.md <tmp>/baseline/
cp zh/shu-yu-biao.md zh/ren-ming-biao.md <tmp>/zh/
```

## 2 十条例行登记（真实命令、六项必填）

每条命令形如：

```
sep.exe termbase add --root <tmp> --kind terms \
  --key a1gate-01 --source "a1 gate test term a1gate-01" \
  --target "A1 门测试术语一" \
  --source-ref "073-A1.7 强制门测试；凭证 2026-12-04" \
  --date 2026-12-04 --owner 测试 --section A --first a1-gate-live-test \
  --definition "用于验证 073-A1.7 术语强制门的测试概念，属受控测试范畴，不进入正式词库。" \
  --subject-field "西方哲学史.古代哲学"
```

10 条键与受控域（`subjectField` 取自 `tools/data/subject-fields.json` 的 `flat` 键）：

| 键 | subjectField |
| ---- | ---- |
| a1gate-01 | 西方哲学史.古代哲学 |
| a1gate-02 | 西方哲学史.中世纪哲学 |
| a1gate-03 | 哲学传统.中国哲学 |
| a1gate-04 | 形而上学与认识论.形而上学 |
| a1gate-05 | 形而上学与认识论.认识论 |
| a1gate-06 | 价值理论.规范伦理学 |
| a1gate-07 | 价值理论.美学 |
| a1gate-08 | 科学、逻辑与数学.逻辑学与逻辑哲学 |
| a1gate-09 | 科学、逻辑与数学.一般科学哲学 |
| a1gate-10 | 科学、逻辑与数学.社会科学哲学 |

结果：10 次 `termbase add` 全部 `EXIT=0`，TBX 条目数 9,244→9,254，`counts_match=true`（日志 `a1-7-live/b-adds-10.txt`）。

写 TBX 后按真实流程渲染指称层：

```
sep.exe termbase render --root <tmp> --kind terms
```

`EXIT=0`，`entries=9254`（日志 `a1-7-live/b-render-10.txt`）。概念层 `baseline/term-concepts.md` 无 Rust/Python 写入命令（`termbase add --kind` 只接受 terms／persons；`render` 只写 `shu-yu-biao.md`／`ren-ming-biao.md`），故在临时树按表头列序追加 10 行概念行（定义＋学科域非空），模拟“新登记同时补概念行”的合规状态。

## 3 门禁运行与退出码

### 3.1 10 条合规登记（临时树补表头后）

`termbase render` 产物在 A 节开头没有表头行（A 节表头被放在约第 100 行数据之后；见 §5），为使检查器能按列名取 `键`／`裁定日期`，在**临时树**首个数据行前插入：

```
| 键 | 原文 | 译法 | 首现（slug 或书目） | 依据 | 裁定日期 |
| ---- | ---- | ---- | ---- | ---- | ---- |
```

命令：

```
sep.exe check term-concepts --strict --since 2026-12-04 --root <tmp>
```

输出（`EXIT=0`）：

```
{
  "since": "2026-12-04",
  "strict": true,
  "missing": [],
  "missing_count": 0
}
```

### 3.2 反例（第 11 条，不补概念行）

新增：

```
sep.exe termbase add --root <tmp> --kind terms --key a1gate-11 \
  --source "a1 gate test term a1gate-11" \
  --target "A1 门测试术语十一（反例）" \
  --source-ref "073-A1.7 反例；故意不补概念行；凭证 2026-12-04" \
  --date 2026-12-04 --owner 测试 --section A --first a1-gate-live-test \
  --definition "用于验证强制门反例的测试概念，故意不在概念层登记。" \
  --subject-field "价值理论.元伦理学"
```

`EXIT=0`，条目数 9,255；`termbase render` 后指称层出现 `a1gate-11`，概念层只有 10 行。

同一命令（临时树补表头后）：

```
sep.exe check term-concepts --strict --since 2026-12-04 --root <tmp>
```

输出（`EXIT=1`）：

```
{
  "since": "2026-12-04",
  "strict": true,
  "missing": [
    ["a1gate-11", "2026-12-04"]
  ],
  "missing_count": 1
}
```

结论：反例退出码 1，且只报反例一条；10 条合规登记未被误报。

### 3.3 同一反例按 render 原样（A 节表头错位）运行

命令与 §3.2 相同，但使用 `termbase render` 刚写出的 `zh/shu-yu-biao.md`（无表头）：

```
{
  "since": "2026-12-04",
  "strict": true,
  "missing": [],
  "missing_count": 0
}
EXIT=0
```

这是**假绿**：11 条新登记、10 条概念行，缺 1 条却报 0。Python 旧入口在同一输入上同样退出 0；补表头后 Python 亦退出 1（`a-python-11-headerless.txt`／`a-python-11-headered.txt`），说明两实现同源同缺陷。

## 4 初测主树未被污染

以下为初测（模板修复前）的前后哈希；复验时主树已含修复，当前哈希见 §0。

| 文件 | 运行前 SHA-256 | 运行后 SHA-256 |
| ---- | ---- | ---- |
| `baseline/termbase/terms.tbx` | `88e1138b6cee75b46d0fc6f857864e504312ae3da253284aaa3b507467fef8cf` | 同左 |
| `zh/shu-yu-biao.md` | `bf6cbcece0b299b193e7c6301b3c2a1c9f67d66de3a4af6090a6ff5ac216535b` | 同左 |
| `baseline/term-concepts.md` | `d86f5165f6459d02879a79b78cad064242df93ed7a7f723c83760831b9a4c148` | 同左 |

`git status --short` 中上述三文件均无改动；未写真实 TBX、未改 `zh/` 正文、未改 Rust。

## 5 关键发现：生产 `term-concepts` 门曾为假绿（2026-12-04 已修复）

> **修复状态（2026-12-04）**：主代理已将 `baseline/termbase/terms.tpl.md` A 节表头移至 `## A` 之后（L16）并重渲染 `zh/shu-yu-biao.md`；§0 复验确认解析器真实读取行、假绿不再复现。以下保留为问题发现时的历史记录。

**事实链**：

1. `zh/shu-yu-biao.md` 的 A 节（`## A` 在 L14）开头没有表头：首个 `|` 行是数据行 `| AI art | … |`（L16）；真正的表头 `| 键 | 原文 | … | 裁定日期 |` 出现在 L114——A 节约 100 行数据之后。B–Z 节的表头位置正确（`## B` L778、表头 L780；其余类推），但解析器只用**全文件第一个** `|` 行当表头，所以 B–Z 的正确表头也救不了全局。
2. 源头在 `baseline/termbase/terms.tpl.md`：`## A` 后直接是 `@@ROW`，表头＋分隔行被放在 A 节第 100 个 `@@ROW` 之后（模板 L114–115）；`## B` 起表头紧跟节标题（L780 起），位置正确。`termbase render` 照模板回填，于是把 A 节的表头错位带进产物。`git show HEAD:zh/shu-yu-biao.md` 同样如此，属存量形态，非本次渲染引入。
3. `sep-core/src/checks/term_concepts.rs` 的 `rows()` 把**第一个 `|` 行**当表头。A 节首条数据行（`| AI art | … |`）被当作列名；此后所有行 `r.get("键")` 均为空，`check()` 对空键 `continue`。错位的真表头行反被当作数据行（`键` 非日期，跳过）。
4. 因此 `missing` 恒为空：即使新增 11 条、缺 1 条概念行，`--strict` 仍返回 0。
5. Python `tools/check_term_concepts.py` 的 `rows()` 是同一写法，行为相同。

**影响**：A0 交付门要求的 `sep check term-concepts --strict` 在当树“可跑且绿”不构成合规证明；071 所说的“假 0”不只是“2026-12-01 后新登记 0 条”，而是**任何新登记都不会被检查**。主树实测亦为假绿：`baseline/term-concepts.md` 除表头外 0 行，`sep.exe check term-concepts --strict` 仍报 `missing_count=0`（默认 `since=2026-12-01`）。

**修复记录**：首选方案已由主代理执行（A 节表头移至 `## A` 后，见 §0），复验通过。以下保留原始建议备查。

- 首选：把 `baseline/termbase/terms.tpl.md` 中 A 节的表头＋分隔行（L114–115）移到 `## A` 之后、首个 `@@ROW` 之前，与 B–Z 节形态一致；改后跑 `termbase render` 与 `termbase render --check`，确认产物首行即表头。同时对 `persons.tpl.md` 做同类自查。
- 并行加固：`term_concepts.rs`／Python `rows()` 对“首行即数据”或“表头出现在数据之后”的表不应静默返回空集；可改为缺表头即硬错误，或按 6 列固定列序兜底。
- 修复后以本证据 §3.3 的 11 条反例回归：无表头应硬错误或仍能报 1，不得再返回 0。

## 6 产物与日志

- 主证据：本文件。
- 原始日志目录：`specs/073-residual-consolidation/results/a1-7-live/`
  - 树 A（发现假绿）：`a-adds-10.txt`、`a-render-10.txt`、`a-check-10-headerless.txt`、`a-add-11.txt`、`a-render-11.txt`、`a-check-11-headerless.txt`、`a-check-11-headered.txt`、`a-python-11-headerless.txt`、`a-python-11-headered.txt`
  - 树 B（正式序列）：`b-adds-10.txt`、`b-render-10.txt`、`b-check-10-headerless.txt`、`b-check-10-headered.txt`、`b-add-11.txt`、`b-render-11.txt`、`b-check-11-headerless.txt`、`b-check-11-headered.txt`
  - 同一二进制最终复跑：`final-check-10-headered.txt`（0）、`final-check-11-headerless.txt`（0，假绿）、`final-check-11-headered.txt`（1）
  - 复验（模板修复后，2026-12-04，首轮 `4af43b…`）：`reverify-prod-default.txt`、`reverify-prod-1204.txt`、`reverify-probe-missing.txt`、`reverify-probe-good.txt`、`reverify-temp-inputs.txt`、`reverify-adds-10.txt`、`reverify-render-10.txt`、`reverify-check-10.txt`、`reverify-add-11.txt`、`reverify-render-11.txt`、`reverify-check-11.txt`、`reverify-check-10-minus-one.txt`、`reverify-check-10-minus-one-isolated.txt`
  - 复验（冻结副本 `528bd8…`，最终）：`frozen-prod-default.txt`、`frozen-prod-1204.txt`、`frozen-render-check.txt`、`frozen-temp-inputs.txt`、`frozen-adds-10.txt`、`frozen-render-10.txt`、`frozen-check-10.txt`、`frozen-add-11.txt`、`frozen-render-11.txt`、`frozen-check-11.txt`、`frozen-check-10-minus-one-isolated.txt`
  - 收尾构建 `2f2e9f…` 的活性探针：`frozen-probe-missing.txt`（1）、`frozen-probe-good.txt`（0）
  - 报告时点构建 `3d5f41…` 的生产 check：`latest-prod-default.txt`（0）
- 临时树与冻结副本已删除；复现按 §0–§3 命令重建。
