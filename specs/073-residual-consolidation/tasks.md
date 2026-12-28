# 073 任务清单（勾选摘要，rev 103）

> 本文件只存勾选与计数，不复制任务正文；任务定义、验收与证据以 `ren-wu-shu-073.md` 为准；I 组执行面见 `i-az-sweep.md`；补遗分析见 `specs/076-073-supplement/`。
> 状态词：待执行／部分／待裁／留项／完成。
> 2026-12-04 rev 2：原 074（AZ 遍历）并入 073-I，原 075（P11 别名行）并入 073-H；074／075 销号。合计 **108** 个执行单元。
> 2026-12-05 rev 3：C 组（C1–C3）完成，计数 26／82。
> 2026-12-08 rev 4：新增 **A0b 壳站 CI 全绿**为首个待办（用户指令），已完成；计数 46→47／62→61。
> 2026-12-09 rev 5：新增 **A0c 部署触发链改造**（用户指令“任一变动即构建部署”），已完成；计数 47→48／62→61。
> 2026-12-10 rev 6（主代理独立复核后修正，经用户批准 P0）：① A2.2b／A2.3b／A2.5b 三个 1.x lint 门（ADR-0121／0122）入册，A 组 36→39，合计 110→113；② B1–B4 已勾而表未更新，B 组 0→4 完成；③ B5 关闭（`check_stages` 原红已消，红项 0；证据 `results/b5-close-2026-12-10.md`）；④ A4.3 由“部分”改判“待执行（等日历）”——results 无 netbuild 记录，0/4 不成立“部分”；⑤ 计数由表载 110／48／62 改为实测 113／53／60；⑥ 用户授权本会话滚动多个子代理，范围限 073（ADR-0034 的当轮显式批准例外），登记见 `execution-log.md`。任务书 §11 的 108 口径未含 A0b／A0c／三 lint 门，待任务书 rev 3 一并更新（需用户批准），本文件以实测为准。
> 2026-12-10 rev 7（用户裁定，任务书 rev 3 同步）：Python 删除改为 **A0.0 复核＋替换确认即删**——对件 Rust 替换先经 A0.0 以**当前** Python 重跑差异复核（禁引用移植时旧 parity），再通过本件验收（parity 全等／测试等价／CI 同面实跑绿）后当场 `git rm`，不再归 A3.2；A3.2 收窄为 13 retire＋6 Tier C＋uv 链路与终验。A2.2／A2.3／A2.4 原“删 Python 归 A3.2”注记与 A3.1 旧迁移口径作废，改为 A0.0 复核＋验收全等即删（rev 7）；新增 A0.0 单列计数，合计 114／50／64（A2.2／A2.3／A2.4 因删除未执行重开）。
> 2026-12-11 rev 8：A0.0 首轮完成，计数 114／51／63（A 组 25／39）；删除 20 件、缓删 1 件、修 Rust 3 组老化、登记 4 件真实缺口。证据 `results/a0-0-report.md`。
> 2026-12-15 rev 16（用户签认 2026-12-15）：用户裁定**目标面＝仓内可执行面清零**（tools＋tests＋golden＋活跃 specs 脚本＋CI＋文档命令；约 446 件历史 specs 脚本冻结登记、不迁 Rust）。补遗新增 A0.0b（单列）与 A3.5／A3.6／A3.7／A3.8（A 组 39→43）；**计数口径修正**：A0.0 与 A2.3c 不属 A 组 39 单元，不计入 A 组完成数；A2.8 留项、A3.0 伞任务计入剩余。实测 A 组 27 完成／16 剩余；合计 119／54／65（入册时）。
> 2026-12-19 时点计数（rev 53；已被 rev 78–81 取代，现行见文末“计数”表）：合计 **119** 单元——已完成 **65**、剩余 **54**；分组见文末“计数”表与 rev 53 记录（A 42／43＋单列 4／4，B 4／5，C 3／3，D 5／7，E 0／5，F 2／3，G 1／2，H 3／4，I 1／35，Z 0／8）。
> 2026-12-19 rev 54（B3 收口）：T048 本地 optional parity＋T050 真实 CI 红→绿演练＋T091 现行表复跑完成；B 组 5／0，合计 **119** 单元——已完成 **66**、剩余 **53**（剩余＝A4.3 1＋D5／D7 2＋E 5＋F1 1＋G2 1＋H1 1＋I 34＋Z 8；分组 A 42／43＋单列 4／4、B 5／5、C 3／3、D 5／7、E 0／5、F 2／3、G 1／2、H 3／4、I 1／35、Z 0／8）。证据 `results/b-group-audit-2026-12-19.md` §7、`069 results/m7/wp05.md`、`069 results/m8/t091-rng-report.md`。
> 2026-12-20 rev 55（D5／D7 收口）：D5 解析器修“删亦作”否定语境，现行 **289** 形 0 未判（豁免 166／处置 106／既有 12／改定 1／误报 4；`专家知识` 回源 R→C）；D1 49、D6 334、D3 27 判例与现行 25 组；`d7_closure` 常数 49／289／334，现行三清单 0 未判。D 组 7／7，合计 **119** 单元——已完成 **68**、剩余 **51**（剩余＝A4.3 1＋E 5＋F1 1＋G2 1＋H1 1＋I 34＋Z 8；分组 A 42／43＋单列 4／4、B 5／5、C 3／3、D 7／7、E 0／5、F 2／3、G 1／2、H 3／4、I 1／35、Z 0／8）。证据 `results/d-group-audit-2026-12-19.md` §3、`results/d5-report.md` §6、`results/w3-summary.md`。
> 2026-12-20 rev 57（I32 收口）：I32 T050 人名占位串治理按已裁 B 关闭（`tbx-person-profile.md` 固定 `subjectField=人名`／`definition=人名条目`，4,935 条全符合、无 `relatedConcept`；`termbase check --kind persons --idempotent` 绿）；I 组 2／35，合计 **119** 单元——已完成 **70**、剩余 **49**（剩余＝A4.3 1＋E 5＋G2 1＋H1 1＋I 33＋Z 8）。证据 `results/d-residuals-2026-12-20.md` §4。
> 2026-12-20 rev 58（I33 收口）：`results/pool-l2.tsv` 生成 8,325 行（与 persons 折叠键命中 1＝Henry VIII／未命中 8,324／0 未分），`sep-core/tests/i33_l2.rs` 逐行复算通过；不建行、不动终态。I 组 3／35，合计 **119** 单元——已完成 **71**、剩余 **48**（剩余＝A4.3 1＋E 5＋G2 1＋H1 1＋I 32＋Z 8）。证据 `results/pool-l2-report.md`。
> 2026-12-20 rev 59（I31 收口）：persons 多值 alias 5 条逐条交叉核（两表 key／alias，含剥括注简形）零冲突；`sep-core/tests/i31_alias.rs` 通过；不并键、不改 TBX。I 组 4／35，合计 **119** 单元——已完成 **72**、剩余 **47**（剩余＝A4.3 1＋E 5＋G2 1＋H1 1＋I 31＋Z 8）。证据 `results/i31-alias-review.md`。
> 2026-12-20 rev 60（E3 收口，暂停 I 组）：L4 引文层 7,619 条 0 未分（转 Q 22／留池 7,597；判据 pure 7,227／verb_review 376／sentence 16），人工复核表 22 行与 Q 清单一致；`sep-core/tests/e3_l4.rs` 通过。E 组 1／5，合计 **119** 单元——已完成 **73**、剩余 **46**（剩余＝A4.3 1＋E 4＋G2 1＋H1 1＋I 31＋Z 8）。证据 `results/e3-l4-report.md`。
> 2026-12-20 rev 61（E2／E4 验收收口，暂停 I 组）：E2 L3 20,140 条三态（in_catalog 1,165 全有正文用例／deferred 18,926 全有判据／registered 49，0 未分）；E4 L5 5,294 条五态（new_candidate 2,768 全有 owner/date／补列 100 条复核 68＋32），均按任务书验收口径通过；`e2_l3`／`e4_l5` 测试通过。未写 TBX（实际写库归后续写队列）。E 组 3／5，合计 **119** 单元——已完成 **75**、剩余 **44**（剩余＝A4.3 1＋E 2＋G2 1＋H1 1＋I 31＋Z 8）。证据 `results/e2-l3-report.md`、`results/e4-l5-report.md`。
> 2026-12-20 rev 62（I 组以外全量复核）：F1 22 条 `editorial` 恢复 q1-cite C-4 要求的 `to_verify` 标记（原待核项仍 0；镜像 `ledger_sha=7084a5ce2efa32f5`）；补正 spec W6／069 T048／T050／T091／ren-wu A3.6／E1／E5 状态、D6 四条查无终态、C2 历史横幅、H1 边界；计数仍 **119／75／44**（E1／E5 为部分完成，E2／E4 仅产出验收、未写 TBX）。证据 `results/non-i-full-review-2026-12-20.md`。
> 2026-12-20 rev 63（用户裁定 E2／E4 选 2：重开补写库）：E2／E4 改记部分完成（产出验收已过，1,165 条书名汉译与登记、68 条补列与 2,768 条新登记实际写 TBX 未执行）；E 组 1／5，合计 **119** 单元——已完成 **73**、剩余 **46**（剩余＝A4.3 1＋E 4＋G2 1＋H1 1＋I 31＋Z 8）。
> 2026-12-20 rev 64（E1 B_check 492 核证）：`pool-l1-batch20.tsv`（100 条：A_direct 91／C_deferred 9）与 `pool-l1-batch21.tsv`（392 条：A_direct 383／C_deferred 9）并入 `pool-l1-final.tsv`；final 3,006 条（A 1,021／C 1,894／I 51／W 35／R 5），B_check 清零；E1 余 **1,631** 条 term_shape；`sep-core/tests/e1_l1.rs` 通过；计数不变 **119／73／46**。证据 `results/e1-bcheck-report.md`、`e-group-report.md` §7。
> 2026-12-20 rev 65（E1 term_shape 首批 batch22）：`pool-l1-batch22.tsv`（100 条：A_direct 39／C_deferred 51／I_person 3／W_work 3／R_registered 4）并入 `pool-l1-final.tsv`；final 3,106 条（A 1,060／C 1,945／I 54／W 38／R 9）；E1 余 **1,531** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 66（E1 term_shape batch23）：`pool-l1-batch23.tsv`（100 条：A_direct 38／C_deferred 40／I_person 1／W_work 10／R_registered 11）并入 `pool-l1-final.tsv`；final 3,206 条（A 1,098／C 1,985／I 55／W 48／R 20）；E1 余 **1,431** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 67（E1 term_shape batch24）：`pool-l1-batch24.tsv`（100 条：A_direct 40／C_deferred 43／I_person 4／W_work 6／R_registered 7）并入 `pool-l1-final.tsv`；final 3,306 条（A 1,138／C 2,028／I 59／W 54／R 27）；E1 余 **1,331** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 68（E1 term_shape batch25）：`pool-l1-batch25.tsv`（100 条：A_direct 45／C_deferred 44／I_person 3／W_work 6／R_registered 2）并入 `pool-l1-final.tsv`；final 3,406 条（A 1,183／C 2,072／I 62／W 60／R 29）；E1 余 **1,231** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 69（E1 term_shape batch26＋复核补遗）：`pool-l1-batch26.tsv`（100 条：A_direct 35／C_deferred 45／I_person 5／W_work 4／R_registered 11，含复核补正 2 条）并入 `pool-l1-final.tsv`；final 3,506 条（A 1,217／C 2,117／I 67／W 64／R 41；复核补正 batch24 `Identity relations` 及 batch26 `Regress Arguments`、`microorganisms` 为 R）；E1 余 **1,131** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 70（E1 term_shape batch27）：`pool-l1-batch27.tsv`（100 条：A_direct 33／C_deferred 53／I_person 2／W_work 11／R_registered 1）并入 `pool-l1-final.tsv`；final 3,606 条（A 1,250／C 2,170／I 69／W 75／R 42）；E1 余 **1,031** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 71（E1 term_shape batch28）：`pool-l1-batch28.tsv`（100 条：A_direct 38／C_deferred 48／I_person 6／W_work 5／R_registered 3）并入 `pool-l1-final.tsv`；final 3,706 条（A 1,288／C 2,218／I 75／W 80／R 45）；E1 余 **931** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 72（E1 term_shape batch29）：`pool-l1-batch29.tsv`（100 条：A_direct 42／C_deferred 45／I_person 3／W_work 4／R_registered 6）并入 `pool-l1-final.tsv`；final 3,806 条（A 1,330／C 2,263／I 78／W 84／R 51）；E1 余 **831** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 73（E1 term_shape batch30）：`pool-l1-batch30.tsv`（100 条：A_direct 33／C_deferred 48／I_person 6／W_work 6／R_registered 7）并入 `pool-l1-final.tsv`；final 3,906 条（A 1,363／C 2,311／I 84／W 90／R 58）；E1 余 **731** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 74（E1 term_shape batch31）：`pool-l1-batch31.tsv`（100 条：A_direct 35／C_deferred 51／I_person 3／W_work 7／R_registered 4）并入 `pool-l1-final.tsv`；final 4,006 条（A 1,398／C 2,362／I 87／W 97／R 62）；E1 余 **631** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 75（E1 term_shape batch32）：`pool-l1-batch32.tsv`（100 条：A_direct 25／C_deferred 50／I_person 9／W_work 12／R_registered 4）并入 `pool-l1-final.tsv`；final 4,106 条（A 1,423／C 2,412／I 96／W 109／R 66）；E1 余 **531** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 76（E1 term_shape batch33）：`pool-l1-batch33.tsv`（100 条：A_direct 75／C_deferred 15／I_person 0／W_work 0／R_registered 10）并入 `pool-l1-final.tsv`；final 4,206 条（A 1,498／C 2,427／I 96／W 109／R 76）；E1 余 **431** 条 term_shape；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 77（E1 term_shape batch34–38 收口）：batch34 100（A 80／C 6／R 14）、batch35 100（A 70／C 17／W 1／R 12）、batch36 100（A 68／C 26／I 1／R 5）、batch37 100（A 53／C 39／I 2／W 1／R 5）、batch38 31（A 15／C 1／I 1／R 14）并入 `pool-l1-final.tsv`；final 4,637 条（A 1,784／C 2,516／I 100／W 111／R 126；复核补正 3 条连字符异形 R），**B_check 4,348 全清零、term_shape 剩余 0**；E1 人工复核阶段完成，仍部分完成待 E5 写池；`e1_l1` 测试更新通过；计数不变 **119／73／46**。证据 `results/e1-term-shape-report.md`。
> 2026-12-21 rev 78（E1／E5 收口）：E5 写池完成（`tasks/term-pool.json` SHA `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`；57,099 条闭合；triage deferred 42,070／done 1,784／person_line 8,663／queued 3,933／registered 349／work_line 278／q_layer 22）；E1 人工复核完成并随 E5 写池收口（final 4,637；B_check 0）；E1／E5 完成，E 组 3／5，合计 **119／75／44**（剩余＝A4.3 1＋E2／E4 2＋G2 1＋H1 1＋I 31＋Z 8）；`e1_l1`、`e5_pool` 测试通过。证据 `results/e1-term-shape-report.md`、`results/w5-summary.md`。
> 2026-12-21 rev 79（E4 补列与复核补遗）：68 条 `add_original` 已写 `terms.tbx`（source／source_lang 68/68，MD 重渲染；`sep termbase set --field source_lang` 开放）；扩展变体匹配复核 20 条 `new_candidate` 归 `registered`（`erôs`／`kleśas`／`Upaniṣads`／`禮記`／`春秋` 等，填 tbx_id／key／src_lang）；`pool-l5.tsv` new_candidate 2,748／registered 184；E4 仍部分完成待 2,748 条新登记；计数不变 **119／75／44**。证据 `results/e4-l5-report.md`。
> 2026-12-23 rev 80（A2.3e 英文页源文定界符补遗，用户指令新增；不计入 119 计数）：修复 Rust 转换器两处根因——`link_citations` 数学跨度感知（不向 `$…$`／`$$…$$` 内注入 `[^key]`；引用组止于数学跨度内时把标记移到跨度之后，整组落在数学内时跳过）与行内 `$…$` 首尾空白归一（保留 TeX 控制空格 `\ `，防尾随反斜杠转义闭合 `$`；table／跨块同口径）；重生成受影响 en 镜像（`html/`、`zh/` 零改动，`baseline/entries.json` 随转），补回归测试并跑门禁；证据 `results/a2-3e-report.md`。
> 2026-12-24 rev 81（补遗校正）：计数表更新为 E 组 3／2（E1／E5 已收口，见 rev 78）与合计 **119／75／44**（剩余＝A4.3 1＋E2／E4 2＋G2 1＋H1 1＋I 31＋Z 8），与 rev 78–79 正文一致；I-c 注记按 `results/az/c/checkpoint.json` 校正为 `b2-complete`、已登记 791 条／概念行 791，`results/az/c.tsv` 171 件＝23 完成／16 待补／132 部分（原注“已写 204 条”为 pilot–B21 期快照）。不改任务定义与验收判据。
> 2026-12-25 rev 82（复核补遗，用户指令“复核073，补遗，推送，继续”）：独立复算计数 119／75／44 与剩余构成一致（无变化）；基线钉零漂移（terms 10,030 键／SHA `07f39ab6…`、persons 4,935 键／SHA `fa882171…`、池 57,099／SHA `bbed9841…`）；`sep check --all` **29／29 绿**（现行门数以 `--list-gates` 为准，较 2026-12-19 的 28 门多 083 新增 `xref`）；I-c 恢复点复核 `b2-complete`（registered_total=791、concept_rows=791、c.tsv 171 件 23 完成／16 待补／132 部分；b2 六片队列 6,939 条／裁定 501 行／新登记实写 421（裁定 425，4 条经 `writeplan-rejects-b2a/b/c` 写库前去重剔除））；补 `gates.log` 缺 sq／b2 写后门禁（复跑并追加 TBX 10,030 条目）、修标题 rev 与 Z1 门数表述；不改任务定义与验收判据。证据 `results/073-review-2026-12-25.md`、`execution-log/2026-12-25.md`。
> 2026-12-27 rev 84（用户裁定 I 组执行模式，ADR-0136；任务书 rev 38）：只读裁定切片常设并行授权，子代理只出裁定草稿，主代理逐条核对后单线程写库，073 关闭即失效；同轮 A4.3 本周启动首份净构记录、`sep check golden` 入门禁矩阵（ADR-0135）。不改任务定义、验收判据与计数（121／77／44 不变）。
> 2026-12-20 rev 56（F1 B3 收口）：24 条原 `editorial` 逐条核，原待核项清零（22 条仍为 editorial，按 q1-cite C-4 保留 `to_verify` 标记）；2 条改 `published`（`c-grice-001` Carlyle 1824、`c-personalism-001` Boethius Loeb 1918），2 条译文修订；Q 层 75 分布 sep-inline 41／sep-paraphrase 8／published 4／editorial 22；镜像 `ledger_sha=7084a5ce2efa32f5`（2026-12-20 复核补正），镜像与 check 绿。F 组 3／3，合计 **119** 单元——已完成 **69**、剩余 **50**（剩余＝A4.3 1＋E 5＋G2 1＋H1 1＋I 34＋Z 8）。证据 `results/f1-report.md` §7–8、`results/f-group-audit-2026-12-19.md` §7。

