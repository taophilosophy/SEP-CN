//! Markdown 格式归一（ADR-0121，2026-12-06）。
//!
//! 默认关闭，由 `sep convert entry --normalize` 显式启用；只做格式层：
//! MD004 列表符、MD009 行尾空白、MD012 连续空行、MD022 标题空行、
//! MD028 块引用空行、MD060 表格 compact 与分隔行对齐。
//!
//! 文字、数学与 HTML 块不在此层改写；I2／I3 仍由转换链保证。

use regex::Regex;
use std::sync::LazyLock;

static FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(```+|~~~+)").unwrap());
static FENCE_OPEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)(```+|~~~+)(.*)$").unwrap());
static HEADING_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6}\s").unwrap());
static ORDERED_TEXT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*[*+-]\s+)(\d+)\.(\s+)").unwrap());
static ORDERED_ITEM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\s*)(\d+)([.)])(\s+)").unwrap());
static LINK_LABEL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(!?\[)([^\[\]]*)(\]\([^)]*\))").unwrap());
static LINK_DEST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\]\([^)]*\)").unwrap());
static AUTOLINK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<https?://[^>]+>").unwrap());
static BARE_URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https?://[^\s<>]+").unwrap());
static HTML_TAG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)<\s*/?\s*(?:table|thead|tbody|tfoot|tr|td|th|caption|div)\b").unwrap()
});

fn fence_flags(lines: &[String]) -> Vec<bool> {
    let mut out = Vec::with_capacity(lines.len());
    let mut fence = false;
    let mut marker = String::new();
    for line in lines {
        if let Some(c) = FENCE_RE.captures(line) {
            let ch = c.get(1).map_or("", |m| m.as_str()).chars().next().unwrap_or('`');
            let m = ch.to_string();
            if !fence {
                fence = true;
                marker = m;
            } else if marker == m {
                fence = false;
                marker.clear();
            }
            out.push(true);
        } else {
            out.push(fence);
        }
    }
    out
}

fn strip_trailing_spaces(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if !fences[i] {
            let trimmed = line.trim_end_matches([' ', '\t']).len();
            line.truncate(trimmed);
        }
    }
}

fn normalize_list_markers(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        // 跳过缩进与块引用前缀（> > ...），列表符可出现在引用块内。
        let bytes = line.as_bytes();
        let mut pos = 0usize;
        loop {
            while pos < bytes.len() && (bytes[pos] == b' ' || bytes[pos] == b'\t') {
                pos += 1;
            }
            if pos < bytes.len() && bytes[pos] == b'>' {
                pos += 1;
                continue;
            }
            break;
        }
        let rest = &line[pos..];
        if rest == "-" || rest.starts_with("- ") || rest.starts_with("-\t") {
            line.replace_range(pos..pos + 1, "*");
        }
    }
}

fn normalize_ordered_lists(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        let bytes = line.as_bytes();
        let mut pos = 0usize;
        loop {
            while pos < bytes.len() && (bytes[pos] == b' ' || bytes[pos] == b'\t') {
                pos += 1;
            }
            if pos < bytes.len() && bytes[pos] == b'>' {
                pos += 1;
                continue;
            }
            break;
        }
        let rest = &line[pos..];
        if let Some(c) = ORDERED_ITEM_RE.captures(rest) {
            let indent = c.get(1).map_or("", |m| m.as_str()).to_string();
            let punct = c.get(3).map_or(".", |m| m.as_str()).to_string();
            let ws = c.get(4).map_or(" ", |m| m.as_str()).to_string();
            let suffix = rest[c.get(0).unwrap().end()..].to_string();
            line.replace_range(pos.., &format!("{indent}1{punct}{ws}{suffix}"));
        }
    }
}

fn normalize_link_labels(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        *line = LINK_LABEL_RE
            .replace_all(line, |caps: &regex::Captures| {
                let pre = caps.get(1).map_or("", |m| m.as_str());
                let text = caps.get(2).map_or("", |m| m.as_str()).trim();
                let post = caps.get(3).map_or("", |m| m.as_str());
                format!("{pre}{text}{post}")
            })
            .to_string();
    }
}

