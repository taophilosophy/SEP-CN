//! 数学保真门禁（自 `tools/check_math.py` 迁移；用户 2026-10-27 裁定）。

use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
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
    let Ok(md) = std::fs::read_to_string(&md_path) else {
        return (0, Vec::new(), Vec::new());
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
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Envelope::new("check.math", EXIT_OK).with_data(json!({
            "checked": 0, "formulas": 0, "missing": [], "unbalanced": []
        }));
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return Envelope::new("check.math", EXIT_OK).with_data(json!({
            "checked": 0, "formulas": 0, "missing": [], "unbalanced": []
        }));
    };
    let want: std::collections::HashSet<&str> = slugs.iter().map(String::as_str).collect();
    let recs: Vec<&Value> = data
        .get("entries")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter(|r| r.get("yuanwen").is_some())
        .filter(|r| want.is_empty() || r.get("slug").and_then(|v| v.as_str()).is_some_and(|s| want.contains(s)))
        .collect();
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
}
