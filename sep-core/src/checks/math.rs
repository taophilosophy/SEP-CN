//! 数学保真门禁（自 `tools/check_math.py` 迁移；用户 2026-10-27 裁定）。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use crate::{html_entities::unescape, parser};
use regex::Regex;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::LazyLock;

static MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)(\$\$.*?\$\$|\\\[.*?\\\]|\\\(.*?\\\))").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static PLACEHOLDER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x00T?\d+\x00").unwrap());
static BLOCK_MARKUP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</(?:p|li|dd|dt|div|h\d)>").unwrap());
static INLINE_CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
static MONEY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\d[\d,.]*").unwrap());

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn excerpt(s: &str) -> String {
    s.chars().take(80).collect()
}

fn classify_formula(inner: &str, md_norm: &str) -> &'static str {
    if norm(inner).is_empty() {
        return "ok";
    }
    if md_norm.contains(&norm(inner)) {
        return "ok";
    }
    if inner.contains('<') {
        let head = norm(inner.split('<').next().unwrap_or(""));
        if !head.is_empty() {
            return if md_norm.contains(&head) { "ok" } else { "missing" };
        }
    }
    if BLOCK_MARKUP_RE.is_match(inner) {
        return "warning";
    }
    "missing"
}

fn raw_formulas(html: &str) -> Vec<(String, String)> {
    let cleaned = COMMENT_RE.replace_all(html, "");
    let mut out = Vec::new();
    for cap in MATH_RE.captures_iter(&cleaned) {
        let v = cap.get(1).map_or("", |m| m.as_str());
        let (kind, inner) = if v.starts_with("$$") && v.ends_with("$$") && v.len() > 4 {
            ("display-$$", &v[2..v.len() - 2])
        } else if v.starts_with("\\[") && v.ends_with("\\]") {
            ("display-\\[]", &v[2..v.len() - 2])
        } else if v.starts_with("\\(") && v.ends_with("\\)") {
            ("inline-\\()", &v[2..v.len() - 2])
        } else {
            ("literal-$$", v)
        };
        out.push((kind.to_string(), unescape(inner)));
    }
    out
}

fn check_entry(root: &Path, rec: &Value) -> (usize, Vec<Value>, Vec<String>) {
    let Some(slug) = rec.get("slug").and_then(|v| v.as_str()) else {
        return (0, Vec::new(), Vec::new());
    };
    let Some(md_rel) = rec.get("yuanwen").and_then(|v| v.get("md")).and_then(|v| v.as_str()) else {
        return (0, Vec::new(), Vec::new());
    };
    let md_path = root.join(md_rel);
    let md = match std::fs::read_to_string(&md_path) {
        Ok(t) => t,
        Err(e) => {
            return (
                0,
                vec![json!({
                    "kind": "md-unreadable",
                    "excerpt": excerpt(&format!("yuanwen md 不可读：{md_rel}（{e}）")),
                })],
                Vec::new(),
            );
        }
    };
    let md_norm = norm(&md);
    let md_unesc = unescape(&md_norm);
    let mut formulas = 0usize;
    let mut missing = Vec::new();
    let mut unbalanced = Vec::new();
    let mut htmls = Vec::new();
    let idx = root.join("html").join(slug).join("index.html");
    if let Ok(html) = std::fs::read_to_string(&idx) {
        let (start, end) = match (parser::HEAD_RE.find(&html), parser::TAIL_RE.find(&html)) {
            (Some(m), Some(e)) if m.end() <= e.start() => (m.end(), e.start()),
            _ => (0, html.len()),
        };
        htmls.push(html[start..end].to_string());
        let notes = root.join("html").join(slug).join("notes.html");
        if let Ok(n) = std::fs::read_to_string(notes) {
            htmls.push(n);
        }
    }
    for h in &htmls {
        for (kind, inner) in raw_formulas(h) {
            formulas += 1;
            match classify_formula(&inner, &md_unesc) {
                "ok" => {}
                "warning" => unbalanced.push(format!("[unclosed-delimiter] {}", excerpt(&norm(&inner)))),
                _ => missing.push(json!({"kind": kind, "excerpt": excerpt(&norm(&inner))})),
            }
        }
    }
    if PLACEHOLDER_RE.is_match(&md) {
        missing.push(json!({"kind": "placeholder-leak", "excerpt": "占位符残留"}));
    }
    let mut fence = false;
    for line in md.split('\n') {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let t = line.replace("$$", "");
        let t = INLINE_CODE_RE.replace_all(&t, "");
        let t = MONEY_RE.replace_all(&t, "");
        if t.matches('$').count() % 2 == 1 {
            unbalanced.push(excerpt(line.trim()));
        }
    }
    (formulas, missing, unbalanced)
}