fn normalize_bare_urls(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        let mut store: Vec<String> = Vec::new();
        let mut s = LINK_DEST_RE
            .replace_all(line, |caps: &regex::Captures| {
                store.push(caps.get(0).unwrap().as_str().to_string());
                format!("]\x18{}\x18", store.len() - 1)
            })
            .to_string();
        s = AUTOLINK_RE
            .replace_all(&s, |caps: &regex::Captures| {
                store.push(caps.get(0).unwrap().as_str().to_string());
                format!("\x18{}\x18", store.len() - 1)
            })
            .to_string();
        s = BARE_URL_RE
            .replace_all(&s, |caps: &regex::Captures| {
                let url = caps.get(0).unwrap().as_str().trim_end_matches([',', ';', ':']);
                format!("<{url}>")
            })
            .to_string();
        for (idx, v) in store.iter().enumerate() {
            s = s.replace(&format!("\x18{idx}\x18"), v);
        }
        *line = s;
    }
}

fn normalize_headings(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + 8);
    for (i, line) in lines.iter().enumerate() {
        if fences[i] || !HEADING_RE.is_match(line) {
            out.push(line.clone());
            continue;
        }
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(line.clone());
        if i + 1 < lines.len() && !lines[i + 1].trim().is_empty() {
            out.push(String::new());
        }
    }
    out
}

fn collapse_blank_lines(lines: Vec<String>, fences: &[bool]) -> Vec<String> {
    let mut out = Vec::with_capacity(lines.len());
    let mut blank = false;
    for (i, line) in lines.iter().enumerate() {
        if fences[i] {
            out.push(line.clone());
            blank = false;
            continue;
        }
        if line.trim().is_empty() {
            if blank {
                continue;
            }
            blank = true;
        } else {
            blank = false;
        }
        out.push(line.clone());
    }
    out
}

fn normalize_heading_levels(lines: &mut [String], fences: &[bool]) {
    let mut last = 0usize;
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] || !HEADING_RE.is_match(line) {
            continue;
        }
        let level = line.chars().take_while(|c| *c == '#').count();
        if last > 0 && level > last + 1 {
            let text = line[level..].trim_start();
            *line = format!("{} {}", "#".repeat(last + 1), text);
            last += 1;
        } else {
            last = level;
        }
    }
}

fn escape_ordered_text(lines: &mut [String], fences: &[bool]) {
    for (i, line) in lines.iter_mut().enumerate() {
        if fences[i] {
            continue;
        }
        if let Some(c) = ORDERED_TEXT_RE.captures(line) {
            let whole = c.get(0).unwrap().as_str();
            let new = format!(
                "{}{}\\.{}",
                c.get(1).map_or("", |m| m.as_str()),
                c.get(2).map_or("", |m| m.as_str()),
                c.get(3).map_or("", |m| m.as_str())
            );
            *line = line.replacen(whole, &new, 1);
        }
    }
}

fn fenced_code_language(lines: &mut [String]) {
    let mut fence = false;
    let mut marker = String::new();
    for line in lines.iter_mut() {
        let Some(c) = FENCE_OPEN_RE.captures(line) else {
            continue;
        };
        let ch = c.get(2).map_or("", |m| m.as_str()).chars().next().unwrap_or('`');
        let m = ch.to_string();
        if !fence {
            if c.get(3).map_or("", |x| x.as_str()).trim().is_empty() {
                let prefix = c.get(1).map_or("", |x| x.as_str());
                let marks = c.get(2).map_or("", |x| x.as_str());
                *line = format!("{prefix}{marks}text");
            }
            fence = true;
            marker = m;
        } else if marker == m {
            fence = false;
            marker.clear();
        }
    }
}

fn normalize_blockquote_blanks(lines: &mut [String], fences: &[bool]) {
    for i in 1..lines.len().saturating_sub(1) {
        if fences[i] || !lines[i].trim().is_empty() {
            continue;
        }
        let prev = (0..i).rev().find_map(|k| {
            let t = lines[k].trim();
            if t.is_empty() { None } else { Some(lines[k].clone()) }
        });
        let next = (i + 1..lines.len()).find_map(|k| {
            let t = lines[k].trim();
            if t.is_empty() { None } else { Some(lines[k].clone()) }
        });
        if let (Some(p), Some(n)) = (prev, next)
            && p.trim_start().starts_with('>')
            && n.trim_start().starts_with('>')
        {
            lines[i] = ">".to_string();
        }
    }
}

fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| {
            let o = c as u32;
            let wide = (0x1100..=0x115F).contains(&o)
                || (0x2E80..=0xA4CF).contains(&o)
                || (0xAC00..=0xD7A3).contains(&o)
                || (0xF900..=0xFAFF).contains(&o)
                || (0xFE10..=0xFE19).contains(&o)
                || (0xFE30..=0xFE6F).contains(&o)
                || (0xFF00..=0xFF60).contains(&o)
                || (0xFFE0..=0xFFE6).contains(&o)
                || (0x1F300..=0x1FAFF).contains(&o);
            if wide { 2 } else { 1 }
        })
        .sum()
}

/// 拆 pipe 行 → (前缀, 单元格)；前缀保留块引用与缩进。
fn split_row(line: &str) -> Option<(String, Vec<String>)> {
    let bytes = line.as_bytes();
    let mut idx = 0usize;
    loop {
        let before = idx;
        while idx < bytes.len() && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'>' {
            idx += 1;
            while idx < bytes.len() && (bytes[idx] == b' ' || bytes[idx] == b'\t') {
                idx += 1;
            }
            continue;
        }
        idx = before;
        break;
    }
    let prefix = line[..idx].to_string();
    let rest = line[idx..].trim_end();
    if !rest.starts_with('|') {
        return None;
    }
    let body = rest.strip_suffix('|')?.strip_prefix('|')?;
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            cur.push(ch);
            if let Some(n) = chars.next() {
                cur.push(n);
            }
        } else if ch == '|' {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_string());
    Some((prefix, cells))
}

fn is_delimiter(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            let t = t.strip_prefix(':').unwrap_or(t);
            let t = t.strip_suffix(':').unwrap_or(t);
            !t.is_empty() && t.chars().all(|x| x == '-')
        })
}

fn render_row(prefix: &str, cells: &[String]) -> String {
    let mut s = String::from(prefix);
    s.push('|');
    for cell in cells {
        if cell.is_empty() {
            s.push_str(" |");
        } else {
            s.push(' ');
            s.push_str(cell);
            s.push_str(" |");
        }
    }
    s
}

