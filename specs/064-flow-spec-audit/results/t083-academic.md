# T083 `check_academic` 迁移

- 日期：2026-11-30
- 实现：`sep-core/src/checks/academic.rs`；命令 `sep check academic [--docs <路径>...] [--strict]`
- Python 侧新增 `--json`（结构化输出，供黄金测试与 parity；默认人读输出不变）

## 范围

1. **文档级**：`pubinfo-missing`／`pubinfo-mismatch`／`orphan-ref`／`orphan-def`／`trans-note`、
   `biblio-missing`／`biblio-note-missing`／`biblio-note-outdated`／`biblio-chinese-untranslated`／
   `scholar-tools-missing`／`baseline-lookup-miss`／`orphan-def-unverified`。
2. **任务级**：`task-pin-missing`（pubinfo_date／archive_edition／sha256，含新首发合法缺 archive）、
   `task-evidence-missing`（done ≥6 步且每步 evidence）、`task-style-attest`（ADR-0058 步级时点，
   evidence 须含“语体”）。
3. **豁免**：`_` 前缀脚手架、EXCLUDE_DIRS／EXCLUDE_FILES、在途词条尾节豁免（state ≠ done）、
   补充材料子文档、en/ 缺位时 `note-*` 跨文件引用降级告警。

## 实现要点

- 移植 `biblio_audit.probe_text` 三探针（汉字／假名／典籍专名与作者位姓氏）；西文出版标志与英文标题豁免照搬。
- baseline `zh_doc` 精确匹配 → slug 词元回退（长 slug 优先、pubinfo 歧义告警）。
- 脚注引用/定义按 key 排序配对；文献表条目按内容判据（年份／`-nd` 后缀／`1[0-9]\d?`）豁免。
- 语体留痕读 `rules/naming.json` 别名表（tr-04／sg-01 历史拼写归一）。
- 逐文档 rayon 并行；目录枚举与文件读入按 Python 排序口径；路径统一 POSIX。

## 验证

```text
全库（默认档，--json）：
  Rust == Python 完整 JSON 相等；stats entry 15／stub 1875／nonentry 0／inflight 0；
  tasks 1875；hard 0；warnings 3（sep-core/SUPPLY-CHAIN.md 三项）
全库 --strict：hard 3／warnings 0，Rust == Python，退出码 1
黄金案例：check_academic（exit 0）、check_academic_strict（exit 1）逐字段相等
cargo test；clippy -D warnings -D unsafe_code；parity 两测
耗时：Python 3.08 s／Rust 约 3.3 s（任务 JSON 遍历为主，差异在噪声内）
```

## 兼容性改动

`tools/check_academic.py` 增加 `--json`：输出 `{stats, tasks, hard, warnings}`；默认人读输出与退出码不变。