## 首个待办：壳站 CI 全绿（2026-12-08）

- [x] **A0b 壳站 CI 全绿**：`quality` 与“站点部署”两条红工作流根因定位并修复——① builder 单测非 hermetic（`../docs` 依赖调用方 cwd，CI 不检出 docs 即红）；② 17 处 en 锚点不存在（上游 HTML 标题自带短 id／旧式 `<a name>`，`en/` 镜像按标题文字重算 slug 致断）。修法：**只在壳仓 builder 转换层继承上游标题 id**，`en/` 与 `html/` 零改动，`yuanwen.py` 未改；余 1 处上游自身死锚（`recursive-functions#1.6`，目标二义）走站点层显式豁免＋勘误表 §二十五 登记。验证：builder 27＋6 测试绿（移走 docs 软链亦绿）、`bun run build` 成功、`bun run check` 三关全过、`test:quality` 9/9、`linkcheck broken=0 ignored=1`（修前 17）。证据 `results/shell-ci-anchor-fix.md`；**2026-12-19 复核**：修复验证通过，壳仓 deploy run `50439295205`（commit `f428721`，success；zh 硬门 G29 与 linkcheck broken=0）与 quality run `50439295170` success
- [x] **A0c 部署触发链改造**：实测确认两个缺口——① 主题仓／内容仓 push **不触发**壳仓（壳仓只监听自身 push/schedule）；② 高频 cron 被实质降频（`7,37` 的 59 次运行中位间隔 8.37 小时，达成率约 6%；对照组 3 次/天的低频 cron 达成率也仅 61%，即降频为账号级普遍现象）。用户裁定“只靠定时轮询、不引跨仓 token”。改造：`cron: "17 0,6,12,18 * * *"` 低频开窗 ＋ `tools/poll-upstream.sh` 窗口内每 5 分钟 `ls-remote` 轮询（320 分钟窗口，受 6 小时作业上限约束），有变立即更新子模块并构建；`sync` 放独立并发组 `poll-upstream`（否则长跑会把 push 构建堵在 `pages` 组外最长 5 小时）；子模块更新后按用户要求留在 `main`（`merge-base --is-ancestor` 判真领先，避免误报）。验证：push 档两条 CI 连跑两次全绿、手动同步档两次全绿、本地窗口实测抓到双指针变化、探针已清理。证据 `results/trigger-chain-test.md`

## A 必要前提与 I 组交付门（43；A0.0／A0.0b 单列）

- [x] A0.0 存量 Python 替换差异复核（**完成首轮**：`tools/*.py` 195→175，20 件 `git rm`；缓删 `check_summary.py`（Rust 缺 `--sync-headers`）；Rust 跟随修正转换器 12-10/12-11 三项＋format-closure 12-11＋catalog-network G2；发现 4 件真实缺口 `logic/punct/register audit`＋`check_terms`；全库 format-closure 2,424 件 0/0、catalog-network G1–G5 全绿、pair-index 四部深等、term_relations 逐字节相等；golden 6 例重录；证据 `results/a0-0-report.md`、`a0-0-python-rust-diff.tsv`）
- [x] A0.0b 台账与死引用刷新（**完成（2026-12-15）**：tool-inventory 195→131 逐件对账（66 条已删标日期／提交、2 条台账外入账，盘上＝ported 48／partial 4／missing 4／retire 13＋golden 2＋tests 60）；a0-0-report 标历史快照；死引用 35 条／18 文件入 `results/a0-0b-deadrefs.tsv`（34 待 A3.5、1 历史注记）；`rules/05/tools.md` 计数同步）；**2026-12-19 复核**：历史路径补全至 **205** 条（0 在盘／205 已删；`results/a0-0b-report.md`）
- [x] A0 I 组开工门（7 条全绿＋用户签“可开工”并批准写库；证据 `results/handoff-gate-074.md`）
- [x] A1.1 T001 路径与表头修复（Rust 主＋Python oracle；3 回归；证据 `results/a1-1-1-2-report.md`）
- [x] A1.2 T002 `--all` 模式（1,889 件；分节 TSV；`results/a1-relations-all.tsv`）
- [x] A1.3 T003 依据档位复算（9,244 行；对账 1,446；`results/a1-3-4-report.md`）
- [x] A1.4 T004 审定采信率复算（1,622 行；三态；比 18.6%；`results/a1-adoption-2026-12-04.tsv`）
- [x] A1.5 T005 锚点重建（3,593 反查＋1,828 剥壳；`results/anchor-map.tsv`／`anchor-none.tsv`；`a1-5-6-report.md`）
- [x] A1.6 T006 域聚类（36 个二级分区；`results/domain-draft.tsv`；`a1-5-6-report.md`）
- [x] A1.7 T007 强制门实战（10 条＋1 反例退出 1；`results/a1-7-gate-live.md`）
- [x] A1.8 T008 波次台账骨架（27 个 TSV；完成时 1,873 行→2026-12-09 上游重钉 1,875 行（`de9616392`）→2026-12-27 再次重钉 1,877 行（`pseudo-scotus`、`ibn-arabi-school` 两件 intake；`results/az/p0-preflight-2026-12-27.md`）；`results/a1-8-wave-ledger.md`）
- [x] A1.9 T010a `term-anchor` 门接线（阈值 2.0%；`results/a1-9-report.md`）
- [x] A1.10 `subjectField` 受控表（36 个二级分区；`tools/data/subject-fields.json`；`results/a1-10-subject-fields.md`）
- [x] A2.1 T039 共享库四 partial（四库转 ported；仅测试 API 清单；`results/a2-1-report.md`）
- [x] A2.2 T031 fetch／fetch_all 残项＋apply-add＋drift `--assembly`（parity 已完成：dry-run／resume 与 drift 全等、apply-add 演练 6/6；**rev 7 重开**：对件删除待 A0.0 复核＋消费者核查；`results/a2-2-report.md`）
- [x] A2.3 T032 entries.json 更新（parity 已完成：全库 1873＋545 全等、--write 免抖动字节相同；**rev 7 重开**：对件删除待 A0.0 复核＋消费者核查；`results/a2-3-report.md`）
- [x] A2.4 T033 辅助链 parity 汇总（parity 已完成：9 ported＋2 retire、三门绿；**rev 7 重开**：对件删除待 A0.0 复核＋消费者核查；`results/a2-4-report.md`）
- [x] A2.5 T034 task_ops 残项（spec flags／三级匹配／--docs 定点／错误码 1-2-3；e2e 7/7；`results/a2-5-report.md`）
- [x] A2.2b 1.1 lint 门：**写 `en/` 命令面＝`apply-add`**（经 `entry_slug` 产主件＋补充件）；重建后跑只读 markdownlint＋Related Entries 本地链接检查（ADR-0121/0122）——**完成（2026-12-13）**：首增量（2026-12-12）共享 `en_lint` 模块与 `sep check en-lint` 落地、`entry_slug` 内存复检；修 `apply-add` 归一开关与有序列表编号缺陷（归一全库主件全等 917→1195）；补遗（2026-12-12）MD060、跨页／notes 锚点解析、已知缺失基线（`results/a2-lint-supplement-report.md`）；**收口（2026-12-13）**：`apply-add` 挂 `en_gate`（现盘主件＋补充件复检），默认只报告、`--en-lint-gate` 红退 1；e2e 12/12（`bin/a2_2b_e2e.py`）；**口径修正**：`rebuild_catalog` 只写 baseline 两账、summary 其余子命令不写 `en/`（Python 原版文件头即注“不写回 en/_catalog/”），均不属门面；余 113 处 HTML 纯度待 ADR（与 A2.3b 同留项）、`rules/pipeline.json` markdownlint 登记待 ADR
- [x] A2.3c HTML 纯度 113 处修复（用户 2026-12-13 裁定：弃行内代码，改**反斜杠转义**）——**完成（2026-12-13）**：上游 `&lt;…&gt;` 实体解码后成 CommonMark 标签形态，Zola／pandoc 实测渲染**丢字**；转换器文本层 `unescape` 后对非白名单标签形态两端加 `\`（`\<…\>`），判据与 `en_lint::literal_tag_spans` 同源（转换器所修即判据所判）；Rust＋Python 双改；45 件重生成（写前前置门：归一后仅本次规则＋既有修正）；**html-purity 113→0、真实 markdownlint 全库 0、en_lint 全库 0**；重生成暴露两处回归均在转换器层修复（MD029 列表全 `1.`、MD051 notes 链接转脚注引用）；判据分叉修复三类（MD060 尾管道不计、`\` 计宽、MD049 掩码）；reassemble parity 判据收窄（oracle 不重录）；`cargo test` 499 passed；证据 `results/a2-3c-report.md`、`bin/a2_3c_precheck.py`、`bin/a2_3c_regen.py`；**2026-12-19 复核**：全 en 单反斜杠转义 `\<` 197／`\>` 197 覆盖 47 件（旧 189／43 为 12-13 快照），notes 相对残留 0；见 `results/a2-3c-report.md`
- [x] A2.3e 英文页源文定界符补遗（用户 2026-12-23 指令；**不计入 119 计数**）——**完成（2026-12-23）**：主题侧报告 5 个英文页 `[^key]` 落 `$…$`／`$$…$$` 或 `$ …$` 前导空格致 `wrap_math` 配对错位；根因在 Rust 转换器：`link_citations` 无数学跨度感知（引用组横跨／落入公式时把标记写进公式内），行内 `$…$` 发射保留上游数学体首尾空白。修 `yuanwen::citations::link_citations`（数学跨度扫描；组止于数学内移到跨度后、整组在数学内跳过）、`inline::restore_math_value`（行内边界裁白，保留 TeX 控制空格 `\ `；`table`／`restore_cross_block_math` 同口径），补回归测试（citations 3＋inline 1＋table 1）；全库重生成 en 镜像与 `baseline/entries.json`（`html/`、`zh/` 零改动）；证据 `results/a2-3e-report.md`
- [x] A2.3b 1.2 lint 门：转换器输出过共同规则面＋最小转义／HTML 纯度＋Related Entries 本地链接（ADR-0121/0122）——**主体完成（2026-12-13）**：`sep check en-lint`（MD004／MD022／MD049／MD060／HTML 纯度／本地链接／锚点）；判据与真实 markdownlint 对拍一致（MD060 94/94）；en 全库 markdownlint **0 issue**；MD060 255→0、MD049 53→0、锚点缺失 5→0、缺失链接 30 全在基线；新增 `sep convert normalize` 与 6 例 golden（en_lint_clean／md004／md022／md049／md060／links）；**HTML 纯度 113 处留项**：须先立 ADR 定表示层口径（回转义破坏 I2/I3）；证据 `results/a2-lint-supplement-report.md`
- [x] A2.5b 1.3 lint 门：`compare`／`detect-updates`／`reopen` 触发 `en/` 变更后跑只读 markdownlint＋本地链接检查，缺失目标入报告（ADR-0121/0122）——**完成（2026-12-12）**：三命令接共享 `en_lint`（compare 取变更 slug、detect-updates 取队列、reopen 仅 `--upstream-sync`）；默认只报告，`--en-lint-gate` 硬红（compare 3／detect-updates 1／reopen 3）；已知缺失基线只对新增判红；e2e 9/9；证据 `results/a2-5b-report.md`、`bin/a2_5b_e2e.py`

> **notes 归属（2026-12-09 用户裁定：按 en 做，详见 `spec.md` §6.1）**：1.1 只登记 `files[].kind = "notes"` 资产，不建独立任务／`SUMMARY`／`mu-lu-s` 行；1.2 并入主词条 `## Notes（原文脚注）`（中文 `## 脚注`），不产独立 notes 文件；1.3 notes 变更随主词条重译，不新建 notes 任务；补充材料仍为点号独立页并随主任务 `scope_files` 交割。判据：`en/`／`zh/` 无独立 notes 文件。

