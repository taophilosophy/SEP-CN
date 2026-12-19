# 0129. 术语指纹算法与 profile 版本规则

accepted | 2026-12-19（用户批准 B 组整改；落实 069 spec §11 TBD-08。原拟编号 0128；因 0128 已由 2026-12-19 并行整改“缺失本地条目链接按引用标题存否回退纯文字”占用，按编号约定顺延为 0129）

## 背景

069 spec §11 TBD-08 裁定：单独立 ADR 固定指纹算法（`sha256`＋长度前缀编码＋字段序），同时固定 `sortProfile v1` 与 profile 版本策略。理由是逻辑指纹用于跨年对账，算法一旦变更即历史不可比；只有写入 ADR 才有约束力。现行实现已在 `sep-core/src/merkle.rs`（`SCHEMA = "sep-cn-merkle/1"`）、`sep-core/src/termbase/tbx.rs`（`SORT_PROFILE = "v1"`、`profileVersion`）、`sep-core/src/termbase/fold.rs` 与 `baseline/termbase/tbx-profile.md`、`tbx-person-profile.md` 中落地，但算法细节与版本规则分散在规格、代码和 profile 文档中，尚未形成单一有约束力的记载。

本 ADR 只固定“怎么算、怎么排序、何时升版本、如何迁移”；TBX 字段表、序列化格式与字段序仍以 `baseline/termbase/tbx-profile.md`（含 v2 的 `tbx-person-profile.md`）为单一事实源，不在此复制。Rust 工程约束仍以 `rules/05/rust-engineering.md` 为唯一正文，本 ADR 不复制其条文。

## 决策

### 1 公共原语

1. **哈希函数**：一律 SHA-256；内部链式与配对使用 32 字节原始摘要，最终输出 64 位小写十六进制字符串。不得截断、不得改用其他哈希；`@id` 取 `sha256(key)[:16]` 是标识规则（FR-05），不是指纹，不受本条影响。
2. **路径规范**：仓库相对路径，分隔符一律 `/`；按 UTF-8 字节串编码，按无符号字节字典序排序（`as_bytes().cmp`）；不得含 `..`、`.`、空段或前导 `./`；不跟随符号链接；不包含空目录。禁止使用系统 locale、ICU collation 或文件系统枚举顺序。
3. **长度前缀编码**：对任意字段值 `v`（UTF-8 字节串），编码为
   `enc(v) = ASCII 十进制字节长度(v) + ":" + v 的 UTF-8 字节 + LF`
   长度以字节计、不以字符计；十进制无前导零（零写作 `0`）。该编码自定界，保证字段内含 `:`、`\t`、`\n` 或空串时不会产生拼接歧义。
4. **字段序**：按对应 profile 文档的固定 `descrip`／`langSec` 槽位序编码；所有槽位一律出现，缺省或空值编码为 `0:`（后接 LF），不得以“省略字段”改变槽位序。profile 的字段名、枚举、空值纪律与字段序变更按第 4 节规则升 `profileVersion`。
5. **流式读取**：文件字节按 64 KiB（65536 字节）循环读取并增量更新 SHA-256；不得把整文件一次性读入内存。

### 2 TBX 逻辑指纹（表内容摘要）

TBX 逻辑指纹只取表内容，不取库文件自身字节；库文件哈希不作为判据（NFR-02）。

1. **规范行序**：按 `section` 的 UTF-8 字节序升序，再按 `order` 数值升序，再按 `id` 的 UTF-8 字节序升序（仅作同序兜底）。该顺序与 TBX 序列化序、MD 渲染序一致。
2. **规范行编码**：按 profile 固定槽位序依次拼接 `enc(v)`（含 `langSec` 的语种标签与 `term` 槽位；空槽位写 `0:`）；行内不含行号或时间戳。
3. **初值**：`h0 = SHA-256("SEP-CN/tbx-logical-fingerprint/v1\nprofile=<profile>\nprofileVersion=<n>\nsortProfile=<s>\ncount=<n>\n")`，其中 `<n>` 为十进制行数，字段值按字面 UTF-8 写入。
4. **链式**：对规范行序中的每一行 `row_i`，`h_i = SHA-256(h_{i-1} 的 32 字节原始摘要 ‖ row_i 的 UTF-8 字节)`。最终逻辑指纹为 `h_n` 的 64 位小写十六进制。
5. **版本**：上述域分隔串、编码、字段槽位与行序共同构成“TBX 逻辑指纹 v1”。算法任一项变更必须按第 4 节另立新版本（`v2`）并另立 ADR；不得原地改写 v1。

