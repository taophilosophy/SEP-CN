# T080 正则语义审计（R6）

- 日期：2026-11-30
- 工具：`tools/regex_audit.py`；逐条清单 `results/t080-regex-audit.json`（76 条）
- 范围：`tools/*.py` 的 `re.compile/match/search/fullmatch/findall/finditer/sub/subn/split` 字面模式
- 判据：识别 Rust `regex` crate 不支持或语义不同的构造；逐条给处置（改写／留 Python）

## 1 总量与分布

| 类别 | 条数 | Rust regex 状况 |
| ---- | ---- | ---- |
| 后顾 `(?<=`／`(?<!` | 35 | 不支持 |
| 前瞻 `(?=`／`(?!` | 28 | 不支持 |
| 反向引用 `\1`／`\g<` | 10 | 不支持 |
| 占有量词 | 3 | 语义不同 |
| **合计** | **76** | — |

## 2 逐文件处置

| 文件 | 类别分布 | 条数 | 处置 |
| ---- | ---- | ---- | ---- |
| `tools/yuanwen.py` | backref 5／lookahead 8／lookbehind 8／possessive 1 | 22 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/check_style.py` | lookahead 9／lookbehind 8 | 17 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/punct_audit.py` | lookahead 3／lookbehind 5 | 8 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/en_source_audit.py` | backref 2／lookbehind 4 | 6 | 留 Python |
| `tools/check_math_zh.py` | backref 1／lookahead 1／lookbehind 3 | 5 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/check_pairs.py` | lookahead 1／lookbehind 1 | 2 | 留 Python |
| `tools/check_yuanwen_fidelity.py` | backref 1／possessive 1 | 2 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/measure_audit.py` | lookbehind 1／lookahead 1 | 2 | 迁移时改写（前瞻改两遍扫描） |
| `tools/term_harvest.py` | lookbehind 2 | 2 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/term_pairing.py` | lookbehind 1／lookahead 1 | 2 | 迁移时改写（前瞻改两遍扫描） |
| `tools/axis_lib.py` | possessive 1 | 1 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/check_academic.py` | lookahead 1 | 1 | 留 Python |
| `tools/check_format_closure.py` | lookahead 1 | 1 | 迁移时改写（前瞻改两遍扫描） |
| `tools/check_render_artifacts.py` | backref 1 | 1 | 留 Python（Rust regex 无反向引用） |
| `tools/check_tables_images.py` | lookbehind 1 | 1 | 迁移时改写（去回溯等价式）或留 Python |
| `tools/check_terms.py` | lookahead 1 | 1 | 留 Python |
| `tools/compose_from_ledger.py` | lookahead 1 | 1 | 迁移时改写（前瞻改两遍扫描） |
| `tools/logic_audit.py` | lookbehind 1 | 1 | 迁移时改写（去回溯等价式）或留 Python |

逐条模式、行号与处置见 `results/t080-regex-audit.json`。

## 3 处置原则

1. **留 Python**：反向引用、复杂容错 HTML 解析、正则重度判据（check_pairs／check_academic／check_terms／en_source_audit）——Rust 重写收益低于 parity 风险。
2. **迁移时改写**：单点前瞻／后顾可改为两遍扫描或手工边界判断；改写后须黄金测试集合一致。
3. **占有量词**：Rust regex 不区分贪婪／占有，语义不同，按具体模式逐一验证后再迁。
4. 本审计不是门禁；不改变任何现行工具行为。

## 4 验证

```text
python tools/regex_audit.py --json → 76 条；by_kind 见上
python tools/check_all.py --quiet → 24 项全绿（审计工具不进 GATES）
```