- [x] A2.6 T035 check_all 26 门编排（`--all` 与 `--list-gates` 逐键相等；26/26 绿；`results/a2-6-report.md`）
- [x] A2.7 T036 term_harvest 五路引擎＋缓存（I 组硬条件；全库 parity 2,420/2,420；`results/a2-7-report.md`）
- [x] A2.8 T037 术语在线四件（**经 ADR-0126 冻结退役**：四件＋依赖已删，2026-12-17；非迁移完成）
- [x] A2.9 T038 mandatory_backfill 迁 `sep task backfill`（幂等＋indent=1 单测；retire 清单归 A3.2；`results/a2-9-report.md`）
- [x] A3.0 T068 伞任务：Tier A＋B Python 计数 0＋tools.md 同步（**完成 2026-12-18**：`tools/*.py` 0、台账 total=0／已删 197、`rules/05/tools.md` 同步；证据 `results/a3-0-report.md`）
- [x] A3.1 T040 测试与 golden 迁 Rust（**补遗口径**：实测 60 件测试＝58 `test_*`＋2 辅助，任务书“77”为旧口径；测试分三批见 A3.1b，golden 53 案例中 31 件 python-oracle 换轨见 A3.1c；迁一件、验一件、删一件；A0.0 同规）——**收口 2026-12-18**：`cargo test --locked` 1179 passed／0 failed、`golden --all` 53/53、golden meta python 命令 0、`tools/tests` 无 `.py`；证据 `results/a3-1-close-report.md`（原 `a3-1-report.md` 保留为首批快照）
- [x] A3.2 T041 残项收口与终验：13 retire（含 `tools/__init__.py`）＋6 Tier C＋uv 链路；85 ported／9 partial／81 测试已随对件删除，不重复；终验 `git ls-files 'tools/*.py'` 为空——**完成 2026-12-18**：`pyproject.toml`／`uv.lock`／`.venv`／`uv-shadow.yml` 均退役，13 retire＋6 Tier C 全删、0 未删净；证据 `results/a3-2-report.md`
- [x] A3.3 T042 `git ls-files 'tools/*.py'` 为空＋CI 绿——**完成 2026-12-18**：27 门全 `state/sep`、`sep check --all` 27/27、`golden --all` 53/53；证据 `results/a3-3-report.md`
- [x] A3.4 T055／T069 unittest 门移除＋CI 去 Python＋红项演练（**补遗验收**：CodeQL 去 `python` 语言、`sonar.yml` 去 3 个 python 规则键、`checks.yml` 去 setup-python；`create-pdf.yml` 豁免单独登记）——**完成 2026-12-18**：`checks.yml` 无 setup-python／unittest，`codeql.yml` 无 python，`sonar.yml` 4 条 python 键清零，`create-pdf.yml` 豁免；红→绿见 `results/a3-4-report.md`、`results/a3-8-redgreen.md`；证据 `results/a3-4-report.md`
- [x] A3.5 文档与契约命令清零（**补遗**：`rules/**`、`AGENTS.md`、`tasks/README.md`、`tools/README.md`、`tools/golden/README.md`、`specs/001` contracts 等 `python tools/…` 换 `sep` 等价；ADR 与历史 results 豁免；验收白名单外 `rg 'python tools/'` 0）
- [x] A3.6 specs 活跃证据脚本退役（**补遗**：14 件逐件迁 `sep` 子命令／Rust 测试／结果快照；035 `entry_pdf` 随 PDF 豁免；验收活跃引用 0 或逐条豁免）——**完成 2026-12-18**：4 `migrate-sep`（en-patches --refresh／toc-titles／phase12／audit citations）＋2 `rust-test`（term_collision_notes／d7_closure）＋7 快照＋1 PDF 豁免；manifest history 462／active 0／exempt 1；证据 `results/a3-6-close-report.md`、`a3-6-final-disposition.tsv`
- [x] A3.7 历史 specs .py 冻结登记（**补遗**：约 446 件一次性脚本建 `results/py-history-manifest.tsv`，不迁 Rust、不进删除面；与 `git ls-files` 对账 0 漏登）
- [x] A3.8 零 Python 防复发门（**补遗**：`sep check python-zero`；`tools/*.py`=0、`specs/**/*.py` ⊆ 冻结清单、活跃文档引用 0；新增即红）——**完成 2026-12-18**：门入 `--list-gates` 27 门／`--all`，5 单测＋红→绿演练，真库绿；证据 `results/a3-8-report.md`、`a3-8-redgreen.md`
- [x] A4.1 T064 `cli/*` 域拆分（lib.rs 减负；语义不变）
- [x] A4.2 T065 release 首跑（SPDX 3.0.1＋attestation＋SHA256SUMS）
- [ ] A4.3 T066 连续 4 周净构复验（4 份记录）——**进行中（1／4，2026-12-27）**：第 1 份 `results/netbuild-2026-12-27.md`（空 target 冷构建 32m29s、两次净构 SHA 一致、测试 1,309 passed、clippy／doc／deny 0、30 门复核 3 次全绿、CI 缓存 hit）；第 2–4 周待 2027-01；未满 4 周不勾选
- [x] A4.4 T067 `sep clean` mtime 保留期筛选（age／retention／eligible；--go 幂等；保护件 0 误删；`results/a4-4-report.md`）
- [x] A5.1 T063 账外 77 件补登（77／77 已在 `files[]`、sha 一致；闭包 72／上游残留 5；0 未判；2026-12-18 复核恢复 TSV 定性列并加防回归测试；`results/a5-1-report.md`）
- [x] A5.2 T064 catalog `bundle` 正本＋`baseline/bundles.json` 投影（≥3 试金石；G1–G5；2026-12-18 复核重建：1,876／1,876 项含 bundle、`catalog bundle --check` changed=[]；`results/a5-2-report.md`）
- [x] A5.3 T065 包内全量发现（axiom-choice／logic-preference 试金石；`results/a5-3-report.md`）
- [x] A5.4 T066 点号文件保真扩面（I2／I3；1 反例；`results/a5-4-report.md`）
- [x] A5.5 T067 compare `supplement-changed`（3 用例＋shared 反例；`--bundle` 按 files[].kind=supplement sha 判定；`results/supplement-compare-cases.md`）
- [x] A5.6 T068 任务账 `zh_docs`／`scope_files`（兼容层＋1,873 回填＋幂等；2026-12-18 Rust `sep task backfill-fields --go --drop-legacy` 覆盖 1,876 件、`zh_doc` 0 残留、scope_files 全量；`results/a5-6-report.md`）
- [x] A5.7 T069 抽取扩源＋`from_supplement`＋任意 `<slug>.<base>`（I 组硬条件；`results/a5-7-report.md`）

## B 069 TBX 收口（5）

- [x] B1 T022 WP-03 残项（T028；render 字节／幂等／check-md；2026-12-05 删 Python 版，证据 `results/b1-baseline-2026-12-05.md`）
- [x] B2 T023 WP-04（069 T031–T037，7 项；写入器清零／站点验证；证据 `069 results/m4/wp04.md`）——**2026-12-19 补证**：T035 由壳仓站点部署 run `50439295205`（2026-12-19T03:44:24Z，commit `f428721`，success；zh 硬门 G29 与 linkcheck broken=0）补证（另 quality run `50439295170` success；local 实跑已验；见 `results/b-group-audit-2026-12-19.md`）
- [x] B3 T024 WP-05（069 T041–T050，10 项；三次 parity／回退演练／CI termbase 作业；证据 `069 results/m7/wp05.md`、ADR-0117）——**完成（2026-12-19 B3 收口）**：T041–T047、T049 前轮完成；本轮关闭 T048 Rust 本地 optional parity（`sep check termbase-parity`：现行实跑 `status=ok`、6 项全绿，不入 `--list-gates`／CI 矩阵，缺 TBX 显式 skipped；单测通过）、T050 真实 CI 红→绿演练（红 run `50494477067`：`termbase` 作业 `error[E_MD]` exit 1；revert 绿 run `50495969643` 全 job success，checks `50495969690` success）、T091 现行 TBX lxml 6.2.1 复跑（terms 10,030／persons 4,935；两正例 true，3 反例 false 且 Rust exit 1，`consistent_all=true`）；见 `results/b-group-audit-2026-12-19.md` §7。
- [x] B4 T025 WP-07（069 T081–T105，25 项；标准／追溯／并发／零 unsafe／Merkle）——**23 完成／2 不适用（T086／T105 条件任务）**；T098 已裁分支合并（ADR-0119）；T091 V22 已对账（lxml 2 正 3 反全一致）；见 `069 results/m8/b4-report.md`、`t090-t103-report.md`、`t091-rng-report.md`；**2026-12-19 补**：ADR-0129、标准 baseline v2（A19／E0）、b4 证据校正（T091 历史快照注记；见 `results/b-group-audit-2026-12-19.md`）
- [x] B5 T026 069 收口（T051–T053，3 项）——**3 项已执行**（`069 results/m9/wp06.md`）；2026-12-10 复核关闭：`check stages` 红项 0（原记 ST5 红已消），`sep check --all` 27 门 26 绿，唯一红 `unittest` 归 golden 陈旧（A3.1／Z1 前置），非 B5 遗留；证据 `results/b5-close-2026-12-10.md`；**2026-12-19 现行口径**：`sep check --all` 28/28 门（`sep check --list-gates` 28 项；`results/b-group-audit-2026-12-19.md`）

## C 064 残项（3）

- [x] C1 T016 G29 渲染残留扫描接线（不恢复已删工作流；壳仓 `deploy.yml` build job＋本地红／绿实跑；`results/c1-render-artifacts.md`）——**2026-12-19 复核**：G29 根级页面扫描修复（`--exclude en --exclude zh` 覆盖根级 `index.html`／`404.html` 与字母目录），壳仓 deploy run `50439295205`（commit `f428721`）zh 硬门 0 残留、linkcheck broken=0；见 `results/c-group-audit-2026-12-19.md`
- [x] C2 T017 G31 机检误报词表（四器共用；`tools/data/inspection-false-positives.json` v1；`results/c2-false-positives.md`）——**2026-12-19 复核**：现行词表 v3（6 条）／证据 JSON `results/c2-false-positives-v3-2026-12-19.json`（suppressed logic 78／register 19／measure 1／punct 4）／`false_positive_list.errors` 非空判红（`E_FALSE_POSITIVES`）／四例 golden 同步 v3；见 `results/c2-false-positives.md` §7、`results/c-group-audit-2026-12-19.md`
- [x] C3 T018 G32 术语生命周期（未用撤回／并键＋审计日志；`results/c3-flow-lifecycle.md`）——**2026-12-19 复核**：并键语义（`from` 键＋`from.alias` 去重保序、输出 `skipped_aliases`）＋审计 fail-closed（`E_AUDIT`、`tbx_written`）＋4 新回归测试；见 `results/c3-flow-lifecycle.md` §7、`results/c-group-audit-2026-12-19.md`

## D 关系处置（7）

- [x] D1 T040 多义行定性（真实登记 50 条；旧记 52 含 2 行代码围栏示例；50 并键／0 分行／0 删行；`results/pool-d1.tsv`、`d1-report.md`）——**2026-12-20 Z4 复算**：`radical evil` 原文列置 `—` 后现行 **49** 行（49 并键），`relations --all` 多义 49 一致
- [x] D2 T041 分行键格式统一（半角 `键(限定语)`＋`formerId`；4 个全角键归一；`results/d2-format.md`）
- [x] D3 T042 27 组真撞形逐组规范句（豁免 8／处置 17／残余并键 2；`results/d3-cases.md`、`d3-report.md`）
- [x] D4 T043 表头污染修复＋① 项 28→27（并修 `term` 键误杀；2026-12-06 再修代码围栏示例计入；`results/d4-header-fix.md`）
- [x] D5 T044 译法变体层撞形检测（251 形 0 未判，3 改定候选；`results/d5-report.md`）——**完成（2026-12-20 Z4 复算）**：解析器跳过“删亦作”历史注记，13 个误报形退出；现行 **289** 形 0 未判（豁免 166／处置 106／既有组 12／改定候选 1／误报 4；`专家知识` 回源 R→C），历史 251 保留于报告与 git 历史；证据 `results/d5-report.md` §6、`results/d-residuals-2026-12-20.md`、`results/d-group-audit-2026-12-19.md` §3
- [x] D6 T045 别名补齐判定（真实归并行 510 中 336 行判不补／补 0；旧记 511 含 1 行示例；`results/d6-report.md`）——**2026-12-19 复核**：补两原文列 `vijñaptimātra`／`aspect`（撤回“查无”结论；`radical evil` 按体例置 `—`）；**2026-12-20 Z4 复算**：两条补正后现行判定对象 **334** 行（334 不补）；4 条非英语“查无”仍无权威显式配对，按 ADR-0087 留 `—` 终态；见 `results/d6-report.md`、`results/d-group-audit-2026-12-19.md`
- [x] D7 T046 W3 收口（双向核对＋`w3-summary.md`；`bin/d7_check.py`；2026-12-06 第二轮复核 `results/d-group-review-2.md`）——**完成（2026-12-20 Z4 复算）**：D1 49／D5 289／D6 334 现行三清单 0 未判；D3 27 判例与现行① 25 组双向核对通过；`d7_closure` 常数同步通过；证据 `results/w3-summary.md`、`results/d-group-audit-2026-12-19.md` §3

