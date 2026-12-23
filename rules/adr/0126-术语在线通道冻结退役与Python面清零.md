# 0126. 术语在线通道冻结退役与 Python 面清零

状态：accepted　日期：2026-12-16（用户当轮裁定：A2.8 留项终局采“另立 ADR 冻结退役”）

## 背景

`073-A2.8`（源 070-T037）的术语在线四件（`termonline_token.py`／`tl_browser_batch.py`／`tl_crawler.py`／`tl_jwt_crawl.py`）按 ADR-0113 显式留项：JWT 会话 2026-11-27 过期，无法做试金石与 parity；2026-11-14 起该通道已只作存量凭证通道、不再新增查询。四件当前依赖 `cnki_query.py`（retire）、`common.py`、`register_lib.py`；其 Python 测试 `tools/tests/test_cnki_query.py` 是 `tools/tests/` 最后一个测试文件。A 组收口要求“仓内可执行面清零”（073 rev 4）与 `tools/*.py` 为空（A3.2／A3.3／A3.8），留项与其依赖构成唯一剩余障碍。

2026-12-16 用户就 A2.8 处置裁定：**另立 ADR 冻结退役**（不迁 Rust、不引入 DPAPI／浏览器自动化依赖）。

## 决策

1. **冻结退役**：`termonline_token.py`、`tl_browser_batch.py`、`tl_crawler.py`、`tl_jwt_crawl.py`、`cnki_query.py` 不再作为 `tools/` 在盘工具维护，按 A3.2 退役流程 `git rm`；`tools/tests/test_cnki_query.py`、`tools/tests/contained_io.py`、`tools/tests/__init__.py` 与 `tools/__init__.py` 随最后的 Python 测试一并删除。代码与历史行为保留在 Git 历史，可从对应删除提交回溯；`tool-inventory.json` 逐件标删（删除日期与提交）。
2. **依赖闭合**：转换器链三件（`yuanwen.py`／`parser.py`／`en_patch_lib.py`）按 A2.3 的 A0.0 复核＋验收结论先行删除；此后 `common.py`、`register_lib.py` 在本仓无 Python 消费者，同批删除，不留空壳共享库。
3. **口径**：本次为**退役**而非“已迁 Rust”。`cnki_query` 仍记 `retire`；术语在线四件在台账记 `missing→deleted`（退役豁免，原因指向本 ADR）。ADR-0113 的①（留项）与④（不得删）由本 ADR 取代，其余条款（不新增依赖、凭证纪律、复评条件）保留为历史口径；未来如用户提供有效会话并要求重抓，须从 Git 历史取回四件并按 ADR-0113 第 3 条重新做 ≥3 试金石，不得直接复活为在盘工具。
4. **收口记录**：A2.8 以本 ADR 关闭（冻结退役，非迁移完成）；A3.2／A3.3／A3.8 以本 ADR 为 `tools/*.py` 清零依据；`rules/05/tools.md` 对应行标删并注本 ADR。

## 后果

- 正面：`tools/*.py` 归零，A3.2 退役、A3.3 零 Python 门禁、A3.8 `python-zero` 门可按“仓内可执行面清零”收口；不再为休眠通道保留 Python 依赖面。
- 负面：术语在线重抓能力仅存于 Git 历史；若需要复用须重新恢复并补试金石（ADR-0113 第 3 条）。
- 跟进：A3.4 移除 `unittest` 门与 CI Python 面（CodeQL python、`checks.yml` setup-python、`sonar.yml` python 规则键）；`rules/05/tools.md`／`rules/03-terminology.md` 的命令与消费面表述同步。

## 补记（2026-12-17，A3.4 落地）

A3.4 落地 Python 面清零时，ADR-0098 的根级 Python 项目条目（`pyproject.toml`、`uv.lock`）与 `.venv` 本地态随 Python 依赖面清零一并退役：删除两文件、`rules/layout.json` v4 移除三条、`rules/01-repository-structure.md` 同步；ADR-0098 标 `superseded（0126）`。CI 面移除 `checks.yml` setup-python、`codeql.yml` python 语言位、`sonar.yml` 4 条 python 规则键与 `unittest` 过渡门，并以 Rust 新门 `sep check python-zero`（`checks/python_zero.rs`）防复发，进入 `check --all` 门禁矩阵。
