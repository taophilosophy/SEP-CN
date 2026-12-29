//! 术语落册统一流水线（自 `tools/term_flow.py` 迁移，T036／specs/008）。
//!
//! rowspec 清单驱动：登记册（术语=锚点后插，人名=二分）→ 池 publish → 自检计数。
//! 键已存在自动跳过；锚点缺失即报错不写盘（杜绝半成品）。

use super::fold::norm_key;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Python `str.strip("《》")` 等价：两端剥书名号。
fn trim_book(s: &str) -> &str {
    s.trim_matches(['《', '》'])
}

fn get_str<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

fn split_row(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|c| c.trim().to_string())
        .collect()
}

/// 写册前引号归一（rules/02 第 11 条）：直角引号一律改弯引号。
fn quote_norm(text: &str) -> String {
    text.replace('「', "“")
        .replace('」', "”")
        .replace('『', "‘")
        .replace('』', "’")
}

fn key_of(line: &str) -> String {
    let cell = line.trim().trim_matches('|').split('|').next().unwrap_or("").trim();
    norm_key(cell)
}

fn build_row(spec: &Value, top_date: &str) -> String {
    let en = get_str(spec, "en");
    let zh = get_str(spec, "zh");
    let table = spec.get("table").and_then(Value::as_str).unwrap_or("term");
    let date = spec.get("date").and_then(Value::as_str).unwrap_or(top_date);
    let basis = match spec.get("basis").and_then(Value::as_str) {
        Some(b) if !b.is_empty() => b.to_string(),
        _ => {
            let note = spec.get("note").and_then(Value::as_str).unwrap_or("学界惯例");
            if note.starts_with("审定") {
                format!("{note}；凭证 {date}")
            } else {
                format!("学界惯例（{note}）；凭证 {date}")
            }
        }
    };
    let basis = quote_norm(&basis);
    let field = |key: &str, fallback: &str| spec.get(key).and_then(Value::as_str).unwrap_or(fallback).to_string();
    if table == "term" {
        // 6 列：键｜原文｜译法｜首现｜依据｜裁定日期
        format!(
            "| {} | {} | {} | {} | {} | {} |",
            quote_norm(en),
            field("orig", "—"),
            quote_norm(zh),
            field("first_seen", "语料回收"),
            basis,
            date
        )
    } else {
        // 8 列：原文｜别名｜译法｜籍属｜生卒｜首现｜依据｜裁定日期
        format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            quote_norm(en),
            field("alias", "—"),
            quote_norm(zh),
            quote_norm(&field("affiliation", "—")),
            field("dates", "—"),
            field("first_seen", "语料回收（全目录）"),
            basis,
            date
        )
    }
}

/// 登记册表头行（`| 键 | … |`／`| 原文 | … |`）：二分插入须跳过。否则任何 ASCII 键
/// 都因「键／原文」码位大于 ASCII 而被插到表头之前（人名登记判例）。
fn is_header_row(line: &str) -> bool {
    let cell = line.trim().trim_matches('|').split('|').next().unwrap_or("").trim();
    matches!(
        cell,
        "键" | "原文" | "人名" | "别名" | "英文" | "术语" | "term" | "Term" | "name"
    )
}

fn bisect_insert(lines: &mut Vec<String>, row: &str) -> Option<usize> {
    let k = key_of(row);
    for (i, ln) in lines.iter().enumerate() {
        if ln.starts_with('|') && !is_header_row(ln) && key_of(ln) > k && !ln.contains("----") {
            lines.insert(i, row.to_string());
            return Some(i);
        }
    }
    None
}

fn anchor_insert(lines: &mut Vec<String>, anchor: &str, row: &str) -> Option<usize> {
    let hit = lines.iter().position(|ln| ln.starts_with(anchor))?;
    lines.insert(hit + 1, row.to_string());
    Some(hit)
}

struct PyCompact;

impl serde_json::ser::Formatter for PyCompact {
    fn begin_array_value<W>(&mut self, writer: &mut W, first: bool) -> std::io::Result<()>
    where
        W: ?Sized + std::io::Write,
    {
        if first { Ok(()) } else { writer.write_all(b", ") }
    }

