//! 列表渲染（自 `tools/yuanwen.py::list_to_md` 迁移）。
//!
//! 列表项内的真表按内容列缩进；嵌套 `<ul>`／`<ol>` 递归，缩进 +2。

use regex::Regex;
use std::sync::LazyLock;

use super::inline::inline_to_md;
use super::table::{split_tables, table_to_md};

static LI_SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<li[^>]*>").unwrap());
static LI_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</li>\s*$").unwrap());
static SUBLIST_TAIL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)(<ul[^>]*>.*</ul>|<ol[^>]*>.*</ol>)\s*$").unwrap());
// 外层括号显式限定 alternation 与 ^／$ 的作用域（Sonar S5850）；语义与原式一致。
static SUBLIST_STRIP_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:^(?:<(?:ul|ol)[^>]*>)|(?:</(?:ul|ol)>\s*$))").unwrap());
static LIST_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?(?:ul|ol|li)[^>]*>").unwrap());

/// 列表嵌套深度上限；超限转扁平，避免上游恶意深层标签导致栈溢出。
pub const MAX_LIST_DEPTH: usize = 100;

fn strip_one_sublist_tag(s: &str) -> String {
    let Some(m) = SUBLIST_STRIP_RE.find(s) else {
        return s.to_string();
    };
    format!("{}{}", &s[..m.start()], &s[m.end()..])
}

/// `<ul>`／`<ol>` 内容 → Markdown 列表。
pub fn list_to_md(inner: &str, ordered: bool, slug: Option<&str>, indent: usize) -> String {
    list_to_md_depth(inner, ordered, slug, indent, 0)
}

fn list_to_md_depth(inner: &str, ordered: bool, slug: Option<&str>, indent: usize, depth: usize) -> String {
    if depth >= MAX_LIST_DEPTH {
        let flat = LIST_TAG_RE.replace_all(inner, " ");
        let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
        if flat.trim().is_empty() {
            return String::new();
        }
        return format!("{}{}", " ".repeat(indent), inline_to_md(&flat, slug));
    }
    let pad = " ".repeat(indent);
    let items: Vec<&str> = LI_SPLIT_RE.split(inner).skip(1).collect();
    let mut out: Vec<String> = Vec::new();
    for (idx, it) in items.iter().enumerate() {
        let mut it = LI_CLOSE_TAIL_RE.replace(it.trim(), "").to_string();
        let mut sub = String::new();
        if let Some(sm) = SUBLIST_TAIL_RE.find(&it) {
            let sub_html = sm.as_str().trim().to_string();
            it = it[..sm.start()].to_string();
            let sub_o = sub_html.to_lowercase().starts_with("<ol");
            let nested = strip_one_sublist_tag(&sub_html);
            sub = format!("\n{}", list_to_md_depth(&nested, sub_o, slug, indent + 2, depth + 1));
        }
        let marker = if ordered {
            format!("{}. ", idx + 1)
        } else {
            "- ".to_string()
        };
        let segs = split_tables(&it);
        if !segs.iter().any(|(is_t, _)| *is_t) {
            out.push(format!("{pad}{marker}{}{sub}", inline_to_md(&it, slug)));
            continue;
        }
        // 列表项内嵌真表：文本行 + 内容列缩进的 md 表 + 续文本行。
        let content_pad = " ".repeat(indent + marker.len());
        let mut lines: Vec<String> = Vec::new();
        for (is_t, chunk) in segs {
            if is_t {
                let tbl = table_to_md(&chunk, slug);
                lines.push(String::new());
                lines.extend(tbl.split('\n').map(|ln| format!("{content_pad}{ln}")));
            } else {
                let t = inline_to_md(&chunk, slug);
                if !t.is_empty() {
                    if lines.is_empty() {
                        lines.push(format!("{pad}{marker}{t}"));
                    } else {
                        lines.push(String::new());
                        lines.push(format!("{content_pad}{t}"));
                    }
                }
            }
        }
        out.push(format!("{}{sub}", lines.join("\n")));
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_ul_and_ol() {
        assert_eq!(list_to_md("<ul><li>a</li><li>b</li></ul>", false, None, 0), "- a\n- b");
        assert_eq!(list_to_md("<ol><li>a</li><li>b</li></ol>", true, None, 0), "1. a\n2. b");
    }

    #[test]
    fn nested_list_matches_python_greedy_tail() {
        // Python 同名输入亦为 "- a\n- b"（贪婪匹配把外层 </ul> 一并吞入）。
        assert_eq!(
            list_to_md("<ul><li>a<ul><li>b</li></ul></li></ul>", false, None, 0),
            "- a\n- b"
        );
    }

    #[test]
    fn list_item_with_table_uses_content_pad() {
        let out = list_to_md("<ul><li>x<table><tr><td>y</td></tr></table></li></ul>", false, None, 0);
        assert!(out.contains("- x"), "{out}");
        assert!(out.contains("  | y |"), "{out}");
    }

    #[test]
    fn deep_nesting_is_bounded_and_flattened() {
        let depth = 8000usize;
        let mut html = String::new();
        for _ in 0..depth {
            html.push_str("<ul><li>");
        }
        html.push('x');
        for _ in 0..depth {
            html.push_str("</li></ul>");
        }
        // 旧实现无界递归：8000 层在 512 KiB 线程栈上会栈溢出导致进程 abort。
        let out = std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(move || list_to_md(&html, false, None, 0))
            .expect("spawn")
            .join()
            .expect("深层列表不得 panic 或栈溢出");
        assert!(out.contains('x'), "内容不得丢失：{out}");
        assert!(!out.contains("<ul>") && !out.contains("<li>"), "超限应转扁平：{out}");
    }
}