pub fn run(root: &Path, slugs: &[String]) -> Envelope {
    let path = root.join("baseline/entries.json");
    let empty_data = || {
        json!({
            "checked": 0, "formulas": 0, "missing": [], "unbalanced": []
        })
    };
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Envelope::new("check.math", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error(
                "E_INPUT_MISSING",
                format!("baseline/entries.json 缺失或不可读: {}", path.display()),
            )])
            .with_data(empty_data());
    };
    let data = match serde_json::from_str::<Value>(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.math", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error(
                    "E_PARSE",
                    format!("baseline/entries.json 不可解析: {e}"),
                )])
                .with_data(empty_data());
        }
    };
    let Some(entries) = data.get("entries").and_then(|v| v.as_array()) else {
        return Envelope::new("check.math", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error(
                "E_DATA_ERROR",
                "baseline/entries.json 缺少 entries 数组",
            )])
            .with_data(empty_data());
    };
    let want: std::collections::HashSet<&str> = slugs.iter().map(String::as_str).collect();
    let recs: Vec<&Value> = entries
        .iter()
        .filter(|r| r.get("yuanwen").is_some())
        .filter(|r| want.is_empty() || r.get("slug").and_then(|v| v.as_str()).is_some_and(|s| want.contains(s)))
        .collect();
    if !want.is_empty() {
        let mut unknown: Vec<&str> = slugs
            .iter()
            .map(String::as_str)
            .filter(|s| !recs.iter().any(|r| r.get("slug").and_then(Value::as_str) == Some(*s)))
            .collect();
        unknown.sort_unstable();
        if !unknown.is_empty() {
            return Envelope::new("check.math", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error(
                    "E_SLUG",
                    format!(
                        "指定词条未命中 baseline/entries.json（含 yuanwen）: {}",
                        unknown.join(", ")
                    ),
                )])
                .with_data(empty_data());
        }
    }
    if recs.is_empty() {
        return Envelope::new("check.math", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error(
                "E_EMPTY",
                "baseline/entries.json 无可检词条，拒绝空集通过",
            )])
            .with_data(empty_data());
    }
    let mut formulas = 0usize;
    let mut missing = Vec::new();
    let mut unbalanced = Vec::new();
    for rec in &recs {
        let slug = rec.get("slug").and_then(|v| v.as_str()).unwrap_or("?");
        let (n, m, u) = check_entry(root, rec);
        formulas += n;
        for x in m {
            let mut obj = x;
            obj["slug"] = json!(slug);
            missing.push(obj);
        }
        for line in u {
            unbalanced.push(json!({"slug": slug, "line": line}));
        }
    }
    let code = if missing.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.math", code).with_data(json!({
        "checked": recs.len(),
        "formulas": formulas,
        "missing": missing,
        "unbalanced": unbalanced,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formula_present_and_missing() {
        let md = "正文 $$x^2$$ 与 \\(y\\)。";
        assert_eq!(classify_formula("x^2", &norm(md)), "ok");
        assert_eq!(classify_formula("z", &norm(md)), "missing");
    }

    #[test]
    fn unclosed_delimiter_warning() {
        assert_eq!(classify_formula("a <p>b", "a"), "ok");
        assert_eq!(classify_formula("<p>b", "x"), "missing");
    }

    #[test]
    fn raw_formulas_classifies_delimiters() {
        let f = raw_formulas("$$a$$ \\[b\\] \\(c\\)");
        assert_eq!(f.len(), 3);
        assert_eq!(f[0].0, "display-$$");
        assert_eq!(f[1].0, "display-\\[]");
        assert_eq!(f[2].0, "inline-\\()");
    }

    #[test]
    fn placeholder_detected() {
        assert!(PLACEHOLDER_RE.is_match("x \u{0}12\u{0} y"));
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-math-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(p, content).expect("write");
    }

    #[test]
    fn missing_baseline_is_input_missing() {
        let root = unique("missing");
        let env = run(&root, &[]);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert_eq!(env.data["checked"], 0);
        assert!(!env.errors.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_baseline_json_is_data_error() {
        let root = unique("badjson");
        write(&root, "baseline/entries.json", "{not json");
        let env = run(&root, &[]);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        assert!(!env.errors.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_entries_is_data_error() {
        let root = unique("empty");
        write(&root, "baseline/entries.json", r#"{"entries": []}"#);
        let env = run(&root, &[]);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unknown_slug_is_input_missing_but_known_slug_checked() {
        let root = unique("slug");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "a", "yuanwen": {"md": "en/a/a.md"}}]}).to_string(),
        );
        write(&root, "en/a/a.md", "正文 $$x^2$$。");
        let miss = run(&root, &["nope".to_string()]);
        assert_eq!(miss.exit_code, EXIT_INPUT_MISSING, "{:?}", miss.errors);
        assert!(miss.errors.iter().any(|e| e.message.contains("nope")));
        let hit = run(&root, &["a".to_string()]);
        assert_eq!(hit.exit_code, EXIT_OK, "{:?}", hit.data);
        assert_eq!(hit.data["checked"], 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_yuanwen_md_is_reported_not_skipped() {
        let root = unique("md-missing");
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "a", "yuanwen": {"md": "en/a/a.md"}}]}).to_string(),
        );
        let env = run(&root, &[]);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.data);
        let missing = env.data["missing"].as_array().expect("missing");
        assert!(
            missing.iter().any(|m| m["slug"] == "a" && m["kind"] == "md-unreadable"),
            "{missing:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
