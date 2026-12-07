# Mimosa 路径穿越告警修复（trial.py／divergence.py，2026-12-07）

Mimosa 在提交前门禁中反复报告两组高危“路径穿越”：

- `specs/060-six-axis-quality-gates/bin/trial.py`：38、45、57、64、71、94、173 行
- `tools/divergence.py`：317、395、396、397、426 行

## 定性

两处都属本机 CLI 工具，路径来自操作者参数或仓库账目，不是服务端请求；但原实现确实把
`slug`／路径直接拼进 `open()`，缺少显式边界检查。按“修复而不豁免”处理。

## 修法

`trial.py`
- 新增 `safe_slug()`：只允许 `[A-Za-z0-9-]`，首尾为字母或数字，拒绝 `../`、绝对路径、分隔符。
- 新增 `state_file()`：所有 `state/axis/*` 写入统一经 `tools.common.contained_path()`，真实路径必须留在
  `STATE` 内。
- `find()` 改用 `contained_path(ROOT, "zh", slug[0], slug + ".md", root=ROOT)`；同时修正原先漏掉
  `zh/` 的路径拼接（试跑 `abduction` 已能定位 `zh/a/abduction.md`）。
- 试金石报告 `trial-report.json` 也经 `contained_path(..., root=ROOT)`。

`divergence.py`
- 三方合并的三个临时件改由 `tempfile.NamedTemporaryFile(prefix="part-", dir=tmpdir, delete=False)`
  生成文件名，不再把外部字符串拼进临时路径。
- 冲突三件、快照件、`en/` 目标文件统一经 `contained_path()`（快照另加 `root=ROOT`）。
- `carry`／`register`／`patch` 的 `full` 路径改为 `contained_path(ROOT, p, root=ROOT)`。
- 临时文件名 `_safe_component()` 收敛 slug 为单层安全片段。

## 验证

- `python -m py_compile` 两文件通过。
- `trial.py`：`find('abduction')`、`find('18thGerman-preKant')` 命中；`../etc`、`a/b`、`/abs`、`x..y`
  全部拒绝；单条试跑六器 gate 全 pass（生成的 `trial-report.json` 已还原）。
- `divergence.py`：`list` 正常；`_three_way_merge(b'a\n', b'a\n', b'b\n')` 返回 `(b'b\n', 0)`。
- Mimosa 聚焦扫描 `scan-2026-12-07T01-25-32.667Z-cee991b2bb24`：两文件 findings 为 0
  （项目全量仍有既有 1057 high，未在本次范围；本次只清除提交门禁反复点名的这两组）。

## 边界

本次不改变工具功能语义；`args.new`／`args.merged` 仍是操作者显式给定的文件路径（读取目标文件，
不是落盘边界）。`NOTICE`／`CHANGELOG` 等历史/法律文本不在此次清理范围。

## 追加：同批门禁点名的其余文件（2026-12-07）

- `tools/rebuild_dir.py`：写入 `rewrite_toc`／`cmd_stubs`／`cmd_rebuild`／`toletters`／`flatten` 的
  路径统一经 `contained_path(ROOT, …, root=ROOT)`，写盘改 `Path.write_text`。
- `tools/cnki_query.py`：新增 `_ALLOWED_HOSTS`（`api.termonline.cn`、`www.termonline.cn`、
  `dict.youdao.com`）与 `_checked_url`；所有请求走 `_PinnedHTTPSConnection`：仅 https、
  解析后拒绝私网/环回/链路本地/保留地址、连接钉在已校验 IP、SNI 用原主机名、禁止 3xx 重定向。
  凭证路径经 `contained_path(outdir, safe_key(key)+".json")`，写盘改 `Path.write_text`。
- `tools/tests/test_six_axis.py`：临时文件写入改 `Path.write_text`。
- 验证：`py_compile` 三文件通过；`TestSixInstruments` 8 项 OK；`rebuild_dir.py check` 可运行
  （断链计数为既有状态）；`_checked_url` 接受三主机、拒绝 http 与未知主机；`_public_ip('127.0.0.1')`
  拒绝；`_PinnedHTTPSConnection` 可构造。

