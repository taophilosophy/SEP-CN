# A5.4 点号文件保真扩面报告

- 任务：073-A5.4（源 071-T066；ADR-0112 决策 6）
- 日期：2026-12-05
- 结论：Rust `check fidelity` 已覆盖点号补充材料；I2/I3 沿用原判据；回归与反例通过；默认门绿，深判新增可见 109 件点号件告警。

## 1 映射规则

```text
html/<slug>/<base>.html  →  en/<letter>/<slug>.<base>.md
```

- `<letter>` 与词条主文同规则：首字符为字母时取该小写字母，数字开头进 `en/1/`。
- 主文仍为 `html/<slug>/index.html → en/<letter>/<slug>.md`，不受影响。
- `--slug` 可直接指定点号件，如 `--slug abduction.peirce`；`--dump` 同步支持。

## 2 实现位置

| 文件 | 位置 | 作用 |
| ---- | ---- | ---- |
| `sep-core/src/checks/fidelity.rs` | `EntryRef`（第 153 行） | 主文／点号件统一受检对象 |
| `sep-core/src/checks/fidelity.rs` | `iter_entries`（第 177 行） | 枚举主文与点号件，不再排除 `.` |
| `sep-core/src/checks/fidelity.rs` | `check_supplement_pins`（第 629 行） | 点号件 I2-lite：登记面＋源钉 |
| `sep-core/src/checks/fidelity.rs` | `supplement_html_text`（第 694 行） | 点号件源流；按转换器口径并入被追加的 notes 定义 |
| `sep-core/src/checks/fidelity.rs` | `check_entry`（第 766 行） | 主文／点号件共用 I3 文字流判据 |
| `sep-core/src/checks/fidelity.rs` | 测试（第 943 行起） | 枚举、body/chain/shared 回归、失配反例 |

未改 CLI 分发、`mod.rs`、`Cargo.toml`，未改 Python 入口。

## 3 I2／I3 沿用

### I2-lite

- 点号件登记面：父词条 `baseline/entries.json` 的 `yuanwen.supplements` 必须含 `<slug>.<base>.md`，否则报既有 `no-baseline`。
- 源钉：父词条 `files[]` 中 `html/<slug>/<base>.html` 的 `sha256` 与盘面不符时报既有 `source-drift`。
- 现状缺口：基线没有逐补充材料的 md sha256，因此点号件 I2 不报 `md-hand-edited`；md 侧文字问题由 I3 深判兜底。未新造字段。

### I3

- 源侧：`html/<slug>/<base>.html` 正文＋长 alt；若转换器把主文 `notes.html` 的脚注定义追加到 md，则按同一 `notes.html#key` 口径并入对应定义体，并把 `## Notes（原文脚注，引自主文）` 节题一并规范化，避免合法 Notes 归位被误判为丢字。
- md 侧：沿用原 `md_text`。
- 判据：字符多重集（NFKD、字母流）、数学跨度对称性、`text-stream-diff`／`math-asymmetric-diff` 分类、白名单均未改。

## 4 回归

| 类 | 点号件 | 命令 | 输出摘要 |
| ---- | ---- | ---- | ---- |
| body | `abduction.peirce` | `./sep-core/target/debug/sep.exe --root . check fidelity --slug abduction.peirce --deep` | `checked 1, deep_checked 1, issue_total 0` |
| chain | `evil.alternate` | `./sep-core/target/debug/sep.exe --root . check fidelity --slug evil.alternate --deep` | `checked 1, deep_checked 1, issue_total 0` |
| shared | `set-theory.basic-set-theory` | `./sep-core/target/debug/sep.exe --root . check fidelity --slug set-theory.basic-set-theory --deep` | `issue_total 1`，仅 `math-asymmetric-diff`（缺 0／多 25），无 `text-stream-diff` |
| shared | `goedel.incompleteness-hilbert` | `./sep-core/target/debug/sep.exe --root . check fidelity --slug goedel.incompleteness-hilbert --deep` | `issue_total 1`，仅 `math-asymmetric-diff`（缺 0／多 1），无 `text-stream-diff` |

