# 070 T034：detect_updates 迁 Rust（2026-12-02）

- 范围：`tools/detect_updates.py` → `sep detect-updates`。
- 实现：`sep-core/src/detect_updates.rs`；复用 `http::get`、`parser::parse_archinfo`、`summary_sync::utcnow_iso`。

## 1 离线全字段对拍

夹具：`script/tmp/archive-q/new.html`、`script/tmp/archive-q/sep.xml`。

```text
python tools/detect_updates.py --new-html <new> --feed <feed> --no-write
sep --json --root . detect-updates --new-html <new> --feed <feed> --no-write
```

| 字段 | Python | Rust | 相等 |
| ---- | ----: | ----: | ---- |
| window_months | 3 | 3 | 是 |
| sources | new_html=local:new.html、feed=local:unavailable | 同 | 是 |
| from_web | 1 | 1 | 是（逐条全等） |
| from_web_undated | 0 | 0 | 是 |
| synced_skipped | 78 | 78 | 是 |
| verified_same | 0 | 0 | 是 |
| from_rss | 0 | 0 | 是 |
| from_archinfo | 0 | 0 | 是 |
| queue | 1 | 1 | 是（逐条全等） |

`generated_at` 为运行时戳，比对时归一。队列条目 `emotion-Christian-tradition` → `update`，reason／sources／title／changes 全等。

## 2 口径与边界

- new.html 条目正则、`[NEW]/[REVISED]` 事件、`(NEW|REVISED)` 日期解析（`%B %d, %Y`）、90 天窗（months×30）均按 Python 复刻。
- `filter_synced`：baseline `fetched_at[:10] >= when` 剔除已同步条目。
- feed：拒绝 `<!DOCTYPE`／`<!ENTITY`；无 `<item`／`<entry` 返回不可用；本地夹具判定为 `local:unavailable`。
- `--archinfo`／`--verify-web` 联网路径已实现（HTTP 200 与 main sha 比对），本轮回放未触发网络分支；上线前另做联网实跑。

## 3 单元测试

`cargo test detect_updates` → **4 passed／0 failed**：new.html 条目解析、日期与时间窗、feed DTD 拒绝与最小 feed、队列动作合并。

## 4 余项（T034）

`compare`／`task_ops`／`repair_loop`／`migrate_exec`。
