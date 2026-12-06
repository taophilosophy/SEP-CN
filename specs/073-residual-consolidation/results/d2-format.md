# D2 分行键格式统一

- 日期：2026-12-05
- 范围：分行键（带限定语括注的登记键）格式规范、存量清点与 D1 后新键合规检查
- 依赖：D1（本批 0 分行）；A1.1（Rust 关系审计）
- 产物：`bin/d2_check_keys.py`、本报告、`persons.tbx`／`zh/ren-ming-biao.md` 4 处改名
- 状态：完成

## 1 格式裁定（与 071 §7.2 旧例的冲突处置）

071 §7.2 写作 `原键（限定语）`（全角括号），但 2026-11-21 已执行 **键形归一**：全角括注／斜线改半角，键须为源语形；TBX 依据列现有 80 条“键形归一 2026-11-21”记录，且 4 个残留全角键为存量孤例。**后者晚出且已批量落地，D2 采用之**：

- 分行键形：`原键(限定语)`，**半角圆括号**。
- 限定语：2–8 字，取学科域或义项特征；不得与既有括注冲突。
- 由旧键拆出时 `formerId` 记旧 id（`sep termbase rename` 自动写入）。
- 071 §7.2 的全角示例视为**已被 2026-11-21 键形归一取代**；需在 Z6 的 changelog／ADR 说明中同步，避免后续再按全角执行。

## 2 D1 新键

D1 判真实登记 50 行全部并键、0 分行（旧口径 52 含 2 行代码围栏示例），故本批 **无新分行键**。D2 的“新键 100% 合规”落在 4 个存量全角键的统一上。

## 3 存量清点与统一

修复前（2026-12-05 开工基线）：

| 项 | 数 |
| ---- | ----: |
| 带括注键总数 | 326（半角 322＋全角 4） |
| 全角括注（违规） | 4 |
| 限定语 >8 字（历史遗留） | 168 |

4 个全角键均在人名表，且为同名分立所需的消歧限定语：

| 旧键 | 新键 | formerId |
| ---- | ---- | ---- |
| `Gautama（正理）` | `Gautama(正理)` | `p-8face88395af7521` |
| `Hipparchus（毕达哥拉斯派）` | `Hipparchus(毕达哥拉斯派)` | `p-bede218c07b827f6` |
| `Samantabhadra（耆那）` | `Samantabhadra(耆那)` | `p-cd74d35a56ae33d1` |
| `Vardhamāna（新正理）` | `Vardhamāna(新正理)` | `p-a66a97d2e6968e8a` |

命令：

```bash
sep termbase rename --kind persons --old "<旧键>" --new "<新键>" --date 2026-12-05
sep termbase render --kind persons
```

限定语字数：2／6／2／3，均在 2–8 内。旧 id 已入 `formerId`，可追溯；`date` 为改名日期（rename 语义）。

## 4 合规检查

```bash
python specs/073-residual-consolidation/bin/d2_check_keys.py \
  --new "Gautama(正理)" "Hipparchus(毕达哥拉斯派)" "Samantabhadra(耆那)" "Vardhamāna(新正理)"
```

输出（退出码 0）：

```text
keys=14177 half=326 full=0 legacy_long_qualifier=168
new=4 bad=0
  formerId Gautama(正理): p-8face88395af7521
  formerId Hipparchus(毕达哥拉斯派): p-bede218c07b827f6
  formerId Samantabhadra(耆那): p-cd74d35a56ae33d1
  formerId Vardhamāna(新正理): p-a66a97d2e6968e8a
```

历史遗留 168 个长限定语（如 `actualism (population ethics)`）为存量，不在 D2 “新键”范围，不追溯重命名；若后续统一，须单独立卡并逐键评估，禁批量机械改。

## 5 门禁

```text
sep termbase check --kind persons --idempotent  → ok=true, entries=4935, idempotent=true
sep termbase check --kind terms   --idempotent  → ok=true, entries=9244, idempotent=true
sep termbase render --kind persons --check      → up_to_date=true
sep termbase render --kind terms   --check      → up_to_date=true
sep termbase relations --all                    → 25 撞形／510 别名／50 多义（2026-12-06 口径；旧记 27／511／52 含并键前状态与代码围栏示例）
```

## 6 发现的独立问题（交 D7／Z）

`baseline/termbase/persons.tpl.md` 末尾有 **43 行字面数据行**（L5082–L5124，如 `von Plato, Jan`、`Zuse, Konrad`），不在 `persons.tbx` 中；模板共有 4,935 个 `@@ROW:` 标记，恰好对应 TBX 条目，43 行是模板代码围栏内的格式示例。因此这 43 行绕过了 TBX 单一事实源（ADR-0106），且 `termbase relations` 原解析器会把它们计入登记行（14,220 而非 14,177）；2026-12-06 复核已在 Rust／Python 解析器补代码围栏跳过，示例仍保留作文档。D2 不改动其内容，迁入 TBX 事项仍交 Z7／另立小卡。
