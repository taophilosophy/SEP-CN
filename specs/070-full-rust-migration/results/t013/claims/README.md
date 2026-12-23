# T013 claim 目录

每个组一个文件：`<组>.json`，组名 `A`–`Z`（A 含数字开头 1 件）。

- 文件不存在＝未认领；可新建后提交推送，作为乐观锁。
- 文件存在且 `state=claimed`＝进行中；不要重复认领。
- `state=done`＝已完成，四件产物齐全。
- `state=released`＝主会话放回；可重新认领。

schema 与字段见 `../protocol.md` §1。组会话只写自己组的 claim，不改他人 claim。
