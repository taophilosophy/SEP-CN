# prescreen manifest 重建说明（2026-12-28）

- 背景：K3 B-63 修复后，`sep check term-pool` 要求 `specs/008-terminology-campaign/results/prescreen-*.json` 存在（原缺失，旧实现 `manifest:null` 假绿）。按用户 2026-12-28 批准，先在临时根用 `sep termbase prescreen` 对复制池复算，再决定是否回填。
- 临时根复算：复制 `tasks/term-pool.json`，将 11,267 条 `rejected:自动预筛-*` 临时置回 `new`，在系统临时目录运行 `sep termbase prescreen --root <tmp> --pool <tmp_pool> --out <tmp_out> --json`；未改真实池。
  - 当前 Rust 分类器复算结果：touched 10,436（残渣 5,920／泛词 4,516）；与池中 11,267 条自动预筛记录相比，**831 条为历史分类器遗留、当前分类器不再判为噪声**（泛词:搭配 342、残渣:外语残片 421、泛词:单字 36、泛词:标题 32；样例 `view according`、`General Theory`、`like every` 等）；当前复算结果全部包含在池记录中（无“新的”分类差异）。
- 回填决定：`prescreen-2026-12-28.json` 以真实池的 11,267 条自动预筛记录为事实源回填（与 `specs/050` §2.2“manifest 回填至 11,267 条”及池现状一致），逐条保留原分类（13 类）与 `en` 键；`script` 字段注明重建来源；不改 `tasks/term-pool.json`、不改既有裁定。
  - 键数：`touched` 11,267；去重键 11,267；分类计数：泛词:标题 2,472／泛词:搭配 1,766／泛词:子句片段 574／泛词:单字 114／残渣:外语残片 4,251／残渣:连字符 1,328／残渣:latex 441／残渣:重复 204／残渣:结构标题 47／残渣:cjk虚词 39／残渣:出版社 19／残渣:书目 7／残渣:句子级 5。
- 验证：`sep check term-pool --json` 通过（candidates 71,936；manifest_keys 11,267；i1_ok true／i1 0；i2_ok true／i2 0）；`sep check --all` 的其余门不受影响（term-pool 不在 --all 矩阵中）。
- 遗留：831 条历史分类差异（旧 Python 预筛规则 vs 当前 Rust 分类器）已留档；如未来要收紧分类器或做撤销审计，可按本说明与池状态逐条复核，不自动改写池裁定。
