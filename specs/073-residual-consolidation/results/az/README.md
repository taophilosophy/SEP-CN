# 073-I 波次产物索引与跟踪策略

本目录只放 **I 组 27 波的交付证据与账本**；原始抽取缓存、临时分片、浏览器/构建缓存不入库。

## 1 逐波文件（每节一个目录）

| 文件 | 是否跟踪 | 说明 |
| ---- | ---- | ---- |
| `results/az/<节>.tsv` | 是 | 波次总账；一行一 slug；字段按 `i-az-sweep.md` §7 |
| `results/az/<节>/adjudication.tsv` | 是 | 逐条裁定：key／type／freq／docs／档／译法／依据／出口 |
| `results/az/<节>/concepts.tsv` | 是 | 概念行：key／definition／subjectField／relatedConcept／D 级／锚点 |
| `results/az/<节>/persons.tsv` | 是 | 人名收口：name／译法／籍属／生卒／依据／状态 |
| `results/az/<节>/gates.log` | 是 | 四跑命令、退出码与摘要；**已用 `.gitignore` 负向规则覆盖全局 `*.log`** |
| `results/az/<节>/checkpoint.json` | 是 | 单波进度与 token 记账；子批次覆盖同一文件 |
| `results/az/README.md`、`p0-preflight.md` | 是 | 本索引与 I0 证据 |

## 2 不入库（本地临时物）

| 路径 | 处理 |
| ---- | ---- |
| `results/az/**/tmp/`、`**/*.tmp`、`**/*.cache` | `.gitignore` 忽略 |
| `specs/008-terminology-campaign/results/harvest-cache/` | 已忽略；抽取缓存只作本地 oracle，不在波次里复制 |
| `sep-core/target/`、`state/`、`node_modules/` 等 | 已忽略；不因波次运行入库 |
| 任意 `*.log`（除 `gates.log`） | 已忽略；调试日志不提交 |

## 3 命名与粒度

- 节用 `1` 与 `a`–`z`，与 `results/az/*.tsv` 对应；不再新建拼音目录。
- 一个波次一个目录；子批次只更新本波 `checkpoint.json`，不另建散目录。
- 不把原始候选全量倾倒为多个 TSV：候选明细留 `harvest-cache`（本地），交付面只写裁定／概念／人名三表。
- 波次总账 1,873 行总；每波行数与 `tasks.md`／`i-az-sweep.md` 表一致。

## 4 清理检查（每波收工）

```bash
python tools/check_junk.py
python tools/clean.py --check --strict
git status --short        # 只应出现本节契约文件与 manifest
```

- 发现 `tmp/`、`*.tmp`、`*.cache`、非 `gates.log` 的日志：先删或移 `state/`，不得 `git add -f`。
- `gates.log` 必须存在且可跟踪；若被 `*.log` 误吞，检查 `.gitignore` 负向规则是否被后续规则覆盖。
