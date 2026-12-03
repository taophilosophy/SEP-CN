//! `article_ledger.py` 中装配运行时用到的表块扫描与嵌套暂存（同语料实现）。

use regex::Regex;
use std::sync::LazyLock;

static TABLE_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<table\b[^>]*>|</table\s*>").unwrap());
static CMT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());

/// 顶层 `<table>` 块区间（深度配平；注释先等长抹白以保偏移）。
pub fn table_spans(s: &str) -> Vec<(usize, usize)> {
    let view = CMT_RE
        .replace_all(s, |c: &regex::Captures| " ".repeat(c[0].len()))
        .to_string();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for m in TABLE_TAG_RE.find_iter(&view) {
        if m.as_str().starts_with("</") {
            if let Some(st) = stack.pop()
                && stack.is_empty()
            {
                spans.push((st, m.end()));
            }
        } else {
            stack.push(m.start());
        }
    }
    for st in stack {
        spans.push((st, s.len()));
    }
    spans.sort();
    spans
}

/// 本层内的嵌套表 → `\x06T<k>\x06` 占位；返回 (文本, 内层原文，文档序)。
pub fn stash_nested(inner: &str) -> (String, Vec<String>) {
    let spans = table_spans(inner);
    let store: Vec<String> = spans.iter().map(|(st, en)| inner[*st..*en].to_string()).collect();
    let mut out = inner.to_string();
    for k in (0..spans.len()).rev() {
        let (st, en) = spans[k];
        out = format!("{}\x06T{k}\x06{}", &out[..st], &out[en..]);
    }
    (out, store)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_level_only() {
        let s = "<table><tr><td><table><tr><td>x</td></tr></table></td></tr></table>";
        let spans = table_spans(s);
        assert_eq!(spans.len(), 1);
        assert_eq!(&s[spans[0].0..spans[0].1], s);
    }

    #[test]
    fn comments_do_not_unbalance() {
        let s = "<!--<table>--><table><tr><td>x</td></tr></table>";
        assert_eq!(table_spans(s).len(), 1);
    }
}