## E 候选池分层（5）

- [x] E1 T051 L1 术语主战场 15,721——**完成（2026-12-21 E5 写池后收口）**：入队 14,054；`pool-l1-final.tsv` 4,637 条（A_direct 1,784／C_deferred 2,516／I_person 100／W_work 111／R_registered 126；B_check=0、term_shape 余 0）；`pool-l1-batch20.tsv`（100）／`batch21.tsv`（392）／`batch22.tsv`–`batch37.tsv`（各 100）／`batch38.tsv`（31）；`sep-core/tests/e1_l1.rs` 通过；证据 `results/e1-bcheck-report.md`、`results/e1-term-shape-report.md`、`e-group-report.md`
- [x] E2 T053 L3 书名／刊名 20,140——**完成（2026-12-28）**：产出 `pool-l3.tsv` 20,140 行；b1–b14 对原 in_catalog 1,165 条逐条回源裁定并落库——new 187（新写 TBX）／existing 147（归并既有或同批新建条目）／deferred 831（留池并记理由）；`pool-l3.tsv` 终态 in_catalog 0／deferred 19,757／registered 383；TBX 10,030→10,217（概念层 +188 行）；`term-pool.json` new 55,934（L3 18,975／queued 2,768）；`sep-core/tests/e2_l3.rs`、`e5_pool.rs` 通过；逐批记录 `results/e2-adjudication.tsv`、`results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b1.json`–`b14.json`；证据 `results/e2-l3-report.md`。
- [x] E3 T054 L4 引文 7,619（转 Q，不裁为术语）——**完成（2026-12-20）**：`results/pool-l4.tsv` 7,619 行 0 未分（转 Q 22／留池 7,597；判据 pure_fragment 7,227／verb_review 376／sentence_like 16）；`results/pool-l4-q.tsv` 与 `pool-l4-manual.tsv` 22 行一致；`sep-core/tests/e3_l4.rs` 通过；证据 `results/e3-l4-report.md`
- [x] E4 T055 L5 原文 5,294（补列／新登记／留池）——**完成（2026-12-28）**：`pool-l5.tsv` 5,294 行；2,748 条 new_candidate 经 12 个只读切片子代理初判、主代理归一／去重与写库：new 376（新写 TBX）／existing 340（归并既有或同批新建）／person 516（交 I 组）／work 398（交 E2）／pool 234／reject 884（非术语留池）；`pool-l5.tsv` 终态 registered 900／person_like 744／work_like 562／pool 3,088／new_candidate 0；TBX 10,217→10,593（概念层 +376 行）；`term-pool.json` new 53,166（L5 2,526／queued 0）；`sep-core/tests/e4_l5.rs`、`e5_pool.rs` 通过；逐批记录 `tasks/manifests/2026-12-28-e4-1.json`–`e4-12.json`；证据 `results/e4-l5-report.md`、`results/e4-l5-write-report.md`
- [x] E5 W5 收口（57,099 分层闭合；`w5-summary.md`；I33 回传后复算）——**完成（2026-12-21 写池）**：57,099 闭合（L1 15,721／L2 8,325／L3 20,140／L4 7,619／L5 5,294）；`--write` 落盘 layer／triage（deferred 42,070／done 1,784／person_line 8,663／queued 3,933／registered 349／work_line 278／q_layer 22），写后池 SHA `bbed9841ec62bfc185ff409a29acb06f85ffb7d45163e355d0408d8ee332febc`；I33 L2 8,325 已核；`sep-core/tests/e5_pool.rs` 通过；证据 `results/w5-summary.md`

## F 非英文引文（3）

- [x] F1 T056 Q 层台账 314（DC-2=C：`baseline/citations/` 正本＋060 镜像；B0 定性 Q 75＋B1 english 全补、editorial 23 待核；`results/f1-report.md`）——**完成（2026-12-20 B3 收口）**：正本 316＝314 历史＋2 waived 新；Q 层 75 全 pass；24 条原 editorial 逐条核、原待核项清零（22 保留本库转译并按 C-4 保留 `to_verify` 标记、2 改 published、2 译文修订）；镜像 `ledger_sha=7084a5ce2efa32f5`，`sep audit citations check` 绿；证据 `results/f1-report.md` §7–8、`results/f-group-audit-2026-12-19.md` §7
- [x] F2 T057 Q-T 层 ≤200（DC-1=A：ADR-0118／profile v2／`quotations.tbx` 入册 1；`results/f2-report.md`）——**2026-12-19 复核**：文档数据勘误（候选表 48 行＝36 `q_layer`＋12 `pool:italic`；入册 1 条、留候 2 条；ADR-0118 追加勘误注记）；见 `results/f-group-audit-2026-12-19.md`
- [x] F3 T058 交叠检查＋`citation-overlap` 门（第 27 门；绿 0／红 1；`results/f3-report.md`）——**2026-12-19 复核**：`hash` 改取 F1 canonical＋新增 `norm_hash`；历史报告加 2026-12-06 快照横幅；`tbx_entries=14966`／`q_layer=75`／`hits=0`；见 `results/f-group-audit-2026-12-19.md`

## G 补充材料重评（2）

- [x] G1 T070 11 件既有译件重评（4 件处置＋7 件“无 supplement”；`results/supplement-recheck.md`）
- [ ] G2 T071 W8 全量回归与收口（等 I 回传）

## H P11 别名行清理（原 075，4）

> H0 已完成：484 条分诊、五类闭合、L257 修复；证据 `results/p11-*`、`bin/p11_triage.py`。H0 不计入本组待执行数。

- [ ] H1 B1 P11 判据改判＋ADR（ADR-0116 accepted；P11a／P11b 硬门 0；旧影子 373＝H0 原口径 484 修正解析缺陷后；影子观察期进行中，转 Z7）——**部分完成（2026-12-19 复核整改）**：硬门 P11a／P11b＝0、legacy 373；影子观察期至 2027-01-04，从严 2027-01-15，未到期（见 `results/h1-status-2026-12-19.md`）
- [x] H2 B2 E 类 20 条逐条核（20 条全 retain：A7／B12／E1；`results/h2-p11-e-class.tsv`）——**2026-12-19 复核**：`toc_titles.rs` P11a／P11b 独立计数器修复样本上限截断（新增 12 条命中单测）；20 条按四字段与现行 `SUMMARY.md` 全匹配、仅行号漂移；见 `results/h-group-audit-2026-12-19.md`
- [x] H3 B3 D 类 122 条对照上游（122 条全 retain：A55／B65／D2；0 条补全；`results/h3-p11-d-class.tsv`）——**2026-12-19 复核**：`toc-titles` 纳入 28 门矩阵（`jobs()`／`gates()`＋测试）；122 条按四字段全匹配、仅行号漂移；见 `results/h-group-audit-2026-12-19.md`
- [x] H4 P11 收口（`triage --check` 484 五类和 484；`check_summary` 硬 0；075 无残留；索引更新）——**2026-12-19 复核**：H2 20 条／H3 122 条四字段全匹配（仅行号漂移）、历史 TSV 保留；输入钉方案（SUMMARY／entries／p11-variants／快照 sha256）与 H4 验收口径见 `results/h-group-audit-2026-12-19.md` §5

## I AZ 遍历（原 074，35）

> 执行面见 `i-az-sweep.md`；每波六步＋四跑；写库单线程。
> 执行模式（2026-12-27 用户裁定，ADR-0136）：只读裁定切片常设并行授权，子代理只出裁定草稿；主代理逐条核对后单线程写库；073 关闭即失效。详见 `i-az-sweep.md` §10.2。
> 前置硬门：A0；A0 的硬条件＝A1.1–A1.10＋A2.7＋A5.2–A5.4＋A5.7。A5.7 依赖 A5.2→A5.3 与 A5.2→A5.4。A5.1／A5.5／A5.6／A3 不是 I 组硬前置。

- [x] I0 前置核验（A0 七条＋重钉基准＋样本试读＋写队列；`results/az/p0-preflight.md`；2026-12-09 重钉 `results/az/p0-preflight-2026-12-09.md`）
- [ ] I-c（171，第 1；进行中：`b3-partial`；`results/az/c.tsv` 171 件＝83 完成／88 部分；b3 恢复批 148 件裁定 1,450 行、写库 322 条（TBX 10,915）、撞形 275 组；证据 `results/az/c/checkpoint.json`、`results/az/c/i-c-b3-report-2026-12-29.md`）
- [ ] I-p（164，第 2）
- [ ] I-a（161，第 3）
- [ ] I-s（160，第 4）
- [ ] I-l（144，第 5）
- [ ] I-m（139，第 6）
- [ ] I-f（96，第 7）
- [ ] I-d（92，第 8）
- [ ] I-r（85，第 9）
- [ ] I-i（76，第 10）
- [ ] I-t（70，第 11）
- [ ] I-b（63，第 12）
- [ ] I-h（61，第 13）
- [ ] I-n（50，第 14）
- [ ] I-e（99，第 15）
- [ ] I-g（49，第 16）
- [ ] I-j（38，第 17）
- [ ] I-k（36，第 18）
- [ ] I-w（36，第 19）
- [ ] I-q（33，第 20）
- [ ] I-o（21，第 21）
- [ ] I-v（15，第 22）
- [ ] I-z（6，第 23；并入邻波）
- [ ] I-u（4，第 24；并入邻波）
- [ ] I-x（3，第 25；并入邻波）
- [ ] I-y（2，第 26；并入邻波）
- [ ] I-1（1，第 27；并入 A 组收尾）
- [ ] I28 W2 概念层收口（覆盖＋三项机检＋81 抽样）
- [ ] I29 T047 新增人名登记（终态 ≥767；禁 GND 批量）
- [ ] I30 T048 13 族混指拆键
- [x] I31 T049 别名归并复核——**完成（2026-12-20）**：`persons.tbx` 多值 alias 5 条逐条与两表 key／alias（含剥括注简形）交叉核，零跨名冲突；`sep-core/tests/i31_alias.rs` 通过；证据 `results/i31-alias-review.md`
- [x] I32 T050 人名占位串治理（已裁 B：记例外；profile 登记；4,935 条不改）——**完成（2026-12-20 复核）**：`baseline/termbase/tbx-person-profile.md` 固定 `subjectField=人名`／`definition=人名条目`，4,935 条全符合、无 `relatedConcept`；`termbase check --kind persons --idempotent` 绿；证据 `results/d-residuals-2026-12-20.md` §4
- [x] I33 T052 L2 人名差集（8,325 条；不建行）——**完成（2026-12-20）**：`results/pool-l2.tsv` 8,325 行（`recorded=yes` 1＝Henry VIII／`no` 8,324，0 未分）；`sep-core/tests/i33_l2.rs` 从当前池与 `persons.tbx` 重算逐行校验通过；证据 `results/pool-l2-report.md`、`results/pool-l2.tsv`
- [ ] I34 回传 `results/az-handback.md`（八项）

## Z 收尾（8）

- [ ] Z1 070-T060 全量验证（cargo 四件＋门禁全量〔以 `sep check --list-gates` 为准；2026-12-25 实测 29 门〕＋黄金 53/53）
- [ ] Z2 070-T061 文档同步（specs／README／rules／PROGRESS）
- [ ] Z3 070-T062 070 收口（064／069／070 清零或标阻塞；074／075 无残留）
- [ ] Z4 071-T059 全量回归（anchor／concept／relation／citation 四专项；等 I）
- [ ] Z5 071-T060 27 波台账汇总（`az-summary.md`；等 I）
- [ ] Z6 071-T061 changelog／ADR（DC-1 已裁 A；P11 ADR 同步）
- [ ] Z7 073 全量复核与结束补遗（独立复算；`073-final-audit.md`）
- [ ] Z8 最终提交推送（`git log origin/main..main` 为空）


## J 083 多语种译本对照归档（并入执行；不计入 121 单元）

> **权威清单在 083 侧**：`specs/083-multilingual-xref-archive/tasks.md`（§2“未完成：葡文通读（190 条，按语义册分组）”
> ＋尾段条目）。本组**只记指针与统计，不复制条目**——同一清单不入两处，避免双账与重复勾选（2026-12-26 归一化裁定）。
> **执行授权（2026-12-27 用户裁定，ADR-0138）**：J 组只读通读切片获常设并行授权（子代理逐篇全篇通读，主代理逐条核对后单线程并账；与 ADR-0136 并列，073 关闭即失效）。

| 项 | 值 |
| ---- | ---- |
| 未完成合计 | **191**（原 195；2026-12-27 校正：4 条葡文已于 2026-12-25 完成〔全段通读、349 条 issues 已并入 `ref-errata.tsv`〕而清单未勾）＝ 葡文 186 ＋ 日文 1 ＋ P17 完整评价 1 ＋ 逐批合并 issues 1 ＋ 其余 2 |
| 权威状态源 | `baseline/xref/eval/read-through.jsonl`（逐条 `paras_read`／`paras_total`） |
| 完整清单 | `specs/083-multilingual-xref-archive/tasks.md`（§2 分册 + 尾段） |
| 正本与沿革 | `specs/083-multilingual-xref-archive/spec.md`（状态：**并入 073 执行**） |
| 计入口径 | **不计入 073 的 121 单元**（沿用原“关联子任务”地位） |
| 完成判定 | 每条须 `paras_read=paras_total`、写 issues TSV 并进 `ref-errata.tsv` |

### J 组册分布（41 册／187 条／53,518 段；2026-12-27 按 `read-through.jsonl` 与 083 `tasks.md` 集合差校正，原 191 条／53,872 段）

| 册（source_id） | 条数 | 段数 |
| ---- | ----: | ----: |
| `15540515` | 9 | 2,255 |
| `15454063` | 8 | 2,406 |
| `15717640` | 8 | 1,994 |
| `15514493` | 7 | 1,740 |
| `15540464` | 7 | 2,114 |
| `15547183` | 7 | 1,581 |
| `15453820` | 6 | 1,794 |
| `15514438` | 6 | 1,301 |
| `15547043` | 6 | 1,185 |
| `15571579` | 4 | 479 |
| `15701043` | 6 | 2,581 |
| `15514381` | 5 | 976 |
| `15521822` | 5 | 2,340 |
| `15522084` | 5 | 1,112 |
| `15616742` | 5 | 1,664 |
| `15717723` | 5 | 1,160 |
| `17420071` | 5 | 1,230 |
| `17420157` | 5 | 1,773 |
| `15514535` | 5 | 693 |
| `15467771` | 4 | 1,186 |
| `15514299` | 4 | 1,250 |
| `15521691` | 4 | 1,597 |
| `15571624` | 4 | 1,363 |
| `15616323` | 4 | 1,334 |
| `15616460` | 4 | 1,050 |
| `15700879` | 4 | 1,297 |
| `15700972` | 4 | 1,830 |
| `15701142` | 4 | 1,168 |
| `15717680` | 3 | 488 |
| `15717786` | 4 | 1,972 |
| `18776708` | 4 | 953 |
| `19637924` | 4 | 1,006 |
| `15539871` | 3 | 481 |
| `15540335` | 3 | 486 |
| `15547312` | 3 | 834 |
| `15616889` | 2 | 511 |
| `15616939` | 3 | 351 |
| `15701797` | 3 | 751 |
| `15717818` | 3 | 599 |
| `2000639` | 1 | 1,960 |
| `15522402` | 1 | 673 |
| **合计** | **187** | **53,518** |

