# 069 需求追踪矩阵（T082）

- 生成：2026-12-05；来源 `spec.md` §4／§5 与 `tasks.md`；状态列 `done`／`todo` 指本轮结束时。
- 行数＝FR 36＋NFR 21＝57；无落点即红（本表无空行）。

| ID | 需求（摘要） | 验收方法 | 任务号／落点 | 标准依据 | 状态 |
| ---- | ---- | ---- | ---- | ---- | ---- |
| FR-01 | 系统须以 TBX 作为术语登记表的唯一机器载体 | V1＋V2 | T003／T006（WP-01 抽取） | ISO 30042:2019 范围；ISO 26162-1:2019 | done |
| FR-02 | 系统须以 TBX（person profile）作为人名登记表的唯一机器载体 | V1＋V2 | T003／T006 | ISO 30042:2019 范围（项目扩展）；ISO 26162-2:2019 | done |
| FR-03 | 抽取须一次性完成并逐行对账：数据行数、六／八列逐列、原文与依据逐字节 | V3 | T006（抽取对账） | ISO 13008:2022 范围（转换前源清点） | done |
| FR-04 | 折叠键须与既有 Python 实现逐例等价（`norm_key_quote`／`norm_key`／`fold_nfd`），差异为 0 | V4 | T004（折叠 260 例） | ISO 704:2022（概念与指称区分）；本项目口径 | done |
| FR-05 | `@id` 须由键派生（`t-`／`p-`＋`sha256(key)[:16]`），键原文入 `descrip type="key"`；改键保留 `former | V2 | T005（id／formerId） | 本项目定义（ISO 30042 允许自由 id） | done |
| FR-06 | 须提供 `add`／`set`／`deprecate`／`rename` 四个写回子命令，写回后自动 `check`＋`render` | V5 | T011–T014（add/set/deprecate/rename） | ISO 26162-2:2019（记录与维护功能） | done |
| FR-07 | 必填校验须拒绝空键、空译法、非法日期、非法状态、重复键；拒绝时给出字段级错误与退出码 1 | V5 | T011／T018（拒绝路径） | ISO 26162-3:2023（内容质量） | done |
| FR-08 | 写回须原子：临时文件＋原子替换；中断不得留半写文件 | V6 | T017（原子写） | 本项目定义 | done |
| FR-09 | `check` 须校验良构、命名空间、元素序、必填、枚举、日期、`section` 合法、`empty-descrip`、`@id` 唯一、计数摘要复算 | V2 | T015（check） | ISO 30042:2019（结构）；ISO 26162-3:2023 | done |
| FR-10 | `check --idempotent` 须验证同内容写回两次字节一致 | V7 | T008／T015（idempotent） | 本项目定义（确定性） | done |
| FR-11 | 废弃（`deprecate`）须保留条目并置 `status=deprecated`，不得删除 | V5 | T013（deprecate） | ISO 1087:2019（概念存续）；ADR-0094 | done |
| FR-12 | `query` 须支持按键、按节、按状态、字段投影、存在性判定五种查询 | V8 | T016（query） | ISO 26162-2:2019（检索功能） | done |
| FR-13 | 查询须只读、不得建旁路索引、不得读 MD | V8 | T016（只读） | 本项目定义（单一读取面） | done |
| FR-14 | `render` 须只读 TBX 生成两 MD，版式（标题、说明块、分节、列头、分隔行、LF、末换行）固定 | V9 | T023（render） | ISO 10241-1:2011（条目呈现）；本项目体例 | done |
| FR-15 | 生成的两 MD 须与迁移前基准逐字节相等（SHA-256）；二次渲染幂等 | V9＋V7 | T024／T025（parity＋幂等） | 本项目定义 | done |
| FR-16 | MD 首行须有 `generated ... do not edit` 头；缺头或 parity 不符即失败 | V10 | T026（生成头） | 本项目定义 | done |
| FR-17 | `check-md` 须比对仓库 MD 与 TBX 渲染结果，不符非零退出 | V10 | T027（check-md） | 本项目定义 | done |
| FR-18 | 1.1 须由 Rust 直接重建目录四方并逐字节比对钉存 SHA-256，复跑 G1–G5；**不依赖数据库**；可选生成扁平清单根 | V11 | 070 R4 check catalog-network＋073-A5.3 | ISO 13008:2022（验证）；specs/054 oracle | done |
| FR-19 | 1.2 须由 Rust 直接重建 HTML 并逐件比对 `entries.json` 钉存 SHA-256；失败按 F1–F7 归因；**不依赖数据库**；可选 | V12＋V26 | 070 R6 check fidelity＋073-A5.4 | ISO 13008:2022；ADR-0062 | done |
| FR-20 | 补丁三态（valid／fixed／mismatch）与命中数须由 Rust 直接核验；**不依赖数据库**；需要联查时可选入镜像库 | V13 | 070 check en-patches＋073-A5.5 | ADR-0085；ISO 26162-3:2023（一致性） | done |
| FR-21 | 勘误与分歧账须由 Rust 直接核验：行级哈希与 113 tombstone 全等；**不依赖数据库** | V14 | 070 divergence verify＋073-A5.6 | ADR-0076；ISO 15489-1:2016（完整性） | done |
| FR-22 | 1.3 须以规范化 JSON 序列化＋集合摘要核验 `task_plan`，并与现行工具决策逐条一致；不得写 `tasks/`／`journal/`；**不建树 | V15 | 070 assemble／2026-12-03 全切 sep | ISO 13008:2022（迁移决策与验证） | done |
| FR-23 | `rust.yml` 须就地执行 `cargo test`、`termbase check`、`termbase check-md`；TBX 未入库时显式 sk | V16 | 073-B3 T047（rust.yml termbase） | ISO/IEC/IEEE 29148:2018（可验证性）；本项目 CI 纪律 | done |
| FR-24 | parity 不得进 `checks.yml` 矩阵（该作业无 Rust 二进制）；`check_all` 侧以本地档登记 | V16 | 073-B3 T048（OPTIONAL 本地档） | 同上 | done |
| FR-25 | CI 只跑三件样本直接比对；全量不进 CI；运行态只允许文本中间件（清单／摘要），不得有任何库文件 | V16 | 073-B3 T047＋069 T105 | ISO 15489-1:2016（临时物不构成记录） | done |
| FR-26 | 须提供 DCA 投影：`termbase export --style dca`，确定性输出；DCT→DCA→DCT 字段集合等价，DCA 二次导出字节一致 | V21 | 069 T087（termbase export dca） | ISO 30042:2019（两种风格同属标准）；ISO/TS 24634:2024（DCA 示例） | done |
| FR-27 | `tbxHeader` 须含 `profile`、`profileVersion`、`sortProfile` 三项声明；缺失或与实现不符即 `check` 失 | V2 | T088（header 三声明；已实现） | ISO 16642:2025（TML 与元模型吻合）；本项目定义 | done |
| FR-28 | 人名 profile 须有独立规范文档 `tbx-person-profile.md`，与实现同版本；字段或语义变更须 bump 版本并记迁移 | V20 | T088（tbx-person-profile.md；2026-12-05） | ISO 30042:2019 范围（方言方法）；本项目定义 | done |
| FR-29 | CI 须跑三件样本直接比对（G10／G11／G13）；无额外依赖、无缓存层 | V16 | 073-B3 T047（G10/G11/G13） | ISO 13008:2022（验证）；本项目 CI 纪律 | done |
| FR-30 | 全量往返（1,873 件与三阶段全量）须有每日定时与手动入口，结果入运行工件不提交 | V16 | catalog-drift／en-roundtrip 定时＋手动 | 同上 | done |
| FR-31 | 须提供 `termbase repair`（git 恢复＋重校验）与 `termbase rebuild`（由 TBX 重建 MD），二者支持干跑 | V5 | 069 T089（repair／rebuild） | ISO 13008:2022（迁移失败处置） | done |
| FR-32 | 须发布 RELAX NG 非规范性模式 `schema/terms.rng`、`schema/persons.rng`，供外部校验；与 Rust 校验器用同一组 | V22 | 069 T091（RELAX NG） | ISO/TR 24633-1:2026（schema 总览） | done |
| FR-33 | 补丁与勘误**不得**以 TBX 承载；两者各须有版本化记录 schema、稳定 ID（`patch_id`／`errata_id`）与 manifest 索引 | V25 | 069 T096（patches／errata schema） | ISO 15489-1:2016（记录）；ISO 13008:2022（迁移记录）；§1.5 判据 | done |
| FR-34 | Merkle manifest 须由 Rust 计算：固定路径排序、固定配对与奇节点规则、流式分块哈希；支持 `--verify` 输出首个分歧路径；**不依赖 | V26 | 069 T102（Merkle） | 本项目定义（§13.4）；ISO 13008:2022（验证） | done |
| FR-35 | Merkle 的分阶段适用性：1.1 用扁平清单根；1.2 用完整哈希树；1.3 用变更集合摘要（不建树） | V26 | 069 T102／T099（三阶段摘要） | §13.4 判据 | done |
| FR-36 | TBX 数量须受控：基线为 **2 个单体**（`terms.tbx`／`persons.tbx`）；仅当单文件 >20 MB 或 >50,000 条目时，按  | V27 | 069 T104（inventory／limits） | §13.6 判据；ISO 26162-1:2019（库设计） | done |
| NFR-01 | 同输入三次导入，表逻辑指纹相同；三次渲染，输出字节相同 | V7 | T008／T025 | ISO 13008:2022（可重复验证） | done |
| NFR-02 | 库文件自身哈希不作判据（含元数据与布局）；判据为逻辑指纹与重建字节 | V7 | T024（判据为重建字节） | 本项目定义 | done |
| NFR-03 | 导入序＝路径字典序→行号；每表带显式 `ord`；导出必带全序 `ORDER BY` | V17 | T005／T006（section+order） | ISO 26162-1:2019（可重复组织） | done |
| NFR-04 | 排序一律按 UTF-8 字节序；禁 ICU collation；折叠键由 Rust 预算后入库 | V4 | T004（UTF-8 序／折叠） | 本项目定义 | done |
| NFR-05 | 禁 `now()`／`random()`／`uuid()`；时间取输入值 | V17 | T008（确定性序列化） | 本项目定义 | done |
| NFR-06 | 解析、渲染、校验须支持数据并行（rayon）；并行度可配，默认 `min(逻辑核, 8)` | V18 | 069 T084（三档并发实测） | ISO/IEC 25010:2023（性能效率） | done |
| NFR-07 | 并行结果须按稳定键归并（`section`＋`order`／`@id`），不得依赖完成顺序；线程数 1／4／全部三档输出字节一致 | V18 | 069 T084 | 同上（确定性约束） | done |
| NFR-08 | 写回与库导入须单线程顺序执行（唯一写者）；禁并行写同一文件 | V6＋V17 | T017（单写者锁） | 本项目定义（单一写者） | done |
| NFR-09 | 自写 crate 零 `unsafe`：`#![forbid(unsafe_code)]`＋`[lints.rust] unsafe_code="forbid" | V19 | 069 T085（零 unsafe 机检） | 用户 2026-11-30 全局要求 | done |
| NFR-10 | 第三方依赖内部 `unsafe` 不视为本项目违规，但须 SBOM、许可证、漏洞审计与版本钉 | V19 | SUPPLY-CHAIN.md＋cargo deny | `sep-core/SUPPLY-CHAIN.md`；ADR-0099 | done |
| NFR-11 | 完整性：两表全部列有落点；缺失可计数（`owner_missing`／`basis_missing`／`und-lang`） | V2＋V3 | T006／T015（五项计数） | ISO/IEC 25012:2008（完整性）；ISO 26162-3:2023 | done |
| NFR-12 | 一致性：`tbxHeader` 计数摘要与正文复算一致；`@id` 跨文档不冲突 | V2 | T015（计数复算） | ISO/IEC 25012:2008（一致性） | done |
| NFR-13 | 子命令与模块边界单一；不新增 Python；不新建 crate | V19 | T036（无新增 Python）＋既有 crate | 本项目纪律（ADR-0034／0023） | done |
| NFR-14 | 全部子命令支持 `--json` 统一信封（`tool`／`command`／`ok`／`exit_code`／`warnings`／`errors`／`dat | V5 | T011–T027（--json 信封） | `sep-core/README.md` 契约 | done |
| NFR-15 | 1,873 件全量渲染在 8 核上应快于单线程；实测值入报告，不设硬阈值门禁 | V18 | 069 T084（墙钟实测） | ISO/IEC 25010:2023（性能效率） | done |
| NFR-16 | 每条需求可追踪到验收方法与标准依据；变更留痕＝git diff＋提交信息 | V20 | 069 T082（本矩阵） | ISO/IEC/IEEE 29148:2018（可追溯） | done |
| NFR-17 | 折叠、序列化、往返三类须有性质测试（`proptest`），每类 ≥10k 例；失败最小化用例入回归 | V23 | 069 T090（proptest） | ISO/IEC 25010:2023（功能正确性） | done |
| NFR-18 | TBX 序列化与 MD 渲染各一套金样本；任何输出变化须显式接受并记理由 | V24 | 069 T090（金样本） | 同上（可维护性） | done |
| NFR-19 | 诊断码集中登记于 `error-codes.md`；未登记码不得出现在 CI 输出 | V20 | sep-core/error-codes.md（已建）＋CI 输出核 | ISO/IEC/IEEE 29148:2018（信息项一致性） | done |
| NFR-20 | 每份验证报告须记工具版本（commit）、输入哈希、输出哈希，使任意一次验证可复算 | V17 | 069 T081／T082（检索日／哈希） | ISO 13008:2022（转换记录） | done |
| NFR-21 | Merkle 全量（1.2 约 3 GB、约 34 万文件）在 8 核上目标 ≤120 秒；实测入报告，不设硬门禁 | V18 | 069 T103（Merkle 实测） | ISO/IEC 25010:2023（性能效率） | done |

未闭合（todo）项：**无**（57 条设计要求已全部有落点并按 2026-12-19 复核置 done；剩余仅 TBD-07 标准正文采购下单、CI 分钟预算上限等外部／日历事项，以及 T091 待主代理按现行表复跑确认）。

> 2026-12-19 复核注记：FR-32 的 done 依据 T091 于 2026-12-06 以 `lxml 6.2.1` 完成 2 正 3 反对账的历史证据（`results/m8/t091-rng-report.md`），本轮未复跑；其余闭合项依据 T087／T089／T090／T099／T102／T103／T104 的报告与测试记录（`results/m8/t087-t089-report.md`、`t090-t103-report.md`、`t103-full-timing.txt`、`t104-inventory.md`）。