补充观测（A5.3 两件直链试金石的 I3 结果）：

- `axiom-choice.choice-and-type-theory`：`math-asymmetric-diff`（缺 0／多 3），无 `text-stream-diff`；
- `logic-preference.figdesc`：`issue_total 0`。

shared 件的 `math-asymmetric-diff` 是既有审计档：两侧数学跨度计数不等时字母判据不适用；回归只要求不出现 `text-stream-diff`。

## 5 反例

测试 `supplement_mismatch_turns_red`（`sep-core/src/checks/fidelity.rs` 第 1020 行）：

- 在临时目录构造 `html/pkg/s1.html`（正文 `Alpha beta gamma.`）与 `en/t/pkg.s1.md`（`Alpha beta delta.`）；
- 基线登记 `yuanwen.supplements = ["pkg.s1.md"]`，源钉与盘面一致；
- 调用 `run(root, Some("pkg.s1"), None, None, true, true, false)`；
- 断言 `env.exit_code != EXIT_OK`，且报告含 `text-stream-diff`。

结果：通过。反例未写仓库 `en/`。

## 6 门禁与深判实测

命令（仓库根）：

```bash
./sep-core/target/debug/sep.exe check fidelity
```

输出：

```json
{
  "schema": "sep-cn-yuanwen-fidelity/1",
  "checked": 2418,
  "deep_checked": 0,
  "math_asymmetric": 0,
  "issues": [],
  "issue_total": 0
}
```

退出码 0。`--gate` 同输出、退出码 0。`checked 2418 = 1873 主文 + 545 点号件`。

深判：

```bash
./sep-core/target/debug/sep.exe --root . check fidelity --deep
```

输出摘要：

```text
checked 2418, deep_checked 2418, math_asymmetric 352, issue_total 389
其中点号件 109 项：math-asymmetric-diff 96；text-stream-diff 13
主文 280 项
```

## 7 深判 109 件点号件清单

“缺”为源侧有、md 侧缺的字母数；“多”为 md 侧多出的字母数。`math-asymmetric-diff` 行的数字是该分类下附带的字母差，判据因数学跨度不对称而不适用。

