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
    // 未闭合表只保留最外层（栈底最早起点）到文末，避免多个未闭合嵌套表生成重叠区间。
    if let Some(st) = stack.first().copied() {
        spans.push((st, s.len()));
    }
    spans.sort();
    spans
}

/// 本层内的嵌套表 → `\x06T<k>\x06` 占位；返回 (文本, 内层原文，文档序)。
pub fn stash_nested(inner: &str) -> (String, Vec<String>) {
    let spans = table_spans(inner);
    let mut store: Vec<String> = Vec::with_capacity(spans.len());
    let mut out = String::with_capacity(inner.len());
    let mut prev = 0usize;
    // 按文档序切分重建，不再逆序原地替换（避免偏移在替换后失效）。
    for (st, en) in spans {
        if st < prev || en < st || en > inner.len() || !inner.is_char_boundary(st) || !inner.is_char_boundary(en) {
            continue;
        }
        out.push_str(&inner[prev..st]);
        let k = store.len();
        out.push_str(&format!("\x06T{k}\x06"));
        store.push(inner[st..en].to_string());
        prev = en;
    }
    out.push_str(&inner[prev..]);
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

    #[test]
    fn unclosed_nested_tables_are_disjoint_and_stash_safe() {
        let cases: [(&str, Vec<(usize, usize)>); 4] = [
            ("<table><table>", vec![(0, 14)]),
            ("<table><table><table>", vec![(0, 21)]),
            ("<table></table><table><table>", vec![(0, 15), (15, 29)]),
            ("<table><table></table>", vec![(0, 22)]),
        ];
        for (s, want) in cases {
            let spans = table_spans(s);
            assert_eq!(spans, want, "input={s}");
            for w in spans.windows(2) {
                assert!(w[0].1 <= w[1].0, "区间重叠：{spans:?}");
            }
        }
        let (out, store) = stash_nested("<table><table>");
        assert_eq!(out, "\x06T0\x06");
        assert_eq!(store, vec!["<table><table>".to_string()]);
    }

    #[test]
    fn stash_nested_keeps_sibling_tables_in_document_order() {
        let (out, store) = stash_nested("<table>a</table><table>b</table>");
        assert_eq!(out, "\x06T0\x06\x06T1\x06");
        assert_eq!(store, vec!["<table>a</table>", "<table>b</table>"]);
    }
}
