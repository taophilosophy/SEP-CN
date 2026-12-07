//! ex-05 格式闭合检查（自 `tools/check_format_closure.py` 迁移；rules/11 §6 八项）。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::LazyLock;

static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+\S").unwrap());
static TABLE_SEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^:?-+:?$").unwrap());
static ENTITY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^&(?:amp|lt|gt|quot|apos|#\d+|#x[0-9A-Fa-f]+);").unwrap());
// 行内公式里出现 HTML 标签，说明 Markdown 已把 `_`／`*`／`[` 等当强调或链接拆坏公式
// （2026-12-07 已修构建器；旧 en 镜像重转前仍会命中）。
static MATH_HTML_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$[^$\n]*<(?:sup|sub|em|strong)\b[^$\n]*\$").unwrap());

fn issue(path: &str, line: usize, rule: &str, detail: &str) -> Value {
    json!({"path": path, "line": line, "rule": rule, "detail": detail})
}

fn check_text(text: &str, path: &str) -> Vec<Value> {
    let mut issues = Vec::new();
    let lines: Vec<&str> = text.split('\n').collect();
    let mut in_fence = false;
    let mut fence_count = 0usize;
    let mut prev_blank = false;
    let mut last_heading = 0usize;
    let mut math_open = false;
    for (idx, line) in lines.iter().enumerate() {
        let i = idx + 1;
        if line.trim_start().starts_with("```") {
            fence_count += 1;
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if line.trim().is_empty() {
            if prev_blank && i < lines.len() {
                issues.push(issue(path, i, "consecutive-blank", "连续空行"));
            }
            prev_blank = true;
            continue;
        }
        prev_blank = false;
        if let Some(c) = HEADING_RE.captures(line) {
            let level = c.get(1).map_or(0, |m| m.as_str().len());
            if last_heading != 0 && level > last_heading + 1 {
                issues.push(issue(
                    path,
                    i,
                    "heading-skip",
                    &format!("标题跳级 H{last_heading} → H{level}"),
                ));
            }
            last_heading = level;
        }
        if line.trim_end() != *line {
            issues.push(issue(path, i, "trailing-space", "行尾空白"));
        }
        let prev_line = if i >= 2 { lines[i - 2] } else { "" };
        if line.trim_start().starts_with('|') && !prev_line.trim_start().starts_with('|') {
            let next = if i < lines.len() { lines[i] } else { "" };
            let cells: Vec<&str> = next.trim().trim_matches('|').split('|').map(str::trim).collect();
            let ok = next.contains('|')
                && !cells.is_empty()
                && cells.iter().filter(|c| !c.is_empty()).all(|c| TABLE_SEP_RE.is_match(c));
            if !ok {
                issues.push(issue(path, i, "table-sep", "表块缺对齐行"));
            }
        }
        if line.matches('$').count() % 2 == 1 {
            math_open = !math_open;
        }
        if MATH_HTML_RE.is_match(line) {
            issues.push(issue(
                path,
                i,
                "math-html",
                "行内公式含 HTML 标签（Markdown 已拆坏公式）",
            ));
        }
        for (pos, _) in line.match_indices('&') {
            if !ENTITY_RE.is_match(&line[pos..]) {
                issues.push(issue(path, i, "html-entity", "未转义 &"));
                break;
            }
        }
    }
    if fence_count % 2 == 1 {
        issues.push(issue(path, lines.len(), "code-fence", "代码围栏未闭合"));
    }
    if math_open {
        issues.push(issue(path, lines.len(), "math-delim", "行内 $ 定界符未闭合"));
    }
    // `\(`／`\)`、`\[`／`\]` 是 SEP 公式的主要形态，配对数量必须相等。
    if text.matches("\\(").count() != text.matches("\\)").count() {
        issues.push(issue(path, lines.len(), "math-paren", "\\( 与 \\) 数量不等"));
    }
    if text.matches("\\[").count() != text.matches("\\]").count() {
        issues.push(issue(path, lines.len(), "math-bracket", "\\[ 与 \\] 数量不等"));
    }
    if !text.is_empty() && !text.ends_with('\n') {
        issues.push(issue(path, lines.len(), "final-newline", "文件末缺换行"));
    }
    issues
}

pub fn run(root: &Path, paths: &[String]) -> Envelope {
    if paths.is_empty() {
        return Envelope::new("check.format-closure", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            "用法：sep check format-closure <路径>...",
        )]);
    }
    let mut files = Vec::new();
    let mut issues = Vec::new();
    for p in paths {
        let fp = if Path::new(p).is_absolute() {
            Path::new(p).to_path_buf()
        } else {
            root.join(p)
        };
        let text = match std::fs::read_to_string(&fp) {
            Ok(v) => v,
            Err(err) => {
                return Envelope::new("check.format-closure", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_READ", format!("读 {p} 失败：{err}"))]);
            }
        };
        files.push(p.clone());
        issues.extend(check_text(&text, p));
    }
    let pass = issues.is_empty();
    Envelope::new("check.format-closure", if pass { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "files": files,
        "issues": issues,
        "pass": pass,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_text_passes() {
        assert!(check_text("# 标题\n\n正文。\n", "x.md").is_empty());
    }

    #[test]
    fn heading_skip_and_trailing_space() {
        let issues = check_text("# 一\n\n### 三  \n", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "heading-skip"));
        assert!(issues.iter().any(|i| i["rule"] == "trailing-space"));
    }

    #[test]
    fn table_without_separator() {
        let issues = check_text("| a | b |\n| c | d |\n", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "table-sep"));
    }

    #[test]
    fn unclosed_fence_and_final_newline() {
        let issues = check_text("```\ncode", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "code-fence"));
        assert!(issues.iter().any(|i| i["rule"] == "final-newline"));
    }

    #[test]
    fn unclosed_math() {
        let issues = check_text("$ x\n", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "math-delim"));
    }

    #[test]
    fn math_html_and_delimiters() {
        let issues = check_text("公式 $x<sup>2</sup>$ 与 \\(y\n", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "math-html"), "{issues:?}");
        assert!(issues.iter().any(|i| i["rule"] == "math-paren"), "{issues:?}");
    }

    #[test]
    fn clean_math_passes() {
        let issues = check_text("公式 $x_{1}$ 与 \\(y^{2}\\) 及 \\[z\\]\n", "x.md");
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn consecutive_blank_and_entity() {
        let issues = check_text("a\n\n\nb & c\n", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "consecutive-blank"));
        assert!(issues.iter().any(|i| i["rule"] == "html-entity"));
    }

    // 073-A3.1：补正例（与 `test_format_closure.py` 的 *_ok 组对齐）。

    #[test]
    fn table_with_separator_passes() {
        let issues = check_text("| a | b |\n| --- | --- |\n| c | d |\n", "x.md");
        assert!(!issues.iter().any(|i| i["rule"] == "table-sep"), "{issues:?}");
    }

    #[test]
    fn escaped_entity_passes() {
        let issues = check_text("a &amp; b\n", "x.md");
        assert!(!issues.iter().any(|i| i["rule"] == "html-entity"), "{issues:?}");
    }

    #[test]
    fn single_blank_and_final_newline_pass() {
        let issues = check_text("# 题\n\n正文。\n", "x.md");
        assert!(issues.is_empty(), "{issues:?}");
    }
}