    fn begin_object_key<W>(&mut self, writer: &mut W, first: bool) -> std::io::Result<()>
    where
        W: ?Sized + std::io::Write,
    {
        if first { Ok(()) } else { writer.write_all(b", ") }
    }

    fn begin_object_value<W>(&mut self, writer: &mut W) -> std::io::Result<()>
    where
        W: ?Sized + std::io::Write,
    {
        writer.write_all(b": ")
    }
}

/// Python `json.dump(..., ensure_ascii=False)` 等价（逗号／冒号后带空格，无缩进）。
fn py_compact(v: &Value) -> String {
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, PyCompact);
    v.serialize(&mut ser).expect("serialize");
    String::from_utf8(buf).expect("utf8")
}

fn read_lines(path: &Path) -> Option<Vec<String>> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.split('\n').map(str::to_string).collect())
}

fn write_atomic(path: &Path, content: &str) -> std::io::Result<()> {
    let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("file");
    let tmp = path.with_file_name(format!(".{file}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, content)?;
    let res = std::fs::rename(&tmp, path);
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

fn rel_display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

pub fn run(root: &Path, spec_path: Option<&str>, dry_run: bool) -> Envelope {
    let Some(spec_path) = spec_path else {
        return Envelope::new("termbase.flow", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT_MISSING", "缺少 --spec <rowspec.json>")]);
    };
    let spec_path = root.join(spec_path);
    let Ok(text) = std::fs::read_to_string(&spec_path) else {
        return Envelope::new("termbase.flow", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("rowspec 缺失: {}", spec_path.display()),
        )]);
    };
    let Ok(spec) = serde_json::from_str::<Value>(&text) else {
        return Envelope::new("termbase.flow", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_DATA_ERROR",
            format!("rowspec 非合法 JSON: {}", spec_path.display()),
        )]);
    };
    let rows = spec.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    let top_date = spec.get("date").and_then(Value::as_str).unwrap_or("").to_string();

    let reg_path: PathBuf = root.join("zh/shu-yu-biao.md");
    let ren_path: PathBuf = root.join("zh/ren-ming-biao.md");
    let pool_path: PathBuf = root.join("tasks/term-pool.json");
    let Some(mut reg) = read_lines(&reg_path) else {
        return Envelope::new("termbase.flow", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("术语登记册缺失: {}", reg_path.display()),
        )]);
    };
    let Some(mut ren) = read_lines(&ren_path) else {
        return Envelope::new("termbase.flow", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("人名登记册缺失: {}", ren_path.display()),
        )]);
    };
    let Ok(pool_text) = std::fs::read_to_string(&pool_path) else {
        return Envelope::new("termbase.flow", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("候选池缺失: {}", pool_path.display()),
        )]);
    };
    let Ok(mut pool) = serde_json::from_str::<Value>(&pool_text) else {
        return Envelope::new("termbase.flow", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_DATA_ERROR",
            format!("候选池非合法 JSON: {}", pool_path.display()),
        )]);
    };

    let mut reg_keys: HashSet<String> = reg
        .iter()
        .filter(|ln| ln.starts_with("| "))
        .map(|ln| key_of(ln))
        .collect();
    let mut ren_keys: HashSet<String> = ren
        .iter()
        .filter(|ln| ln.starts_with("| "))
        .map(|ln| key_of(ln))
        .collect();
    // 中文主形查重：同主形不同英文＝疑似同概念异拼写重复登记，只告警不拦截。
    let mut zh_main: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for ln in &reg {
        if !ln.starts_with("| ") {
            continue;
        }
        let cells = split_row(ln);
        if cells.len() != 6 || cells[2] == "—" || cells[2].is_empty() {
            continue;
        }
        let m = trim_book(cells[2].split('（').next().unwrap_or("")).to_string();
        if !m.is_empty() {
            zh_main.entry(m).or_default().push((cells[0].clone(), cells[2].clone()));
        }
    }
    let mut warnings = Vec::new();
    for sp in &rows {
        if sp.get("table").and_then(Value::as_str).unwrap_or("term") != "term" {
            continue;
        }
        let zh = get_str(sp, "zh");
        let m = trim_book(zh.split('（').next().unwrap_or("")).to_string();
        if m.is_empty() {
            continue;
        }
        let Some(olds_all) = zh_main.get(&m) else { continue };
        let en_n = norm_key(get_str(sp, "en"));
        let old = olds_all
            .iter()
            .find(|(k, _)| !k.split('/').any(|x| norm_key(x) == en_n));
        if let Some((k, z)) = old {
            warnings.push(format!(
                "{}（{} 已有：{}＝{}）",
                get_str(sp, "en"),
                m,
                k,
                z.chars().take(40).collect::<String>()
            ));
        }
    }

    let mut miss: Vec<String> = Vec::new();
    let mut dup = 0usize;
    let mut ok_rows = 0usize;
    let mut skipped: Vec<String> = Vec::new();
    for sp in &rows {
        let row = build_row(sp, &top_date);
        let table = sp.get("table").and_then(Value::as_str).unwrap_or("term");
        let en_key = key_of(&row);
        let (target, keys): (&mut Vec<String>, &mut HashSet<String>) = if table == "term" {
            (&mut reg, &mut reg_keys)
        } else {
            (&mut ren, &mut ren_keys)
        };
        if keys.contains(&en_key) {
            dup += 1;
            skipped.push(get_str(sp, "en").to_string());
            continue;
        }
        let anchor = sp.get("anchor").and_then(Value::as_str).unwrap_or("");
        if table == "term" && !anchor.is_empty() {
            if anchor_insert(target, anchor, &row).is_none() {
                miss.push(format!("{}（锚点 {anchor}）", get_str(sp, "en")));
                continue;
            }
        } else if bisect_insert(target, &row).is_none() {
            miss.push(format!("{}（二分失败）", get_str(sp, "en")));
            continue;
        }
        ok_rows += 1;
    }

    let pk: HashSet<String> = rows.iter().map(|sp| norm_key(get_str(sp, "en"))).collect();
    let mut published = 0usize;
    if let Some(cands) = pool.get_mut("candidates").and_then(Value::as_array_mut) {
        for c in cands {
            // 只转 `new`：`published@`／`superseded:*`／`rejected:*`／`held:*` 一律不动。
            // ADR-0144 决策 2：`superseded` 是「原判被人审推翻」，本步不得把它重置回
            // `published@`（否则留痕档位被覆盖，且本步在重复跑时应保持幂等）。
            if c.get("status").and_then(Value::as_str) == Some("new") && pk.contains(&norm_key(get_str(c, "en"))) {
                c["status"] = Value::String(format!("published@{top_date}"));
                published += 1;
            }
        }
    }

    let wrote = !dry_run && miss.is_empty();
    let mut written: Vec<String> = Vec::new();
    if wrote {
        let writes = [
            (&reg_path, reg.join("\n")),
            (&ren_path, ren.join("\n")),
            (&pool_path, py_compact(&pool)),
        ];
        for (path, content) in writes {
            let rel = rel_display(root, path);
            if let Err(e) = write_atomic(path, &content) {
                return Envelope::new("termbase.flow", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error(
                        "E_WRITE",
                        format!(
                            "写 {} 失败（此前已写：{}）: {e}",
                            rel,
                            if written.is_empty() {
                                "无".to_string()
                            } else {
                                written.join("、")
                            }
                        ),
                    )])
                    .with_data(serde_json::json!({
                        "wrote": false,
                        "written": written,
                        "failed": rel,
                        "error": e.to_string(),
                    }));
            }
            written.push(rel);
        }
    }
    let exit = if miss.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let mut messages = Vec::new();
    if !warnings.is_empty() {
        messages.push(format!(
            "  告警 中文主形已存在（同概念异拼写？）：{}",
            warnings.join("；")
        ));
        messages.push(
            "  提示 同形不同义请在译法加域括注后重跑；同概念请并键（键写 A / B，依据栏记旧键与旧首现），勿两行照登"
                .to_string(),
        );
    }
    messages.push(format!(
        "登记册: 插入 {ok_rows} | 跳过(已存在) {dup}{}",
        if miss.is_empty() {
            String::new()
        } else {
            format!("；锚点缺失: {}", miss.join("; "))
        }
    ));
    messages.push(format!("池: published={published}"));
    let env = Envelope::new("termbase.flow", exit)
        .with_warnings(warnings.into_iter().map(|w| Diagnostic::warn("W_ZH_MAIN", w)).collect())
        .with_data(serde_json::json!({
            "inserted": ok_rows,
            "skipped": dup,
            "skipped_en": skipped,
            "missing": miss,
            "published": published,
            "dry_run": dry_run,
            "wrote": wrote,
            "messages": messages,
            "registry": rel_display(root, &reg_path),
            "registry2": rel_display(root, &ren_path),
            "pool": rel_display(root, &pool_path),
        }));
    if exit == EXIT_VIOLATION {
        env.with_errors(vec![Diagnostic::error(
            "E_ANCHOR_MISSING",
            format!("锚点缺失，未写盘: {}", messages.last().cloned().unwrap_or_default()),
        )])
    } else {
        env
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn build_term_row_quotes_basis() {
        let sp = json!({"en": "A 「x」", "zh": "乙『y』", "table": "term", "note": "依据「引」"});
        assert_eq!(
            build_row(&sp, "2026-12-01"),
            "| A “x” | — | 乙‘y’ | 语料回收 | 学界惯例（依据“引”）；凭证 2026-12-01 | 2026-12-01 |"
        );
    }

    #[test]
    fn build_person_row_defaults_and_date_override() {
        let sp = json!({"en": "P", "zh": "人", "table": "person", "date": "2026-02-03", "note": "n"});
        assert_eq!(
            build_row(&sp, "2026-12-01"),
            "| P | — | 人 | — | — | 语料回收（全目录） | 学界惯例（n）；凭证 2026-02-03 | 2026-02-03 |"
        );
    }

    #[test]
    fn py_compact_matches_json_dump_defaults() {
        let v = json!({"a": 1, "b": [1, 2], "c": "中"});
        assert_eq!(py_compact(&v), "{\"a\": 1, \"b\": [1, 2], \"c\": \"中\"}");
    }

    #[test]
    fn key_of_strips_pipes_and_whitespace() {
        assert_eq!(key_of("|  A  B | x |"), "a b");
        assert_eq!(key_of("| *Italic* | — |"), "italic");
    }

    // ---- 080 补遗：run 流水线端到端 ----

    const REG: &str = "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- |\n| Alpha | — | 甲 | a/demo | ADR | 2026-12-01 |\n| Gamma | — | 丙 | a/demo | ADR | 2026-12-01 |\n";
    const REN: &str = "| 原文 | 别名 | 译法 | 籍属 | 生卒 | 首现 | 依据 | 裁定日期 |\n| ---- | ---- | ---- | ---- | ---- | ---- | ---- | ---- |\n| Abelard | — | 阿伯拉尔 | 法国 | 1079-1142 | a/abelard | ADR | 2026-12-01 |\n| Zed | — | 泽德 | 美国 | 1900-1980 | z/zed | ADR | 2026-12-01 |\n";

    fn flow_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-flow-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("zh")).unwrap();
        std::fs::create_dir_all(root.join("tasks")).unwrap();
        std::fs::write(root.join("zh/shu-yu-biao.md"), REG).unwrap();
        std::fs::write(root.join("zh/ren-ming-biao.md"), REN).unwrap();
        std::fs::write(root.join("tasks/term-pool.json"), json!({"candidates": []}).to_string()).unwrap();
        root
    }

    fn write_spec(root: &Path, name: &str, spec: &Value) -> String {
        let rel = format!("specs/{name}");
        std::fs::create_dir_all(root.join("specs")).unwrap();
        std::fs::write(root.join(&rel), spec.to_string()).unwrap();
        rel
    }

    #[test]
    fn write_failure_returns_data_error_and_lists_written_files() {
        let root = flow_root("writefail");
        let spec = json!({
            "date": "2026-12-15",
            "rows": [{"en": "Beta", "zh": "乙", "anchor": "| Alpha |"}]
        });
        let rel = write_spec(&root, "rows.json", &spec);
        // 用同名目录占住第三份写入的临时文件路径，确定性触发写失败。
        let tmp_dir = root.join(format!("tasks/.term-pool.json.tmp-{}", std::process::id()));
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let env = run(&root, Some(&rel), false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert_eq!(env.data["wrote"], false);
        let written: Vec<&str> = env.data["written"]
            .as_array()
            .expect("written")
            .iter()
            .filter_map(|v| v.as_str())
            .collect();
        assert_eq!(written, vec!["zh/shu-yu-biao.md", "zh/ren-ming-biao.md"]);
        assert_eq!(env.data["failed"], "tasks/term-pool.json");
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_rejects_missing_and_malformed_inputs() {
        let root = flow_root("inputs");
        let env = run(&root, None, false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = run(&root, Some("specs/nope.json"), false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::create_dir_all(root.join("specs")).unwrap();
        std::fs::write(root.join("specs/bad.json"), "not json").unwrap();
        let env = run(&root, Some("specs/bad.json"), false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        let good = write_spec(&root, "ok.json", &json!({"rows": []}));
        // 缺登记册／池
        std::fs::remove_file(root.join("zh/shu-yu-biao.md")).unwrap();
        let env = run(&root, Some(&good), false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::write(root.join("zh/shu-yu-biao.md"), REG).unwrap();
        std::fs::remove_file(root.join("zh/ren-ming-biao.md")).unwrap();
        let env = run(&root, Some(&good), false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::write(root.join("zh/ren-ming-biao.md"), REN).unwrap();
        std::fs::remove_file(root.join("tasks/term-pool.json")).unwrap();
        let env = run(&root, Some(&good), false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        std::fs::write(root.join("tasks/term-pool.json"), "bad").unwrap();
        let env = run(&root, Some(&good), false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_inserts_rows_publishes_pool_and_respects_dry_run() {
        let root = flow_root("insert");
        std::fs::write(
            root.join("tasks/term-pool.json"),
            json!({"candidates": [
                {"en": "Beta", "status": "new"},
                {"en": "Other", "status": "new"},
                {"en": "Beta", "status": "done"}
            ]})
            .to_string(),
        )
        .unwrap();
        let spec = json!({
            "date": "2026-12-15",
            "rows": [
                {"en": "Beta", "zh": "乙", "anchor": "| Alpha |", "first_seen": "b/demo", "basis": "ADR"},
                {"en": "M", "zh": "姆", "table": "person"},
                {"en": "Alpha", "zh": "甲", "anchor": "| Alpha |"}
            ]
        });
        let rel = write_spec(&root, "rows.json", &spec);
        let reg_before = std::fs::read_to_string(root.join("zh/shu-yu-biao.md")).unwrap();
        let ren_before = std::fs::read_to_string(root.join("zh/ren-ming-biao.md")).unwrap();
        // 干跑：不写盘，计数照报
        let env = run(&root, Some(&rel), true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["inserted"], 2);
        assert_eq!(env.data["skipped"], 1);
        assert_eq!(env.data["skipped_en"][0], "Alpha");
        assert_eq!(env.data["published"], 1);
        assert_eq!(env.data["wrote"], false);
        assert_eq!(
            std::fs::read_to_string(root.join("zh/shu-yu-biao.md")).unwrap(),
            reg_before
        );
        assert_eq!(
            std::fs::read_to_string(root.join("zh/ren-ming-biao.md")).unwrap(),
            ren_before
        );
        // 实写
        let env = run(&root, Some(&rel), false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["wrote"], true);
        let reg = std::fs::read_to_string(root.join("zh/shu-yu-biao.md")).unwrap();
        let lines: Vec<&str> = reg.split('\n').collect();
        let alpha = lines.iter().position(|l| l.starts_with("| Alpha |")).unwrap();
        assert!(lines[alpha + 1].starts_with("| Beta |"), "{reg}");
        let ren = std::fs::read_to_string(root.join("zh/ren-ming-biao.md")).unwrap();
        let ren_lines: Vec<&str> = ren.split('\n').collect();
        let m_row = ren_lines.iter().position(|l| l.starts_with("| M |")).unwrap();
        let zed = ren_lines.iter().position(|l| l.starts_with("| Zed |")).unwrap();
        let abelard = ren_lines.iter().position(|l| l.starts_with("| Abelard |")).unwrap();
        let header = ren_lines.iter().position(|l| l.starts_with("| 原文 |")).unwrap();
        assert!(header < m_row && m_row < zed && abelard < m_row, "{ren}");
        let pool = std::fs::read_to_string(root.join("tasks/term-pool.json")).unwrap();
        assert!(pool.contains("\"published@2026-12-15\""), "{pool}");
        assert!(
            pool.contains("{\"en\": \"Beta\", \"status\": \"published@2026-12-15\"}"),
            "{pool}"
        );
        assert!(pool.contains("{\"en\": \"Other\", \"status\": \"new\"}"), "{pool}");
        assert!(pool.contains("{\"en\": \"Beta\", \"status\": \"done\"}"), "{pool}");
        // 幂等：再跑同一 spec，两行均已存在（跳过）
        let env = run(&root, Some(&rel), false);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["inserted"], 0);
        assert_eq!(env.data["skipped"], 3);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_missing_anchor_or_bisect_blocks_write() {
        let root = flow_root("miss");
        let spec = json!({
            "date": "2026-12-15",
            "rows": [
                {"en": "Beta", "zh": "乙", "anchor": "| Nope |"},
                {"en": "ZZZ", "zh": "最末", "table": "person"}
            ]
        });
        let rel = write_spec(&root, "rows.json", &spec);
        let reg_before = std::fs::read_to_string(root.join("zh/shu-yu-biao.md")).unwrap();
        let env = run(&root, Some(&rel), false);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["inserted"], 0);
        assert_eq!(env.data["wrote"], false);
        let miss = env.data["missing"].as_array().unwrap();
        assert!(
            miss.iter().any(|m| m.as_str().unwrap_or("").contains("锚点 | Nope |")),
            "{miss:?}"
        );
        assert!(
            miss.iter().any(|m| m.as_str().unwrap_or("").contains("二分失败")),
            "{miss:?}"
        );
        assert!(env.errors.iter().any(|e| e.code == "E_ANCHOR_MISSING"));
        assert_eq!(
            std::fs::read_to_string(root.join("zh/shu-yu-biao.md")).unwrap(),
            reg_before
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_warns_duplicate_zh_main_form_but_not_slash_key() {
        let root = flow_root("warn");
        let reg = format!(
            "{REG}| OldKey | — | 乙（某域） | a/demo | ADR | 2026-12-01 |\n| Old/Beta | — | 丁 | a/demo | ADR | 2026-12-01 |\n"
        );
        std::fs::write(root.join("zh/shu-yu-biao.md"), reg).unwrap();
        let spec = json!({
            "date": "2026-12-15",
            "rows": [
                {"en": "NewOne", "zh": "乙", "anchor": "| Alpha |"},
                {"en": "Beta", "zh": "丁", "anchor": "| Alpha |"}
            ]
        });
        let rel = write_spec(&root, "rows.json", &spec);
        let env = run(&root, Some(&rel), true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let warns = env
            .warnings
            .iter()
            .filter(|w| w.code == "W_ZH_MAIN")
            .collect::<Vec<_>>();
        assert_eq!(warns.len(), 1, "{:?}", env.warnings);
        assert!(warns[0].message.contains("NewOne"), "{}", warns[0].message);
        assert_eq!(env.data["inserted"], 2);
        std::fs::remove_dir_all(&root).ok();
    }
}
