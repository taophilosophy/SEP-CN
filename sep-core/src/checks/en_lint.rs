//! en 侧 lint 门（073-A2.2b／A2.3b 共用；ADR-0121／0122）。
//!
//! 判据：MD004（无序列表星号）、MD022（标题前后空行）、MD049（强调星号）、
//! HTML 纯度（表格外裸尖括号，白名单 sub/sup/br/wbr/span/img）、
//! Related Entries 本地链接缺失（相对 `](../L/slug.md)` 与 HTML `href` 两种形态）。
//! 只读：不写盘；是否致红由调用方（`--strict`／命令内联）决定。
//! MD060 表格对齐与跨页锚点解析留后续增量，`anchors_unverified` 先计数不判红。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::path::Path;
use std::sync::LazyLock;

static MD004_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[-+]\s+").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6}\s").unwrap());
static EMPH_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?<![A-Za-z0-9])_[^_\s][^_]*_(?![A-Za-z0-9])").unwrap());
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`+[^`]*`+").unwrap());
static MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\$[\s\S]*?\$\$|\$[^$\n]+\$").unwrap());
static TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    // CommonMark 标签语法：标签名＋属性名（字母/下划线/冒号起头）＋可选引号值；
    // `<this very thought won’t …>` 等不合法形态按字面文本，不判纯度。
    Regex::new(
        r#"</?([A-Za-z][A-Za-z0-9-]*)(?:\s+[A-Za-z_:][A-Za-z0-9_.:-]*(?:\s*=\s*(?:[^"'<>`\s]+|'[^']*'|"[^"]*"))?)*\s*/?>"#,
    )
    .unwrap()
});
static LINK_MD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\(\.\./([a-z0-9])/([A-Za-z0-9._-]+)\.md(#[^)]*)?\)").unwrap());
static LINK_HREF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"href="\.\./([a-z0-9])/([A-Za-z0-9._-]+)\.md(#[^"]*)?""#).unwrap());
const INLINE_OK: [&str; 6] = ["sub", "sup", "br", "wbr", "span", "img"];

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub path: String,
    pub line: usize,
    pub rule: String,
    pub detail: String,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct MissingLink {
    pub source: String,
    pub target: String,
    pub link: String,
}

#[derive(Serialize, Debug, Clone)]
pub struct Report {
    pub files: usize,
    pub issues: Vec<Issue>,
    pub missing: Vec<MissingLink>,
    pub anchors_unverified: usize,
    pub pass: bool,
}

fn mask_inline(line: &str) -> String {
    let line = CODE_RE.replace_all(line, " ");
    MATH_RE.replace_all(&line, " ").to_string()
}

/// 单文件判据（纯函数；不读盘、不查链接目标）。
pub fn check_text(md: &str, path: &str) -> Vec<Issue> {
    let lines: Vec<&str> = md.split('\n').collect();
    let mut issues = Vec::new();
    let mut in_fence = false;
    let mut fence_char = ' ';
    let mut in_table = false;

    for (idx, line) in lines.iter().enumerate() {
        let no = idx + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let ch = trimmed.chars().next().unwrap_or('`');
            if !in_fence {
                in_fence = true;
                fence_char = ch;
            } else if ch == fence_char {
                in_fence = false;
            }
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.contains("<table") {
            in_table = true;
        }
        if MD004_RE.is_match(line) {
            issues.push(Issue {
                path: path.to_string(),
                line: no,
                rule: "MD004".to_string(),
                detail: "无序列表应用星号 `*`".to_string(),
            });
        }
        if HEADING_RE.is_match(line) {
            if idx > 0 && !lines[idx - 1].trim().is_empty() {
                issues.push(Issue {
                    path: path.to_string(),
                    line: no,
                    rule: "MD022".to_string(),
                    detail: "标题上方缺空行".to_string(),
                });
            }
            if idx + 1 < lines.len() && !lines[idx + 1].trim().is_empty() {
                issues.push(Issue {
                    path: path.to_string(),
                    line: no,
                    rule: "MD022".to_string(),
                    detail: "标题下方缺空行".to_string(),
                });
            }
        }
        let masked = mask_inline(line);
        if let Ok(Some(_)) = EMPH_RE.find(&masked) {
            issues.push(Issue {
                path: path.to_string(),
                line: no,
                rule: "MD049".to_string(),
                detail: "强调应用星号 `*` 而非下划线".to_string(),
            });
        }
        if !in_table {
            let mut pos = 0usize;
            let bytes = masked.as_bytes();
            while pos < bytes.len() && bytes[pos] != b'<' {
                pos += 1;
            }
            if pos < bytes.len() {
                // 只判 CommonMark 会当标签吞掉的 `<`（字母起头标签名）；
                // `<[…]…>` 等字面尖括号按文本渲染，不属纯度违规。
                let bad_tag = TAG_RE.captures(&masked[pos..]).and_then(|c| {
                    let whole = c.get(0)?;
                    if whole.start() != 0 {
                        return None;
                    }
                    c.get(1).map(|m| !INLINE_OK.contains(&m.as_str()))
                });
                if bad_tag == Some(true) {
                    issues.push(Issue {
                        path: path.to_string(),
                        line: no,
                        rule: "html-purity".to_string(),
                        detail: "表格外非白名单 HTML 标签".to_string(),
                    });
                }
            }
        }
        if trimmed.contains("</table>") {
            in_table = false;
        }
    }
    issues
}

/// 本地链接目标缺失（只查文件存在；带锚点的计 `anchors_unverified`）。
pub fn missing_links(md: &str, path: &str, root: &Path) -> (Vec<MissingLink>, usize) {
    let mut out: Vec<MissingLink> = Vec::new();
    let mut anchors = 0usize;
    let mut push = |letter: &str, slug: &str, link: String, anchors: &mut usize| {
        let target = root.join("en").join(letter).join(format!("{slug}.md"));
        if !target.is_file() {
            out.push(MissingLink {
                source: path.to_string(),
                target: format!("{letter}/{slug}"),
                link,
            });
        } else if link.contains('#') {
            *anchors += 1;
        }
    };
    for caps in LINK_MD_RE.captures_iter(md) {
        let letter = caps.get(1).map_or("", |m| m.as_str());
        let slug = caps.get(2).map_or("", |m| m.as_str());
        let link = caps.get(0).map_or("", |m| m.as_str()).to_string();
        push(letter, slug, link, &mut anchors);
    }
    for caps in LINK_HREF_RE.captures_iter(md) {
        let letter = caps.get(1).map_or("", |m| m.as_str());
        let slug = caps.get(2).map_or("", |m| m.as_str());
        let link = caps.get(0).map_or("", |m| m.as_str()).to_string();
        push(letter, slug, link, &mut anchors);
    }
    out.sort_by(|a, b| (&a.target, &a.source, &a.link).cmp(&(&b.target, &b.source, &b.link)));
    out.dedup();
    (out, anchors)
}

/// 内存 md 的整件报告（写盘前复用；`path` 仅用于定位）。
pub fn lint_md(md: &str, path: &str, root: &Path, strict: bool) -> Report {
    let issues = check_text(md, path);
    let (missing, anchors_unverified) = missing_links(md, path, root);
    let pass = issues.is_empty() && (!strict || missing.is_empty());
    Report {
        files: 1,
        issues,
        missing,
        anchors_unverified,
        pass,
    }
}

/// 按 slug 汇总受影响 en 件（主件＋补充件），供 1.3 门内联调用。
/// 无件时返回 `status: skipped`，避免把“没有可查对象”误报成绿。
pub fn lint_slugs(root: &Path, slugs: &[String], strict: bool) -> serde_json::Value {
    let mut paths: Vec<String> = Vec::new();
    // 字母目录以实际落盘为准（不按 slug 首字符猜，18thGerman-preKant 等判例）。
    let letters: Vec<String> = std::fs::read_dir(root.join("en"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    for slug in slugs {
        for letter in &letters {
            let dir = root.join("en").join(letter);
            if dir.join(format!("{slug}.md")).is_file() {
                paths.push(format!("en/{letter}/{slug}.md"));
            }
            let prefix = format!("{slug}.");
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n.starts_with(&prefix) && n.ends_with(".md") {
                        paths.push(format!("en/{letter}/{n}"));
                    }
                }
            }
        }
    }
    paths.sort();
    paths.dedup();
    if paths.is_empty() {
        return json!({"status": "skipped", "files": 0, "issues": [], "missing": [], "pass": true});
    }
    let env = run(root, &paths, strict);
    let mut data = env.data;
    if let Some(obj) = data.as_object_mut() {
        let failed = obj
            .get("issues")
            .and_then(|v| v.as_array())
            .is_some_and(|a| !a.is_empty())
            || (strict
                && obj
                    .get("missing")
                    .and_then(|v| v.as_array())
                    .is_some_and(|a| !a.is_empty()));
        obj.insert("status".to_string(), json!(if failed { "fail" } else { "pass" }));
    }
    data
}

/// 只读子命令：`sep check en-lint <路径>... [--strict]`。
pub fn run(root: &Path, paths: &[String], strict: bool) -> Envelope {
    if paths.is_empty() {
        return Envelope::new("check.en-lint", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            "用法：sep check en-lint <路径>... [--strict]",
        )]);
    }
    let mut files = 0usize;
    let mut issues = Vec::new();
    let mut missing = Vec::new();
    let mut anchors = 0usize;
    for p in paths {
        let fp = if Path::new(p).is_absolute() {
            Path::new(p).to_path_buf()
        } else {
            root.join(p)
        };
        let text = match std::fs::read_to_string(&fp) {
            Ok(v) => v,
            Err(err) => {
                return Envelope::new("check.en-lint", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_READ", format!("读 {p} 失败：{err}"))]);
            }
        };
        files += 1;
        issues.extend(check_text(&text, p));
        let (m, a) = missing_links(&text, p, root);
        missing.extend(m);
        anchors += a;
    }
    let pass = issues.is_empty() && (!strict || missing.is_empty());
    Envelope::new("check.en-lint", if pass { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "files": files,
        "issues": issues,
        "missing": missing,
        "anchors_unverified": anchors,
        "strict": strict,
        "pass": pass,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_text_passes() {
        assert!(check_text("# T\n\n正文。\n\n* a\n\n* b\n", "x.md").is_empty());
    }

    #[test]
    fn md004_dash_list() {
        let issues = check_text("# T\n\n- a\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "MD004"), "{issues:?}");
    }

    #[test]
    fn md022_heading_needs_blank_lines() {
        let issues = check_text("前文\n# 标题\n正文\n", "x.md");
        assert_eq!(issues.iter().filter(|i| i.rule == "MD022").count(), 2, "{issues:?}");
    }

    #[test]
    fn md049_underscore_emphasis() {
        let issues = check_text("# T\n\n_强调_\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "MD049"), "{issues:?}");
    }

    #[test]
    fn underscore_in_code_and_word_not_flagged() {
        assert!(
            !check_text("# T\n\n`a_b_c` 与 snake_case\n", "x.md")
                .iter()
                .any(|i| i.rule == "MD049")
        );
    }

    #[test]
    fn html_purity_outside_table() {
        let issues = check_text("# T\n\n正文 <gold> 结束\n", "x.md");
        assert!(issues.iter().any(|i| i.rule == "html-purity"), "{issues:?}");
        let ok = check_text("# T\n\n<table><tr><td><gold></td></tr></table>\n", "x.md");
        assert!(!ok.iter().any(|i| i.rule == "html-purity"), "{ok:?}");
    }

    #[test]
    fn missing_and_anchor_links() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-{}", std::process::id()));
        let _ = std::fs::create_dir_all(tmp.join("en/b"));
        std::fs::write(tmp.join("en/b/yes.md"), "# yes\n").unwrap();
        let md = "[a](../b/nope.md) [b](../b/yes.md#sec) [c](../b/yes.md)\n";
        let (missing, anchors) = missing_links(md, "src.md", &tmp);
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].target, "b/nope");
        assert_eq!(anchors, 1);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn fence_contents_ignored() {
        let issues = check_text("# T\n\n```md\n- a\n# h\n```\n\n正文\n", "x.md");
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[test]
    fn lint_slugs_covers_main_and_supplements() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-slug-{}", std::process::id()));
        let dir = tmp.join("en/a");
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("x.md"), "# x\n\n正文\n").unwrap();
        std::fs::write(dir.join("x.sup.md"), "# x\n\n- 列表\n").unwrap();
        let data = lint_slugs(&tmp, &["x".to_string()], false);
        assert_eq!(data["files"], 2, "{data}");
        assert_eq!(data["status"], "fail", "{data}");
        assert_eq!(data["issues"][0]["rule"], "MD004", "{data}");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn lint_slugs_skips_when_no_files() {
        let tmp = std::env::temp_dir().join(format!("sep-en-lint-none-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let data = lint_slugs(&tmp, &["zzz".to_string()], false);
        assert_eq!(data["status"], "skipped", "{data}");
        assert_eq!(data["files"], 0, "{data}");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
