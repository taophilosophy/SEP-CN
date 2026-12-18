# A5.1 账外 77 件补登报告（2026-12-06）

> **2026-12-18 复核整改**：`results/supplement-ledger-gap.tsv` 的 verdict/action 列曾被提交 `926c2abfe`（仅修 LF 的提交）误在 apply 后重跑 triage 覆盖为 77 行全 `误判`；已按 `50cf00845` 恢复正确内容并保持 LF（闭包补抓 72／上游残留 5／误判 0），`baseline/entries.json` 实际结果复核一致（77 路径均在 `files[]`、`orphan_retained=true` 5 条）。冻结 Python 脚本不再作活跃命令；新增 Rust 测试 `sep-core/tests/a_group_evidence.rs` 守护。

- 任务：073-A5.1（源 071-T063）账外 77 件补登：逐件定性（闭包补抓／上游残留／脚本误判），补 `files[]` 或 `orphan_retained`；77 件 0 未判；不动 `html/`。
- 基线：HEAD（A2.6／A2.1 之后）；输入 `specs/071-az-term-person-sweep/results/supplement-crosswalk.json`（545 件、unledgered 77）。
- 结论：完成。77 件全部定性并写回 `baseline/entries.json`：闭包补抓 72、上游残留 5、脚本误判 0；`orphan_retained=true` 5 条；`html/` 未动。

## 1 定性与判据

| 定性 | 件数 | 判据 | 处置 |
| ---- | ----: | ---- | ---- |
| 闭包补抓 | 72 | `class ∈ {body, chain}`（包内 index／notes／次级页引用），或 `cross` 且本包含入边（shared 归属含包） | 追加 `files[]`，`kind=supplement`，`sha256`／`bytes` 取自现文件 |
| 上游残留 | 5 | `class=orphan`（无入边），或 `cross` 且本包无入边 | 追加 `files[]` 并标 `orphan_retained: true`，不补抓 |
| 脚本误判 | 0 | 已逐件核 `files[]` 同名 basename（大小写不敏感）与 notes 承载，均无命中 | — |

分类明细：`body 59`、`chain 12`、`orphan 4`、`cross 2`；cross 两件处置不同——`logic-deontic/supplement.html` 有本包入边（figdesc／index／notes）判闭包补抓；`idiolects/appendix.html` 无本包入边判上游残留。

## 2 写回

- 文件：`baseline/entries.json`（indent=2、无末换行、LF；`updated_at` 更新为写入时刻）。
- 规模：+468 行／−1 行（77 条 × 6 行＋updated_at）；追加式写入，不改既有 `files[]` 顺序。
- 原子性：脚本先序列化到内存再整文件写入；行尾显式 `newline="\n"`（Windows 文本模式默认 CRLF 的坑已规避，首轮试写已回滚）。

## 3 证据与门禁

| 项 | 命令／文件 | 结果 |
| ---- | ---- | ---- |
| 定性清单 | `results/supplement-ledger-gap.tsv` | 77 行，0 未判；sha256／bytes／入边证据齐 |
| 定性脚本 | `bin/a5_1_triage.py` | 退出 0；`count=77`；`闭包补抓 72／上游残留 5` |
| 写回脚本 | `bin/a5_1_apply.py` | 干跑 `added=77`；`--go` 后 diff +468/−1 |
| 补登完整性 | 现查 | 77 路径全部在 `files[]`；`orphan_retained` 5 |
| 保真门 | `sep check fidelity --gate` | 2,418 件、issue 0 |
| 镜像完整性 | `sep check en-integrity --all` | `problems: []` |
| 目录四方 | `sep check catalog-network --gate` | 全绿（1,873） |
| 基线核 sha | `sep audit baseline actualism-possibilism-ethics albo-joseph aristotle-de-motu` | `hash_ok=12`、`hash_fail=[]`、`missing_files=[]` |

## 4 未做

- 未改 `html/`、未补抓网络件（闭包补抓指“补登记”，文件本已在盘）。
- 未改 `baseline/catalog.json`／`bundles.json`：bundle 是包内全量清单正本（A5.2），与 entries.files 是两账；本轮只补抓取账。
- 77 件仅 5 件标 `orphan_retained`，未删除任何盘上文件。
