# P7 任务书修订与本轮落地（2026-12-23）

- 依据：用户 2026-12-23 七条指令；Q8–Q11 答复（比对对象＝版次原文↔`en/`；版次未知按发布时间＋文内信息；260 条全评分两榜；证据留哈希＋URL＋时间）
- 任务书：`specs/083-multilingual-xref-archive/spec.md` §12–§18（rev 10）；`specs/073-residual-consolidation/ren-wu-shu-073.md` §13 追加 rev 33
- 门禁：`sep check xref` → `sources=6, items=320, admitted=257, pending=50, rejected=13, violations=0`；admitted 哈希复核 0 异常

## 1 中文条目口径（回应用户质疑）

| 状态 | 条数 | 条件 |
| ---- | ----: | ---- |
| admitted | **35** | 有全文、译者实名＋单位、非机翻 |
| pending | **47** | 缺原文链接（34 条人证齐全）／缺单位（11）／缺作者（2） |
| rejected | **10** | 匿名 5、无作者 3、AI 翻译 1、其他 1 |
| 合计 | **92** | 083 记录的中文条目总数 |

- 47 条 pending 对应词条在 `zh/` 全部已有本项目译文，属可校对缺口；其中 32 条译者单位已核实。
- 新口径「有全文即可，链接非必要」：准入以**全文＋人证**为准，URL 只作定位。据此，pending 中凡能取到全文且人证合格者可升 admitted。

## 2 去重（§12）

同 slug＋同译者集合、正文相似度 ≥0.95 判重。本轮 3 组，均取双语卷第 38 册（`17203290`）为 canonical，另一册（`15547043`）标 `rejected/duplicate` 并删正文、留哈希：

| slug | canonical | 置 duplicate |
| ---- | ---- | ---- |
| mohism | `pt-sif-ufpel-17203290__mohism` | `pt-sif-ufpel-15547043__mohism` |
| mohist-canons | `pt-sif-ufpel-17203290__mohist-canons` | `pt-sif-ufpel-15547043__mohist-canons` |
| school-names | `pt-sif-ufpel-17203290__school-names` | `pt-sif-ufpel-15547043__school-names` |

其余 6 个「同 slug 多 admitted」为异语种／异译者，非重复。admitted 260 → **257**。

## 3 不合格译文只留元数据（§14）

- 删除 16 份 pending 正文快照（`evidence/weixin-cn/snapshots/`），清单与 SHA-256 存 `results/purged-2026-12-23.tsv`；目录已移除。
- 全量 `pending`／`rejected` 置 `refetch_policy`：`rejected=deny`（永久不重抓）、`pending=approval_required`（经批准可重抓）。
- 所有 `pending`／`rejected` 现无 `archive_path`。

## 4 版次审计（§13 前置）

- 已明确 `sep_edition`：**192** 条（含原 explicit）。
- 凭正文题注 `archives/<edition>/entries/` 反推并回填：**65** 条（`edition_basis=text-url`）。
- 仍未知：**71** 条（`has-pub` 70、无信号 1），待按「发布时间＋文内信息」推断（脚本已就绪）。

## 5 补链尝试与结果（本轮）

| 条目 | 通道 | 结果 |
| ---- | ---- | ---- |
| `weixin-cn__kant-transcendental-idealism` | mp 直链（长链） | 验证页拦截；freewechat 镜像仅存目录＋摘要（518 字）→ **回退 pending**（`mirror_abstract_only`） |
| `weixin-cn__qualia` | mp 直链（长链） | 验证页拦截；freewechat 得「中英文对照 一」（2.7 万字），二／三篇未合并 → **回退 pending**（`partial_mirror`） |

**新发现的可用通道**：freewechat 镜像可检索到「哲学园」SEP 词条系列 **38 篇**（含康德的先验观念论、指称、元伦理学、感受质一/二/三、意识 1/2 等），按标题可直达正文页。该系列是后续批量恢复 pending 的入口；本轮只做了单条验证，未批量写入。

## 6 待办（按 §12–§18）

1. 版次推断（71 条）：按译文发布时间＋文内日期推最近归档版次，标 `edition_inferred`／`edition_basis`。
2. `src/<edition>/<slug>.jsonl`：抓取并清洗、归一化，删 raw HTML，只留 manifest 哈希。
3. `diff/sentence-diff.jsonl` + `align/scope.jsonl`：差异句排除校对。
4. `toc-crosswalk.jsonl`：目录翻译 ↔ `en` 节标题 ↔ `zh/SUMMARY.md`。
5. `eval/score.jsonl` + `评价书.pdf`（260 条全评，中文榜／非中文榜）。
6. 哲学园 freewechat 系列 38 篇批量核对与 pending 恢复。

## 7 边界

- 083 不写 TBX、不改 `zh/` 两表与 `SUMMARY.md`；三表冲突只交 073 写队列。
- 非中文（pt／ja／ru）不翻译、不参与三表交叉，只参与去重、原文标准化与评价。
