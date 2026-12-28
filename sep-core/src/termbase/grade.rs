//! 候选池 A/B/C 分档提议（自 `tools/term_grade.py` 迁移，T068／specs/050 §6）。
//!
//! 机检为筛、人审为判（ADR-0070）：只给每条的建议档位与理由，不登记、不译名。

use crate::term_hood::{COMMON_SINGLE, FOREIGN_LEXICON, GERMAN_SUFFIX_RE, NONASCII_LATIN_RE, TERM_SUFFIX_RE, WORD_RE};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

static ASCII_LOWER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[a-z][a-z'\-]*").unwrap());

fn fullmatch(re: &Regex, s: &str) -> bool {
    re.find(s).is_some_and(|m| m.start() == 0 && m.end() == s.len())
}

fn freq_of(c: &Value) -> u64 {
    c.get("freq").and_then(Value::as_u64).unwrap_or(0)
}

/// 返回（档位，理由）。
pub fn grade(c: &Value) -> (&'static str, String) {
    let en = c.get("en").and_then(Value::as_str).unwrap_or("");
    let typ = c.get("type").and_then(Value::as_str).unwrap_or("");
    let freq = freq_of(c);
    let toks: Vec<&str> = WORD_RE.find_iter(en).map(|m| m.as_str()).collect();
    let low: Vec<String> = toks.iter().map(|t| t.case_fold().collect()).collect();
    if typ == "person" {
        return ("P", "人名（type=person）".to_string());
    }
    if typ == "ism" {
        return ("A", "-ism 学说名".to_string());
    }
    if typ == "foreign" {
        let has_ascii_lower = toks.iter().any(|t| fullmatch(&ASCII_LOWER_RE, t));
        let has_nonascii = en.chars().any(|ch| ch as u32 > 127);
        if (has_nonascii && !has_ascii_lower)
            || GERMAN_SUFFIX_RE.is_match(en)
            || FOREIGN_LEXICON.contains(en.case_fold().collect::<String>().as_str())
        {
            return ("A", "foreign 纯原文术语".to_string());
        }
    }
    if typ != "topic" && !toks.is_empty() {
        for t in &toks {
            if let Some(m) = TERM_SUFFIX_RE.find(t)
                && t[..m.start()].chars().count() >= 3
                && freq >= 3
            {
                return ("A", format!("术语后缀（{t}）"));
            }
        }
    }
    if typ == "topic" {
        return ("C", "标题/节名（topic）".to_string());
    }
    if toks.len() == 1
        && en.chars().next().is_some_and(char::is_uppercase)
        && !TERM_SUFFIX_RE.is_match(&low[0])
        && !NONASCII_LATIN_RE.is_match(en)
    {
        return ("C", "单 Token 大写（书名/刊名候选，ADR-0011）".to_string());
    }
    if ["phrase", "quoted"].contains(&typ)
        && freq >= 100
        && !low.is_empty()
        && low.iter().all(|w| COMMON_SINGLE.contains(w.as_str()))
    {
        return ("C", "高频全普通词（泛搭配）".to_string());
    }
    ("B", "需核".to_string())
}

fn to_indent1<T: Serialize>(v: &T) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).expect("serialize");
    String::from_utf8(buf).expect("utf8")
}

fn rel_display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn most_common(m: &Map<String, Value>) -> Vec<(String, u64)> {
    let mut items: Vec<(String, u64)> = m.iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap_or(0))).collect();
    items.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    items
}

