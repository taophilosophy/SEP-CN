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
  `notes.html#note-1`→`#fn-note-1`、`Langer.md`→`langer.md` 都是链接目标/大小写变更，不能入池。
- 正式流程 `sep convert entry`（Rust，`sep-core/src/yuanwen/inline.rs`）：
  - `normalize_entry_slug`：SEP 旧 URL 大小写不敏感；本地主条目实测 0 个大写开头，
    首字母大写整体小写（Langer/Moore/Psychologism 判例），数字开头
    `18thGerman-preKant` 保留原大小写；
  - `entry_slug_from_href` / `entry_slug_from_absolute` 归一 slug，并排除 `assets`；
  - SEP 条目链接本地化时保留 `#anchor`（修复 `#KolmCompRand`／`#HaltProbEnts`／
    `#ShorAlgo` 被丢弃）；notes.html 分支原已存在，表格转 Markdown 后 `[^note-N]` 生效；
  - normalize 模式：含 `notes.html#` 的表格不保留 HTML（HTML 透传会让引用变成手写锚点，
    Zola 认为脚注定义未被引用而丢弃）；空表头列补 `&nbsp;` 以满足 MD060
    `aligned_delimiter`；`inline::fix_crossrefs` 在 normalize 后兜底透传 HTML 的 href。
- 同步 `tools/yuanwen.py`（旧入口／parity）：`_link` 增相对/绝对 SEP 条目本地化与
  大小写归一；`fix_crossrefs()` 兜底表格 notes 锚点、缺字母目录、Related 段本地化、
  本地链接大小写校正（幂等）。
- `html/` 零改动；`en/` 由重转生成，未手改。

## 重转与验证

```sh
# 正式流程（Rust，normalize 归一并过 en lint）
sep-core/target/debug/sep.exe convert entry <slug> --write --normalize --root .
# 旧入口／parity（Python）
python tools/yuanwen.py <slug>...
python tools/tests/test_yuanwen.py            # 88 tests OK
cargo test --lib yuanwen::                    # 68 passed
python tools/check_yuanwen_fidelity.py --slug <each>   # issue_total 0 ×3
bun x markdownlint-cli2@0.24.2 --config .markdownlint-cli2.jsonc \
  --no-globs "en/**/*.md"                     # 2421 files, 0 issues
```

站点重建（builder → zola）后 `tools/linkcheck.py public`：

- 修复前：`broken=75`（目标不存在 71 + 锚点不存在 4）；
- 修复后：`broken=17`（目标不存在 0 + 锚点不存在 17）。

残留：`#KolmCompRand`、`#PosWorSem`、`#ModAxiConFra` 等 17 条锚点不存在，
属上游锚点与本地标题 id 映射范畴，按用户裁定交其他会话处理。
