# A2.5c 缺失本地链接逐个判定与清零（2026-12-19）

- 任务：承接 073-A2.3b／A2.5b 的本地链接缺失基线（`results/a2-5b-known-missing.tsv`），按用户 2026-12-19 裁定“逐个判断，原文指向标题不存在时，退回文字，不链接”清零。
- 状态：**完成**。30 行／19 目标基线清零；34 处原始出现逐条判定落表；29 个源文件重生成。
- 上位：ADR-0128（修订 ADR-0122 决策 4 的缺失面）、`rules/11-source-side.md` ex-02。

## 1 现状底数（2026-12-19 复核）

`a2-5b-known-missing.tsv` 为 **30 行（按 target+source+link 去重）／19 目标／29 源文件**；原始出现 **34 处**（去重少的 4 处为同文件同目标重复：`bioethics-moral-reasoning` 3 处、`ethics-social-networking` 2 处、`privacy-health` 2 处）。此前文档中的 68 条与 ADR-0122 的 262 处／132 目标均为过期快照。

逐目标查证：

- 29 处来自上游归档版 URL（`/archives/<edition>/entries/旧slug/`，归档页 HTTP 200 真实存在；当前 `/entries/旧slug/` 为 `Document Not Found` 占位）；
- 1 处来自 `emily-elizabeth-constance-jones` 的 Related Entries 指向 `https://plato.stanford.edu/entries/feminist-history-of-philosophy`（现网 404）；
- 19 个目标在冻结 `html/` 与 `en/` 中均不存在。

## 2 逐条判定结果（`a2-5c-missing-link-decisions.tsv`）

34 处原始出现：**3 处改指本地现存条目，31 处退回纯文字（不链接）**：

| 源文件:行 | 原目标 | 判定 | 依据 |
| ---- | ---- | ---- | ---- |
| `en/e/emily-elizabeth-constance-jones.md:338` | `f/feminist-history-of-philosophy` | 本地链接 `../f/feminism-femhist.md` | 显示标题 Feminist History of Philosophy 与本地现存条目 `feminism-femhist` 标题完全一致 |
| `en/s/structure-scientific-theories.md:546` | `h/heredity` | 本地链接 `../h/heritability.md` | 脚注 URL 前引用标题 Heritability 对应本地现存条目 `heritability` |
| `en/e/ethics-social-networking.md:244` | `e/ethics-computer` | 本地链接 `../e/ethics-internet-research.md` | 上游 href 误写 `ethics-computer`，显示 URL／引用标题 Internet Research Ethics 对应本地现存条目 `ethics-internet-research` |
| `en/h/heritability.md:7` | `h/heredity` | 纯文字 | 显示标题 Heritability 对应本地同题条目即本页（前条已被本页取代），自指无意义 |
| 其余 30 处 | 18 个目标 | 纯文字 | 引用标题（Actualism／Causal Processes／Concepts of God／Croce's Aesthetics／Epigenesis and Preformationism／Evolutionary Genetics／Approaches to Feminism／Descartes and the Pineal Gland／Plato on utopia／Privacy and Medicine／Pufendorf's Moral and Political Philosophy／Scientific Explanation／Theory and Bioethics／The Experience and Perception of Time／Wisdom／Computer and Information Ethics 等）无本地同名条目 |

说明：本地虽有后继条目（如 `possibilism-actualism`、`scientific-explanation-20th`、`wisdom-analytic`、`consciousness-temporal` 型改名或 `baseline/retired.json` 的 successor），但标题与原文指向的标题不同，按用户裁定不强行改指。判定逐条记录于 `a2-5c-missing-link-decisions.tsv`（34 行）。

## 3 实现

- `sep-core/src/yuanwen/inline.rs`：写盘链 thread-local 根上下文（`enter_local_entries`）；本地目标缺失时：
  1. 显示 URL 为 SEP 条目／归档 URL → 取其 slug，本地存在且非当前词条则改指；
  2. 显示文字为 URL → 取脚注 URL 前最近引号标题（`“Heritability,”` 类），按 `baseline/entries.json` 的 title 归一精确匹配本地条目；
  3. 显示文字为普通标题（Editor's Note／Related Entries／正文）→ 直接按 title 匹配；
  4. 未命中或命中自指 → `plain_text_fallback`：去掉链接外壳保留显示文字；URL 文本冒号改为 `&#58;` 实体（防 CommonMark 自动链接与 `normalize_bare_urls` 二次包装，兼容 B3.1 往返）。
  新增 5 例单测（纯文字回退、引号标题命中、显示 URL 命中、自指回退、上下文内已有目标仍本地化）；无上下文时保持旧行为（旧单测／夹具不变）。
- `sep-core/src/yuanwen.rs`：`entry_slug` 进入本地条目上下文。
- `sep-core/src/assembly/cli.rs`：B3.1 判官 `judge_slug` 进入同上下文，保证判官与写盘链同视图。
- 重生成：用基于 HEAD＋本次补丁的隔离二进制（不含同树并行会话在途改动）对 29 个 slug 执行 `sep convert entry <slug> --write --normalize`；`html/` 零改动；`en/` 28 主件＋1 补充件刷新；`baseline/entries.json` 同步 28 主件记录（补充件不变更主件 sha）。
- 基线：`results/a2-5b-known-missing.tsv` 清空至表头；保留 `en_lint --strict` 对新增缺失判红机制。

## 4 验证

- 29 个改动源文件 `sep check en-lint --strict --json`：`files=29, issues=0, missing=0, new_missing=0, pass=true`。
- 全库 en 扫描（2,426 个 md，隔离二进制）：`missing=0, new_missing=0`（同树并行会话在途文件另有 25 条 lint issues，不属本任务 29 文件；本任务 29 文件严格 lint 为 0）。
- B3.1 往返判官（29 个 slug，隔离二进制）：`ok=29, fail=0, skipped=0`。
- `cargo test --locked --lib yuanwen::inline`（隔离 HEAD＋补丁）：`44 passed, 0 failed`；`yuanwen::` 模块 `213 passed`，仅 3 例依赖仓内 `baseline/en-patches` 的真实仓库测试在隔离临时树缺目录失败，非本改动。
- 逐文件 `git diff` 复核：29 文件共 34 处行变（与判定表 34 行一致），无无关行变更。