## K 085 全量审计加固承接（2026-12-25 移交；2026-12-27 入册）

> 来源：`specs/085-full-audit-quality-hardening/spec.md`（状态“已移交 073”）。移交前已完成：CI 拆 fmt 独立 job、golden 回放入 CI、golden `retired` 机制与 4 例显式退役、测试密封化（`results/085-handover-2026-12-25.md`）。本组只承接移交时未动的三块；任务定义与验收以任务书 §14 为准。

- [x] K1 全量审计 findings 清单：`sep-core` 全部源码与 CI 工作流、供应链配置、规则与机器事实源一致性；逐条可回源到 `file:line` 并定性（`CONFIRMED_DEFECT`／`ACCEPTED_RISK`／`FALSE_POSITIVE`／`FIXED`）——**完成（2026-12-28）**：多子代理 5 切片只读初审＋主代理合并校验；219 条（high 19／medium 116／low 84；CONFIRMED_DEFECT 206／ACCEPTED_RISK 8／FALSE_POSITIVE 5）；证据 `results/k1-findings.tsv`、`results/k1-report.md`
- [x] K2 行覆盖升门：本地与 CI 均 ≥80%，再按 `specs/080` §4 连续两次 CI 绿后上调 `.github/workflows/rust.yml` 的 `--fail-under-lines`（现 70，2026-12-25 由 60 上调）——**完成**（2026-12-27）：本地 80.67%（71,202 行／未覆盖 13,760）、CI 80.48%（run `52114625350`／`52118648580` 两次连续绿），门限 70→80（证据 `results/k2-coverage.md`）
- [x] K3 剩余缺陷修复：K1 确认的功能、安全与原生工程缺陷逐处“修前红、修后绿”回归测试（含可触达 `panic`／`unwrap`、静默兜底、硬编码、路径穿越、SSRF、非原子写盘、资源无上限）——**完成（2026-12-28）**：三批 206／206 CONFIRMED_DEFECT 全部 FIXED（high 19 全清／medium 115／low 72；新增 291 个回归测试；`cargo test --locked` 1,651 通过）；C-18 按用户裁定“改义重建 D3/D7”：relations ① 改中文译名主形口径、265 组判例重建并落 TBX、D7 门禁同步（`results/d3-rebuild-2026-12-28.md`）；证据 `results/k3-fixes.md`、`results/k3-b2/`、`results/k3-b3/`

## 计数

| 组 | 单元 | 已完成 | 剩余 |
| ---- | ----: | ----: | ----: |
| A0.0 存量 Python 复核 | 1 | 1 | 0 |
| A0.0b 台账与死引用刷新 | 1 | 1 | 0 |
| A0b 壳站 CI | 1 | 1 | 0 |
| A0c 触发链 | 1 | 1 | 0 |
| A | 45 | 44 | 1 |
| B | 5 | 5 | 0 |
| C | 3 | 3 | 0 |
| D | 7 | 7 | 0 |
| E | 5 | 5 | 0 |
| F | 3 | 3 | 0 |
| G | 2 | 1 | 1 |
| H | 4 | 3 | 1 |
| I | 35 | 4 | 31 |
| Z | 8 | 0 | 8 |
| K | 3 | 3 | 0 |
| 合计（含 K） | 124 | 82 | 42 |
| J（083 并入执行；不计入执行单元） | 195 | 4 | 191 |

> 2026-12-27 rev 85（用户裁定记账三项）：① **K 组入册**——085 移交时未动的三块（K1 审计 findings 清单、K2 覆盖率升 ≥80% 并升门、K3 缺陷修复）计入执行单元，合计 **124 单元／77 完成／47 剩余**（剩余 47＝A4.3 1＋E2／E4 2＋G2 1＋H1 1＋I 31＋K 3＋Z 8）；任务书 rev 39 增 §14。② **J 组计数校正**——4 条葡文已于 2026-12-25 完成（全段通读、349 条 issues 已并入 `ref-errata.tsv`）而清单未勾，未完成由 195 校正为 **191**，册分布改 41 册／187 条／53,518 段，083 `tasks.md` 同步补勾。③ 复核记录与执行记录落盘（`results/073-review-2026-12-26.md`、`execution-log/2026-12-27.md`）。
> 2026-12-27 rev 86（A4.3 首份净构记录）：`results/netbuild-2026-12-27.md` 落盘（第 1 周／4：空 target 冷构建两次净构 SHA 一致、测试 1,309 passed、clippy／doc／deny 0、30 门复核 3 次全绿、CI 缓存两腿 hit）；A4.3 改记“进行中（1／4）”，不勾选；计数不变（124／77／47）。
> 2026-12-27 rev 87（上游新增两件与重钉，ADR-0137）：`pseudo-scotus`（p）与 `ibn-arabi-school`（i）补入台账（p 164→165、i 76→77、合计 1,875→1,877）；重钉 `results/az/p0-preflight-2026-12-27.md`；`i-az-sweep.md` 新增 §11“上游变动后的 I 组调整”（A／B／C 三档、单 slug 重扫六步、TBX 只加注不撤回、留档追加版）；不涉计数（124／77／47 不变）。
> 2026-12-27 rev 88（J 组常设授权＋K2 覆盖率补测）：ADR-0138 立（083 J 组只读通读切片常设授权，rules/06／AGENTS.md／rules/README／ADR 索引同步；J 组注记加授权行）；K2 补测 6 模块（article_ledger_extract／checks/catalog／checks/en_source／checks/v2／rebuild_catalog／termbase/render），本地行覆盖 77.30% → 80.4%（`llvm-cov --summary-only` 实测；CI 与升门另记 `results/k2-coverage.md`）；不改计数（124／77／47）。
> 2026-12-27 rev 89（K2 收口）：本地行覆盖 **80.67%**（71,202 行／未覆盖 13,760），CI 实测 **80.48%** 且 `08affbda`（run `52114625350`）与 `e0feee24`（run `52118648580`）**连续两次 CI 绿**；按 `specs/080` §4 上调 `.github/workflows/rust.yml` 的 `--fail-under-lines` 70→80（注释记实测与运行号）。K2 勾选完成，K 组 1／3，合计 **124 单元／78 完成／46 剩余**（剩余 46＝A4.3 1＋E2／E4 2＋G2 1＋H1 1＋I 31＋K1／K3 2＋Z 8）；证据 `results/k2-coverage.md`。
> 2026-12-28 rev 90（E2 逐条裁定写库 b1，试金石批）：用户四问裁定（逐条回源裁定／同步更新池／分桶分批流水）；b1＝按 freq 降序前 60 条：new 12（Grundgesetze der Arithmetik、Statesman、De Motu Animalium、Euthyphro、Periphyseon、De trinitate (Augustine)、Convention、Policraticus、Ion、Convivio、Instauratio magna、Crito）、existing 15（Book of Letters 并键归入既有 Kitāb al-ḥurūf）、deferred 33；TBX 10,030→10,042（含 1 例并键）；概念层补 13 行；`pool-l3.tsv` 计数 1,105／18,959／76；池 new 57,099→57,039（L3 20,080；queued 3,873），`e2_l3`／`e5_pool` 同步（`results/e2-l3-write-report.md`、`results/e2-adjudication.tsv`、`tasks/manifests/2026-12-28-e2-b1.json`）；计数不变（124／78／46，E2 仍为部分完成）。
> 2026-12-28 rev 91（E2 b2）：按 freq 降序第 61–130 条共 70 条：new 10（Academica、Opticks、Middlemarch、De Iside、Xici／繫辭、Laches、Charmides、Cur Deus Homo、Emile、Clouds）、existing 13、deferred 47；TBX 10,042→10,052；概念层 +10 行；`pool-l3.tsv` 计数 1,035／19,006／99；池 new 57,039→56,969（L3 20,010；queued 3,803）；`e2_l3`／`e5_pool` 与 `term_grade` 黄金期望同步；证据 `results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b2.json`；计数不变（124／78／46）。
> 2026-12-28 rev 92（E2 b3）：按 freq 降序第 131–200 条共 70 条：new 6（Dialogues concerning Natural Religion、Jerusalem (Mendelssohn)、Oration on the Dignity of Man / Oration、Bergsonism、Letter concerning Toleration、Anti-Oedipus）、existing 9、deferred 55；TBX 10,052→10,058；概念层 +6 行；`pool-l3.tsv` 计数 965／19,061／114；池 new 56,969→56,899（L3 19,940；queued 3,733）；`e2_l3`／`e5_pool` 与 `term_grade` 黄金期望同步；另修 CHANGELOG 直角引号（并行提交 f5893f0f 引入）并重建 release 二进制；证据 `results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b3.json`；计数不变（124／78／46）。
> 2026-12-28 rev 93（E2 b4）：按 freq 降序第 201–270 条共 70 条：new 3（Aesthetica、Nausea、Dialectics of Nature）、existing 7、deferred 60；TBX 10,058→10,061；概念层 +3 行；`pool-l3.tsv` 计数 895／19,121／124；池 new 56,899→56,829（L3 19,870；queued 3,663）；`e2_l3`／`e5_pool` 与 `term_grade` 黄金期望同步；证据 `results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b4.json`；计数不变（124／78／46）。
> 2026-12-28 rev 94（E2 b5）：按 freq 降序第 271–340 条共 70 条：new 7（Memorabilia、Concluding Unscientific Postscript、Soliloquia、Toward Perpetual Peace、Antigone、Introduction to Logic、Revival）、existing 6、deferred 57；TBX 10,061→10,068；概念层 +7 行；`pool-l3.tsv` 计数 825／19,178／137；池 new 56,829→56,759（L3 19,800；queued 3,593）；`e2_l3`／`e5_pool` 与 `term_grade` 黄金期望同步；证据 `results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b5.json`；计数不变（124／78／46）。
> 2026-12-28 rev 95（E2 b6）：按 freq 降序第 341–410 条共 70 条：new 3（De l’Esprit、War and Peace、Muqaddimah）、existing 10、deferred 57；TBX 10,068→10,071；概念层 +3 行；`pool-l3.tsv` 计数 755／19,235／150；池 new 56,759→56,689（L3 19,730；queued 3,523）；`e2_l3`／`e5_pool` 与 `term_grade` 黄金期望同步；证据 `results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b6.json`；计数不变（124／78／46）。
> 2026-12-28 rev 96（复核补遗）：`results/073-review-2026-12-28.md` 独立复算 K2 与 E2 b1–b6（410 行，new 41／existing 60／deferred 309；TBX 10,071；池 new 56,689，L3 19,730；pool-l3 755／19,235／150），补齐 b1 Grundgesetze 行 `source_orig`／`source_lang` 记录缺口，并补记任务书 rev 41／`spec.md` rev 7／`e2-l3-report.md`／076 执行日志；计数不变（124／78／46）。
> 2026-12-28 rev 97（E2 L3 收口）：余 755 条经 b7–b14 由多子代理只读切片初裁、主代理逐条复核并归并重复（尚书 4→1、双论 2→1、清净道论 2→1、论创世 2→1、实体与功能 2→1）：new 146／existing 87／deferred 522（去重后）；E2 累计 b1–b14：new 187／existing 147／deferred 831，1,165 条全部裁定；TBX 10,030→10,217（概念层 +188 行）；`pool-l3.tsv` in_catalog 0／deferred 19,757／registered 383；`term-pool.json` new 55,934（L3 18,975／queued 2,768）；E2 勾选完成，E 组 4／5，合计 **124 单元／79 完成／45 剩余**（剩余 45＝A4.3 1＋E4 1＋G2 1＋H1 1＋I 31＋K1／K3 2＋Z 8）；证据 `results/e2-l3-write-report.md`、`tasks/manifests/2026-12-28-e2-b7..b14.json`。
> 2026-12-28 rev 103（K3 收口／C-18 重建）：用户裁定“改义重建 D3/D7”：relations ① 改中文译名主形口径（265 组），原 27 组原文形判例归档，新 D3 判例表 265 行（豁免 158／处置 106／改定 1），TBX `source_ref` 落规范句 249 次；`rules/03` 与 `d7_closure` 门禁同步；`cargo test --locked` 1,651 通过；K1 FIXED 206／206；K3 勾选完成，K 组 3／3，合计 **124 单元／82 完成／42 剩余**（剩余 42＝A4.3 1＋G2 1＋H1 1＋I 31＋Z 8）；证据 `results/d3-rebuild-2026-12-28.md`、`results/k3-fixes.md` §8。
> 2026-12-28 rev 102（K3 第三批）：7 个文件所有权切片处理 low 69 条全部关闭（68 fixed＋B-08 already_fixed）；主代理收口 A-15／fetch_audit 黄金更新、D-30 fetch referenced_assets 改 parser、D-28 en_integrity 消费 PatchPool.errors、A-23 divergence 安全截断、A-25 同步、E-16／E-20／E-23 文档与 cargo-llvm-cov=0.9.4 登记；新增 90 个回归测试（三批 290；`cargo test --locked` 1,650 通过），fmt／clippy／deny 通过；`results/k1-findings.tsv` FIXED 205／CONFIRMED_DEFECT 1（C-18 待裁）；K3 仍未勾选，计数保持 **124 单元／81 完成／43 剩余**；归档 `results/k3-b3/`。
> 2026-12-28 rev 101（K3 第二批）：7 个文件所有权切片处理 medium 104 条→103 fixed＋1 blocked（C-18 因 D7 判例表口径冲突回退待裁）；B-61／E-15／E-14 主代理跨文件收口；D-14 fetch/all、E-19 递归、B-16 夹具、E-04 markdownlint、E-12 allow-empty、B-29 scan_docs_checked、A-09 嵌套 mimosa 同轮完成；用户批准 B-63 manifest 回填（11,267 键，term-pool i1／i2 0；831 历史分类差异存档）、C-01 历史 384 事件复算（errata-apply 0，无需重开）、A-05 state/axis 迁移（12 份／5,729 句／1,254 判定保留／467 置 pending）；新增 144 个回归测试（两批 200；`cargo test --locked` 1,560 通过），fmt／clippy／deny 通过；`results/k1-findings.tsv` FIXED 136／CONFIRMED_DEFECT 70；K3 仍未勾选，计数保持 **124 单元／81 完成／43 剩余**；整合记录 `results/k3-b2/MAIN-NOTES.md`。
> 2026-12-28 rev 100（K3 第一批）：用户批准至多 7 个子代理，按文件所有权互不重叠切片修复 33 条（high 19 全清／medium 11／low 3），新增 56 个回归测试；`cargo test --locked` 1,416 通过、fmt／clippy／deny 通过；本地 `sep check --all` 27／30（仅环境物红）；`results/k1-findings.tsv` 33 条转 FIXED，`results/k3-fixes.md` 落盘；K3 仍未勾选（余 173 条 CONFIRMED_DEFECT），计数保持 **124 单元／81 完成／43 剩余**。
> 2026-12-28 rev 99（E4 收口）：余 2,748 条 new_candidate 经 12 个只读切片子代理初判、主代理归一（out-5 决策简写映射）／补齐默认注记／去重（7 组：類/Lèi、列女/lienü、刑名/形名、始覚/始覺、無/无、色/rūpa、Yogācāra 异写；并给 履/旅、比/賁、漸/蹇 拼音撞键加限定）后：new 376／existing 340／person 516／work 398／pool 234／reject 884；TBX 10,217→10,593；`pool-l5.tsv` registered 900／person_like 744／work_like 562／pool 3,088／new_candidate 0；`term-pool.json` new 53,166（L5 2,526；queued 0）；E4 勾选完成，E 组 5／5，合计 **124 单元／81 完成／43 剩余**（剩余 43＝A4.3 1＋G2 1＋H1 1＋I 31＋K3 1＋Z 8）；证据 `results/e4-l5-write-report.md`、`tasks/manifests/2026-12-28-e4-1..12.json`。
> 2026-12-28 rev 98（K1 收口）：K1 全量审计 findings 清单完成——5 只读切片（A checks a–l 30 条／B checks m–z＋golden 74／C termbase 数据线 57／D fetch／task／cli 35／E assembly／yuanwen／CI 配置 23），合计 **219 条**（high 19／medium 116／low 84；CONFIRMED_DEFECT 206／ACCEPTED_RISK 8／FALSE_POSITIVE 5），逐条 file:line（`results/k1-findings.tsv`、`results/k1-report.md`）；K1 勾选完成，K 组 2／3，合计 **124 单元／80 完成／44 剩余**（剩余 44＝A4.3 1＋E4 1＋G2 1＋H1 1＋I 31＋K3 1＋Z 8）；K3 待执行。