fn normalize_tables(lines: &mut [String], fences: &[bool]) {
    let mut i = 0usize;
    while i + 1 < lines.len() {
        if fences[i] || fences[i + 1] {
            i += 1;
            continue;
        }
        let Some((prefix, header)) = split_row(&lines[i]) else {
            i += 1;
            continue;
        };
        let Some((dprefix, delimiter)) = split_row(&lines[i + 1]) else {
            i += 1;
            continue;
        };
        if prefix != dprefix || !is_delimiter(&delimiter) || header.len() != delimiter.len() {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && !fences[j] {
            match split_row(&lines[j]) {
                Some((p, _)) if p == prefix => j += 1,
                _ => break,
            }
        }
        // 特殊表格（嵌套 HTML／标签）留给转换器的 HTML 分支，不在此改。
        // 不能用裸 `<` 判断：数学里的 β<λ 会误伤整张表。
        if lines[i..j].iter().any(|l| HTML_TAG_RE.is_match(l)) {
            i = j;
            continue;
        }
        let widths: Vec<usize> = header.iter().map(|c| display_width(c)).collect();
        let aligned: Vec<String> = widths
            .iter()
            .zip(delimiter.iter())
            .map(|(w, d)| {
                let left = d.starts_with(':');
                let right = d.ends_with(':');
                let colons = usize::from(left) + usize::from(right);
                let n = (*w).saturating_sub(colons).max(1);
                format!(
                    "{}{}{}",
                    if left { ":" } else { "" },
                    "-".repeat(n),
                    if right { ":" } else { "" }
                )
            })
            .collect();
        for (k, line) in lines.iter_mut().enumerate().take(j).skip(i) {
            if let Some((p, cells)) = split_row(line) {
                *line = render_row(&p, if k == i + 1 { &aligned } else { &cells });
            }
        }
        i = j;
    }
}

/// 入口：返回不带末尾换行的 Markdown；写盘方负责补单个换行。
pub fn normalize_markdown(input: &str) -> String {
    let mut lines: Vec<String> = input.lines().map(ToString::to_string).collect();
    let fences = fence_flags(&lines);
    strip_trailing_spaces(&mut lines, &fences);
    normalize_list_markers(&mut lines, &fences);
    normalize_ordered_lists(&mut lines, &fences);
    normalize_link_labels(&mut lines, &fences);
    normalize_bare_urls(&mut lines, &fences);
    normalize_heading_levels(&mut lines, &fences);
    escape_ordered_text(&mut lines, &fences);
    fenced_code_language(&mut lines);
    let fences = fence_flags(&lines);
    lines = normalize_headings(lines, &fences);
    let fences = fence_flags(&lines);
    normalize_blockquote_blanks(&mut lines, &fences);
    normalize_tables(&mut lines, &fences);
    let fences = fence_flags(&lines);
    lines = collapse_blank_lines(lines, &fences);
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_marker_to_asterisk() {
        assert_eq!(normalize_markdown("- a\n  - b\n"), "* a\n  * b");
    }

    #[test]
    fn heading_gets_blank_lines() {
        assert_eq!(normalize_markdown("# T\ntext"), "# T\n\ntext");
    }

    #[test]
    fn table_compact_and_delimiter_aligned() {
        let input = "| *Statement* | B |\n| --- | --- |\n| x | y |";
        let out = normalize_markdown(input);
        assert_eq!(out, "| *Statement* | B |\n| ----------- | - |\n| x | y |");
    }

    #[test]
    fn table_empty_cell_compact() {
        let input = "| A | B |\n| --- | --- |\n|   |   |";
        let out = normalize_markdown(input);
        assert_eq!(out, "| A | B |\n| - | - |\n| | |");
    }

    #[test]
    fn blockquote_table_aligned() {
        let input = "> | *V*₀ | = | ∅ |\n> | --- | --- | --- |\n> | *V*_{α+1} | = | ℘*V*_{α} |";
        let out = normalize_markdown(input);
        assert_eq!(
            out,
            "> | *V*₀ | = | ∅ |\n> | ---- | - | - |\n> | *V*_{α+1} | = | ℘*V*_{α} |"
        );
    }

    #[test]
    fn blockquote_table_after_paragraph() {
        let input = "**The cumulative hierarchy**. There is a unique operation taking ordinals α to sets *V*_{α} such that\n\n> | *V*₀ | = | ∅ |\n> | --- | --- | --- |\n> | *V*_{α+1} | = | ℘*V*_{α} |\n> | *V*_{λ} | = | ∪_{β<λ} *V*_{β} for λ a limit ordinal |\n\n**The *ZFC* axioms**.";
        let out = normalize_markdown(input);
        assert!(out.contains("> | ---- | - | - |"), "{out}");
    }

    #[test]
    fn table_direct_after_paragraph() {
        let mut lines: Vec<String> = vec![
            "**The cumulative hierarchy**. There is a unique operation taking ordinals α to sets *V*_{α} such that".into(),
            "".into(),
            "> | *V*₀ | = | ∅ |".into(),
            "> | --- | --- | --- |".into(),
            "> | *V*_{α+1} | = | ℘*V*_{α} |".into(),
        ];
        let fences = fence_flags(&lines);
        normalize_tables(&mut lines, &fences);
        assert_eq!(lines[3], "> | ---- | - | - |");
    }

    #[test]
    fn steps_keep_table_delimiter_until_tables() {
        let input = "**The cumulative hierarchy**. There is a unique operation taking ordinals α to sets *V*_{α} such that\n\n> | *V*₀ | = | ∅ |\n> | --- | --- | --- |\n> | *V*_{α+1} | = | ℘*V*_{α} |";
        let mut lines: Vec<String> = input.lines().map(ToString::to_string).collect();
        let fences = fence_flags(&lines);
        strip_trailing_spaces(&mut lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        normalize_list_markers(&mut lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        let fences = fence_flags(&lines);
        lines = normalize_headings(lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        let fences = fence_flags(&lines);
        normalize_blockquote_blanks(&mut lines, &fences);
        assert_eq!(lines[3], "> | --- | --- | --- |");
        let fences = fence_flags(&lines);
        normalize_tables(&mut lines, &fences);
        assert_eq!(lines[3], "> | ---- | - | - |");
    }

    #[test]
    fn heading_levels_clamped() {
        assert_eq!(normalize_markdown("# T\n\n#### Sub"), "# T\n\n## Sub");
    }

    #[test]
    fn ordered_text_escaped() {
        assert_eq!(normalize_markdown("- 1. a"), "* 1\\. a");
    }

    #[test]
    fn fence_language_added() {
        assert_eq!(normalize_markdown("```\nx\n```"), "```text\nx\n```");
    }

    #[test]
    fn idempotent() {
        let input = "# T\ntext\n\n- a\n\n| A | B |\n| --- | --- |\n| x | y |\n";
        let once = normalize_markdown(input);
        assert_eq!(once, normalize_markdown(&once));
    }
}
