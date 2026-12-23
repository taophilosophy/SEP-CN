# 0106. 登记表 TBX 唯一机器载体与 Markdown 装配化

**状态**：accepted | **日期**：2026-12-01

## 背景

术语表 `zh/shu-yu-biao.md` 与人名表 `zh/ren-ming-biao.md` 长期是登记册的事实源；ADR-0086／ADR-0094 已建 TBX-Core 导出与 10 条迁移样本，但全量切换未发生，两表仍是过渡期机器载体。`specs/069-tbx-standardization` rev 16 已获原则批准，要求 TBX 为唯一机器载体、MD 降为装配产物、工具链全 Rust、不使用数据库。本 ADR 固定载体、标识、序列化与回退口径，作为 WP-01 的实施依据。

## 决定

1. **唯一机器载体**：术语与名人的机器载体固定为 `baseline/termbase/terms.tbx` 与 `baseline/termbase/persons.tbx`；`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 为 TBX 渲染的装配产物，禁手改。不设 JSON 中间层，不使用任何数据库（含临时库）。
2. **标识**：`@id`＝`t-`／`p-`＋`sha256(key)` 前 16 位十六进制；键原文入 `descrip type="key"`；改键时旧 id 入 `descrip type="formerId"`，不合并撞形。
3. **profile**：`tbxHeader` 声明 `profile`（`sep-cn/term`／`sep-cn/person`）、`profileVersion`、`sortProfile`；术语与人名的字段序、必填、空值纪律与计数摘要写入 `baseline/termbase/tbx-profile.md`，实现与文档同版本。
4. **序列化**：固定元素序与属性序、两空格缩进、LF、末换行；无注释、无时间戳、无生成器版本串。同一记录集两次序列化字节一致。
5. **写回路径**：编辑一律走 `sep termbase` 子命令；`extract` 为一次性入口，跑完封存；`render` 为两 MD 的唯一写者；`check-md` 拦手改。
6. **parity 与 Python**：WP-02 的 G9 以 Rust 生产格式为准；为使 `tools/term_tbx.py` 可作对跑参考，仅允许对 ID、header、key 描述与排序做最小对齐，不新增功能；对齐后仍须逐字节对跑，差异逐条登记；T028 在 parity 通过后删除 Python 版。
7. **回退**：TBX 或 MD 损坏时用 git 快照恢复；不得手改 TBX；`termbase repair`／`rebuild` 在 WP-07 提供。回退不改变本 ADR，撤销须另立 ADR。
8. **边界**：补丁与勘误不以 TBX 承载（ADR-0085／ADR-0076）；TBX 不承载词条元数据、任务账、原始字节。

## 后果

- 两份 MD 由事实源变为生成物；读取器继续读 MD，迁移期输出应不变。
- 载体表述须同步 `rules/03`、`rules/01` 与宪法 III；旧 ADR 不改写，由本 ADR 承接。
- 全量切换前仍以两 MD 为可用视图；parity 未过不得删 Python、不得宣布切换完成。
- 新增 `baseline/termbase/` 目录与 profile 文档；不新增根级条目，不新增数据库或 JSON 层。
