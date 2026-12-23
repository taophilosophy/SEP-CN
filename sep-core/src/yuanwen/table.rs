//! 表格渲染（自 `tools/yuanwen.py::_split_tables`／`_sanitize_table_html`／
//! `_stash_inline_tables`／`table_to_md`／`_cell` 迁移）。
//!
//! 约定：嵌套表先整体替为 `\x00T{n}\x00`，行/列解析完成后再还原；
//! 单元格内的竖线按数学段/非数学段分别转义。

use fancy_regex::Regex as FancyRegex;
use regex::Regex;
use std::cell::Cell;
use std::sync::LazyLock;

use super::find_close;
use super::inline::inline_to_md;

thread_local! {
    /// 仅 `sep convert entry --normalize` 开启：特殊表格保留 HTML，
    /// 不把 colspan/rowspan/空表头压成无法对齐的 pipe 表。
    static SPECIAL_TABLES_HTML: Cell<bool> = const { Cell::new(false) };
}

pub fn set_special_tables_html(on: bool) {
    SPECIAL_TABLES_HTML.with(|v| v.set(on));
}

fn special_tables_html() -> bool {
    SPECIAL_TABLES_HTML.with(Cell::get)
}

static TABLE_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<table[\s>]").unwrap());
static FONT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</?font\b[^>]*>").unwrap());
static IMG_SRC_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)(<img\b[^>]*\ssrc=")([A-Za-z0-9._%+-]+)(")"#).unwrap());
static TABLE_OPEN_ONLY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*<table[^>]*>").unwrap());
static TABLE_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</table>\s*$").unwrap());
static CAPTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<caption[^>]*>(.*?)</caption>").unwrap());
static TR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<tr[^>]*>(.*?)</tr>").unwrap());
static TD_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<t[dh][^>]*>").unwrap());
static CELL_CLOSE_TAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)</t[dh]>\s*$").unwrap());
static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t\r\n\f\v]+").unwrap());
static NEWLINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[ \t]*\n\s*").unwrap());
static CELL_TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static ESC_LT_RE: LazyLock<FancyRegex> = LazyLock::new(|| FancyRegex::new(r"(?<!\\)\\<").unwrap());
static MATH_SPLIT_RE: LazyLock<FancyRegex> =
    LazyLock::new(|| FancyRegex::new(r"(?s)(\$\$.*?\$\$|(?<!\\)\$(?:\\.|[^$\\])*\$)").unwrap());

fn fancy_replace_all(re: &FancyRegex, s: &str, repl: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last = 0usize;
    for m in re.find_iter(s).flatten() {
        out.push_str(&s[last..m.start()]);
        out.push_str(repl);
        last = m.end();
    }
    out.push_str(&s[last..]);
    out
}

/// 按配平的 `<table>…</table>` 切分 → [(is_table, chunk)]。
pub fn split_tables(html: &str) -> Vec<(bool, String)> {
    let mut segs = Vec::new();
    let mut pos = 0usize;
    for m in TABLE_OPEN_RE.find_iter(html) {
        if m.start() < pos {
            continue;
        }
        let end = find_close(html, "table", m.end());
        segs.push((false, html[pos..m.start()].to_string()));
        segs.push((true, html[m.start()..end].to_string()));
        pos = end;
    }
    let tail = &html[pos..];
    if !tail.is_empty() {
        segs.push((false, tail.to_string()));
    }
    segs
}

/// 特殊表格 HTML 内的数学处理（保形 HTML 分支）：`\(…\)`→`$…$`、`\[…\]`→`$$…$$`，
/// 展开当前词条 local.js 宏；字面 `$`（如货币 `$100,000`、紧邻 `\(…\)` 的 `$`）
/// 不能留在原始 HTML 文本里被 MathJax 当作定界符——独立字面量转 `&#36;`，
/// 紧邻行内数学的与数学合为一个 `$…\$…$`（旧盘面 `$\$5$` 形态）。
/// 数学体内未转义的 `$` 加反斜杠（`\$` 保持）：`\($1\)`→`$\$1$`，
/// 否则 `$…$` 在第一个内层 `$` 处提前闭合（formal-epistemology 判例）。
fn escape_inner_dollars(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    let mut prev = '\0';
    for c in s.chars() {
        if c == '$' && prev != '\\' {
            out.push('\\');
        }
        out.push(c);
        prev = c;
    }
    out
}

