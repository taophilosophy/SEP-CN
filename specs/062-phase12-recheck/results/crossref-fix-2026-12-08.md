# 转换层交叉引用修复（2026-12-08）

## 范围

| 词条 | 问题 | 条数 |
| ---- | ---- | ---- |
| computational-complexity | 正文表格 `../logic-*/` 缺字母目录（上游以 `/entries/` 平铺为基准） | 12 |
| emily-elizabeth-constance-jones | Related Entries `Langer.md`/`Moore.md`/`Psychologism.md` 大小写与本地文件名不符 | 3 |
| buddhism-tiantai | 表格 `notes.html#note-1/2/3`；notes.html 已镜像并转成文末脚注定义 | 3 |

## 根因

- `yuanwen.inline_to_md._link` 对 `../<slug>/` 这类 SEP 相对条目链接没有分支，旧行为直接丢链接；ADR-0122 的本地化由事后归一脚本完成，转换器重转会回退。
- 原样透传的 HTML 表格不经过 `<sup>` 脚注分支，`notes.html#note-N` 残留为链接。
- ADR-0122 归一用 href 末段原样大小写，未按本地实际文件名校正。

## 落点（转换器；补丁池不适用）

- 补丁池 C2 准入只允许空白差或标记差；`../logic/`→`../l/logic.md`、
  `notes.html#note-1`→`#fn-note-1`、`Langer.md`→`langer.md` 都是链接目标变更，不能入池。
- `tools/yuanwen.py`：
  - `_link` 增 SEP 相对条目分支：`../<slug>/` → `../<letter>/<slug>.md`，
    仅当本地有该主条目（未收录保留旧行为，不制造死链）；锚点保留。
  - `fix_crossrefs()` 在 `restore_cross_block_math` 后统一执行（幂等）：
    表格 `notes.html#note-N` → `#fn-note-N`（仅同名脚注定义存在）、
    正文缺字母目录、Related Entries 段本地化（含缺失项按 ADR-0122 写本地路径）、
    本地链接大小写按实际文件名校正。
- `html/` 零改动；`en/` 由重转生成，未手改。

## 重转与验证

```sh
python tools/yuanwen.py computational-complexity emily-elizabeth-constance-jones buddhism-tiantai
python tools/tests/test_yuanwen.py            # 88 tests OK
python tools/check_yuanwen_fidelity.py --slug <each>   # issue_total 0 ×3
```

站点重建（builder → zola）后 `tools/linkcheck.py public`：

- 修复前：`broken=75`（目标不存在 71 + 锚点不存在 4）；
- 修复后：`broken=17`（目标不存在 0 + 锚点不存在 17）。

残留：`computational-complexity` 的 `#PosWorSem`/`#ModAxiConFra` 等 17 条锚点不存在，
属锚点映射/标题 id 范畴，按用户裁定交其他会话处理。
