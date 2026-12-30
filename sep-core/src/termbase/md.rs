//! 两登记册 Markdown 表格解析（与迁移前 Python 实现 `rows/layout_rows` 语义对齐；Python 版已于 T028 删除）。

use std::fs;
use std::path::Path;

pub const TERM_HEADER: &[&str] = &["键", "原文", "译法", "首现（slug 或书目）", "依据", "裁定日期"];
pub const PERSON_HEADER: &[&str] = &[
    "原文",
    "别名",
    "译法",
    "籍属",
    "生卒",
    "首现（slug 或书目）",
    "依据",
    "裁定日期",
];
pub const CONCEPT_HEADER: &[&str] = &["键", "定义", "学科域", "概念关系", "依据", "裁定日期"];

#[derive(Debug, Clone)]
pub struct Row {
    pub cells: Vec<(String, String)>,
    pub section: String,
    pub order: usize,
    pub line_no: usize,
}

impl Row {
    pub fn pref(&self, name: &str) -> &str {
        if let Some((_, v)) = self.cells.iter().find(|(k, _)| k == name) {
            return v;
        }
        self.cells
            .iter()
            .find(|(k, _)| k.starts_with(name))
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    }

    /// 取列并套用空值纪律：""、"—"、"-"、"－" 均视为空。
    pub fn cell(&self, name: &str) -> String {
        clean(self.pref(name))
    }
}

pub fn clean(value: &str) -> String {
    let v = value.trim();
    if matches!(v, "" | "—" | "-" | "－") {
        String::new()
    } else {
        v.to_string()
    }
}

#[derive(Debug, Clone)]
pub struct Table {
    pub rows: Vec<Row>,
    pub pipe_lines: usize,
    pub header_lines: usize,
    pub separator_lines: usize,
    pub column_mismatch: usize,
}

fn is_separator(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
}

pub fn parse(path: &Path, default_header: &[&str]) -> Result<Table, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mut rows = Vec::new();
    let mut header: Option<Vec<String>> = if default_header.is_empty() {
        None
    } else {
        Some(default_header.iter().map(|s| s.to_string()).collect())
    };
    let mut section = String::new();
    let mut fence = false;
    let mut pipe_lines = 0usize;
    let mut header_lines = 0usize;
    let mut separator_lines = 0usize;
    let mut column_mismatch = 0usize;

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        if let Some(rest) = line.strip_prefix("## ") {
            section = rest.trim().to_string();
            continue;
        }
        if !line.starts_with('|') {
            continue;
        }
        pipe_lines += 1;
        // 按未转义竖线切列，并把 `\|` 还原为字面竖线（与 render::cell 的转义成对）。
        let trimmed = line.trim();
        let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
        let inner = inner.strip_suffix('|').unwrap_or(inner);
        let mut cells: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut escaped = false;
        for ch in inner.chars() {
            if escaped {
                if ch != '|' {
                    cur.push('\\');
                }
                cur.push(ch);
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '|' {
                cells.push(cur.trim().to_string());
                cur.clear();
            } else {
                cur.push(ch);
            }
        }
        if escaped {
            cur.push('\\');
        }
        cells.push(cur.trim().to_string());
        if header.is_none() {
            header = Some(cells.clone());
        }
        let hdr = header.as_ref().expect("header");
        if cells == *hdr {
            header_lines += 1;
            continue;
        }
        if cells.first().map(|s| s.as_str()) == Some("键") || cells.first().map(|s| s.as_str()) == Some("原文") {
            header_lines += 1;
            continue;
        }
        if is_separator(&cells) {
            separator_lines += 1;
            continue;
        }
        if cells.len() != hdr.len() {
            column_mismatch += 1;
        }
        let pairs: Vec<(String, String)> = hdr
            .iter()
            .zip(cells.iter())
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        rows.push(Row {
            cells: pairs,
            section: section.clone(),
            order: rows.len(),
            line_no,
        });
    }

    Ok(Table {
        rows,
        pipe_lines,
        header_lines,
        separator_lines,
        column_mismatch,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmp(name: &str, text: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("sep-md-{}-{}", std::process::id(), name));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("t.md");
        let mut f = fs::File::create(&p).expect("create");
        f.write_all(text.as_bytes()).expect("write");
        p
    }

    #[test]
    fn parses_sections_headers_and_empty_values() {
        let p = tmp(
            "basic",
            "# t\n\n## A\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 此在 | Dasein | 此在 | a/x | ADR | 2026-12-01 |\n| 专名 | — | 专名 | a/z | ADR | 2026-11-01 |\n\n## B\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 新键 | neu | 新 | a/n | ADR | 2026-12-02 |\n",
        );
        let t = parse(&p, TERM_HEADER).expect("parse");
        assert_eq!(t.rows.len(), 3);
        assert_eq!(t.rows[0].cell("键"), "此在");
        assert_eq!(t.rows[1].cell("原文"), "");
        assert_eq!(t.rows[2].section, "B");
        assert_eq!(t.rows[2].order, 2);
        assert_eq!(t.header_lines, 2);
        assert_eq!(t.separator_lines, 2);
    }

    #[test]
    fn fenced_code_block_rows_are_ignored() {
        let p = tmp(
            "fence",
            "# t\n\n## A\n\n| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| 真行 | real | 真 | a/r | ADR | 2026-12-01 |\n\n## 登记格式说明\n\n```\n| 示例键 | ex | 示例 | a/e | ADR | 2026-12-01 |\n```\n",
        );
        let t = parse(&p, TERM_HEADER).expect("parse");
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.rows[0].cell("键"), "真行");
    }

    #[test]
    fn column_mismatch_counted() {
        let p = tmp(
            "mismatch",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| a | b | c |\n",
        );
        let t = parse(&p, TERM_HEADER).expect("parse");
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.column_mismatch, 1);
    }
}
