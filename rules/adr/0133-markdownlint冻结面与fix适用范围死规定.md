# ADR-0133 markdownlint 冻结面与 `--fix` 适用范围死规定

- 状态：accepted（2026-12-25 用户指令）
- 取代链：补充 ADR-0121（中英共用规则面）、ADR-0062（`html/` 绝对冻结）、ADR-0132（归档文本保持原样）、ADR-0120（`en/` 千文件变动前置批准）
- 触发事件：2026-12-25 一次全仓 markdownlint 归一把 `baseline/xref/texts/` 253 件归档译文正文改写（含把裸 URL 包 `<…>` 塞进已有全角括号 `＜…＞` 内部，产生 `<＜<https://…＞>` 嵌套与断行错位），`sep check xref` 由 0 违规变 **602 违规**；同时改写 `tools/golden/fixtures/` 4 件故意写坏的测试夹具，使 `en_lint_md004`／`md022`／`md049`／`registry-errors` 4 例 golden 转红。

## 1 问题

ADR-0121 确立了「中英共用同一规则面」，但对**规则的作用范围**只排除了 `en/`，未逐类列明其他**禁改面**。`.markdownlint-cli2.jsonc` 的 `globs: ["**/*.md", "!en/**", "!yuanwen/**", "!script/**", …]` 与 `ignores: [bun.lock, SUMMARY.md, en/SUMMARY*.md, tools/tests/fixtures/**]` 因此留下三个缺口：

1. **归档/冻结数据目录**：`baseline/xref/texts/**`、`baseline/en-patches/**`、`baseline/en-errata/**` 是**逐字节保真的数据**，不是可自由排版的文档。归一化会直接改变其内容哈希，使 `norm_sha256` 校验全数失败。
2. **故意写坏的测试夹具**：`tools/golden/fixtures/**`（注意与已排除的 `tools/tests/fixtures/**` 是**两个不同目录**）必须保持"错误形态"才能测出 lint 规则；一旦被 `--fix` 归一，测试即恒定通过或恒定失败，等于测试失效。
3. **规则自身的假阳性**：`MD034`（裸 URL 改 `<https://…>`）在**非中文、非英语原文**中会包住已有全角括号内的 URL（日文 `＜…＞`、中文 `＜…＞`），产生嵌套破坏与断行错位。这不是原文缺陷，是规则对全角括号的盲区。

## 2 决策

### 2.1 冻结面清单（一律不入 lint `globs`）

以下目录**永不**进入 markdownlint 的 `globs`，也**永不**被 `--fix` 触碰；任何 `--fix` 命中一律视为违规，门禁应红：

| 冻结面 | 依据 | 允许的写入方 |
| ---- | ---- | ---- |
| `en/**` | ADR-0062／ADR-0120 | 转换器或 `baseline/en-patches/` 补丁 |
| `html/**` | ADR-0062 绝对冻结 | 抓取器（仅上游同步） |
| `yuanwen/**` | 同 `en/` | 转换器 |
| `baseline/xref/texts/**` | ADR-0132 Q16 | `sep xref` 归档抓取 |
| `baseline/en-patches/**` | ADR-0062／0076 | 补丁作者 |
| `baseline/en-errata/**` | ADR-0076 | 勘误登记者 |
| `tools/golden/fixtures/**` | 本 ADR | 无人（人工仅在改测试意图时） |
| `tools/tests/fixtures/**` | 本 ADR | 同上 |
| `state/**`、`script/**` | ADR-0023（本地运行态） | 无 |

**判据**：一个目录若「内容本身即为被校验的数据」，或「故意写坏用于测出缺陷」，则不属 lint 作用面。反之，叙事文档（`rules/`、`specs/`、`zh/`、`README` 等）属作用面，应合规。

### 2.2 `--fix` 的使用死规定

1. **禁止批量 `--fix`**：不得对仓库根、通配符或目录级目标运行 `markdownlint --fix`。
2. **`--fix` 只允许单文件**：一次一个文件，且执行前该文件的 diff 必须已落盘可回溯（先 `git stash` 或先提交基线），执行后逐 hunk 审阅 diff。
3. **`--fix` 永不进 CI**：CI 只做只读 `--check`（既有原则，本 ADR 重申）。
4. **冻结面零例外**：即使 `--fix` 单文件，也不得指向 §2.1 清单内任何路径。
5. **`MD034` 对全角括号的处理**：全角 `＜…＞`／`（…）` 内的 URL **不回写**，按假阳性登记（见 §2.3），不以改原文迁就规则。

### 2.3 假阳性登记

`MD034` 在非中文原文（尤以日文、葡文）中命中全角括号内 URL 的，登入 `tools/data/inspection-false-positives.json`（ADR-0041／C2 既有通道）并附文件:行号；不修改原文，不关规则。

### 2.3b 派生视图与单一事实源（2026-12-25 事故第二发现）

`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md` 由 `baseline/termbase/*.tbx` 经 `sep termbase render` **派生**；`zh/SUMMARY.md`、`zh/mu-lu-s.md` 为结构单一事实源。本次重排把登记册里的凭证 URL 包成 `<https://…>`、在字母分节标题前插空行，导致 `sep termbase render --check` **exit 1**（失配 `render="…https://…" current="…<https://…>"`）。