fn sanitize_table_math(seg: &str) -> String {
    let b = seg.as_bytes();
    let mut out = String::with_capacity(seg.len() + 16);
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'<' {
            // 原样复制 HTML 标签（含属性），不在其中找定界符。
            let end = seg[i..].find('>').map_or(seg.len(), |off| i + off + 1);
            out.push_str(&seg[i..end]);
            i = end;
            continue;
        }
        if b[i] == b'\\' && i + 1 < b.len() {
            if b[i + 1] == b'$' {
                out.push_str("\\$");
                i += 2;
                continue;
            }
            if b[i + 1] == b'(' || b[i + 1] == b'[' {
                let close = if b[i + 1] == b'(' { "\\)" } else { "\\]" };
                if let Some(rel) = seg[i + 2..].find(close) {
                    let j = i + 2 + rel;
                    let expanded = super::macros::expand_active(&seg[i + 2..j]);
                    let (open, shut) = if b[i + 1] == b'(' { ("$", "$") } else { ("$$", "$$") };
                    // 行内 `$…$` 首尾空白无语义，与 inline::restore_math_value 同口径裁掉。
                    let inner = if open == "$" {
                        super::inline::trim_math_boundary_ws(&expanded)
                    } else {
                        expanded.as_str()
                    };
                    out.push_str(open);
                    out.push_str(&escape_inner_dollars(inner));
                    out.push_str(shut);
                    i = j + 2;
                    continue;
                }
            }
            let ch = seg[i..].chars().next().expect("非空");
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        if b[i] == b'$' {
            if i + 1 < b.len() && b[i + 1] == b'$' {
                if let Some(rel) = seg[i + 2..].find("$$") {
                    let j = i + 2 + rel;
                    let inner = super::macros::expand_active(&seg[i + 2..j]);
                    out.push_str("$$");
                    out.push_str(&inner);
                    out.push_str("$$");
                    i = j + 2;
                    continue;
                }
            } else {
                // 单 `$`：在同一文本片段（不跨 `<` 标签）找闭合 `$`。
                let mut j = i + 1;
                let mut close = None;
                while j < b.len() {
                    if b[j] == b'<' {
                        break;
                    }
                    if b[j] == b'\\' {
                        j += 2;
                        continue;
                    }
                    if b[j] == b'$' {
                        if j + 1 < b.len() && b[j + 1] == b'$' {
                            j += 2;
                            continue;
                        }
                        close = Some(j);
                        break;
                    }
                    j += 1;
                }
                if let Some(c) = close {
                    let inner = super::macros::expand_active(&seg[i + 1..c]);
                    out.push('$');
                    out.push_str(&inner);
                    out.push('$');
                    i = c + 1;
                    continue;
                }
                // 字面 `$` 紧邻行内数学 `\(…\)`：合并为单个数学跨度并转义美元。
                if i + 2 < b.len()
                    && b[i + 1] == b'\\'
                    && b[i + 2] == b'('
                    && let Some(rel) = seg[i + 3..].find("\\)")
                {
                    let j = i + 3 + rel;
                    let inner = super::macros::expand_active(&seg[i + 3..j]);
                    out.push('$');
                    out.push_str("\\$");
                    out.push_str(&inner);
                    out.push('$');
                    i = j + 2;
                    continue;
                }
                out.push_str("&#36;");
                i += 1;
                continue;
            }
        }
        let ch = seg[i..].chars().next().expect("非空");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// 嵌套表消毒：font 剥壳、定界符转 `$`／`$$`（含宏展开与字面美元处理）、
/// 图片基座、竖线/星号实体、反斜杠贴标签翻倍、空白压单行。
pub fn sanitize_table_html(seg: &str, slug: Option<&str>) -> String {
    let mut seg = FONT_RE.replace_all(seg, "").to_string();
    seg = sanitize_table_math(&seg);
    if let Some(slug) = slug {
        seg = IMG_SRC_RE
            .replace_all(&seg, |caps: &regex::Captures| {
                let g1 = caps.get(1).map_or("", |m| m.as_str());
                let g2 = caps.get(2).map_or("", |m| m.as_str());
                let g3 = caps.get(3).map_or("", |m| m.as_str());
                format!("{g1}../assets/{slug}/{g2}{g3}")
            })
            .to_string();
    }
    seg = seg.replace('|', "&#124;");
    seg = fancy_replace_all(&ESC_LT_RE, &seg, "\\\\<");
    seg = seg.replace('*', "&#42;");
    WS_RE.replace_all(&seg, " ").trim().to_string()
}

/// 行内语境的嵌套表整体占位 → (新文本, 消毒后 HTML)。
pub fn stash_inline_tables(s: &str, slug: Option<&str>) -> (String, Vec<String>) {
    let parts = split_tables(s);
    if !parts.iter().any(|(is_t, _)| *is_t) {
        return (s.to_string(), Vec::new());
    }
    let mut tstore = Vec::new();
    let mut chunks = String::with_capacity(s.len());
    for (is_t, chunk) in parts {
        if is_t {
            tstore.push(sanitize_table_html(&chunk, slug));
            chunks.push_str(&format!("\x00T{}\x00", tstore.len() - 1));
        } else {
            chunks.push_str(&chunk);
        }
    }
    (chunks, tstore)
}

fn cell(cell_html: &str, slug: Option<&str>) -> String {
    let mut t = inline_to_md(cell_html, slug);
    t = NEWLINE_RE.replace_all(&t, " ").to_string();
    let mut out = String::with_capacity(t.len());
    let mut last = 0usize;
    for cap in MATH_SPLIT_RE.captures_iter(&t).flatten() {
        let Some(m) = cap.get(0) else { continue };
        out.push_str(&t[last..m.start()].replace('|', "\\|"));
        out.push_str(&m.as_str().replace('|', "&#124;"));
        last = m.end();
    }
    out.push_str(&t[last..].replace('|', "\\|"));
    if out.is_empty() { " ".to_string() } else { out }
}

/// 特殊表格：colspan/rowspan、嵌套表、首行空单元格——Markdown pipe 表无法表达，
/// 归一模式下保留 HTML（MD033 关闭，允许特殊表格）。
fn empty_header_count(inner: &str) -> usize {
    let Some(rm) = TR_RE.captures(inner) else {
        return 0;
    };
    let Some(row) = rm.get(1) else {
        return 0;
    };
    let row = row.as_str();
    let opens: Vec<_> = TD_OPEN_RE.find_iter(row).collect();
    let mut empty = 0usize;
    for (k, om) in opens.iter().enumerate() {
        let end = opens.get(k + 1).map_or(row.len(), |x| x.start());
        let chunk = &row[om.end()..end];
        let cleaned = CELL_CLOSE_TAIL_RE.replace(chunk, "");
        let text = CELL_TAG_RE.replace_all(cleaned.as_ref(), "");
        if crate::html_entities::unescape(text.as_ref()).trim().is_empty() {
            empty += 1;
        }
    }
    empty
}

/// 首行短于最大列数时，pipe 表会为表头补出空单元格；空表头宽度 0
/// 无法满足 aligned_delimiter 的“至少一个 dash”约束，同样属特殊表格。
fn ragged_header(inner: &str) -> bool {
    let mut widths = Vec::new();
    for rm in TR_RE.captures_iter(inner) {
        let Some(row) = rm.get(1) else { continue };
        widths.push(TD_OPEN_RE.find_iter(row.as_str()).count());
    }
    let Some(first) = widths.first() else {
        return false;
    };
    widths.iter().any(|w| *w > *first)
}

fn special_table_html(inner: &str, slug: Option<&str>) -> Option<String> {
    // 含 notes.html# 脚注引用的表格必须走 Markdown 管道表：HTML 透传会把
    // 引用变成手写锚点，Zola 认为脚注定义未被引用而丢弃（#fn-note-N 悬空，
    // buddhism-tiantai 判例）。Markdown 表格里的 [^note-N] 才能让 Zola
    // 生成定义 id；normalize 负责管道对齐。
    if inner.to_ascii_lowercase().contains("notes.html#") {
        return None;
    }
    let low = inner.to_ascii_lowercase();
    let nested = low.matches("<table").count() > 1;
    // 空表头（Academic Tools 图标列、矩阵交叉表）无法满足 aligned_delimiter
    // 的“表头宽度 0 与至少一个 dash”约束，属特殊表格；保留 HTML。
    let special = low.contains("rowspan=")
        || low.contains("colspan=")
        || nested
        || empty_header_count(inner) > 0
        || ragged_header(inner);
    if !special {
        return None;
    }
    let html = if low.trim_start().starts_with("<table") {
        inner.to_string()
    } else {
        format!("<table>{inner}</table>")
    };
    Some(sanitize_table_html(&html, slug))
}

/// 表格 HTML → Markdown 管道表；caption 作斜体题注。
pub fn table_to_md(inner: &str, slug: Option<&str>) -> String {
    if special_tables_html()
        && let Some(html) = special_table_html(inner, slug)
    {
        return html;
    }
    let mut inner = inner.to_string();
    if let Some(m0) = TABLE_OPEN_ONLY_RE.find(&inner) {
        let after = m0.end();
        inner = if let Some(cm0) = TABLE_CLOSE_TAIL_RE.find(&inner) {
            inner[after..cm0.start()].to_string()
        } else {
            inner[after..].to_string()
        };
    }
    let (inner, tstash) = stash_inline_tables(&inner, slug);
    let mut cap = String::new();
    let mut body = inner;
    if let Some(cm) = CAPTION_RE.captures(&body) {
        let m = cm.get(0).unwrap();
        if let Some(inner_cap) = cm.get(1) {
            cap = inline_to_md(inner_cap.as_str(), slug);
        }
        body = format!("{}{}", &body[..m.start()], &body[m.end()..]);
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    for rm in TR_RE.captures_iter(&body) {
        let Some(row) = rm.get(1) else { continue };
        let row = row.as_str();
        let opens: Vec<_> = TD_OPEN_RE.find_iter(row).collect();
        let mut cells = Vec::new();
        for (k, om) in opens.iter().enumerate() {
            let end = opens.get(k + 1).map_or(row.len(), |x| x.start());
            let chunk = &row[om.end()..end];
            let cleaned = CELL_CLOSE_TAIL_RE.replace(chunk, "");
            cells.push(cell(cleaned.as_ref(), slug));
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    if rows.is_empty() {
        return cap;
    }
    let width = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    for r in &mut rows {
        while r.len() < width {
            r.push(" ".to_string());
        }
    }
    if special_tables_html()
        && let Some(head) = rows.first_mut()
    {
        // 空表头列无法满足 aligned_delimiter（表头宽 0、分隔行至少 1 dash）；
        // normalize 模式补 &nbsp;，让列宽可计算、MD060 可对齐。
        for cell in head.iter_mut() {
            if cell.trim().is_empty() {
                *cell = "&nbsp;".to_string();
            }
        }
    }
    let mut lines: Vec<String> = rows.iter().map(|r| format!("| {} |", r.join(" | "))).collect();
    lines.insert(1, format!("|{}", " --- |".repeat(width)));
    let mut table = lines.join("\n");
    for (i, v) in tstash.iter().enumerate() {
        table = table.replace(&format!("\x00T{i}\x00"), NEWLINE_RE.replace_all(v, " ").as_ref());
    }
    if cap.is_empty() {
        table
    } else {
        format!("*{cap}*\n\n{table}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_table_stays_html() {
        set_special_tables_html(true);
        let out = table_to_md(
            "<table><tr><td colspan=\"2\">x</td></tr><tr><td>1</td><td>2</td></tr></table>",
            None,
        );
        set_special_tables_html(false);
        assert!(out.starts_with("<table"), "{out}");
        assert!(out.contains("colspan"), "{out}");
    }

    #[test]
    fn empty_header_table_stays_html() {
        set_special_tables_html(true);
        let out = table_to_md(
            "<table><tr><td></td><td>B</td></tr><tr><td>1</td><td>2</td></tr></table>",
            None,
        );
        set_special_tables_html(false);
        assert!(out.starts_with("<table"), "{out}");
    }

    #[test]
    fn simple_table_and_caption() {
        let html = "<table><caption>Cap</caption><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table>";
        assert_eq!(table_to_md(html, None), "*Cap*\n\n| A | B |\n| --- | --- |\n| 1 | 2 |");
    }

    #[test]
    fn cell_pipe_in_math_is_entity() {
        assert_eq!(
            table_to_md("<table><tr><td>$a|b$</td></tr></table>", None),
            "| \\$a\\|b\\$ |\n| --- |"
        );
    }

    #[test]
    fn nested_table_is_stashed_and_single_line() {
        let html = "<table><tr><td>x<table><tr><td>y</td></tr></table></td></tr></table>";
        let out = table_to_md(html, None);
        assert!(out.contains("<table>"), "{out}");
        assert_eq!(out.matches('\n').count(), 1, "{out}");
    }

    #[test]
    fn inline_table_stash_roundtrip() {
        let (s, store) = stash_inline_tables("a<table><tr><td>b</td></tr></table>c", None);
        assert_eq!(store.len(), 1);
        assert!(s.contains("\x00T0\x00"));
    }

    #[test]
    fn nested_table_sanitized() {
        // 对齐 Python test_nested_table_sanitized
        let html = "<table><tr><td>\
<table><tr><td><font size=\"+2\">|</font></td><td>\\(a &lt; b\\)</td></tr></table>\
</td></tr></table>";
        let out = crate::yuanwen::inline::inline_to_md(&format!("<td>{html}</td>"), Some("t"));
        assert!(!out.contains("<font"), "{out}");
        assert!(out.contains("&#124;"), "{out}");
        assert!(!out.replace("&lt;", "LT").contains(" <table"), "{out}");
        assert!(!out.contains("\n<table"), "{out}");
    }

    #[test]
    fn nested_table_img_src_rewritten() {
        // 对齐 Python test_nested_table_img_src_rewritten
        let html = "<table><tr><td><table><tr>\
<td><img src=\"triangle-s-dagger.jpg\" alt=\"x\" /></td>\
</tr></table></td></tr></table>";
        let out = crate::yuanwen::inline::inline_to_md(html, Some("t"));
        assert!(out.contains("../assets/t/triangle-s-dagger.jpg"), "{out}");
    }

    #[test]
    fn table_to_md_accepts_full_table_html() {
        // 对齐 Python test_table_to_md_accepts_full_table_html
        let out = table_to_md("<table><tr><td>a</td></tr></table>", Some("t"));
        assert!(out.contains("| a |"), "{out}");
    }

    #[test]
    fn table_last_cell_without_closing_td() {
        // 对齐 Python test_table_last_cell_without_closing_td
        let md = table_to_md(
            "<table><tr><td>a</td><td>b</td></tr>\
<tr><td>Group</td><td><sub>Yes</sub>&#9586;<sup>No</sup>\n</tr></table>",
            Some("x"),
        );
        assert!(md.contains("Group"), "{md}");
        assert!(md.contains("_{Yes}"), "{md}");
        assert!(md.contains("╲"), "{md}");
    }

    #[test]
    fn passthrough_backslash_doubled() {
        // 对齐 Python test_passthrough_backslash_doubled
        let seg = "<table><tr><td><em>B</em>\\<em>A</em></td></tr></table>";
        let out = sanitize_table_html(seg, Some("t"));
        assert!(out.contains(r"<em>B</em>\\<em>A</em>"), "{out}");
        let masked = out.replace("\\\\", "\u{0}");
        assert!(!masked.contains("<em>B</em>\\<em>A"), "{out}");
    }

    #[test]
    fn passthrough_backslash_idempotent() {
        // 对齐 Python test_passthrough_backslash_idempotent
        let seg = "<table><tr><td>x\\<em>A</em></td></tr></table>";
        let once = sanitize_table_html(seg, Some("t"));
        let twice = sanitize_table_html(&once, Some("t"));
        assert_eq!(once, twice);
    }

    #[test]
    fn passthrough_latex_backslash_untouched() {
        // 对齐 Python test_passthrough_latex_backslash_untouched
        let seg = "<table><tr><td>\\(\\frac{a}{b}\\)</td></tr></table>";
        let out = sanitize_table_html(seg, Some("t"));
        assert!(out.contains("$"), "{out}");
        assert!(!out.contains("\\\\frac"), "{out}");
    }

    #[test]
    fn passthrough_star_entity_escaped() {
        // 对齐 Python test_passthrough_star_entity_escaped
        let seg = "<table><tr><td>a</td><td>*</td><td><em>i</em></td><td>*</td></tr></table>";
        let out = sanitize_table_html(seg, Some("t"));
        assert!(!out.contains("*"), "{out}");
        assert!(out.contains("&#42;"), "{out}");
        assert_eq!(out.matches("&#42;").count(), seg.matches('*').count());
    }

    #[test]
    fn special_table_expands_macros_and_escapes_literal_dollar() {
        let mut table = std::collections::HashMap::new();
        table.insert(
            "bfrac".to_string(),
            super::super::macros::MacroDef {
                definition: "{^{#1}\\unicode{x2044}_{#2}}".to_string(),
                argc: 2,
            },
        );
        super::super::macros::set_active(table);
        let expanded = sanitize_table_html("<table><tr><td>\\(\\bfrac{1}{2}\\)</td></tr></table>", None);
        let dollars = sanitize_table_html("<table><tr><td>$100,000</td><td>$25,000</td></tr></table>", None);
        let merged = sanitize_table_html("<table><tr><td>$\\(5\\)</td></tr></table>", None);
        let math = sanitize_table_html("<table><tr><td>$P_1$</td></tr></table>", None);
        super::super::macros::set_active(std::collections::HashMap::new());
        assert_eq!(
            expanded,
            "<table><tr><td>${^{1}\\unicode{x2044}_{2}}$</td></tr></table>"
        );
        assert!(dollars.contains("&#36;100,000"), "{dollars}");
        assert!(dollars.contains("&#36;25,000"), "{dollars}");
        assert!(merged.contains("$\\$5$"), "{merged}");
        assert!(math.contains("$P_1$"), "{math}");
    }

    #[test]
    fn special_table_trims_inline_math_boundary_ws() {
        let out = sanitize_table_html("<table><tr><td>\\( \\Box \\)</td></tr></table>", None);
        assert!(out.contains("$\\Box$"), "{out}");
        let disp = sanitize_table_html("<table><tr><td>\\[ x \\]</td></tr></table>", None);
        assert!(disp.contains("$$ x $$"), "{disp}");
        // 上游表格内数学跨行：换行同属边界空白，须裁掉（判例 game-evolutionary／reasoning-analogy）。
        let nl = sanitize_table_html("<table><tr><td>\\( \\left( x \\right)\n\\)</td></tr></table>", None);
        assert!(nl.contains("$\\left( x \\right)$"), "{nl}");
        assert!(!nl.contains("$ "), "{nl}");
        let nl2 = sanitize_table_html("<table><tr><td>\\( \\Box \n\\rightarrow\\)</td></tr></table>", None);
        assert!(nl2.contains("$\\Box \\rightarrow$"), "{nl2}");
    }
}
