# A1.10 subjectField 受控表：执行证据

- 日期：2026-12-04
- 任务：073-A1.10（源 071 §12 开放项）
- 状态：完成（表已建、校验器已跑、正反两例均符合预期）
- 产物：
  - `tools/data/subject-fields.json`（SHA-256 `89e87274206c80d9aa9d7c6cccf0a688ee74854ab5025d78665a185842ea4a24`）
  - `specs/073-residual-consolidation/bin/a1_subject_fields.py`（SHA-256 `10b1cc7de118a27dfce79786876f741677978b3ea74b585a000f1ecc30d576bd`）
- 源：`zh/mu-lu-s.md`（SHA-256 `4d6128298b558f8d50eaae2e8fd5e092d987e56cbea2833f47649eaa96f7eac3`）

## 表结构

- `schema`：`subject-fields/v1`；`version`：`1`；`separator`：`.`；`source`：`zh/mu-lu-s.md`。
- `level1`：5 个一级域，按 mu-lu-s 文档顺序（`# 前言`／`# 关于` 已排除）：
  西方哲学史、哲学传统、形而上学与认识论、价值理论、科学、逻辑与数学。
- `fields`：5 项，每项 `{level1, level2[]}`，共 36 个二级分区（5／8／6／8／9）。
- `flat`：36 键映射，键＝`一级域.二级域`（canonical 取值），值＝`{level1, level2}`。分隔符 `.`，每键恰一个。
- 新增二级域须先改本表并重跑校验；表外取值即自由文本，禁。

## 标准依据（联网核证，2026-12-04）

- **ISO 30042:2019 Annex B**：`subjectField` 为 TBX 标准数据类别，定义取 ISO 12620:1999 “A field of special knowledge”；学科域可按层级细分（subfields，以层级索引表示），并非只允许单层平表。来源：TBX Info DC-489（https://www.tbxinfo.net/datcat/dc-489/）。
- **ISO/TS 24634:2024**（Edition 2，2024-10，ISO/TC 37/SC 3）：专门规定学科域与概念关系在 TBX 中的表示，本表的两段式层级与其“学科域可分层”口径一致。来源：https://www.iso.org/standard/87352.html。
- 落地差异：标准允许至多约 9 层，本表当前固定两段（`一级域.二级域`）并以 36 个二级分区为闭集；需要第三段时按本文件末尾备注升 `version`，不得就地追加自由文本。此为**有意收窄**，不是“符合标准”的认证声明。

## 正例（表与 mu-lu-s 一致）

命令：

```
python specs/073-residual-consolidation/bin/a1_subject_fields.py
```

输出（退出码 0）：

```
JSON: C:\Users\ykla\Documents\SEP-CN\tools/data/subject-fields.json
mu-lu-s: C:\Users\ykla\Documents\SEP-CN\zh/mu-lu-s.md
separator: '.'
level1: 5
  西方哲学史: 5
  哲学传统: 8
  形而上学与认识论: 6
  价值理论: 8
  科学、逻辑与数学: 9
level2 total: 36
flat keys: 36
duplicate level2: 0
fields coverage: 36/36
flat coverage: 36/36
OK: 5 一级域 / 36 二级分区全覆盖 / flat 36 键 / 无重复 / 自由文本 0
```

结论：36/36 全覆盖；无重复；分隔符唯一且正确；`flat` 与 `fields`／mu-lu-s 三方一致。

## 反例（证明校验器可红）

在临时目录复制 JSON 并删除 `flat` 的 `西方哲学史.古代哲学` 键，指向副本运行同一校验器：

```
python specs/073-residual-consolidation/bin/a1_subject_fields.py --json <tmp>/subject-fields-broken.json
```

输出（退出码 1）：

```
flat keys: 35
fields coverage: 36/36
flat coverage: 35/36
FAIL (2):
  - flat 映射应为 36 键，实为 35
  - flat 与 fields 不一致：缺 ['西方哲学史.古代哲学']；多 []
EXIT=1
```

结论：校验器对缺键会退出 1，不是只会打印“全绿”。

## 备注

- 本任务只建表与一次性校验，不改 Rust、不改真实 TBX。I 组消费时以 `flat` 键集为唯一允许取值集。
- 表内取值是“一级域.二级域”两段式；若未来需要第三段（如 `…逻辑学与逻辑哲学.模态逻辑`），须升 `version` 并同步改校验器与 I 组读取逻辑，不得就地追加自由文本。