**规则**：派生视图与结构事实源**手改即违规**。
- 派生视图（`zh/shu-yu-biao.md`、`zh/ren-ming-biao.md`）只能由 `sep termbase render` 重生成；要改内容必须改 `baseline/termbase/*.tbx` 的源字段，再重渲染。
- 若确需对派生视图做 lint 归一，**唯一合法路径**是：把归一规则下沉到 `termbase render` 的渲染器（使派生结果本身合规），而非手改产物。手改产物属 ADR-0062 意义上的「改派生」禁令范围。
- 结构事实源（`zh/SUMMARY.md`、`zh/mu-lu-s.md`）同理：只能由对应工具或人工按结构规则改，不得由格式化器批量改写。

### 2.3c 参考译文目录 `translations/`（2026-12-25 用户裁定）

**定位**：根级 `translations/<lang>/` 存放**外部参考译文**（不是本项目产出，也不是 SEP 官方英文）。其下按语言分子目录（`zh/`、`en/`、`ru/`、`pt/`、`ja/`、`ko/` …）。

**与既有目录的区别**（三条中文互不混淆）：

| 目录 | 是什么 | 是否过 lint |
| ---- | ---- | ---- |
| `zh/` | 本项目自己的中文译文 | 是（中文规则面） |
| `en/` | SEP 英文原文的 Markdown 转换镜像 | 只读复核（ADR-0062／0121） |
| `translations/zh/` | **外部**中文译本（参考语料） | 是（中文规则面） |

**准入与保真**：
- 每条须有首行元数据头 `<!-- sep-xref: {...} -->`（沿用 ADR-0132 schema）。
- `raw_sha256` 锁定**抓取时的原始字节**，永不改写——这是「未篡改」的铁证。
- `norm_sha256` 改为**语义归一哈希**：先按 §2.2 合法归一（列表符统一、空行折叠、行尾空白剔除），再算 SHA-256。这样 lint 合规化不破哈希，且仍可证「文字未变」。
- 正文**允许**过 lint（这是本目录与 `baseline/xref/texts/` 的关键差别：后者是冻结证据，前者是可规范化语料）。

**分语言规则面**：用 markdownlint-cli2 官方支持的**目录级嵌套配置**——每个 `translations/<lang>/` 各放 `.markdownlint-cli2.jsonc`，`combine: "replace"` 于父级之上叠加该语言专属规则（CJK 专属规则只对 zh／ja，ru／pt 关闭）。

**迁移**：`baseline/xref/texts/` 现有 257 件（ja 1／pt 221／zh-Hans 35）迁入 `translations/`；`baseline/xref/catalog.jsonl` 的 `archive_path` 同步改并重算 `norm_sha256`。迁移须一次性、可回溯，且同步改 `xref.rs` 的 `TEXT_PREFIX`。

### 2.4 违规即红的判据落点

`sep check en-lint` 与 `sep check --all` 须能识别「冻结面被 lint 归一改写」。落地方式二选一（实施时择一并在实现记录中写明）：

- **首选**：`en-lint` 增加 `frozen_paths_touched` 判据——对 §2.1 清单内路径比对 `git status`／`norm_sha256`，有任何改动即红并列出路径。
- **次选**：在 `sep check xref` 已有 `norm_sha256` 校验基础上，为其余冻结面各建哈希账（`baseline/en-patches/manifest` 已有先例）。

## 3 后果

### 3.1 正面

- 归档保真（ADR-0132）与 `en/` 派生物保真（ADR-0062）不再依赖"操作者自觉"，而由配置＋门禁双重固定。
- 测试夹具不会被"好心修正"而失去测缺陷能力。
- 全仓格式归一仍可在**叙事文档面**推行，但不可能再波及数据面。

### 3.2 负面与代价

- `globs`／`ignores` 需维护一份明确清单；新增数据目录时须同步登记（漏登记即可能重现本事故）。为此本 ADR 要求：**新增任何 `baseline/**` 子目录或 `tools/*/fixtures/**` 时，须同时在本 ADR §2.1 或 `.markdownlint-cli2.jsonc` 的 `ignores` 登记**。
- 假阳性清单会增加维护量（但这是"不改原文"的必然代价）。

### 3.3 回退

若日后需要 lint 覆盖某冻结面（例如要检查归档文本自身的 markdown 合法性），须另立 ADR，改为**只读复核命令**（`--no-globs` 式）而非写入面，并明确"发现缺陷只登记、不改文件"。

## 4 执行记录

| 项 | 内容 |
| ---- | ---- |
| 发现 | 2026-12-25 073 会话独立复核 `sep golden --all` 得 41／12 红、`sep check --all` 24／5 红；追根至全仓重排 |
| 量化 | `baseline/xref/texts/` 253 件被改；`sep check xref` 602 违规／320 items；`tools/golden/fixtures/` 4 件被改致 4 例 golden 红；工作树 1,289 件未提交重排（mtime 集中于 13:14 与 16:16–16:39） |
| 处置 | 冻结面全数 `git checkout` 还原至 HEAD；非冻结面按 MD004／MD012 体例归一后提交；`globs`／`ignores` 补齐 §2.1 清单 |
| 交叉登记 | 085 会话待裁项第 1 条（golden 退役 vs 取回）经用户 2026-12-25 改裁为「接受退役，撤回取回」，本 ADR 不涉该分歧 |
