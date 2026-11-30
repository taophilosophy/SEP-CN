# R5 抓取栈迁移（T070–T074）

- 日期：2026-12-01
- 实现：`sep-core/src/http.rs`（ureq 传输层）、`src/parser.rs`（词条/目录/archinfo）、`src/fetch.rs`、`src/fetch/{entry,all}.rs`
- 命令：`sep fetch [--only SLUG] [--config A|B] [--dry-run] [--limit N] [--resume] [--no-convert]`
  - `sep fetch entry <slug...> [--force] [--archive-edition ED]`
  - `sep fetch catalog [--parse-only HTML] [--snapshot-only]`
  - `sep fetch audit [slug...|--all] [--no-fix]`
  - `sep fetch drift [--latest|--fetched HTML]`

## T070 fetch_all（tokio multi-thread）

- 编排：tokio multi-thread（worker 4）＋`spawn_blocking`（ureq 阻塞客户端），阻塞线程上限＝通道数（A=16／B=64）；共享台账 `Mutex<BaselineState>`，网络期间不持锁。
- unchanged 不写盘不动钉：与 `baseline/entries.json` 主钉及全包 hash 对照；`action` 定点重抓实测 `unchanged=1`，`git status` 无源码/台账变化。
- dry-run：`total 1873／resume_skip 0／would_fetch 1873` 与 Python 全等；`--resume`（1873 全齐 → 0 待抓）与 `--only`／`--config A --limit 5` 变体均全等。
- 留痕：`script/http-log.jsonl`（逐请求 status/bytes/sha256/attempt）、`script/fetch-all-log.jsonl`（逐 slug）、`script/fetch-all-status.json`（每 25 条与收尾检查点）。
- 转换层：默认仍委托 `python tools/yuanwen.py`（分块 80 件）；转换器迁移不在 R5 任务范围，边界已记。

## T071 并发压测（限定规模）

| 配置 | 通道 | 件数 | 墙钟 | unchanged | 失败 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| A | 16 | 8 | 3.7 s | 8 | 0 |
| B | 64 | 8 | 3.0 s | 8 | 0 |

- 逐请求留痕完整；观测窗口内 429／5xx／封禁页 0；一键降并发＝`--config A`。
- 未做 1873 件全量压测（避免对上游造成无必要负载）；全量口径只有 dry-run 计数，加速比数据限于上表。

## T072 fetch／fetch_entry／fetch_catalog／fetch_audit

- `parser.rs`：自写 HTML 词法＋块解析、archinfo、contents.html 目录栈解析；离线对拍：
  - `parser.parse_catalog_full`：items 1873／alias_rows 652／cluster_mothers 187，与 Python 全等；
  - `parse_entry`：action／habermas／digital-art 块数与全字段全等（573／570／182 blocks）；
  - `parse_catalog`（旧接口）用于快照 diff。
- `fetch_entry`：主件/notes/补充/图片/js/css/archinfo 全链；双账语义（同钉不写盘、未搬运分歧拒抓）、`files[]` 并集保留、journal lock 事件；`changed/gone` 判据与 Python 同口径。
- `fetch_catalog`：contents.html → 快照落盘 → 解析 → baseline/catalog.json → 与上一快照 diff；`--parse-only` 与 `--snapshot-only` 离线面可用。
- `fetch_audit`：离线 `--no-fix` 全库 1873 件与 Python 全等（complete 1872、可补抓 1）；`--fix` 联网补抓未迁移（显式 exit 3）。
- 黄金：`fetch_catalog_parse`、`fetch_entry_parse`、`fetch_audit`、`fetch_all_dryrun`；parity 4 项。

## T073 catalog_drift

- 四方差集（上游快照 vs catalog 账／SUMMARY／mu-lu-s）＋挂起集；`--latest` 离线输出与 Python 完整 JSON 相等（changed false）。
- 黄金 `catalog_drift`（`generated_at` 动态）；parity 测试。
- `--assembly`（B3.2 装配核验）仍留 Python：依赖 `rebuild_catalog` 构建管线，不在本项。

## T074 `sep fetch --only <slug>`

- 实测 `sep fetch --only action --config A --no-convert`：2.5 s，`unchanged=1`，退出 0；`baseline/entries.json` 与 `html/action/**` 无改动，主钉一致。

## 安全与边界

- 依赖准入：`ureq 3.5.2`（rustls＋ring）＋`webpki-roots 1.0.12`（CDLA-Permissive-2.0，Mozilla CA 根数据）；`deny.toml` 增列该许可并记录于 `rules/adr/0101-R5抓取依赖与CDLA许可准入.md`；`cargo deny check licenses bans sources advisories` 全通过。
- URL 白名单（http/https、`plato.stanford.edu`／`www`、端口 80/443、禁 userinfo）；重定向逐跳复核；4xx 不重试、429/5xx/网络错误指数退避（1s、2s），重试耗尽显式失败。
- `--net` 活体外链检查（en_source）与 `fetch_audit --fix` 仍未迁移；调用显式 exit 3。
- 网络黄金不可复现，故黄金面均取离线模式；活体证据为本文件所列定点/限量实测。

## 验证

```text
fetch_all --dry-run（及 --resume/--only/--config/--limit 变体）：Rust == Python
fetch_catalog --parse-only：items/alias_rows/cluster_mothers 全等
fetch_entry --parse-only：3 件全等
fetch_audit --all --no-fix：全库全等
catalog_drift --latest：全等
活体：--only action unchanged；A/B 各 8 件 0 失败
黄金 5 项；parity 5 项
```
