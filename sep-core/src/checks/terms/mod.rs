//! 术语登记册门禁与生成侧（064 T091；`tools/check_terms.py` 全量移植）。
//!
//! 覆盖：两表解析与自洽（废弃链／重复／译法混 slug／缺日期／同键异译）、
//! 非英语术语缺原文提醒、术语与人名首现悬空、人名缺籍属／生卒与 013 终态台账、
//! 审订引用配对与库名如实（ADR-0088）、`--docs` 定点核销、判读台账写入与闭合校验。

// 由原单文件按 ADR-0147（>2000 行模块拆分）拆分为子模块；行为与 crate 内路径不变。
use crate::axis;
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

mod part_1;
mod part_2;
mod part_3;
mod part_4;
pub(crate) use part_1::*;
pub(crate) use part_2::*;
pub(crate) use part_3::*;
pub(crate) use part_4::*;

#[cfg(test)]
fn person_stats(lacks: &[Lack]) -> (usize, BTreeMap<String, usize>) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0;
    for lack in lacks.iter().filter(|l| l.terminal) {
        total += 1;
        let key = lack.source.clone().unwrap_or_default();
        *counts.entry(key).or_insert(0) += 1;
    }
    (total, counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supplement_anchor_accepts_any_base() {
        let c = SUPPLEMENT_RE.captures("abduction.peirce").unwrap();
        assert_eq!(&c[1], "abduction");
        assert_eq!(&c[2], "peirce");
        let c = SUPPLEMENT_RE.captures("goedel.incompleteness-hilbert").unwrap();
        assert_eq!(&c[1], "goedel");
        assert_eq!(&c[2], "incompleteness-hilbert");
        assert!(SUPPLEMENT_RE.is_match("logic-preference.figdesc"));
        assert!(SUPPLEMENT_RE.is_match("legacy.supplement"));
        assert!(!SUPPLEMENT_RE.is_match("abduction"));
    }

    fn docs_fixture(tag: &str, table: &str, body: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-terms-docs-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh/aa")).unwrap();
        std::fs::write(root.join("zh/shu-yu-biao.md"), table).unwrap();
        std::fs::write(
            root.join("zh/ren-ming-biao.md"),
            "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Abelard | — | 阿伯拉尔 | 法国 | 1079–1142 | aa/aa.md | 学界通行汉译 | 2026-01-01 |\n",
        )
        .unwrap();
        std::fs::write(root.join("zh/aa/aa.md"), body).unwrap();
        root
    }

    #[test]
    fn docs_mode_keeps_registry_hard_errors() {
        // 同键同译法重复 = 硬错误；定点档不得因只看单文件而放行。
        let table = "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
                     |---|---|---|---|---|---|\n\
                     | 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n\
                     | 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n";
        let root = docs_fixture("hard", table, "# A\n\n甲\n");
        let env = run(&root, None, None, &["zh/aa/aa.md".to_string()], None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        assert_eq!(env.data["docs"], 1);
        assert!(env.data["hard"].as_u64().unwrap_or(0) >= 1);
        fs_cleanup(&root);
    }

    #[test]
    fn docs_mode_warns_without_failing() {
        // 无硬错误：定点译法未落地只记 misses，退出码 0（与 Python `--docs` 同判）。
        let table = "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
                     |---|---|---|---|---|---|\n\
                     | 乙 | beta | 乙 | aa/aa.md | 审定 | 2026-01-01 |\n";
        let root = docs_fixture("warn", table, "# A\n\nalpha\n");
        let env = run(&root, None, None, &["zh/aa/aa.md".to_string()], None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["docs"], 1);
        assert_eq!(env.data["misses"], 1);
        fs_cleanup(&root);
    }

    fn fs_cleanup(root: &std::path::Path) {
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn missing_registry_is_input_missing_not_green() {
        let root = temp_root("missing-registry");
        put(
            &root.join("zh/ren-ming-biao.md"),
            "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n| Abelard | — | 阿伯拉尔 | 法国 | 1079–1142 | aa/aa.md | 学界通行汉译 | 2026-01-01 |\n",
        );
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
        assert!(error_text(&env).contains("登记册"), "{}", error_text(&env));
        assert!(!root.join("specs").exists(), "缺登记册不得继续写报告");
        fs_cleanup(&root);
    }

    #[test]
    fn missing_person_table_is_input_missing_not_green() {
        let root = temp_root("missing-person");
        put(
            &root.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n",
        );
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors.iter().any(|e| e.code == "E_INPUT_MISSING"),
            "{:?}",
            env.errors
        );
        assert!(error_text(&env).contains("人名表"), "{}", error_text(&env));
        assert!(!root.join("specs").exists(), "缺人名表不得继续写报告");
        fs_cleanup(&root);
    }

    // 073-A3.1：对齐 `test_check_terms.py` 的登记册自洽规则（函数级）。

    fn row(term: &str, orig: &str, trans: &str, date: &str, line: usize) -> Row {
        Row {
            term: term.to_string(),
            orig: Some(orig.to_string()),
            trans: trans.to_string(),
            first: "a/alpha.md".to_string(),
            basis: "审定".to_string(),
            date: date.to_string(),
            line,
        }
    }

    #[test]
    fn deprecated_chain_broken_is_hard() {
        let rows = vec![row("甲", "alpha", "甲（已废弃）", "2026-01-01", 3)];
        let (errors, _) = check_registry_self(&rows);
        assert!(errors.iter().any(|e| e.contains("废弃链断裂")), "{errors:?}");
    }

    #[test]
    fn missing_date_is_warning_not_hard() {
        let rows = vec![row("乙", "beta", "乙", "", 3)];
        let (errors, warns) = check_registry_self(&rows);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(warns.iter().any(|w| w.contains("缺裁定日期")), "{warns:?}");
    }

    #[test]
    fn slug_in_translation_column_is_hard() {
        let rows = vec![row("丙", "gamma", "丙；gamma", "2026-01-01", 3)];
        let (errors, _) = check_registry_self(&rows);
        assert!(errors.iter().any(|e| e.contains("slug")), "{errors:?}");
    }

    #[test]
    fn duplicate_rows_are_hard() {
        let rows = vec![
            row("丁", "delta", "丁", "2026-01-01", 3),
            row("丁", "delta", "丁", "2026-01-01", 4),
        ];
        let (errors, _) = check_registry_self(&rows);
        assert!(errors.iter().any(|e| e.contains("重复行")), "{errors:?}");
    }

    // 073-A3.1：对齐 `test_check_terms.py` 与 `test_check_terms_person_terminal.py`。

    const FIX: &str = "tools/tests/fixtures/check_terms";

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .to_path_buf()
    }

    fn fix(name: &str) -> String {
        format!("{FIX}/{name}")
    }

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-terms-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    fn put(path: &Path, text: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, text).unwrap();
    }

    fn list(data: &Value, key: &str) -> Vec<String> {
        data[key]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
            .unwrap_or_default()
    }

    fn joined(data: &Value, key: &str) -> String {
        list(data, key).join("\n")
    }

    fn error_text(env: &Envelope) -> String {
        env.errors
            .iter()
            .map(|d| d.message.clone())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn fixture_gate_hard_and_warnings() {
        let repo = repo_root();
        let env = run(&repo, Some(&fix("registry.md")), None, &[], None);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let hard = joined(&env.data, "hard");
        assert!(hard.contains("废弃链断裂：brokenchain"), "{hard}");
        assert!(hard.contains("重复行：dupterms|重复译法"), "{hard}");
        let warnings = joined(&env.data, "warnings");
        assert!(warnings.contains("缺裁定日期（告警）：nodate"), "{warnings}");
        assert!(joined(&env.data, "parse_warnings").contains("缺依据列（告警）：abductive reasoning"));
        assert!(!warnings.contains("词汇表"));
        assert_eq!(env.data["person_rows"], 0, "注入单表模式应跳过人名表");
    }

    #[test]
    fn five_column_registry_parsing() {
        let repo = repo_root();
        let env = run(&repo, Some(&fix("registry5.md")), None, &[], None);
        let w = format!(
            "{}\n{}",
            joined(&env.data, "parse_warnings"),
            joined(&env.data, "warnings")
        );
        assert!(!w.contains("缺裁定日期（告警）：dialetheism"), "{w}");
        assert!(!w.contains("缺依据列（告警）：dialetheism"), "{w}");
        assert!(w.contains("缺依据列（告警）：oldcol"), "{w}");
        assert!(!w.contains("缺裁定日期（告警）：oldcol"), "{w}");
        assert!(w.contains("仅 3 列"), "{w}");
    }

    #[test]
    fn register_lib_parse_cases_match_python() {
        // 073-A3.1：对齐 test_register_lib.py 的 TestParse／TestConsumerAliases 解析组。
        let root = temp_root("regparse");
        let six = root.join("six.md");
        put(&six, "| a priori | a priori | 先天 | x | 学界惯例 | 2026-11-01 |\n");
        let (rows, warns) = parse_registry(&six).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].term, "a priori");
        assert_eq!(rows[0].orig.as_deref(), Some("a priori"));
        assert_eq!(rows[0].trans, "先天");
        assert_eq!(rows[0].first, "x");
        assert_eq!(rows[0].basis, "学界惯例");
        assert_eq!(rows[0].date, "2026-11-01");
        assert!(warns.is_empty(), "{warns:?}");
        let eight = root.join("eight.md");
        put(
            &eight,
            "| Abelard Peter | — | 阿伯拉尔 | 法国 | 1079–1142 | y | 依据 | 2026-11-02 |\n",
        );
        let persons = parse_person(&eight).unwrap();
        assert_eq!(persons.len(), 1);
        assert_eq!(persons[0].term, "Abelard Peter");
        assert_eq!(persons[0].nation.as_deref(), Some("法国"));
        assert_eq!(persons[0].years.as_deref(), Some("1079–1142"));
        assert_eq!(persons[0].first, "y");
        assert_eq!(persons[0].basis, "依据");
        assert_eq!(persons[0].line, 1);
        let missing = root.join("missing.md");
        put(&missing, "| k | — | 译 | x |  | 2026-11-03 |\n");
        let (_rows, warns) = parse_registry(&missing).unwrap();
        assert_eq!(warns.len(), 1);
        assert!(warns[0].contains("缺依据列"), "{warns:?}");
        let header = root.join("header.md");
        put(&header, "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n");
        let (rows, warns) = parse_registry(&header).unwrap();
        assert!(rows.is_empty());
        assert!(warns.is_empty());
        // 2026-12-29 回归：登记键恰为表头词（`term`／词项）时，必须仍计入登记行。
        // 原判据只查首格是否 HEADER_WORDS，会把该行当表头静默丢弃
        // （现象：registry_rows 11,209 而 terms.tbx 11,210，差恰为 1）。
        let term_key = root.join("term-key.md");
        put(
            &term_key,
            "| term | — | 词项 | 首现（william-jevons） | 学界通行（逻辑学标准译名） | 2026-11-07 |\n",
        );
        let (rows, warns) = parse_registry(&term_key).unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].term, "term");
        assert_eq!(rows[0].trans, "词项");
        assert!(warns.is_empty(), "{warns:?}");
        // 同形的六列真表头仍必须被丢弃（首格为 `键`，其余各格为表头词）。
        assert!(!is_data_row(&[
            "键".to_string(),
            "原文".to_string(),
            "译法".to_string()
        ]));
        // 其余表头词作键时也要计入（覆盖 HEADER_WORDS 全表口径）。
        for w in ["原文", "译法", "人名", "文献", "条目"] {
            let p = root.join(format!("hdrkey-{w}.md"));
            put(&p, &format!("| {w} | — | 译形 | s | 依据 | 2026-11-07 |\n"));
            let (rows, _) = parse_registry(&p).unwrap();
            assert_eq!(rows.len(), 1, "表头词作键必须计入：{w}");
        }
        let doc = root.join("doc.md");
        put(
            &doc,
            "# 术语表\n\n| k1 | — | 译一 | s1 | 依据 | 2026-11-04 |\n| k2 | — | 译二 | s2 | 依据 | 2026-11-05 |\n",
        );
        let (rows, _) = parse_registry(&doc).unwrap();
        assert_eq!(
            rows.iter().map(|r| r.term.as_str()).collect::<Vec<_>>(),
            vec!["k1", "k2"]
        );
        let fenced = root.join("fenced.md");
        put(
            &fenced,
            "# 人名表\n\n| 真行 | — | 真译 | 德国 | 1900–1980 | s1 | 依据 | 2026-12-29 |\n\n## 登记格式说明\n\n```\n| 真行 | — | 真译 | 德国 | 1900–1980 | s9 | 示例 | 2026-11-10 |\n```\n",
        );
        // 围栏内示例行不是登记行：不得与真行构成“重复行”硬错误（2026-12-29 修正）。
        let (rows, warns) = parse_registry(&fenced).unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(warns.is_empty(), "{warns:?}");
        let (hard, _) = check_registry_self(&rows);
        assert!(hard.is_empty(), "{hard:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn person_table_exempt_from_orig_warning() {
        let repo = repo_root();
        let env = run(
            &repo,
            Some(&fix("registry.md")),
            Some(&fix("persons_orig.md")),
            &[],
            None,
        );
        assert_eq!(env.data["person_rows"], 2);
        let orig = env.data["orig_missing"].as_array().cloned().unwrap_or_default();
        assert!(
            orig.iter().all(|e| e["table"] != "人名表"),
            "人名表不应计入缺原文：{orig:?}"
        );
    }

    #[test]
    fn editorial_paren_whitelist_ignores_width() {
        let rows = vec![
            row("anarchy(国际关系)", "—", "无政府状态", "2026-01-01", 1),
            row("anarchy（国际关系）", "—", "无政府状态", "2026-01-01", 2),
        ];
        assert!(orig_missing(&rows).is_empty());
    }

    #[test]
    fn slug_fixture_gate_is_hard() {
        let repo = repo_root();
        let env = run(&repo, Some(&fix("registry_slug.md")), None, &[], None);
        let hard = joined(&env.data, "hard");
        assert!(hard.contains("译法列混入词条 slug：deductive system"), "{hard}");
        assert!(!hard.contains("译法列混入词条 slug：modus ponens"), "{hard}");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
    }

    #[test]
    fn injected_mode_writes_no_reports() {
        let repo = repo_root();
        let root = temp_root("injected-nowrite");
        std::fs::copy(repo.join(FIX).join("registry5.md"), root.join("reg.md")).unwrap();
        let env = run(&root, Some("reg.md"), None, &[], None);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert!(!root.join("specs").exists(), "注入模式不得写报告清单");
    }

    fn ledger_root(tag: &str) -> std::path::PathBuf {
        let root = temp_root(tag);
        std::fs::copy(repo_root().join(FIX).join("ledger_registry.md"), root.join("reg.md")).unwrap();
        put(
            &root.join("demo.md"),
            "# 演示\n\n本段只写平均二字，不含其他登记译法。\n",
        );
        root
    }

    fn run_ledger(root: &Path) -> Envelope {
        let docs = vec!["demo.md".to_string()];
        run_opts(
            root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &docs,
                ledger: Some("ledger.json"),
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some("missing-std.json.gz"),
            },
        )
    }

    #[test]
    fn ledger_written_with_facts_and_blank_judgement() {
        let root = ledger_root("ledger");
        let env = run_ledger(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        let data: Value = serde_json::from_str(&std::fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
        assert_eq!(data["schema"], LEDGER_SCHEMA);
        let rows = data["rows"].as_array().cloned().unwrap_or_default();
        assert_eq!(rows.len(), 3);
        let by_term = |t: &str| rows.iter().find(|r| r["term"] == t).cloned().unwrap();
        assert_eq!(by_term("modus ponens")["status"], "missing");
        assert_eq!(by_term("nohit-term")["status"], "missing");
        assert_eq!(by_term("isonomia")["status"], "ripple");
        for r in &rows {
            for key in ["d_class", "exit", "evidence", "source", "reviewer"] {
                assert_eq!(r[key], "", "判读字段应留空：{key}");
            }
            assert!(r["variants"].is_array());
        }
        assert!(env.data["ledger"].as_str().unwrap_or("").contains("ledger.json"));
        fs_cleanup(&root);
    }

    #[test]
    fn ledger_requires_docs_mode() {
        let root = ledger_root("ledger-usage");
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: Some("ledger.json"),
                pair_index: None,
                std_index: None,
            },
        );
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(
            error_text(&env).contains("仅在 --docs 模式可用"),
            "{}",
            error_text(&env)
        );
        fs_cleanup(&root);
    }

    #[test]
    fn ledger_write_failure_is_data_error_not_silent_ok() {
        let root = ledger_root("ledger-fail");
        // 台账父路径被普通文件占据：原子写无法建目录，须显式报错而非静默留空。
        put(&root.join("blocker"), "x\n");
        let docs = vec!["demo.md".to_string()];
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &docs,
                ledger: Some("blocker/ledger.json"),
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some("missing-std.json.gz"),
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{}", error_text(&env));
        assert!(
            env.errors.iter().any(|e| e.code == "E_TERMS_LEDGER"),
            "{:?}",
            env.errors
        );
        assert!(error_text(&env).contains("写台账失败"), "{}", error_text(&env));
        assert!(!root.join("blocker/ledger.json").exists());
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_rejects_unfilled_rows() {
        let root = ledger_root("ledger-check");
        assert_eq!(run_ledger(&root).exit_code, EXIT_OK);
        let env = check_ledger(&root, "ledger.json");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let text = error_text(&env);
        assert!(text.contains("d_class 须为"), "{text}");
        assert!(text.contains("exit 须为"), "{text}");
        assert!(text.contains("缺 evidence"), "{text}");
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_accepts_closed_ledger() {
        let root = ledger_root("ledger-closed");
        assert_eq!(run_ledger(&root).exit_code, EXIT_OK);
        let mut data: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
        for r in data["rows"].as_array_mut().unwrap() {
            r["d_class"] = json!("D2");
            r["exit"] = json!("fix");
            r["evidence"] = json!("回源核对：该概念未出现，按 D2 记不适用");
        }
        put(&root.join("ledger.json"), &serde_json::to_string(&data).unwrap());
        let env = check_ledger(&root, "ledger.json");
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert_eq!(env.data["violations"], 0);
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_requires_source_and_reviewer() {
        let root = ledger_root("ledger-source");
        assert_eq!(run_ledger(&root).exit_code, EXIT_OK);
        let mut data: Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
        {
            let rows = data["rows"].as_array_mut().unwrap();
            rows[0]["d_class"] = json!("D4");
            rows[0]["exit"] = json!("register");
            rows[0]["evidence"] = json!("新分行登记");
            rows[1]["d_class"] = json!("D1");
            rows[1]["exit"] = json!("exempt");
            rows[1]["evidence"] = json!("登记错，保留英文");
        }
        put(&root.join("ledger.json"), &serde_json::to_string(&data).unwrap());
        let text = error_text(&check_ledger(&root, "ledger.json"));
        assert!(text.contains("D3–D5 须填 source"), "{text}");
        assert!(text.contains("豁免须填 reviewer"), "{text}");
        fs_cleanup(&root);
    }

    #[test]
    fn check_ledger_unreadable_file() {
        let root = temp_root("ledger-missing");
        let env = check_ledger(&root, "nope.json");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(error_text(&env).contains("台账不可读"), "{}", error_text(&env));
        fs_cleanup(&root);
    }

    #[test]
    fn letter_prefix_firstseen_not_matched_by_suffix() {
        let root = temp_root("letter-prefix");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n## 术语\n\n| 原文 | 译法 | 首现 | 裁定日期 |\n\
             | ---- | ---- | ---- | -------- |\n\
             | scholemterm | 绝不会出现的译法 | s/scholem 首译 | 2026-11-15 |\n",
        );
        put(&root.join("as.md"), "# 任意\n\n正文不含该译法。\n");
        let docs = vec!["as.md".to_string()];
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &docs,
                ledger: None,
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some("missing-std.json.gz"),
            },
        );
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert_eq!(env.data["misses"], 0, "单字母字头不得以 endswith('s.md') 误配");
        fs_cleanup(&root);
    }

    fn save_test_index(root: &Path, name: &str, records: &[Value]) -> String {
        let cache = root.join("cache");
        for (i, rec) in records.iter().enumerate() {
            put(&cache.join(format!("k{i}.json")), &json!({"hits": [rec]}).to_string());
        }
        let mut files: Vec<std::path::PathBuf> =
            std::fs::read_dir(&cache).unwrap().flatten().map(|e| e.path()).collect();
        files.sort();
        let index = crate::term_pairing::build_index(&files, None);
        crate::term_pairing::save_index(&index, &root.join(name)).unwrap();
        name.to_string()
    }

    #[test]
    fn pair_gate_matched_unmatched_negative() {
        let root = temp_root("pairgate");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | halting problem | — | 停机问题 | test | 审定名词库（termonline-all，凭证 2026-11-23） | 2026-11-23 |\n\
             | knowing how | — | 知道如何 | test | 审定名词库（termonline-all，凭证 2026-11-23） | 2026-11-23 |\n\
             | negative case | — | 反证形 | test | 审定库无对口条目（2026-11-26 界面复核：未审定） | 2026-11-26 |\n",
        );
        let pair = save_test_index(
            &root,
            "pair.json.gz",
            &[json!({"standard": "自然辩证法名词", "cn": "停机问题", "en": "halting problem", "code": "03.662"})],
        );
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: None,
                pair_index: Some(&pair),
                std_index: Some("missing-std.json.gz"),
            },
        );
        let w = joined(&env.data, "warnings");
        assert!(w.contains("审定引用无配对（告警）: knowing how"), "{w}");
        assert!(!w.contains("halting problem"), "{w}");
        assert!(!w.contains("negative case"), "{w}");
        assert_eq!(env.exit_code, EXIT_OK, "配对告警不得升为硬错误");
        fs_cleanup(&root);
    }

    #[test]
    fn std_pair_gate_matched_unmatched_negative() {
        let root = temp_root("stdgate");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | scada system | — | 数据采集系统 | test | 知网系查证在案（termonline-standard GB 标准库凭证 2026-10-28） | 2026-10-28 |\n\
             | noise term | — | 噪声项 | test | 知网系查证在案（termonline-standard GB 标准库凭证 2026-10-28） | 2026-10-28 |\n\
             | negative std | — | 反证标 | test | 知网系查证无收录（GB 标准库凭证在案 2026-10-28） | 2026-10-28 |\n",
        );
        let std = save_test_index(
            &root,
            "std.json.gz",
            &[
                json!({"standard": "国家标准 工业自动化 术语", "cn": "数据采集系统", "en": "SCADA system", "code": "GB/T 1"}),
            ],
        );
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: None,
                pair_index: Some("missing-pair.json.gz"),
                std_index: Some(&std),
            },
        );
        let w = joined(&env.data, "warnings");
        assert!(w.contains("标准库引用无配对（告警）: noise term"), "{w}");
        assert!(!w.contains("scada system"), "{w}");
        assert!(!w.contains("negative std"), "{w}");
        assert_eq!(env.exit_code, EXIT_OK);
        fs_cleanup(&root);
    }

    #[test]
    fn lib_honesty_gate_warns_mislabel_only() {
        let root = temp_root("libgate");
        put(
            &root.join("reg.md"),
            "# 测试登记册\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n\
             | --- | --- | --- | --- | --- | --- |\n\
             | abnormality | — | 异常 | test | 审定作“畸形”（解剖与组织胚胎学名词） | 2026-11-26 |\n\
             | hermeneutics | — | 诠释学 | test | 审定作“诠释学”（自然辩证法名词） | 2026-11-26 |\n",
        );
        let pair = save_test_index(
            &root,
            "pair.json.gz",
            &[
                json!({"standard": "海峡两岸解剖与组织胚胎学名词", "cn": "畸形", "en": "malformation", "code": ""}),
                json!({"standard": "自然辩证法名词", "cn": "诠释学", "en": "hermeneutics", "code": "03.001"}),
            ],
        );
        let env = run_opts(
            &root,
            &Options {
                registry: Some("reg.md"),
                registry2: None,
                docs: &[],
                ledger: None,
                pair_index: Some(&pair),
                std_index: Some("missing-std.json.gz"),
            },
        );
        let w = joined(&env.data, "warnings");
        assert!(w.contains("引证库名失实（告警）: abnormality"), "{w}");
        assert!(!w.contains("hermeneutics："), "库名如实不得误报：{w}");
        assert_eq!(env.exit_code, EXIT_OK);
        fs_cleanup(&root);
    }

    fn person_row(
        term: &str,
        nation: Option<&str>,
        years: Option<&str>,
        first: &str,
        basis: &str,
        line: usize,
    ) -> PersonRow {
        PersonRow {
            term: term.to_string(),
            nation: nation.map(str::to_string),
            years: years.map(str::to_string),
            first: first.to_string(),
            basis: basis.to_string(),
            line,
        }
    }

    fn html_root(tag: &str) -> std::path::PathBuf {
        let root = temp_root(tag);
        std::fs::create_dir_all(root.join("html/croce")).unwrap();
        root
    }

    #[test]
    fn person_dangling_slug_and_path_forms() {
        let root = html_root("person-dangling");
        let rows = vec![person_row("X", Some("—"), Some("—"), "no-such-entry-xyz", "b", 1)];
        let (bad, informal) = person_dangling_first(&root, &rows);
        assert_eq!(
            bad,
            vec![("X".to_string(), "no-such-entry-xyz".to_string(), 1, String::new())]
        );
        assert!(informal.is_empty());
        let rows = vec![person_row("A", Some("—"), Some("—"), "c/croce", "b", 5)];
        let (bad, informal) = person_dangling_first(&root, &rows);
        assert!(bad.is_empty());
        assert_eq!(
            informal,
            vec![("A".to_string(), "c/croce".to_string(), 5, "croce".to_string())]
        );
        fs_cleanup(&root);
    }

    #[test]
    fn person_dangling_prose_and_uppercase_skipped() {
        let root = html_root("person-prose");
        let rows = vec![
            person_row("Y", Some("—"), Some("—"), "语料回收（全目录）", "b", 2),
            person_row("Z", Some("—"), Some("—"), "—", "b", 3),
            person_row("W", Some("—"), Some("—"), "SUMMARY 定名（b/croce.md）", "b", 4),
            person_row("D", Some("—"), Some("—"), "SUMMARY", "b", 8),
        ];
        assert_eq!(person_dangling_first(&root, &rows), (Vec::new(), Vec::new()));
        fs_cleanup(&root);
    }

    #[test]
    fn person_dangling_letter_path_unknown_and_semicolon_list() {
        let root = html_root("person-path");
        let rows = vec![person_row("B", Some("—"), Some("—"), "f/no-such-entry-xyz", "b", 6)];
        let (bad, _) = person_dangling_first(&root, &rows);
        assert_eq!(
            bad,
            vec![(
                "B".to_string(),
                "f/no-such-entry-xyz".to_string(),
                6,
                "no-such-entry-xyz".to_string()
            )]
        );
        let rows = vec![person_row(
            "C",
            Some("—"),
            Some("—"),
            "c/croce；语料回收（全目录）",
            "b",
            7,
        )];
        let (bad, informal) = person_dangling_first(&root, &rows);
        assert!(bad.is_empty());
        assert_eq!(
            informal,
            vec![("C".to_string(), "c/croce".to_string(), 7, "croce".to_string())]
        );
        fs_cleanup(&root);
    }

    fn term_row(fs: &str) -> Row {
        Row {
            term: "t".to_string(),
            orig: Some("t".to_string()),
            trans: "t".to_string(),
            first: fs.to_string(),
            basis: "b".to_string(),
            date: "2026-01-01".to_string(),
            line: 1,
        }
    }

    #[test]
    fn term_dangling_bare_and_supplement_forms() {
        let root = html_root("term-dangling");
        put(&root.join("html/geometry-19th/supplement.html"), "<html></html>");
        assert!(term_dangling_first(&root, &[term_row("croce")]).is_empty());
        assert_eq!(
            term_dangling_first(&root, &[term_row("no-such-entry-xyz")]),
            vec![("t".to_string(), "no-such-entry-xyz".to_string(), 1)]
        );
        assert!(term_dangling_first(&root, &[term_row("geometry-19th.supplement")]).is_empty());
        assert_eq!(
            term_dangling_first(&root, &[term_row("no-such-entry-xyz.supplement")]),
            vec![("t".to_string(), "no-such-entry-xyz.supplement".to_string(), 1)]
        );
        fs_cleanup(&root);
    }

    #[test]
    fn term_dangling_paren_and_prose() {
        let root = html_root("term-paren");
        assert_eq!(
            term_dangling_first(&root, &[term_row("首现（no-such-entry-xyz）")]),
            vec![("t".to_string(), "no-such-entry-xyz".to_string(), 1)]
        );
        assert!(term_dangling_first(&root, &[term_row("语料回收（全目录）")]).is_empty());
        assert!(term_dangling_first(&root, &[term_row("SUMMARY 定名（b/croce.md）")]).is_empty());
        fs_cleanup(&root);
    }

    #[test]
    fn report_write_creates_overwrites_and_leaves_no_tmp() {
        let root = temp_root("report-write");
        let path = root.join("sub/report.txt");
        write_report(&path, &["a".to_string(), "b".to_string()]).expect("write");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "a\nb\n");
        write_report(&path, &["new".to_string()]).expect("write");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new\n");
        let leftovers: Vec<String> = std::fs::read_dir(root.join("sub"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        fs_cleanup(&root);
    }

    #[test]
    fn atomic_write_surfaces_parent_error_instead_of_silent_return() {
        let root = temp_root("atomic-fail");
        put(&root.join("blocker"), "x\n");
        let err = atomic_write(&root.join("blocker/report.txt"), "body\n").expect_err("父路径是文件应报错");
        assert!(err.contains("建") || err.contains("blocker"), "{err}");
        write_report(&root.join("blocker/report.txt"), &["a".to_string()]).expect_err("写报告应传播错误");
        fs_cleanup(&root);
    }

    #[test]
    fn write_reports_failure_surfaces_error() {
        let root = temp_root("report-fail");
        put(
            &root.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n|---|---|---|---|---|---|\n| 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n",
        );
        put(
            &root.join("zh/ren-ming-biao.md"),
            "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n|---|---|---|---|---|---|---|---|\n| Abelard | — | 阿伯拉尔 | 法国 | 1079–1142 | aa/aa.md | 学界通行汉译 | 2026-01-01 |\n",
        );
        // specs 落点是普通文件 → 报告目录无法建立，写盘必须显式报错而非静默成功。
        put(&root.join("specs"), "blocker\n");
        let report = Report {
            registry_rows: 0,
            person_rows: 0,
            parse_warnings: Vec::new(),
            hard: Vec::new(),
            warnings: Vec::new(),
            orig_missing: Vec::new(),
            dangling: Vec::new(),
            exit: 0,
        };
        let err = write_all_reports(&root, &report, &[], &[], &[], false, false, None).unwrap_err();
        assert!(!err.is_empty(), "写报告失败必须返回非空错误");
        // 默认路径只读：即使 specs 不是目录也照常跑完检查而不写盘。
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        assert_eq!(std::fs::read_to_string(root.join("specs")).unwrap(), "blocker\n");
        fs_cleanup(&root);
    }

    #[test]
    fn default_run_is_read_only_and_leaves_tracked_reports_intact() {
        let root = temp_root("default-ro");
        put(
            &root.join("zh/shu-yu-biao.md"),
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n|---|---|---|---|---|---|\n| 甲 | alpha | 甲 | aa/aa.md | 审定 | 2026-01-01 |\n",
        );
        put(
            &root.join("zh/ren-ming-biao.md"),
            "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n|---|---|---|---|---|---|---|---|\n| Abelard | — | 阿伯拉尔 | 法国 | 1079–1142 | aa/aa.md | 学界通行汉译 | 2026-01-01 |\n",
        );
        let sentinels = [
            TERM_PATHS.pair_report,
            TERM_PATHS.std_pair_report,
            TERM_PATHS.lib_report,
            TERM_PATHS.orig_report,
            TERM_PATHS.term_first_report,
            TERM_PATHS.person_report,
            TERM_PATHS.person_first_report,
            TERM_PATHS.person_terminal_index,
        ];
        for p in sentinels {
            put(&root.join(p), "sentinel-keep\n");
        }
        let env = run(&root, None, None, &[], None);
        assert_eq!(env.exit_code, EXIT_OK, "{}", error_text(&env));
        for p in sentinels {
            assert_eq!(
                std::fs::read_to_string(root.join(p)).unwrap(),
                "sentinel-keep\n",
                "默认运行不得改写报告 {p}"
            );
        }
        fs_cleanup(&root);
    }

    #[test]
    fn write_reports_env_flag_only_accepts_one() {
        assert!(write_reports_flag_value(Some("1")));
        assert!(write_reports_flag_value(Some(" 1 ")));
        assert!(!write_reports_flag_value(Some("true")));
        assert!(!write_reports_flag_value(Some("0")));
        assert!(!write_reports_flag_value(None));
    }

    #[test]
    fn report_paths_are_centralized_and_resolve_in_repo() {
        let paths = [
            TERM_PATHS.pair_report,
            TERM_PATHS.std_pair_report,
            TERM_PATHS.lib_report,
            TERM_PATHS.orig_report,
            TERM_PATHS.term_first_report,
            TERM_PATHS.person_report,
            TERM_PATHS.person_first_report,
            TERM_PATHS.person_terminal_index,
            TERM_PATHS.person_results_dir,
        ];
        for p in paths {
            assert!(p.starts_with("specs/"), "{p}");
            assert!(!p.contains(".."), "{p}");
        }
        let unique: HashSet<&str> = paths.into_iter().collect();
        assert_eq!(unique.len(), paths.len(), "报告路径不得重复登记");
        let root = repo_root();
        for p in paths {
            assert!(root.join(p).exists(), "报告路径落点缺失：{p}");
        }
    }

    #[test]
    fn parse_person_reads_nation_and_years() {
        let rows = parse_person(&repo_root().join(FIX).join("persons_orig.md")).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].nation.as_deref(), Some("中亚／伊斯兰哲学"));
        assert_eq!(rows[0].years.as_deref(), Some("c. 872–950"));
        assert_eq!(rows[0].first, "al-farabi");
        assert_eq!(rows[1].term, "Ibn Sīnā");
    }

    fn terminal_rows() -> Vec<PersonRow> {
        vec![
            person_row("Filled", Some("德国"), Some("1900–1990"), "首现", "凭证", 1),
            person_row(
                "SoftTerminal",
                Some("—"),
                Some("—"),
                "首现",
                "查无权威源，留空并登记",
                2,
            ),
            person_row("Pending", Some("—"), Some("—"), "首现", "留白待考", 3),
            person_row("HardTerminal", Some("—"), Some("—"), "首现", "终态：013 B 档", 4),
            person_row("HalfMissing", Some("法国"), Some("—"), "首现", "凭证", 5),
            person_row("BlankTerminal", Some("—"), Some("—"), "首现", "生卒留白（生年无考）", 6),
            person_row("LedgerOnly", Some("—"), Some("—"), "首现", "凭证", 7),
        ]
    }

    #[test]
    fn person_terminal_pending_kept_and_stats_split() {
        let rows = terminal_rows();
        let lacks = person_lack(&rows, &HashMap::new());
        let missing: Vec<&str> = lacks.iter().filter(|l| !l.terminal).map(|l| l.term.as_str()).collect();
        assert_eq!(missing, vec!["Pending", "HalfMissing", "LedgerOnly"]);
        let (total, by) = person_stats(&lacks);
        assert_eq!(total, 3);
        assert_eq!(by.get("basis"), Some(&3));
    }

    #[test]
    fn person_terminal_nosource_ledger_exempts_but_pending_wins() {
        let root = temp_root("person-nosource");
        let path = root.join("per-line.jsonl");
        put(
            &path,
            "{\"key\": \"LedgerOnly\", \"v\": \"NOSOURCE\"}\n{\"key\": \"Pending\", \"v\": \"NOSOURCE\"}\n",
        );
        let keys = load_terminal_keys(&[(path, LedgerKind::PerLine)]);
        let lacks = person_lack(&terminal_rows(), &keys);
        let missing: Vec<&str> = lacks.iter().filter(|l| !l.terminal).map(|l| l.term.as_str()).collect();
        assert_eq!(missing, vec!["Pending", "HalfMissing"]);
        fs_cleanup(&root);
    }

    #[test]
    fn person_terminal_gnd_none_and_reject_ledgers() {
        let root = temp_root("person-gnd");
        let tri = root.join("triage.tsv");
        put(&tri, "键\tverdict\t理由\t候选\nLedgerOnly\tnone\t查无\t-\n");
        let dec = root.join("decisions.tsv");
        put(
            &dec,
            "键\t候选名\t生卒\t出生地\t职业\tGND\t判定\t理由\nHalfMissing\t某某\t\t\t\t\t同名驳回\t同名异人\n",
        );
        let keys = load_terminal_keys(&[(tri, LedgerKind::Triage), (dec, LedgerKind::Decisions)]);
        let lacks = person_lack(&terminal_rows(), &keys);
        let missing: Vec<&str> = lacks.iter().filter(|l| !l.terminal).map(|l| l.term.as_str()).collect();
        assert_eq!(missing, vec!["Pending"]);
        fs_cleanup(&root);
    }

    #[test]
    fn person_terminal_index_written() {
        let root = temp_root("person-index");
        let (missing, terminal) =
            write_person_reports(&root, &terminal_rows(), &HashMap::new()).expect("write reports");
        assert_eq!((missing, terminal), (3, 3));
        let text = std::fs::read_to_string(root.join(TERM_PATHS.person_terminal_index)).unwrap();
        assert!(text.contains("SoftTerminal"));
        assert!(text.contains("BlankTerminal"));
        assert!(text.contains("basis"));
        assert!(!text.contains("Pending"));
        let report = std::fs::read_to_string(root.join(TERM_PATHS.person_report)).unwrap();
        assert!(report.contains("汇总\t3\t人名缺籍属/生卒（已判终态 3 条未计入）"));
        fs_cleanup(&root);
    }

    #[test]
    fn latest_ledger_picks_latest_by_date_suffix() {
        let root = temp_root("latest-ledger");
        let dir = root.join(TERM_PATHS.person_results_dir);
        for name in [
            "gnd-triage-2026-11-26.tsv",
            "gnd-triage-2026-12-03.tsv",
            "gnd-triage-2026-11-30.tsv",
        ] {
            put(&dir.join(name), "x\n");
        }
        let latest = latest_ledger(&root, TERM_PATHS.person_results_dir, "gnd-triage-", ".tsv").unwrap();
        assert_eq!(
            latest.file_name().unwrap().to_string_lossy(),
            "gnd-triage-2026-12-03.tsv"
        );
        let empty = temp_root("latest-empty");
        assert!(latest_ledger(&empty, TERM_PATHS.person_results_dir, "gnd-triage-", ".tsv").is_none());
        fs_cleanup(&root);
        fs_cleanup(&empty);
    }
}
