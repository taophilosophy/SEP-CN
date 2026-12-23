//! ex-05 格式闭合检查（自 `tools/check_format_closure.py` 迁移；rules/11 §6 八项）。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::LazyLock;

static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6})\s+\S").unwrap());
static TABLE_SEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^:?-+:?$").unwrap());
// 行内代码、数学体、图片 alt 都不属于 Markdown 文本层的 HTML 实体语境：
// 数学内 `\&` 是 TeX 命令，`$1M` 之类只是 alt 文字，不能当 $ 定界符（2026-12-11）。
static CODE_SPAN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`+[^`]*`+").unwrap());
static MATH_SPAN_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(\$\$[\s\S]*?\$\$|(?<!\\)\$[^$\n]+\$|\\\(.*?\\\)|\\\[.*?\\\])").unwrap());
static IMAGE_ALT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[[^\]]*\]").unwrap());
static LINK_DEST_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\]\([^)]*\)").unwrap());
static HTML_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]*>").unwrap());
static ESCAPED_DOLLAR_RE: LazyLock<FancyRegex> = LazyLock::new(|| FancyRegex::new(r"(?<!\\)((?:\\\\)*)\\\$").unwrap());
static ENTITY_NO_SEMI_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"&([A-Za-z][A-Za-z0-9]*)(?![A-Za-z0-9;])").unwrap());
const COMMON_ENTITIES: [&str; 6] = ["amp", "lt", "gt", "quot", "apos", "nbsp"];

/// 去掉行内代码/数学/图片 alt/链接目标/HTML 标签，留下 Markdown 文本层。
fn text_only(line: &str) -> String {
    let line = CODE_SPAN_RE.replace_all(line, " ");
    let line = MATH_SPAN_RE.replace_all(&line, " ");
    let line = LINK_DEST_RE.replace_all(&line, "]");
    let line = IMAGE_ALT_RE.replace_all(&line, " ");
    HTML_TAG_RE.replace_all(&line, " ").to_string()
}

/// 留下参与 `$` 配对计数的文本：去行内代码/图片 alt/转义美元。
///
/// 只有**奇数个**反斜杠前的 `$` 才是转义；`\\\\$`（两个反斜杠）里的 `$`
/// 仍是定界符。旧实现 replace("\\$", "") 会把后者误删。
fn delim_only(line: &str) -> String {
    let line = CODE_SPAN_RE.replace_all(line, " ");
    let line = IMAGE_ALT_RE.replace_all(&line, " ");
    ESCAPED_DOLLAR_RE.replace_all(&line, "$1").to_string()
}

/// 只把「已知 HTML5 实体名但缺分号」判为 html-entity；裸 `&` 是字面量。
fn bad_entity(text: &str) -> Option<String> {
    for caps in ENTITY_NO_SEMI_RE.captures_iter(text).flatten() {
        let name = caps.get(1).map_or("", |m| m.as_str());
        if COMMON_ENTITIES.contains(&name) {
            return caps.get(0).map(|m| m.as_str().to_string());
        }
    }
    None
}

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
            prev_blank = false;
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
        if delim_only(line).matches('$').count() % 2 == 1 {
            math_open = !math_open;
        }
        if let Some(bad) = bad_entity(&text_only(line)) {
            issues.push(issue(path, i, "html-entity", &format!("非法实体 {bad}")));
        }
    }
    if fence_count % 2 == 1 {
        issues.push(issue(path, lines.len(), "code-fence", "代码围栏未闭合"));
    }
    if math_open {
        issues.push(issue(path, lines.len(), "math-delim", "行内 $ 定界符未闭合"));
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
    fn math_html_is_not_a_rule() {
        // Python 现行八项判据不含 math-html／math-paren／math-bracket；
        // HTML 表格里的 `$…$` 与 `<em>` 不再误报。
        let issues = check_text("<td>$E$</td><td><em>X</em></td>\n", "x.md");
        assert!(!issues.iter().any(|i| i["rule"] == "math-html"), "{issues:?}");
    }

    #[test]
    fn clean_math_passes() {
        let issues = check_text("公式 $x_{1}$ 与 \\(y^{2}\\) 及 \\[z\\]\n", "x.md");
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn consecutive_blank_and_entity() {
        let issues = check_text("a\n\n\nb &amp c\n", "x.md");
        assert!(issues.iter().any(|i| i["rule"] == "consecutive-blank"));
        assert!(issues.iter().any(|i| i["rule"] == "html-entity"));
    }

    #[test]
    fn bare_amp_and_unknown_entity_pass() {
        // 裸 `&` 是字面量；`&foo;` 未知名字按文本（2026-12-11 判据）。
        let issues = check_text("A & B\n\n&amp;llquo;\n", "x.md");
        assert!(!issues.iter().any(|i| i["rule"] == "html-entity"), "{issues:?}");
    }

    #[test]
    fn escaped_dollar_parity_counts_odd_backslashes() {
        // `\$` 不计入定界符；`\\$` 里的 `$` 仍计。
        assert!(check_text("a \\$ b\n", "x.md").is_empty());
        assert!(
            check_text("a \\\\$ b\n", "x.md")
                .iter()
                .any(|i| i["rule"] == "math-delim")
        );
    }

    #[test]
    fn math_and_code_entities_are_ignored() {
        let issues = check_text("公式 $a \\& b$ 与 `&amp` 都不算实体。\n", "x.md");
        assert!(!issues.iter().any(|i| i["rule"] == "html-entity"), "{issues:?}");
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