### 3 Merkle manifest 与三阶段摘要

1. **叶节点**：`sha256(file bytes)`；文件字节数 `bytes` 单列，不参与叶哈希。
2. **配对与奇节点**：叶按路径排序后从左到右两两配对；父节点＝`SHA-256(raw32(left) ‖ raw32(right))`，定长 32 字节直接拼接，无分隔符、不把十六进制字符串当输入。奇数节点不下沉、不复制、不与自身配对，原样提升到上一层并记录在 manifest 的 `promoted` 数组。单叶的根即该叶；空集合的根固定为 `SHA-256("")`（`e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`）。
3. **三形态**（`sep merkle build --form`）：
   * `tree`：完整哈希树，适合 1.2 的逐件定位；
   * `flat`：`root = SHA-256(按路径序拼接的 "path\tsha256\tbytes\n")`，适合 1.1 扁平清单根；
   * `set`：`root = SHA-256(按路径序拼接的 "path\tsha256\n")`，仅用于文件集合摘要。1.3 的 `task_plan` 事件集合摘要是另一种行格式（`slug\tsha256(old)\tsha256(new)\taction\n`，按 `slug` UTF-8 字节序排序后整体哈希，见 069 spec §1.4）；两者不可混用。
4. **manifest 结构**：`SCHEMA = "sep-cn-merkle/1"`；顶层仅含 `schema`、`form`、`root`、`count`、`promoted`、`files`；`files` 每项仅含 `path`、`sha256`、`bytes`，按路径序排列；不含时间戳、主机名、工具版本串或生成时刻。
5. **校验与定位**：`sep merkle verify --manifest <相对路径>` 按 manifest 的路径序复算；`root_ok` 表示根哈希一致，`first_diff` 为路径序中第一个缺失、字节数或摘要不一致的路径；不一致以非零退出。manifest 是派生件，可随时重算，只回答“有没有变、变在哪”，不是判据本身；判据仍是重建字节与钉存全等。
6. **并行与边界**：文件哈希可并行计算，但结果必须按路径归并，线程数变化不得改变根；不得引入数据库或临时库。

### 4 sortProfile v1 与 profileVersion 版本规则

1. **`sortProfile v1` 语义**：
   * `tbxHeader` 必须声明 `descrip type="sortProfile">v1</descrip>`；缺失、未知或与实现不符即 `check` 失败（FR-27）。
   * 排序与渲染序：`section` UTF-8 字节序 → `order` 升序 → `id` UTF-8 字节序兜底；导入序为路径 UTF-8 字节序 → 行号，每表写显式 `order`。禁 ICU collation、禁 locale 排序。
   * 折叠键不入 TBX，由版本化 Rust 代码即时计算。v1 固定三口径：`norm_key_quote`（剥 `*` 与首尾空白、引号类折为 ASCII `'`、NFD 后去组合类 0 的变音符、连续空白折为单空格、casefold）、`norm_key`（不折引号）、`fold_nfd`（不剥 `*`、不折引号）；`bucket_of` 仅用于呈现分节（A–Z 或 `#`）。
   * v1 明确保留 U+1E9A（`ẚ`）两轮收敛边界（首轮 `aʾ`，次轮 `a'`，与既有 Python 口径一致）；不得未经版本升级改成一步幂等。
