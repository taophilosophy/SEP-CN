//! 术语概念层校验（自 `tools/check_term_concepts.py` 迁移，ADR-0084 D5=B）。
//!
//! 指称层默认读 `baseline/termbase/terms.tbx`（保留 `--registry` 兼容 MD 视图）；
//! 裁定日期 ≥ since 的键，必须在 `baseline/term-concepts.md` 有定义与学科域都非空的概念行。

use crate::{EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

const REG: &str = "zh/shu-yu-biao.md";
const REG_TBX: &str = "baseline/termbase/terms.tbx";
const CON: &str = "baseline/term-concepts.md";

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());

fn rows(path: &Path) -> Result<Vec<BTreeMap<String, String>>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    let mut out = Vec::new();
    let mut header: Option<Vec<String>> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<String> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        let Some(h) = header.as_ref() else {
            if cells.len() < 2 || cells.iter().any(|c| c.trim().is_empty()) {
                return Err(format!("{}：表头为空或列数不足（拒绝畸形表头假绿）", path.display()));
            }
            let mut uniq = BTreeSet::new();
            for c in &cells {
                if !uniq.insert(c.clone()) {
                    return Err(format!("{}：表头列名重复：{c}", path.display()));
                }
            }
            header = Some(cells);
            continue;
        };
        let joined: String = cells.concat();
        if joined.chars().all(|c| matches!(c, '-' | ':' | ' ')) {
            continue;
        }
        // 跳过重复表头（登记册内示例表或分节重抄表头），不得当作数据行。
        if cells.len() == h.len() && cells.iter().zip(h.iter()).all(|(a, b)| a == b) {
            continue;
        }
        let mut row = BTreeMap::new();
        for (k, v) in h.iter().zip(cells.iter()) {
            row.insert(k.clone(), v.clone());
        }
        out.push(row);
    }
    Ok(out)
}

fn rows_from_tbx(path: &Path) -> Result<Vec<BTreeMap<String, String>>, String> {
    let parsed = crate::termbase::tbx::parse(path)?;
    if parsed.kind != crate::termbase::tbx::Kind::Terms {
        return Err(format!("{}：期望术语 TBX（profile sep-cn/term）", path.display()));
    }
    Ok(parsed
        .records
        .into_iter()
        .map(|r| {
            let mut row = BTreeMap::new();
            row.insert("键".to_string(), r.key);
            row.insert("裁定日期".to_string(), r.date);
            row
        })
        .collect())
}

fn is_tbx_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("tbx"))
}

fn check(
    reg_rows: &[BTreeMap<String, String>],
    con_rows: &[BTreeMap<String, String>],
    since: &str,
) -> Vec<(String, String)> {
    let con: BTreeSet<String> = con_rows
        .iter()
        .filter(|r| {
            r.get("定义").map(|x| !x.trim().is_empty()).unwrap_or(false)
                && r.get("学科域").map(|x| !x.trim().is_empty()).unwrap_or(false)
        })
        .filter_map(|r| r.get("键").map(|x| x.trim().to_string()))
        .collect();
    let mut missing = Vec::new();
    for (idx, r) in reg_rows.iter().enumerate() {
        let key = r.get("键").map(|x| x.trim()).unwrap_or("");
        let date = r.get("裁定日期").map(|x| x.trim()).unwrap_or("");
        if key.is_empty() {
            missing.push((format!("<第 {} 行>", idx + 1), "缺键列".to_string()));
            continue;
        }
        if !DATE_RE.is_match(date) {
            missing.push((key.to_string(), format!("裁定日期非法：{date:?}")));
            continue;
        }
        if date < since {
            continue;
        }
        if !con.contains(key) {
            missing.push((key.to_string(), date.to_string()));
        }
    }
    missing
}

fn resolve(root: &Path, rel: &str) -> PathBuf {
    if Path::new(rel).is_absolute() {
        PathBuf::from(rel)
    } else {
        root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR))
    }
}