| 序 | slug | 规则 | 缺 | 多 |
| ---- | ---- | ---- | ---- | ---- |
| 1 | `artificial-intelligence.oscar` | `math-asymmetric-diff` | 0 | 1 |
| 2 | `artificial-intelligence.watson` | `math-asymmetric-diff` | 0 | 2 |
| 3 | `axiom-choice.choice-and-type-theory` | `math-asymmetric-diff` | 0 | 3 |
| 4 | `brouwer.weakcounterex` | `math-asymmetric-diff` | 0 | 5 |
| 5 | `causal-models.axiomatization` | `math-asymmetric-diff` | 0 | 3 |
| 6 | `chance-randomness.algorithmic-randomness` | `math-asymmetric-diff` | 0 | 22 |
| 7 | `chance-randomness.proofs` | `math-asymmetric-diff` | 0 | 26 |
| 8 | `chaos.chaotic-hierarchy` | `math-asymmetric-diff` | 0 | 1 |
| 9 | `chaos.definition-trouble` | `math-asymmetric-diff` | 0 | 2 |
| 10 | `chaos.global-lyapunov-exponents` | `math-asymmetric-diff` | 0 | 2 |
| 11 | `church.supplementD` | `math-asymmetric-diff` | 0 | 10 |
| 12 | `common-knowledge.proof2-08` | `math-asymmetric-diff` | 0 | 1 |
| 13 | `common-knowledge.proof2-15` | `math-asymmetric-diff` | 0 | 2 |
| 14 | `common-knowledge.proof2-16` | `math-asymmetric-diff` | 0 | 1 |
| 15 | `common-knowledge.proof2-17` | `math-asymmetric-diff` | 0 | 5 |
| 16 | `common-knowledge.proof3-01` | `math-asymmetric-diff` | 0 | 2 |
| 17 | `common-knowledge.proof3-04` | `math-asymmetric-diff` | 0 | 1 |
| 18 | `common-knowledge.proof3-11` | `math-asymmetric-diff` | 0 | 2 |
| 19 | `common-knowledge.proof3-12` | `math-asymmetric-diff` | 0 | 4 |
| 20 | `dynamic-epistemic.appendix-G-EAL` | `math-asymmetric-diff` | 0 | 2 |
| 21 | `dynamic-epistemic.appendix-I-variants` | `math-asymmetric-diff` | 0 | 1 |
| 22 | `dynamic-epistemic.appendix-L-probability` | `math-asymmetric-diff` | 0 | 2 |
| 23 | `epistemic-game.supplement` | `math-asymmetric-diff` | 0 | 3 |
| 24 | `ergodic-hierarchy.appendix` | `math-asymmetric-diff` | 0 | 8 |
| 25 | `fictionalism-modal.supplement2` | `math-asymmetric-diff` | 0 | 8 |
| 26 | `formal-epistemology.supplement` | `math-asymmetric-diff` | 0 | 0 |
| 27 | `frege-theorem.Gg-Hume` | `math-asymmetric-diff` | 0 | 1 |
| 28 | `frege-theorem.HerOnQN` | `math-asymmetric-diff` | 0 | 5 |
| 29 | `frege-theorem.LemPred` | `math-asymmetric-diff` | 0 | 1 |
| 30 | `frege-theorem.PredNoRefl` | `math-asymmetric-diff` | 0 | 2 |
| 31 | `frege-theorem.Q0` | `math-asymmetric-diff` | 0 | 4 |
| 32 | `frege-theorem.WAfact6` | `math-asymmetric-diff` | 0 | 3 |
| 33 | `frege-theorem.example` | `math-asymmetric-diff` | 0 | 2 |
| 34 | `frege-theorem.proof1` | `math-asymmetric-diff` | 0 | 3 |
| 35 | `frege-theorem.proof4` | `math-asymmetric-diff` | 0 | 1 |
| 36 | `frege-theorem.proof5` | `math-asymmetric-diff` | 0 | 2 |
| 37 | `frege-theorem.proof6` | `math-asymmetric-diff` | 0 | 1 |
| 38 | `frege-theorem.rule-substitution` | `math-asymmetric-diff` | 0 | 9 |
| 39 | `frege-theorem.subproof1` | `math-asymmetric-diff` | 0 | 2 |
| 40 | `frege-theorem.subproof2` | `math-asymmetric-diff` | 0 | 2 |
| 41 | `goedel.incompleteness-hilbert` | `math-asymmetric-diff` | 0 | 1 |
| 42 | `goodman.supplement` | `math-asymmetric-diff` | 0 | 14 |
| 43 | `imprecise-probabilities.supplement-formal` | `math-asymmetric-diff` | 0 | 11 |
| 44 | `imprecise-probabilities.supplement-historical` | `math-asymmetric-diff` | 0 | 2 |
| 45 | `infinity.surreal-numbers` | `math-asymmetric-diff` | 0 | 2 |
| 46 | `intuitionistic-logic-development.objections` | `math-asymmetric-diff` | 0 | 5 |
| 47 | `jury-theorems.figdesc` | `math-asymmetric-diff` | 0 | 2 |
| 48 | `lambda-calculus.recursive-functions` | `math-asymmetric-diff` | 0 | 20 |
| 49 | `learning-formal.supplement` | `math-asymmetric-diff` | 0 | 54 |
| 50 | `lewis-metaphysics.counterpart-sem` | `math-asymmetric-diff` | 0 | 5 |
| 51 | `logic-conditionals.figdesc` | `math-asymmetric-diff` | 0 | 1 |
| 52 | `logic-conditionals.supplement` | `math-asymmetric-diff` | 0 | 6 |
| 53 | `logic-if.supplement` | `math-asymmetric-diff` | 0 | 23 |
| 54 | `logic-inductive.appendix4` | `math-asymmetric-diff` | 0 | 2 |
| 55 | `logic-information.supplement` | `math-asymmetric-diff` | 0 | 10 |
| 56 | `logic-justification.supplement` | `math-asymmetric-diff` | 0 | 10 |
| 57 | `logic-many-sorted.early-history` | `math-asymmetric-diff` | 0 | 12 |
| 58 | `logic-nonmonotonic.suppl1` | `math-asymmetric-diff` | 0 | 4 |
| 59 | `logic-temporal.axiomatic-fotl-constant` | `math-asymmetric-diff` | 0 | 3 |
| 60 | `logic-temporal.axiomatic-fotl-free` | `math-asymmetric-diff` | 0 | 2 |
| 61 | `logic-temporal.axiomatic-fotl-varying` | `math-asymmetric-diff` | 0 | 2 |
| 62 | `logic-temporal.interdefine-hs` | `math-asymmetric-diff` | 0 | 1 |
| 63 | `logic-temporal.obtl` | `math-asymmetric-diff` | 0 | 1 |
| 64 | `logic-temporal.pbtl` | `math-asymmetric-diff` | 0 | 2 |
| 65 | `logic-temporal.transition-semantics` | `math-asymmetric-diff` | 0 | 2 |
| 66 | `lukasiewicz.polish-notation` | `math-asymmetric-diff` | 0 | 0 |
| 67 | `mathematics-constructive.supplement1` | `math-asymmetric-diff` | 0 | 2 |
| 68 | `mathematics-constructive.supplement2` | `math-asymmetric-diff` | 0 | 8 |
| 69 | `natural-deduction.figdesc` | `math-asymmetric-diff` | 0 | 8 |
| 70 | `negation.unary-connective` | `math-asymmetric-diff` | 0 | 2 |
| 71 | `phil-multimodallogic.appendix` | `math-asymmetric-diff` | 0 | 4 |
| 72 | `physics-experiment.app1` | `math-asymmetric-diff` | 0 | 1 |
| 73 | `physics-experiment.app2` | `math-asymmetric-diff` | 0 | 1 |
| 74 | `physics-experiment.app4` | `math-asymmetric-diff` | 0 | 6 |
| 75 | `physics-experiment.app8` | `math-asymmetric-diff` | 0 | 15 |
| 76 | `possibilism-actualism.lewis` | `math-asymmetric-diff` | 0 | 1 |
| 77 | `preferences.revealed-preference` | `math-asymmetric-diff` | 0 | 3 |
| 78 | `proof-theory.appendix-a` | `math-asymmetric-diff` | 0 | 14 |
| 79 | `proof-theory.appendix-b` | `math-asymmetric-diff` | 0 | 17 |
| 80 | `proof-theory.appendix-c` | `math-asymmetric-diff` | 0 | 6 |
| 81 | `proof-theory.appendix-d` | `math-asymmetric-diff` | 0 | 24 |
| 82 | `proof-theory.appendix-e` | `math-asymmetric-diff` | 0 | 3 |
| 83 | `proof-theory.appendix-f` | `math-asymmetric-diff` | 0 | 7 |
| 84 | `realism-sem-challenge.model-theory-completeness` | `math-asymmetric-diff` | 0 | 1 |
| 85 | `reasoning-defeasible.suppl1` | `math-asymmetric-diff` | 0 | 22 |
| 86 | `reasoning-defeasible.suppl2` | `math-asymmetric-diff` | 0 | 4 |
| 87 | `reasoning-defeasible.suppl6` | `math-asymmetric-diff` | 0 | 1 |
| 88 | `recursive-functions.ackermann-peter` | `math-asymmetric-diff` | 0 | 5 |
| 89 | `russell-paradox.supplement` | `math-asymmetric-diff` | 0 | 2 |
| 90 | `science-mechanisms.figdesc` | `math-asymmetric-diff` | 0 | 1 |
| 91 | `set-theory-constructive.axioms-CZF-IZF` | `math-asymmetric-diff` | 0 | 6 |
| 92 | `set-theory-constructive.incompatible-set-axs` | `math-asymmetric-diff` | 0 | 8 |
| 93 | `set-theory.ZF` | `math-asymmetric-diff` | 0 | 6 |
| 94 | `set-theory.basic-set-theory` | `math-asymmetric-diff` | 0 | 25 |
| 95 | `truth-values.slingshot-argument` | `math-asymmetric-diff` | 0 | 7 |
| 96 | `truthlikeness.compatibility-approaches` | `math-asymmetric-diff` | 0 | 1 |
| 97 | `artificial-intelligence.aixi` | `text-stream-diff` | 2 | 0 |
| 98 | `artificial-intelligence.bayesian-nets` | `text-stream-diff` | 2 | 0 |
| 99 | `critical-thinking.assessment` | `text-stream-diff` | 63 | 0 |
| 100 | `genomics.encode-project` | `text-stream-diff` | 2 | 0 |
| 101 | `heidegger.other-beginning` | `text-stream-diff` | 777 | 0 |
| 102 | `heinrich-rickert.math` | `text-stream-diff` | 4546 | 0 |
| 103 | `identity-transworld.properties` | `text-stream-diff` | 871 | 0 |
| 104 | `justice-distributive.bib` | `text-stream-diff` | 3 | 0 |
| 105 | `levinas.supplements` | `text-stream-diff` | 728 | 0 |
| 106 | `logic-normative.bridge-principles` | `text-stream-diff` | 3 | 0 |
| 107 | `mohism.social` | `text-stream-diff` | 41 | 0 |
| 108 | `mohism.texts` | `text-stream-diff` | 39 | 0 |
| 109 | `mohism.triads` | `text-stream-diff` | 45 | 0 |