> 2026-12-26 归一化核定（rev 83）：计数 **121 单元／77 完成／44 剩余**（上一口径 rev 82 为 119／75／44）。**变更说明**：A 节实有 47 条勾选项，而原 §11 只承认 45 条（A 组 43＋单列 A0.0／A0.0b），差 2 条为 **A2.3c**（HTML 纯度 113 处修复）与 **A2.3e**（英文页源文定界符补遗）；二者均为实际完成的独立单元，故按事实入册：A 组 43→45、A2 12→14、合计 119→121、完成 75→77，**剩余 44 不变**。此项修正使“勾选数 77”与“完成数 77”一致（此前 77 vs 75 的差即源于此）。
>
> 2026-12-25 rev 82 起：083 按用户指令“083任务也合入073”并入执行——083 保留原目录与正本，状态改“并入 073 执行”；073 的 **J 组为指针**（本节只记 195 项未完成与权威位置，不复制清单，避免双账）。**J 组不计入 121 单元**。073 自身计数：**121／77／44**。

> 2026-12-15 rev 16 计数口径（草案）：A 组 43＝原 39＋A3.5–A3.8；A0.0 与 A2.3c 不属 A 组 39 单元，不计入 A 组完成数（原表“29”含此二项，属混口径）；A2.8 留项与 A3.0 伞任务计入剩余、暂不单列完成；合计 119＝114＋A3.5–A3.8 四单元＋A0.0b 单列。

> 2026-12-13 rev 10：A2.3b 主体完成（A 组 27／39、合计 53／61）；en 全库 lint 0 issue、锚点 0 缺失、缺失链接 30 全在基线；HTML 纯度 113 处留项待 ADR。A2.2b 仍进行中。A2.2／A2.3／A2.4 仍因“对件删除未执行”保持重开（删除受 A3.1 测试消费者约束）。

> 2026-12-13 rev 11：A2.2b 完成（A 组 28／39、合计 54／61）——1.1 门面口径修正为“写 `en/` 命令面＝`apply-add`”（`rebuild_catalog`／summary 其余子命令经核验不写 en，Python 原版同）；`apply-add` 挂 `en_gate`＋`--en-lint-gate` 红退 1；e2e 12/12。`sep check --all` 26/27，唯一红 `unittest`＝`test_terms_parity` 既有缺口（Rust `dangling` 未实现 15 条＋审定配对告警多 11 条，未重录快照），仍列“四件真实缺口”。证据 `results/a2-2b-close-report.md`、`bin/a2_2b_e2e.py`。

> 2026-12-13 rev 12：A2.3c 完成（A 组 29／39、合计 55／59）——用户裁定弃行内代码改反斜杠转义：`\<…\>` 两端成对，判据与 `en_lint::literal_tag_spans` 同源；45 件重生成，**html-purity 113→0、markdownlint 全库 0、en_lint 全库 0**；顺带修两处重生成回归（MD029 列表全 `1.`、MD051 转脚注引用）与三类判据分叉（尾管道不计、`\` 计宽、MD049 掩码）；reassemble parity 判据收窄；`cargo test` 499 passed、`check --all` 26/27（红项同 rev 11）。证据 `results/a2-3c-report.md`。

> 2026-12-13 rev 13：**check_terms parity 收口**——“四件真实缺口”减为三件（logic／punct／register audit）。① Python `_first_exists` 对齐 ADR-0009 现行口径（`<slug>.<base>` → `html/<slug>/<base>.html`），15 条 dangling 假阳性归零；② `gate_json` 补齐审定／标准库配对与库名失实告警（pair→lib→std，与 Rust `audit_pairs` 同面同序）；③ `check_terms`／`check_terms_fixture` 快照按当前 Python 重录；④ Python／Rust 输出逐字段全等，`test_rust_parity` 32 项通过，**`sep check --all` 27/27 全绿**，`golden --all` 34/37。证据 `execution-log.md` 同日条。

> 2026-12-14 rev 14：**A0.0 四件真实缺口清零**——① logic／punct／register 三件 parity 收口：Python 侧三器未接 `tools/data/inspection-false-positives.json` 误报词表，`axis_lib` 新增 `FalsePositives`（与 Rust `checks::false_positives` 同判据，含 POSIX 字符类转换坑），三件双端**逐字段全等**，三处 `@unittest.skip` 解除；② 裁定 5 实施：`fix_crossrefs` 增 `cross_page`（补充件 notes 链接转跨页 `../<letter>/<slug>.md#note-N`），`#fn-note-N` 修正为 `#note-N`（Zola 实测脚注 id），补充件接入该规则，Python 同步；`levinas.supplements`／`ibn-sina-logic` 重生成验证。**`sep check --all` 27/27、`test_rust_parity` 32/32（0 skipped）、en_lint／markdownlint／fidelity 全库 0**。证据 `execution-log.md` 同日条。

> 2026-12-14 rev 15：**A3.1 测试脱钩启动＋试点**——① 清点：`tools/tests` 对 67 个 `tools/*.py` 有 98 条引用（65 测试文件），清单落 `results/a3-1-import-map.tsv`（`bin/a3_1_import_map.py` 生成）；② 新增承载体 kind `rust`（`stages.rs::carrier_ok`＋`check_stages.py` 两处同口径、越界防护），使 Python 对件删除后判据由 `sep-core` 源码承接，不再依赖 `tools/<name>.py` 默认解析；③ 试点删除 `check_quotes.py`／`check_junk.py`＋两测试文件（Rust 8＋9 例单测与 golden 覆盖），`pipeline.json` 两条登记、`tools.md` 同步；**单测 973 OK（2 skipped 既有）、门禁 27/27、parity 32/32**。余 65 模块按“单引用件→共享库（common／axis_lib 等）”分批。证据 `results/a3-1-import-map.tsv`、`execution-log.md` 同日条。

> 2026-12-15 rev 16（用户签认）：补遗 A0.0b＋A3.5–A3.8 入册；A3.1 口径改为实测 60 件（58 `test_*`＋2 辅助）并拆 A3.1b／A3.1c；A3.4 增补 CI Python 面验收。复核实测（本轮）：`sep check --all` 27/27（193s，unittest 门 164s 占 85%）、`cargo test --locked` 525 passed、`golden --all` 53/53、`tools/*.py` 131（69＋2 golden＋60 tests）、`*.py` 591（specs 460）。

> 2026-12-15 rev 17：**A0.0b 完成**——台账 197 条（131 tracked＋66 deleted，0 路径差）、2 条台账外入账；a0-0-report 标历史快照；死引用 35 条／18 文件入 `results/a0-0b-deadrefs.tsv`（34 待 A3.5、1 历史注记）；`rules/05/tools.md` 计数改为 131（69／2／60）。计数 119／55／64。

> 2026-12-15 rev 18：**A3.1 第 5 批（三审计器）**——`measure_audit`／`punct_audit`／`register_audit` 三件＋三测试删除；Python 单测 4／5／1 例先移植进 Rust（`checks/measure.rs`／`punct.rs`／`register.rs`，10/10 绿），golden 三例保留、`pipeline.json` 承载体 `kind=rust` 登记（level=warn）；死引用重生成 36 条。`tools/*.py` 131→125、tests 60→57、台账已删 66→72。

> 2026-12-15 rev 19：**A3.1 第 6 批＋第 5 批补漏**——① 补漏：`test_axis_gap_cases.py` 仍导入已删三审计器，把 Register／Measure／Punct／Cite gap 用例移植进 Rust（register 地址正反例、measure 空格负例、punct ASCII 引号／省略号、cite gap 3 例），移除 Python 侧 12 例与四模块导入；② `term_prescreen` 删件：当前 Python 重跑 280 例分类夹具 **0 差异**，Rust fixture＋3 例分类单测全绿，`git rm` 两件、`tools.md` 标删。`tools/*.py` 125→123、tests 57→56、台账已删 72→74；导入面重生成 40 模块／40 测试／63 引用。

> 2026-12-15 rev 20：**A3.1 第 7 批（fidelity）**——`check_yuanwen_fidelity` 删件：strip_math 10 例、md 侧向 11 例、iter_entries 枚举 5 例逐项移植（新增 8 组 Rust 测试；supplement 3 例为既有覆盖），`test_adr0063.py` 的 `TestFidelity` 6 例亦随迁并移除；`checks/fidelity.rs` 16 例全绿；`check_fidelity`／`check_fidelity_deep` 两 golden 绿；`pipeline.json` 承载体 `kind=rust`／`level=hard`（gate_owner 节点）；`git rm` 模块与测试。`tools/*.py` 123→121、tests 56→55、台账已删 74→76。

> 2026-12-15 rev 21：**A3.1 第 8 批（task_ops 共享状态机）**——`task_ops.py` 删件：38 例 Python 单测按类移植（新增 29 例 Rust 测试；门禁用 `cfg(test)` 线程级旁路对齐 Python monkeypatch；补齐 `project_spec` 未知字段／空值的真实校验缺口），`sep task` 单测 41 例绿；`test_six_axis` 的 ORDER／expected_prev 迁 Rust；retire `wipe_translations.py` 作为唯一 task_ops 消费者一并删除。`tools/*.py` 121→118、tests 55→54、台账已删 76→79。

> 2026-12-15 rev 22：**A3.1 第 9 批（cite／logic 审计器）**——`test_six_axis` 剩余 cite／logic 断言迁 Rust（quote_level、scan Unicode、skeleton pending／trivial），`checks/cite.rs` 6 例、`checks/logic.rs` 4 例全绿；golden 两例绿；`pipeline.json` 承载体 `kind=rust`（warn）；`git rm` 两模块两测试。`tools/*.py` 118→114、tests 54→52、台账已删 79→83。

> 2026-12-15 rev 23：**A3.1 第 10 批（en_source 解锁链）**——删除 `mandatory_backfill.py`（`sep task backfill` 承接；补账名分离／干跑不写／缺 zh_doc 失败 3 例）、`regex_audit.py`（retire）、`en_source_audit.py`（2 例已被 en_source.rs 覆盖；`_net_check` 阻断 URL 断言移植）；`test_security_hardening` 移除 Python 侧依赖；`pipeline.json` 承载体 `kind=rust`（warn）。`tools/*.py` 114→109、tests 52→50、台账已删 83→88。

> 2026-12-15 rev 24：**A3.1 第 11 批（en_integrity）**——18 例 Python 单测迁 Rust（新增 8 例：clean counts、case／missing、cross／unmirrored、orphans／registered／fetched、comments／subdir／not-sep、suspect／truncated／nested／empty、inbound、default-absent），`checks/en_integrity.rs` 16 例全绿；`pipeline.json` 承载体 `kind=rust`（hard）；`git rm` 模块与测试。`tools/*.py` 109→107、tests 50→49、台账已删 88→90。

> 2026-12-15 rev 25：**A3.1 第 12 批（check_academic）**——20 例 Python 单测迁 Rust（fixture 直跑；新增 10 例覆盖 pubinfo／脚注孤儿／note 未核／任务钉与证据／存根／在途／done 仍把关／下划线脚手架／docs 模式／语体留痕 cutoff），`checks/academic.rs` 10 例全绿；**修真实缺口**：`step_matches` 未把 `r1`／`s2` 别名解析到 `sg-01`／`tr-04`（`load_naming` 改 alias→identifier 映射）；`pipeline.json` 承载体 `kind=rust`（hard）；`git rm` 模块与测试（fixture 保留给 Rust）。`tools/*.py` 107→105、tests 49→48、台账已删 90→92。

> 2026-12-15 rev 26：**A3.1 第 13 批（check_terms 全量）**——48 例 Python 单测（`test_check_terms` 42＋`test_check_terms_person_terminal` 6）迁 Rust，新增 28 例（`checks/terms.rs` 合计 35 例全绿）：注入密闭、五列解析、原文豁免、slug 硬错误、台账写入／闭合校验／exit 2、字头前缀、配对／标准库／库名三闸、人名首现五形、术语首现六形、原子写、人名终态台账（per-line／triage／decisions）；**补齐 Rust 缺失面**：人名缺项三清单与终态索引、`--check-ledger`、`--pair-index`／`--std-index` 注入、台账 schema `sep-cn-term-ledger/1`；**修副作用**：注入模式与 golden 回放不再写报表（golden `check_terms_fixture` 曾把夹具写进仓内三清单）；消费面改指 `register_lib`（`term_harvest`／`tl_browser_batch`／`cnki_query`）。`pipeline.json` 承载体 `kind=rust`（hard，rv-01 gate_owner）；`git rm` 模块与两测试（fixture 保留）。`tools/*.py` 105→102、tests 48→46、台账已删 92→95。