pub fn run(root: &Path, registry: Option<&str>, concepts: Option<&str>, since: &str, strict: bool) -> Envelope {
    let reg = match registry {
        Some(rel) => resolve(root, rel),
        None => {
            let tbx = resolve(root, REG_TBX);
            if tbx.exists() { tbx } else { resolve(root, REG) }
        }
    };
    let con = resolve(root, concepts.unwrap_or(CON));
    for p in [&reg, &con] {
        if !p.exists() {
            return Envelope::new("check.term-concepts", EXIT_INPUT_MISSING).with_errors(vec![
                crate::Diagnostic::error("E_INPUT", format!("输入缺失: {}", p.display())),
            ]);
        }
    }
    let reg_rows = match if is_tbx_path(&reg) {
        rows_from_tbx(&reg)
    } else {
        rows(&reg)
    } {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    if reg_rows.is_empty() {
        return err_env(format!("{}：无有效登记行（拒绝空集假绿）", reg.display()));
    }
    let con_rows = match rows(&con) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let missing = check(&reg_rows, &con_rows, since);
    let code = if strict && !missing.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let env = Envelope::new("check.term-concepts", code).with_data(json!({
        "since": since,
        "strict": strict,
        "missing": missing.iter().take(20).map(|(k, d)| json!([k, d])).collect::<Vec<_>>(),
        "missing_count": missing.len(),
    }));
    if !strict && !missing.is_empty() {
        env.with_warnings(vec![crate::Diagnostic::warn(
            "W_TERM_CONCEPTS",
            format!(
                "{} 个新登记键缺概念定义或学科域（非 strict 仅告警；门禁须以 --strict 运行）",
                missing.len()
            ),
        )])
    } else {
        env
    }
}

fn err_env(msg: String) -> Envelope {
    Envelope::new("check.term-concepts", crate::EXIT_DATA_ERROR)
        .with_errors(vec![crate::Diagnostic::error("E_INPUT", msg)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tcon-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    #[test]
    fn rows_parses_table_and_skips_separator() {
        let root = unique("rows");
        write(
            &root,
            "t.md",
            "| 键 | 定义 | 学科域 |\n| --- | --- | --- |\n| 此在 | 定义 | 形而上学 |\n\n正文\n",
        );
        let r = rows(&root.join("t.md")).expect("rows");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].get("键").map(String::as_str), Some("此在"));
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn check_flags_new_keys_missing_definition_or_domain() {
        let reg_rows = vec![
            BTreeMap::from([
                ("键".to_string(), "此在".to_string()),
                ("裁定日期".to_string(), "2026-12-01".to_string()),
            ]),
            BTreeMap::from([
                ("键".to_string(), "旧词".to_string()),
                ("裁定日期".to_string(), "2026-01-01".to_string()),
            ]),
            BTreeMap::from([
                ("键".to_string(), "无日".to_string()),
                ("裁定日期".to_string(), "bad".to_string()),
            ]),
        ];
        let con_rows = vec![
            BTreeMap::from([
                ("键".to_string(), "此在".to_string()),
                ("定义".to_string(), "".to_string()),
                ("学科域".to_string(), "形而上学".to_string()),
            ]),
            BTreeMap::from([
                ("键".to_string(), "旧词".to_string()),
                ("定义".to_string(), "定义".to_string()),
                ("学科域".to_string(), "伦理学".to_string()),
            ]),
        ];
        let missing = check(&reg_rows, &con_rows, "2026-06-01");
        assert_eq!(
            missing,
            vec![
                ("此在".to_string(), "2026-12-01".to_string()),
                ("无日".to_string(), "裁定日期非法：\"bad\"".to_string()),
            ]
        );
        // since 提前到更早：旧词已有概念行，仍缺此在（及非法日期行）
        let missing2 = check(&reg_rows, &con_rows, "2025-01-01");
        assert_eq!(missing2.len(), 2);
    }

    #[test]
    fn run_strict_vs_not_strict_and_missing_files() {
        let root = unique("run");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 裁定日期 |\n| --- | --- |\n| 此在 | 2026-12-01 |\n",
        );
        write(
            &root,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 |\n| --- | --- | --- |\n",
        );
        let loose = run(&root, None, None, "2026-06-01", false);
        assert_eq!(loose.exit_code, EXIT_OK);
        assert_eq!(loose.data["missing_count"], 1);
        let strict = run(&root, None, None, "2026-06-01", true);
        assert_eq!(strict.exit_code, EXIT_VIOLATION);
        let missing = run(&root, Some("no/such.md"), None, "2026-06-01", true);
        assert_eq!(missing.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn default_registry_prefers_tbx_over_md_view() {
        let root = unique("tbx-default");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 裁定日期 |\n| --- | --- |\n| 旧视图键 | 2026-12-01 |\n",
        );
        write(
            &root,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 |\n| --- | --- | --- |\n",
        );
        let mut rec = crate::termbase::tbx::Record::base(crate::termbase::tbx::Kind::Terms, "此在", "Dasein", "此在");
        rec.date = "2026-12-01".into();
        rec.source_ref = "ADR".into();
        let recs = vec![rec];
        let counts = crate::termbase::tbx::counts(&recs);
        write(
            &root,
            "baseline/termbase/terms.tbx",
            &crate::termbase::tbx::serialize(crate::termbase::tbx::Kind::Terms, &recs, &counts),
        );
        let env = run(&root, None, None, "2026-06-01", false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["missing_count"], 1);
        assert_eq!(env.data["missing"][0][0], "此在");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn non_strict_reports_missing_as_explicit_warning() {
        let root = unique("warn");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 裁定日期 |\n| --- | --- |\n| 此在 | 2026-12-01 |\n",
        );
        write(
            &root,
            "baseline/term-concepts.md",
            "| 键 | 定义 | 学科域 |\n| --- | --- | --- |\n",
        );
        let loose = run(&root, None, None, "2026-06-01", false);
        assert_eq!(loose.exit_code, EXIT_OK);
        assert_eq!(loose.data["missing_count"], 1);
        assert!(
            loose.warnings.iter().any(|w| w.code == "W_TERM_CONCEPTS"),
            "非 strict 不得静默放过缺失项：{:?}",
            loose.warnings
        );
        let strict = run(&root, None, None, "2026-06-01", true);
        assert_eq!(strict.exit_code, EXIT_VIOLATION);
        assert!(strict.warnings.is_empty(), "{:?}", strict.warnings);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