说明：

- 序 26、66 的 `math-asymmetric-diff` 字母差为 0，但两侧数学跨度计数不等，仍按既有规则归审计档。
- 13 件 `text-stream-diff` 是扩面后新可见的转换漂移候选，本轮只暴露，未修转换器、未重转。

## 8 测试命令与结果

```bash
cd sep-core
cargo test --locked --lib 'checks::fidelity'
# running 7 tests; test result: ok. 7 passed; 0 failed

cargo test --locked --lib 'fetch::entry::tests'
# running 4 tests; test result: ok. 4 passed; 0 failed

cargo test --locked --lib 'parser::tests'
# running 3 tests; test result: ok. 3 passed; 0 failed

cargo test --locked
# running 328 tests; test result: ok. 328 passed; 0 failed
# golden: running 4 tests; test result: ok. 4 passed; 0 failed
```

说明：默认 `target/debug/sep.exe` 被并行会话占用时，全量测试使用隔离的 `CARGO_TARGET_DIR` 复跑，结果同上。

## 9 Python oracle 同步（2026-12-05 补遗）

- Python `tools/check_yuanwen_fidelity.py` 的 `iter_entries` 已纳入点号件，受检面从 1,873 件扩为 2,418 件。
- `python tools/check_yuanwen_fidelity.py --gate`：`checked 2418`、`issue_total 0`、退出 0。
- `python tools/check_yuanwen_fidelity.py --deep`：`checked 2418`、`deep_checked 2418`、`math_asymmetric 352`、`issue_total 389`；与 Rust 深判逐条比对，`slug`、`rule`、`detail` 三元组 0 差异。
- 口径以 Rust 为准；本次 Python 与 Rust 深判一致，无需按 Rust 修正 Python 结果。
- 仍待处理：`tools/golden/cases/check_fidelity/expected.json` 与 `tools/tests/test_rust_parity.py` 的 fidelity golden 仍是旧 1,873 件口径，需重生成后才能恢复 golden 对齐；Python oracle 本身已对齐。
- `tools/check_all.py` 的 fidelity 门调用 Python 脚本，因此该门现已覆盖 2,418 件。