pub fn run(root: &Path, pool: Option<&str>, out: Option<&str>, dry_run: bool) -> Envelope {
    let pool_path = pool.map_or_else(|| root.join("tasks/term-pool.json"), |p| root.join(p));
    let out_dir = out.map_or_else(|| root.join("specs/008-terminology-campaign/results"), |p| root.join(p));
    if !pool_path.is_file() {
        return Envelope::new("termbase.grade", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("候选池缺失: {}", pool_path.display()),
        )]);
    }
    let Ok(text) = std::fs::read_to_string(&pool_path) else {
        return Envelope::new("termbase.grade", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("读 {} 失败", pool_path.display()),
        )]);
    };
    let pool_json: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("termbase.grade", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_DATA",
                format!("解析候选池失败 {}：{e}", pool_path.display()),
            )]);
        }
    };
    let cands = match pool_json.get("candidates").and_then(Value::as_array) {
        Some(a) => a,
        None => {
            return Envelope::new("termbase.grade", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_DATA",
                format!("候选池缺 candidates 数组：{}", pool_path.display()),
            )]);
        }
    };
    let mut counts: Map<String, Value> = Map::new();
    let mut bytype: Map<String, Value> = Map::new();
    let mut buckets: HashMap<&'static str, Vec<Value>> = HashMap::new();
    let mut total = 0usize;
    for c in cands {
        if !c.get("status").and_then(Value::as_str).unwrap_or("").starts_with("new") {
            continue;
        }
        let (b, reason) = grade(c);
        total += 1;
        let n = counts.get(b).and_then(Value::as_u64).unwrap_or(0);
        counts.insert(b.to_string(), json!(n + 1));
        let typ = c.get("type").and_then(Value::as_str).unwrap_or("").to_string();
        let tm = bytype.entry(b.to_string()).or_insert_with(|| json!({}));
        if let Some(obj) = tm.as_object_mut() {
            let n = obj.get(&typ).and_then(Value::as_u64).unwrap_or(0);
            obj.insert(typ, json!(n + 1));
        }
        buckets.entry(b).or_default().push(json!({
            "en": c.get("en").and_then(Value::as_str).unwrap_or(""),
            "type": c.get("type").and_then(Value::as_str).unwrap_or(""),
            "freq": freq_of(c),
            "reason": reason,
        }));
    }
    for v in buckets.values_mut() {
        v.sort_by_key(|x| std::cmp::Reverse(x["freq"].as_u64().unwrap_or(0)));
    }
    let today = crate::task::now_iso()[..10].to_string();
    let mut buckets_map = Map::new();
    for b in ["A", "B", "C", "P"] {
        buckets_map.insert(b.to_string(), Value::Array(buckets.get(b).cloned().unwrap_or_default()));
    }
    let manifest = json!({
        "date": today,
        "script": "tools/term_grade.py",
        "pool": rel_display(root, &pool_path),
        "total_new": total,
        "counts": Value::Object(counts.clone()),
        "bytype": Value::Object(bytype.clone()),
        "buckets": Value::Object(buckets_map.clone()),
    });
    let jp = out_dir.join(format!("grade-{today}.json"));
    let mut lines = vec![
        format!("# 候选池 A/B/C 分档提议 {today}"),
        String::new(),
        format!(
            "机检为筛、人审为判：下列为**建议档位**，登记与译名仍由人逐条裁定（A 直裁 / B 查证 / C 挂起或驳）。合计 new {total} 条。"
        ),
        String::new(),
        "| 档 | 条数 | 按 type |".to_string(),
        "| ---- | ---- | ---- |".to_string(),
    ];
    for b in ["A", "B", "C", "P"] {
        let n = counts.get(b).and_then(Value::as_u64).unwrap_or(0);
        let detail = bytype
            .get(b)
            .and_then(Value::as_object)
            .map(|m| {
                most_common(m)
                    .into_iter()
                    .map(|(k, v)| format!("{k} {v}"))
                    .collect::<Vec<_>>()
                    .join("，")
            })
            .unwrap_or_default();
        lines.push(format!("| {b} | {n} | {detail} |"));
    }
    for b in ["A", "B", "C", "P"] {
        lines.push(String::new());
        lines.push(format!("## {b} 档样例（前 40，按 freq 降序）"));
        lines.push(String::new());
        if let Some(items) = buckets_map.get(b).and_then(Value::as_array) {
            for r in items.iter().take(40) {
                lines.push(format!(
                    "* [{}|{}] {}",
                    r["type"].as_str().unwrap_or(""),
                    r["freq"],
                    r["en"].as_str().unwrap_or("")
                ));
            }
        }
    }
    let md = format!("{}\n", lines.join("\n"));
    let mp = out_dir.join(format!("grade-{today}.md"));
    // dry-run：只报告不落盘（073-A3.1）；输出路径字段置 null 以保确定性
    if !dry_run {
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            return Envelope::new("termbase.grade", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("建输出目录失败 {}：{e}", out_dir.display()),
            )]);
        }
        if let Err(e) = std::fs::write(&jp, to_indent1(&manifest)) {
            return Envelope::new("termbase.grade", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("写 {} 失败：{e}", jp.display()),
            )]);
        }
        if let Err(e) = std::fs::write(&mp, md) {
            return Envelope::new("termbase.grade", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("写 {} 失败：{e}", mp.display()),
            )]);
        }
    }
    let (out_json, out_md) = if dry_run {
        (Value::Null, Value::Null)
    } else {
        (json!(rel_display(root, &jp)), json!(rel_display(root, &mp)))
    };
    Envelope::new("termbase.grade", EXIT_OK).with_data(json!({
        "total_new": total,
        "counts": Value::Object(counts),
        "out_json": out_json,
        "out_md": out_md,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_buckets() {
        assert_eq!(grade(&json!({"en":"realism","type":"ism","freq":5})).0, "A");
        assert_eq!(grade(&json!({"en":"Wirklichkeit","type":"foreign","freq":5})).0, "A");
        assert_eq!(grade(&json!({"en":"Introduction","type":"topic","freq":9})).0, "C");
        assert_eq!(grade(&json!({"en":"sublime","type":"quoted","freq":5})).0, "B");
        assert_eq!(grade(&json!({"en":"John Smith","type":"person","freq":5})).0, "P");
    }

    #[test]
    fn dry_run_reports_without_writing() {
        // 073-A3.1：dry-run 只报告——out_* 为 null 且不落盘（golden 回放只读前提）
        let root = std::env::temp_dir().join(format!("sep-grade-dry-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tasks")).expect("dir");
        std::fs::write(
            root.join("tasks/term-pool.json"),
            r#"{"candidates":[{"en":"realism","type":"ism","freq":5,"status":"new"}]}"#,
        )
        .expect("pool");
        let env = run(&root, None, None, true);
        let data = env.data;
        assert_eq!(data["total_new"], 1, "{data}");
        assert!(data["out_json"].is_null(), "{data}");
        assert!(data["out_md"].is_null(), "{data}");
        assert!(
            !root.join("specs/008-terminology-campaign/results").exists(),
            "dry-run 不得建目录或写报告"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_pool_json_and_missing_candidates_are_data_errors() {
        let root = std::env::temp_dir().join(format!("sep-grade-bad-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tasks")).expect("dir");
        std::fs::write(root.join("tasks/term-pool.json"), "{not-json").expect("pool");
        let env = run(&root, None, None, true);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        std::fs::write(root.join("tasks/term-pool.json"), r#"{"other":[]}"#).expect("pool");
        let env = run(&root, None, None, true);
        assert_eq!(
            env.exit_code, EXIT_DATA_ERROR,
            "缺 candidates 应数据错误: {:?}",
            env.errors
        );
        // 显式空集合合法：total_new=0 且退出 OK。
        std::fs::write(root.join("tasks/term-pool.json"), r#"{"candidates":[]}"#).expect("pool");
        let env = run(&root, None, None, true);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["total_new"], 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn write_failure_is_reported_not_silently_ok() {
        let root = std::env::temp_dir().join(format!("sep-grade-write-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tasks")).expect("dir");
        std::fs::write(
            root.join("tasks/term-pool.json"),
            r#"{"candidates":[{"en":"realism","type":"ism","freq":5,"status":"new"}]}"#,
        )
        .expect("pool");
        // out 指向一个普通文件，create_dir_all 必然失败。
        std::fs::write(root.join("blocked"), "x").expect("blocker");
        let env = run(&root, None, Some("blocked"), false);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.data);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        assert!(env.data["out_json"].is_null(), "失败不得报成功输出路径: {}", env.data);
        let _ = std::fs::remove_dir_all(&root);
    }
}