2. **`sortProfile` 升版**：排序键、折叠口径、分节桶或渲染排序任一变化 → `sortProfile` 由 `v1` 升为 `v2`（整数递增，写为 `vN`）；同步更新 Rust 实现、金样本、`check` 与 profile 文档，先过金样本与性质测试再合入。因折叠键不入库，原则上不迁移条目字段；但须经 `termbase` 命令更新头部声明、重渲染并留报告；旧版本数据在升级前保持可校验。
3. **`profileVersion` 升版**：`profileVersion` 按 profile（kind）独立编号，当前 `sep-cn/term`、`sep-cn/person` 为 `1`，`sep-cn/quotation` 为 `2`（ADR-0118）。以下任一变化必须升该 profile 的 `profileVersion`：profile 名称／命名空间、字段集合或字段序、`descrip` 类型枚举、必填与空值纪律、语言标签判定、`@id`／`formerId` 派生规则、属性序或序列化格式。升版须同步 profile 文档、Rust 实现、金样本与 `check` 复算；未同步不得合入；历史 TBX 不手改，迁移须经 `termbase` 迁移命令（确定性、原子、幂等）并在 `results/` 留报告。不同 profile 的 `profileVersion` 互不牵连；同一文件不得混用版本；未知的 `profileVersion` 按 fail-closed 拒绝。
4. **指纹算法升版**：第 1–3 节的哈希、长度前缀、字段槽位、行序、路径排序、配对／奇节点规则、流式缓冲任一变化，必须另立 ADR 并启用新版本标识（`v2`）；旧版本算法与历史指纹保留、不得重算覆盖，报告必须注明所用版本。
5. **独立性**：`profileVersion`（数据模式）与 `sortProfile`（排序／折叠语义）是两个独立轴，可分别升版；二者任一变化都须同步 `tbxHeader` 声明与 `check` 比对，不做隐式联动。TBX 逻辑指纹与 Merkle 摘要版本由本 ADR 固定，不能由 profile 文档单方面改变。

### 5 与现行文件的引用关系

1. **`rules/05/rust-engineering.md`**：Rust 工程约束的唯一正文。本 ADR 的实现受 R4.2（零 `unsafe`）、R4.3（行为变更先有黄金／差分／性质测试）、R9.2（标准号与版本核证）、R10.1（证据与基准）约束；本 ADR 不复制 R1–R10 条文，二者冲突时以 `rules/05/rust-engineering.md` 与更高位规则为准。
2. **`baseline/termbase/tbx-profile.md` 与 `tbx-person-profile.md`**：TBX 字段、序、序列化与空值纪律的单一事实源；其“变更程序”节引用本 ADR。字段／语义变化由 profile 文档承载并升 `profileVersion`；排序／折叠／指纹由本 ADR 承载并升 `sortProfile` 或指纹版本。二者必须同提交更新，不得只改一边。
3. **`specs/069-tbx-standardization/spec.md` §11 TBD-08**：本 ADR 的委托裁定来源；对应需求为 FR-27（header 三声明）、FR-28（profile 版本化）、FR-34／FR-35（Merkle 与阶段适用性）、NFR-01–05（确定性／排序）、§13.4（固定规则）。本 ADR 是对这些条款的算法级固定，不改变其验收判据。追踪矩阵见 `specs/069-tbx-standardization/results/standards/traceability.md`。

## 后果

- 正面：跨年、跨机器、跨实现可复算同一逻辑指纹与 Merkle 根；路径、字段与奇节点规则无歧义；版本升级与历史可比性有明确闸门；不依赖数据库或 ICU。
- 代价：任何算法或语义变化都需 ADR／版本升级、金样本与报告，维护成本增加；旧版本需保留校验路径。
- 边界：指纹与 manifest 是证明与定位工具，不是判据本身；标准引用仍限于范围级（`clause_level=未取得`），不因本 ADR 声称条款级符合；未取得正文前不写条款号。
- 编号说明：0128 已被 2026-12-19 并行整改占用；本 ADR 顺延为 0129，内容按 TBD-08 原意不变。任务书、索引与摘要中以本 ADR 为准。

## 落点

* `sep-core/src/merkle.rs`：`SCHEMA = "sep-cn-merkle/1"`、`tree_root`／`flat_root`／`set_root`、64 KiB 流式读取、`promoted` 与 `verify` 的 `first_diff`。
* `sep-core/src/termbase/tbx.rs`：`SORT_PROFILE = "v1"`、`PROFILE_VERSION`、`sorted` 与 `tbxHeader` 三声明校验。
* `sep-core/src/termbase/fold.rs`：三口径折叠与 `bucket_of`；`sep-core/tests/proptest_termbase.rs`、`sep-core/tests/proptest_merkle.rs` 覆盖折叠／序列化／往返与排序／配对／奇节点。
* `baseline/termbase/tbx-profile.md` §6、`baseline/termbase/tbx-person-profile.md`：profile 变更程序与 profileVersion 声明。
* `specs/069-tbx-standardization/spec.md` §11 TBD-08、§13.4、FR-27／FR-28／FR-34／FR-35、NFR-01–05；`specs/069-tbx-standardization/results/standards/traceability.md`。
* `specs/069-tbx-standardization/results/m8/t090-t103-report.md`、`t103-full-timing.txt`、`t091-rng-report.md`：实现与测试证据。