> 2026-12-15 rev 27：**A3.1 第 14 批（style／math_zh／pairs）**——三器全量删件：18 例 `test_check_style` 迁 Rust（`style.rs` 21 例）、12 例 `test_check_math_zh`＋6 例 C10 希腊字母组迁 Rust（`math_zh.rs` 14 例）、16 例 `test_check_pairs_rules`＋ADR-0063 体例轴 29 例＋希腊归一对拍 3 例迁 Rust（`pairs.rs` 36 例）；三器全量命令与 Python `--json` **逐字段全等**（style 4 样例＋connector／pairs `--gate --all` 1873 件／math 全库）。`pipeline.json` 三承载体 `kind=rust`（hard，rv-09／rv-02／tr-03 gate_owner）；`errata_check` 由 axis 改 rust 承载体（宿主已删）；retire 件 `indep_review.py`（check_style／check_pairs 唯一消费者）与 `bench_check_all.py` 一并删除；`test_adr0063` 只留补丁准入谓词。`tools/*.py` 102→93、tests 46→42、台账已删 95→104。

> 2026-12-15 rev 28：**A3.1 第 15 批（summary／doc_size／doc_shape／layout／taskfile）**——五门禁小件全量删件：summary 14 例（三分账／H1 转义括号／`--sync-headers` 幂等／无链接分组／别名残片）、doc_size 9 例、doc_shape 11 例、layout 16 例、taskfile 7 例迁 Rust（五模块合计 54 例）；**补 Rust 缺口**：`sep check summary --sync-headers`（写回后残差门）与 `--headers`；**修真实缺口**：layout L4 `exclusive_pairs` 只查目录未查文件（现按子项全集判，暴露并整改 `specs/073/execution-log.md` 与目录并存——主日志迁入 `execution-log/2026-12-04.md`）。全量 JSON parity：summary／doc_size／layout／taskfile **逐字段全等**，doc_shape 仅 `root` 元数据表示（`.` vs 绝对路径）不同、issues 全等。消费面：`check_stages` ST14 改本地过渡实现、`progress.py` 改调 Rust `sep check taskfile`。`pipeline.json` 增 `check_summary` 承载体（rust／hard）；`tools/*.py` 93→81、tests 42→35、台账已删 104→116。

> 2026-12-15 rev 29：**A3.1 第 16 批（baseline／biblio／grammar／fetch 四分析器）**——`baseline_audit`（双账哈希）、`biblio_audit`（三探针）、`grammar_audit`（G-5／G-7 与误报白名单）、`fetch_audit`（引用闭包）删件；新增 Rust 测试 11 例（grammar 4、biblio 4、parser 引用闭包 3），其中 `test_six_axis`／`test_axis_gap_cases` 的语法轴断言随迁后移除。全量 parity：baseline 三件与 Python 除 `at` 时间戳外**逐字段全等**；biblio 全库除 `ran_at` 外全等；grammar／fetch 由 golden 两例覆盖。`pipeline.json` 增 `fetch_audit`（rust／hard，ex-01 gate_owner）与 `grammar_audit`（rust／warn，rv-05）承载体；`AGENTS.md` 抓取完整性条款改指 `sep fetch audit`。`tools/*.py` 81→74、tests 35→32、台账已删 116→123。

> 2026-12-15 rev 30：**A3.1 第 17 批（check_en_patches／check_qa_scorecard／check_stages）**——三器删件：en patches 15 例（池缺失／空池／INDEX／可逆／文件域／探针／篡改）迁 `yuanwen::patches`（20 例）；qa 计分新增 `score`／`score_file` 与 `sep check v2 --score`（11 例，与 Python 逐字段全等）；stages 拆 `evaluate` 并移植 S1／S2／S5／S6／S7 与 ST3／ST4／ST8 共 13 例反例（17 例全绿），**补真实缺口**：ST5 未查 marks 源文件未提交改动（新增 `mark_git_bad`，脏改即红）。`pipeline.json` 增 `check_en_patches` 承载体（rust／hard）；`en_patch_lib.py` 保留（yuanwen.py 消费），离线体检由 `sep check en-patches` 承接。`tools/*.py` 74→68、tests 32→29、台账已删 123→129；`sep check --all` 27/27、`golden --all` 53/53、`cargo test` 791 passed、clippy 0、fmt 0；Python 376 OK（2 skipped）。

> 2026-12-16 rev 31：**A3.1 第 18 批（catalog_drift／detect_updates）**——两器删件（`check_images.py` 已在更早批次删除）：`fetch.rs` 新增 5 例（`slugs_from_md`／`drift_report` 五轴／suspended 本地免噪／clean 渲染／rename）、`detect_updates.rs` 新增 4 例（多条目解析／窗口过滤／`filter_synced`／web＋archinfo 合并）、`parser.rs` 新增 2 例（archinfo 未归档／已归档）；`sep detect-updates --new-html` 与 Python HEAD 逐字段全等（仅 `generated_at`）；golden `catalog_drift` 回放不受影响。`tools/*.py` 68→65、tests 29→28、台账已删 129→132；`sep check --all` 27/27、`golden --all` 53/53、`cargo test` 791 passed、clippy 0、fmt 0；Python 365 OK（2 skipped）。

> 2026-12-16 rev 32：**A3.1 第 19 批（compare／fetch_entry／extract_text＋fetch_all 连带）**——`compare.rs` 新增 6 例（parse_sections／diff_sections 四例／map_zh 编号标题）、`fetch/entry.rs` 新增 6 例（is_soft404／entry_base／main_sha_of／journal_lock 幂等／merge_files／upsert 护栏，**补真实缺口**：`upsert` 拒绝无 files 记录）、`convert_extract.rs` 新增 2 例（确定性／实体数学保留，顺带对齐 `substantive_revision` 空串→`(same)`）；`compare` 与 `extract` CLI 对 Python 逐字段／逐字节对拍一致；`fetch_all.py` 为 `fetch_entry.py` 唯一 Python 消费者同批删除；`test_common` 移除 TestExtract、`test_golden` 移除 Python 回放用例。`tools/*.py` 65→58、tests 28→25、台账已删 132→139；`sep check --all` 27/27、`golden --all` 53/53、`cargo test` 812 passed、clippy 0、fmt 0；Python 341 OK（2 skipped）。

> 2026-12-16 rev 33：**A3.1 第 20 批（check_tables_images／progress／sync_guard）**——三器删件（删件随并发提交 7c080fc79 落库）：`checks/tables_images.rs` 新增 18 例（表形态 3／表体例 7／图片 8，含 `iter_zh` 现布局 >1000 件）并**补真实缺口**：`img-base` 仍认旧 `../assets/` 与 `../../assets/`，未随 ADR-0115 两套制改严为唯一基座 `../../en/assets/`；`progress.rs` 新增 9 例（`load_journal` 折叠与 `s1`／`R3`／`draft` 归一、空目录、非 pass 忽略、`backfill:` 只认 pass、缺目录空集、`count_skeletons` 四例），并补 pass 空 `node` 过滤；`sync_guard.rs` 9 例合并覆盖 Python 11 例。`pipeline.json` 增 `check_tables_images` 承载体（rust／hard，rv-02 gate_owner）；`sep check tables-images` zh（2422 件／29 处）与 Python 报告逐条全等、yuanwen（2423 件／1 处）与 corpus（497 条）全等；`sep progress` 与 Python 输出 91 行仅注释工具名与生成时间两行不同。文档同步 `rules/05/tools.md`（计数 52／28／2／22、已删 145）、`tools/README.md`、`rules/06-governance.md`、`rules/01`、`rules/README.md`、`AGENTS.md`。`cargo test --locked` 848 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy 0；Python 单测 303 OK（2 skipped）。`tools/*.py` 58→52、tests 25→22、台账已删 139→145；死引用 75→77 条／19 文件（+2 待 A3.5）。

> 2026-12-16 rev 34：**A3.1 第 21 批（divergence／rebuild_catalog／registry_azsort）**——三器删件（删件随并发提交 c39d64207 落库）：`rebuild_catalog.rs` 新增 11 例（basename_any 跨平台、same_bytes、strip_variants 七形态、夹具往返逐字节、残差 kind 清点、render_event 三形态、快照路径钳制四例含 check_paths 读前拦截）并**修真实缺口**：账与快照不同时点的 `account_source` 原返回全路径，改为与 Python 同的 basename；`registry_azsort.rs` 新增 4 例（首节标题不重复／幂等／重排行守恒／显式路径只处理单文件）＋`allow_dirty` 短路避免无谓 git 调用；`divergence.rs` 23 例已覆盖 Python 16 例，无代码改动。`pipeline.json` 增 `divergence` 承载体（rust／hard，ex-02 gate_owner）。对拍：`sep check divergence --deep` 与 Python 逐字段全等（4936 pristine／0 divergent／0 failures，仅 `at` 时间戳）；`sep catalog rebuild` 与 Python `--check` 输出全等（equal true／sha 同／residual_used 194）；`sep registry azsort` 干跑两册 rows 10030／4935、buckets 全同、status dry-run 与 Python 全等。消费面：`tl_browser_batch.py` 改从 `register_lib` 取 `bucket_of`；`test_register_lib` 移除 azsort 别名断言（-1 例）。文档同步 `rules/05/tools.md`（计数 46／25／2／19、已删 151）、`rules/06-governance.md`、`rules/05/ci-workflows.md`、`specs/001 contracts/cli.md`。`cargo test --locked` 877 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy 0；Python 单测 266 OK（2 skipped，303−37）。`tools/*.py` 52→46、tests 22→19、台账已删 145→151；死引用 77 条／19 文件。

> 2026-12-16 rev 35：**A3.1 第 22 批（retire 清理＋axis_lib）**——7 个 retire 一次性工具（compose_from_ledger／migrate_exec／migrate_state_names／patch_pack／rebuild_dir／repair_loop／wipe_history）与 `axis_lib.py`＋`test_six_axis.py` 删件（删件随并发提交 18c532353 落库）：`axis.rs` 补 protect 等长掩码与 lang_of／bcp47 两例单测（覆盖 test_six_axis 现存断言；axis.rs 原 0 例）。`rules/05/tools.md` 计数改 37／17／2／18、已删 160（ported 9／partial 2／missing 4／retire 2），五行标删并记 retire 清理。`cargo test --locked` 881 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy 0；Python 单测 264 OK（2 skipped，266−2）。`tools/*.py` 46→37、tests 19→18、台账已删 151→160；死引用 77 条／19 文件。

> 2026-12-16 rev 36：**A3.1 第 23 批（naming_lib／journal_lib）**——两库删件＋`test_naming.py` 移除（删件随并发提交 650bf9bd6 落库）：`journal.rs` 新增 4 例（仓内 naming.json 22 节点与 ex／tr／rv／sg 计数 5／5／9／3＋state 派生与 `review.cite` 名称；14 个别名映射与未知名 None；11 个 legacy state 归一 + pending；s0／rv-04／review.punctuation／R3／q1 全拼写可解析且有状态），`checks/stages.rs` 新增 1 例（`s7_registry_reusing_reserved_number_is_red`：复用预留号 ex-07 即红），映射 test_naming 全部 8 例断言（validate 正向已由 `repo_registry_validates_empty` 覆盖）。`rules/05/tools.md` 计数改 34／15／2／17、已删 163（ported 7／partial 2／missing 4／retire 2）。`cargo test --locked` 886 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy 0；Python 单测 256 OK（2 skipped，264−8）。`tools/*.py` 37→34、tests 18→17、台账已删 160→163；死引用 77 条／19 文件。

> 2026-12-16 rev 37：**A3.1 第 24 批（fetch／net_guard）**——两件删件（删件随并发提交 9f8160970 落库）：`http.rs` 补 3 例白名单单测（SEP 主机／协议／非标端口与用户信息，对齐 `test_security_hardening` 的 TestFetchAllowlist）；`net_guard.rs` 既有 5 例覆盖 TestPublicUrlGuard 三断言（私网/回环拒绝、非 http 拒绝、公网字面通过；Python mock DNS 案例由公网 IP 字面路径等价覆盖）；`test_security_hardening.py` 移除 TestFetchAllowlist／TestPublicUrlGuard 与 socket／patch／fetch／net_guard 导入，保留 contained_path 与 redact_secrets 测试。`rules/05/tools.md`（计数 32／13／2／17、已删 165；fetch.py 行标删并记 net_guard 同批）与 `tools/README.md` 同步。`cargo test --locked` 895 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy 0；Python 单测 250 OK（2 skipped，256−6）。`tools/*.py` 34→32、tests 17 不变、台账已删 163→165；死引用 77 条／19 文件。

> 2026-12-16 rev 38：**A3.1 第 25 批（term_pairing）**——`term_pairing.py`＋`test_term_pairing.py` 删件（删件随并发提交 71e13961d 落库）：Rust `term_pairing.rs` 新增 `classify_row_hit`（返回 verdict＋命中记录 `[cn,en,std,code,lib]`，`classify_row` 改为其 verdict 投影），补 10 例单测（合计 18 例，覆盖 Python 35 例全部断言：strong 属格／CJK、en_stems 复数与 -ise/-ize、cn_keys 方括号与括注、zh_forms 引号／审定作、lib_of 四库、classify_row 五档＋斜线键、needs_pairing 正反各例、claim_text／explicit_citation、citation_claims／audit_citation_libs 六例含混标与带码豁免、多形译法分拆）。`rules/05/tools.md` 计数改 30／12／2／16、已删 167（ported 5／partial 1／missing 4／retire 2），term_pairing 行标删并记 specs 旧脚本留 A3.6；死引用 +1（`rules/03-terminology.md:42`，待 A3.5；该文件属 marks 源故本批未改以免 ST5 红）。`cargo test --locked` 913 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy --lib 0（all-targets 余并发 merkle.rs:346 一处外部告警）；Python 单测 215 OK（2 skipped，250−35）。`tools/*.py` 32→30、tests 17→16、台账已删 165→167；死引用 78 条／19 文件。

> 2026-12-16 rev 39：**A3.1c golden 换轨**——31 件 python-oracle 案例 `meta.json` 的 `command` 由 Python argv 改为空数组（`sep_command` 与 `expected.json` 不动；`sep golden --check-map` 53/53 mapped、`sep golden --all` 53/53）；`sep-core/tests/golden.rs` 新增集成测试 `golden_metas_have_no_python_command`（扫描 53 meta，残留 python/python3 即红），`tools/golden/README.md` 说明 Rust 契约轨道 `command: []`。验收：meta.json 中 python 命令 0 条、golden 53/53。`cargo test --locked` 913 passed＋golden 集成 5 passed、`sep check --all` 27/27、Python 单测 215（2 skipped）不变；fmt 0、clippy --lib 0（all-targets 余并发 merkle.rs:346 外部告警）。`tools/*.py` 30 不变、已删 167；死引用 78 条／19 文件。

