# I31 T049 别名归并复核（2026-12-20）

- 对象：`baseline/termbase/persons.tbx` 中 `alias` 多值（`；` 分隔）的 5 条记录，以及 `terms.tbx` 别名链。
- 口径：`norm_key` B 折叠键（剥 `*`、NFD 去组合符、空白归一、casefold）；逐 alias 值与两表全部 key／alias 交叉核，含括注剥除后的简形。

## 结果

| 人名键 | alias 值 | 结论 |
| ---- | ---- | ---- |
| ʿAbd al-Laṭīf al-Baghdādī | عبداللطيف البغدادي；Abd al-Latif（简形） | 同人异写／简形，无跨名冲突 |
| Cordemoy, Géraud de / Géraud de Cordemoy | Géraud de Cordemoy；Cordemoy | 同人姓／全名，无跨名冲突 |
| Dashtakī, Ghiyāth al-Dīn Manṣur | Ghiyāth al-Dīn Dashtakī；Ghiyat-al-Din Dashtaki | 同人转写变体，无跨名冲突 |
| Qummī, Qāḍī Saʿīd | Saʿīd al-Qummī；Saʿīd Qummī | 同人转写变体，无跨名冲突 |
| Shīrāzī, Quṭb al-Dīn | قطب الدين الشيرازي；古特布丁·设拉子（旧译）；库特卜丁·设拉子（旧形） | 同人原文／旧译，无跨名冲突 |

- 5 条多值 alias 均为同一人物的异写、简形或旧译；`terms.tbx` 别名链（含单值 alias）零重合；与其他人名 key／alias 零重合（含剥括注后简形）。
- 0 条需判未分；未并键、未改 `persons.tbx`。
- 复算校验：`sep-core/tests/i31_alias.rs`（1 例）读取两表验证 5 条多值 alias 及零冲突。
- I 组由 3／35 进为 4／35；合计 119 单元中 72 完成／47 剩余。