## 10 未决

1. 点号件 I2 无逐件 md sha256，`md-hand-edited` 不在 I2 面；目前由 I3 深判兜底。
2. 13 件 `text-stream-diff` 已逐条初判，见 §11 与 `a5-4-text-stream-diffs.tsv`；按处置建议另立任务，不在本轮改 `en/` 或 `html/`。
3. 全量 `cargo clippy --all-targets --locked -- -D warnings -D unsafe_code` 当前仍被并行会话的 `catalog_bundle.rs`、`termbase/harvest.rs`、`termbase/analysis.rs`、`termbase/relations.rs` 阻塞；本次改动的三个 Rust 文件无 clippy 诊断。

## 11 13 件点号 `text-stream-diff` 定性（2026-12-05 补遗）

清单文件：`specs/073-residual-consolidation/results/a5-4-text-stream-diffs.tsv`。

| slug | 缺失字母数 | 初判 | 处置建议 |
| ---- | ---- | ---- | ---- |
| `artificial-intelligence.aixi` | 2 | 脚注/Notes 归位误判（marker 剥离不对称） | 判据修复，不重转 |
| `artificial-intelligence.bayesian-nets` | 2 | 脚注/Notes 归位误判（marker 剥离不对称） | 判据修复，不重转 |
| `critical-thinking.assessment` | 63 | 非真缺文（引用地址剥离不对称） | 判据修复，不重转 |
| `genomics.encode-project` | 2 | 脚注/Notes 归位误判（marker 剥离不对称） | 判据修复，不重转 |
| `heidegger.other-beginning` | 777 | 真缺文（转换器漏追加 note-107 定义） | 转换器修复 + 回炉重转 |
| `heinrich-rickert.math` | 4546 | 真缺文（References 书目未转换） | 转换器修复 + 回炉重转 |
| `identity-transworld.properties` | 871 | 真缺文（References 书目未转换） | 转换器修复 + 回炉重转 |
| `justice-distributive.bib` | 3 | 非真缺文（实体标签 `<I>`/`<D>` 剥离不对称） | 判据修复，不重转 |
| `levinas.supplements` | 728 | 脚注/Notes 归位误判（判据侧对非 marker 链接也并入定义） | 判据修复，不重转 |
| `logic-normative.bridge-principles` | 3 | 脚注/Notes 归位误判（marker 剥离不对称） | 判据修复，不重转 |
| `mohism.social` | 41 | 真缺文（References 条目未转换） | 转换器修复 + 回炉重转 |
| `mohism.texts` | 39 | 真缺文（References 条目未转换） | 转换器修复 + 回炉重转 |
| `mohism.triads` | 45 | 真缺文（References 条目未转换） | 转换器修复 + 回炉重转 |

结论：

- 7 件为判据侧假阳性（4 件字母数字脚注 marker、1 件裸 URL、1 件实体编码斜体标签、1 件非 marker 的 notes 链接被误并入定义），不应回炉重转，应修判据。
- 6 件为真缺文：`heidegger.other-beginning` 漏 1 条脚注定义；`heinrich-rickert.math`、`identity-transworld.properties`、`mohism.social`、`mohism.texts`、`mohism.triads` 的 References 书目未进 md。
- 不建议把任何一件登记为“已知基线”；全部可归入判据修复或转换器修复。
- 本轮只做定性与清单，未改 `en/`、`html/`、转换器或 Rust。

Python 侧补测：

```bash
python -m unittest tools.tests.test_yuanwen_fidelity
# Ran 29 tests ... OK

python -m unittest tools.tests.test_adr0063
# Ran 39 tests ... OK
```

全量 `python -m unittest discover -s tools/tests`：978 tests，1 failure（`test_rust_parity.RustParityTest.test_fidelity_parity`，golden 仍登记 1,873 件），2 skipped；该失败即 §9 所述旧 golden，待重生成后恢复。

