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

fn bisect_insert(lines: &mut Vec<String>, row: &str) -> Option<usize> {
    let k = key_of(row);
    for (i, ln) in lines.iter().enumerate() {
        if ln.starts_with('|') && key_of(ln) > k && !ln.contains("----") {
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
            if c.get("status").and_then(Value::as_str) == Some("new") && pk.contains(&norm_key(get_str(c, "en"))) {
                c["status"] = Value::String(format!("published@{top_date}"));
                published += 1;
            }
        }
    }

    let wrote = !dry_run && miss.is_empty();
    if wrote {
        let _ = std::fs::write(&reg_path, reg.join("\n"));
        let _ = std::fs::write(&ren_path, ren.join("\n"));
        let _ = std::fs::write(&pool_path, py_compact(&pool));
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
}