> 2026-12-16 rev 40：**A3.1 第 26 批（term_harvest）**——`term_harvest.py`＋`test_term_harvest.py` 删件（删件随并发提交 6bca418b8 落库）：`termbase/harvest.rs` 补 5 例（提取求差：斜体／-ism／引语／人名与登记差集、停用词剔除；二次运行幂等与 candidates／files_processed／freq 守恒；阿位专名与变音符折叠＋`Fakhr al-Qūx al-Zâhir`／`Ibn Quxâz` 类型 arabic；termhood 噪声拦截与真术语保留；缺语料退出码 2），**修真实缺口**：缺语料原返回 `EXIT_DATA_ERROR`(3)，对齐 Python 改 `EXIT_INPUT_MISSING`(2)。`rules/05/tools.md` 计数改 28／11／2／15、已删 169（ported 5／missing 4／retire 2；partial 清零），term_harvest 行标删；死引用 +2（`rules/03-terminology.md:234`、`tasks/README.md:10`，待 A3.5）→80 条／19 文件。`cargo test --locked` 930 passed（本批 +5＋并发 summary_sync／citation_overlap／term_anchor 17 例）、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy --lib 0；Python 单测 210 OK（2 skipped，215−5）。`tools/*.py` 30→28、tests 16→15、台账已删 167→169。

> 2026-12-16 rev 41：**A3.1 第 27 批（golden Python runner 清理）**——删 `tools/golden/run_golden.py`、`tools/golden/fixtures/fake_tool.py`、`tools/tests/test_golden.py`（Python 录制／回放器与其 9 例框架测试退役；Rust `sep golden` 8 单测＋5 集成测试承接，53 例已换轨无 Python 命令）；`tools/golden/README.md` 改 Rust-only 用法（去 Python runner／假工具）；`rules/05/tools.md` 计数改 25／11／0／14、已删 172（golden 清零）。`cargo test --locked` 930 不变＋golden 集成 5 passed、`sep check --all` 27/27、`sep golden --all` 53/53；Python 单测 201 OK（2 skipped，210−9）。`tools/*.py` 28→25、tests 15→14、台账已删 169→172；死引用 80 条／19 文件。

> 2026-12-16 rev 42：**A3.1 第 28 批（check_all／patch_codec 测试迁移）**——`checks/all.rs` 新增 2 例、`assembly/codec.rs` 新增 3 例覆盖 `test_check_all` 4 例与 `test_patch_codec` 6 例；两测试文件删除（随并发提交 `17879de29` 落库）；`rules/05/tools.md` 计数改 23／11／0／12、已删 174。`cargo test --locked --lib` 962 passed、`sep check --all` 27/27、`sep golden --all` 53/53、fmt 0、clippy 0；Python 单测 191 OK（2 skipped）。`tools/*.py` 25→23、tests 14→12、台账已删 172→174；死引用 80 条／19 文件。

> 2026-12-16 rev 43：**A3.1 第 29 批（补丁三测试删件）**——`test_adr0063`（4 例）／`test_en_patch_pool`（8 例）／`test_en_patch_reverse`（4 例）删件，由 `yuanwen::patches` 20 例单测承接；`sep check en-patches` 4/4 绿。`rules/05/tools.md` 计数改 20／11／0／9、已删 177。Python 单测 175 OK（2 skipped）。`tools/*.py` 23→20、tests 12→9、台账已删 174→177。

> 2026-12-16 rev 44：**A3.1 第 30 批（test_register_lib 删件）**——`termbase/fold.rs` 新增 `register_lib_folds_and_buckets_match_python`、`checks/terms.rs` 新增 `register_lib_parse_cases_match_python`；删除 `tools/tests/test_register_lib.py`（提交 `4ed27f8d0`）。`rules/05/tools.md` 计数改 19／11／0／8、已删 178。Python 单测 160 OK（2 skipped）。`tools/*.py` 20→19、tests 9→8、台账已删 177→178。

> 2026-12-16 rev 45：**A3.1 第 31 批（test_common 删件）**——`parser.rs` 新增 5 例、`checks/catalog.rs` 新增 `zh_doc_from_lines` 1 例；删除 `tools/tests/test_common.py`（提交 `be124ba6c`，13 例）。`tools/*.py` 19→18、tests 8→7、台账已删 178→179；Python 单测 147 OK（0 skipped）。

> 2026-12-16 rev 46：**A3.1 第 32 批（test_rust_parity／test_security_hardening 特殊删件）**——前者 32 例由 `sep golden --all` 53/53＋`audit_chain` 既有单测承接，后者测 Python 路径钳制／脱敏助手（随 `a3-1-test-map` 特殊删除）；提交 `763ea67ef`。`tools/*.py` 18→16、tests 7→5、台账已删 179→181；Python 单测 109 OK（0 skipped）。

> 2026-12-16 rev 47：**A3.1 第 33 批（yuanwen 两测试删件）**——`test_yuanwen`（实测 92 例）＋`test_yuanwen_backslash`（8 例）共 100 例，新增 Rust 96 例（yuanwen 六文件），`cargo test --lib yuanwen` 189 passed；删件提交 `8be2d5049`；映射 `results/a3-1-yuanwen-map.md`。`tools/*.py` 16→14、tests 5→3、台账已删 181→183；Python 单测 109→9（仅余 test_cnki_query）。

> 2026-12-16 rev 48：**A3.5／A3.7／A4.1 完成**——A3.5 活跃文档旧 Python 工具命令全量改写为 `sep` 等价（外部 `rg "python tools/"` 除 ADR 外 0；死引用 77 条已改写＋2 历史注记保留＋1 原误标已改写；证据 `results/a3-5-report.md`）；A3.7 历史 specs 脚本冻结清单 `results/py-history-manifest.tsv`（460＝446 历史＋13 A3.6 活跃＋1 PDF 豁免；生成器 `bin/a3_7_manifest.py --check` 0 差异；`rules/05/tools.md` 写入口径）；A4.1 `cli/{mod,check,fetch,term,catalog,journal,ops}.rs` 域拆分（`lib.rs` 1911→63 行；`cargo test --locked` 1066＋12 集成全绿；clippy／fmt 0；`--help` 15 子命令逐字节同；证据 `results/a4-1-report.md`）。提交后 `sep check --all` 27/27、`sep golden --all` 53/53。计数 A 组 30／43、合计 58／119（余 61）。

> 2026-12-16 rev 49：**A4.2 release 首跑完成**——`v0.1.0` 首触（`49736114182`）因 syft 1.18 不支持 `spdx-json@3.0.1` 按裁定停手不降级；核上游 PR #4269（v1.46.0 起支持，格式标识 `spdx-json@3.0`，tools-golang `v3_0` 输出 SPDX 3.0.1），改 `release.yml` syft v1.57.2＋`spdx-json@3.0`＋jq 3.0.1 校验，重打 `v0.1.0` 后 run `49741454391` 成功：3 附件（sep／sep-core.spdx.json／SHA256SUMS）＋attestation＋release note（rustc／cargo／lock 哈希）；下载复核 sha256 相符、specVersion／@context 3.0.1、ISO/IEC 命中 0。证据 `results/a4-2-report.md`。计数 A 组 31／43、合计 59／119。

> 2026-12-17 rev 50：**A2.3 逐差审计＋全量归一重生成＋转换器链删件；A2.8 ADR-0126 退役**——逐差判定账 5,451 hunk／0 未归类（`results/a2-3-diff-dispositions.tsv`、`results/a2-3-diff-review-report.md`）；修转换器 B1–B5（特殊表宏展开 877→0、数学区反斜杠转义 166→0、裸链误包 71 处、字面美元、哨兵泄漏；提交 `e24b5ce89`）；经用户批准执行 `sep convert all --write --normalize`（1876 ok）；`convert check-all --normalize` **1876/1876＋547/547 全等**；`check --all` 27/27、`golden --all` 53/53（3 例 en 基线快照重录）、cargo 1113 passed；删 yuanwen／parser／en_patch_lib（`525da5727`）与 ADR-0126 退役 11 件（`2442fe7e6`），`tools/*.py`＝0；A2.2／A2.3／A2.4／A2.8 关闭；计数 A 35／43、合计 63／119。

> 2026-12-18 rev 51：**A 组收口（A3.0／A3.1／A3.2／A3.3／A3.4／A3.6／A3.8 完成；A 组 42／43，余 A4.3 等日历）**——① A3.0：`tools/*.py` 0、台账 197 已删、`tools.md` 同步（`a3-0-report.md`）；② A3.1：测试 60 件全迁／删、`cargo test --locked` 1179 passed（lib 1156＋集成 23）、`golden --all` 53/53、golden meta python 命令 0（`a3-1-close-report.md`）；③ A3.2：13 retire＋6 Tier C＋`pyproject.toml`／`uv.lock`／`.venv`／`uv-shadow.yml` 退役，0 未删净（`a3-2-report.md`）；④ A3.3：27 门全 `state/sep`、`check --all` 27/27（`a3-3-report.md`）；⑤ A3.4：`checks.yml` 去 setup-python／unittest、`codeql.yml` 去 python、`sonar.yml` 4 条 python 键清零、`create-pdf.yml` 单独豁免；红→绿演练与 CI 红项根因修复（normalize 裸 URL／空有序项，重转 68 词条／69 en 文件；`a3-4-report.md`、`a3-8-redgreen.md`）；⑥ A3.6：4 `migrate-sep`（`en-patches --refresh`／`toc-titles`／`phase12`／`audit citations`）＋2 `rust-test`（`term_collision_notes`／`d7_closure`）＋7 快照＋1 PDF 豁免；manifest 463 行＝history 462／active 0／exempt 1；新增 `sep phase12`、`sep audit citations scan|build|mirror|check`、`phase12.rs`、`citations_ledger.rs`、`tests/{d7_closure,term_collision_notes}.rs`（`a3-6-close-report.md`、`a3-6-final-disposition.tsv`）；⑦ A3.8：`sep check python-zero` 入 27 门／`--all`，5 单测＋红→绿（`a3-8-report.md`）。合计 119：**70 完成／49 剩余**（E 5、G2 1、I 34、Z 8、A4.3 1）。

> 2026-12-18 rev 52：**A 组全量复核与整改（6 项待裁全部按用户批准执行）**——① A5.6 补口：新增 Rust `sep task backfill-fields [--go] [--drop-legacy]`，覆盖 1,876 任务补齐/校正 `scope_files`（含新件 `art-ethical-value`／`taxation`／`pseudo-scotus` 与 `perception-contents` 漏列 supplement）并移除 `zh_doc`（0 残留），任务创建改单写 `zh_docs`＋`scope_files`，读取面同步；② A5.2 重建 `catalog bundle`：`--write` 修复 3 件漂移后 `checked=1876 changed=[]`，`catalog.json` 1,876 项与 `bundles.json` 1,876 项一致；③ A5.1 恢复 `supplement-ledger-gap.tsv` 被 `926c2abfe` 覆写的 verdict/action（72／5／0，LF），冻结 triage 不再重跑；④ A1.5／A1.6 恢复被 `6c9a5153b` 覆盖的 `anchor-map.tsv`／`domain-draft.tsv`（9,168＋76＝9,244；domain 9,244／8,940／304）并补注；⑤ A2.8 口径同步：任务书／spec 状态改记 ADR-0126 冻结退役关闭（非迁移完成），A 组各节状态回填；⑥ A3.7／A3.8 生成器迁 Rust `sep audit py-manifest [--write]`，`git rm` `a3_7_manifest.py`，移除 `GENERATOR` 白名单，现 `git ls-files 'specs/**/*.py'` 463＝manifest 463 严格 ⊆；另补 A3.4 CI 实测 run 号（76b3 checks `50161453556` 5m50s vs 基线 `50056105489` 5m34s +4.8%；01f checks `50186661739` 4m40s）、A1.8 1,875 重钉注记、A3.6 最终表指针。新增 Rust 测试 `sep-core/tests/a_group_evidence.rs`（4 例）与任务字段回填测试；复核报告 `results/a-group-audit-2026-12-18.md`。计数不变：A 42／43（余 A4.3 等日历）、合计 70／119。

> 2026-12-19 rev 53（复核整改计数）：按 2026-12-19 复核整改结果更新当前计数为 **119 单元／65 完成／54 剩余**（剩余＝A4.3 1＋B3 1＋D5／D7 2＋E 5＋F1 1＋G2 1＋H1 1＋I 34＋Z 8；单列 A0.0／A0.0b／A0b／A0c 各 1 完成共 4；A 42／43；B 4／5；C 3／3；D 5／7；E 0／5；F 2／3；G 1／2；H 3／4；I 1／35；Z 0／8）。本轮关闭／补证：A0b 修复验证（壳仓 deploy run `50439295205`，commit `f428721`，success；quality run `50439295170` success）、A0.0b 205 历史路径台账（`results/a0-0b-report.md`）、A2.3c 197（47 件；`results/a2-3c-report.md`）、B2 站点部署 run `50439295205` 补证、B4 ADR-0129＋标准 baseline v2＋证据校正、B5 现行 28/28 门（`--list-gates` 28 项）、C1 G29 根级页面扫描修复与 run `50439295205`、C2 v3 词表／证据 JSON／errors 判红／golden 更新、C3 并键语义＋审计 fail-closed＋测试、D6 两原文列补正（`vijñaptimātra`／`aspect`）、F2 文档数据勘误、F3 `hash` canonical＋`norm_hash` 与历史横幅、H2 计数截断修复、H3 纳入 28 门矩阵、H4 对账／行号／输入钉与验收口径。重新打开（部分完成，保留旧记录与证据）：B3（T041–T047、T049 完成；T048 本地 optional parity 等价与 T050 真实 CI 红→绿演练待补）、D5（历史 251 快照；现行复算 302 形含 51 新候选待 Z4；严谨性改误报、John Collins 留项关闭）、D7（历史快照闭合；现行待 Z4；`d7_closure` 新增 d5 纠正测试）、F1（正本 316＝314 历史＋2 waived 新；Q 层 75；B3 23 条 `editorial` 待核，F1-B3 未闭合）、H1（硬门 P11a／P11b＝0、legacy 373；影子观察期至 2027-01-04，从严 2027-01-15，未到期）。证据：`results/a-group-audit-2026-12-18.md`、`b-group-audit-2026-12-19.md`、`c-group-audit-2026-12-19.md`、`d-group-audit-2026-12-19.md`、`f-group-audit-2026-12-19.md`、`h-group-audit-2026-12-19.md`、`h1-status-2026-12-19.md`。

> H0（原 075-B0）与 070 已完成项、071-T062、070-T056 只记在基线，不重复勾选。I 组进度见 `i-az-sweep.md` 与原 074 回传；销号后以 073 为准。
