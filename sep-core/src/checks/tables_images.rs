//! 表格与图片预检（自 `tools/check_tables_images.py` 迁移，T068／ADR-0037）。
//!
//! 默认扫 zh 顶层字母目录译文＋三本根级登记册：表格列数、缺分隔行、学术工具节表格形态、
//! 单元格填充／全角空格、未译英文散文候选、图片 alt 语言、图片基座与解析。
//! `--yuanwen` 只扫 en 镜像的列数与解析；`--corpus` 出表格/图片词条并集清单。
//! 默认告警级（exit 0），`--gate` 只把客观项（img-base／img-resolve／read-error）升硬。

use crate::mech_audit::py_repr;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u4e00-\u9fff]").unwrap());
static EN_WORD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z]{3,}").unwrap());
static IMG_MD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"!\[([^\]]*)\]\(([^)\s]+)[^)]*\)").unwrap());
static TABLE_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:>\s?)?[ \t]*\|").unwrap());
static SEP_CELL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^:?-+:?$").unwrap());
static H2_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+(.+?)\s*$").unwrap());
static CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());
static MATH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$[^$]*\$").unwrap());
static LEAD_PIPE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:>\s?)?\|").unwrap());
static LEAD_QUOTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^>\s?").unwrap());

pub(crate) const HARD_RULES: [&str; 3] = ["img-base", "img-resolve", "read-error"];
const ROOT_TABLES: [&str; 3] = ["zh/ren-ming-biao.md", "zh/shu-yu-biao.md", "zh/yi-zhe-shuo-ming.md"];

struct TableBlock {
    start: usize,
    heading: String,
    raw: Vec<String>,
    rows: Vec<Vec<String>>,
}

fn split_row(line: &str) -> Vec<String> {
    let mut body = line.trim().to_string();
    body = LEAD_QUOTE_RE.replace(&body, "").trim().to_string();
    if body.starts_with('|') {
        body.remove(0);
    }
    if body.ends_with('|') {
        body.pop();
    }
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut it = body.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' {
            if it.peek() == Some(&'|') {
                cur.push('|');
                it.next();
            } else {
                cur.push('\\');
            }
        } else if c == '|' {
            cells.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    cells.push(cur);
    cells.into_iter().map(|c| c.trim().to_string()).collect()
}

fn parse_tables(lines: &[&str]) -> Vec<TableBlock> {
    let mut blocks = Vec::new();
    let mut cur: Vec<Vec<String>> = Vec::new();
    let mut raw: Vec<String> = Vec::new();
    let mut start: Option<usize> = None;
    let mut heading = String::new();
    let mut fence = false;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            if !cur.is_empty() {
                blocks.push(TableBlock {
                    start: start.unwrap_or(i + 1),
                    heading: heading.clone(),
                    raw: std::mem::take(&mut raw),
                    rows: std::mem::take(&mut cur),
                });
                start = None;
            }
            continue;
        }
        if fence {
            continue;
        }
        if let Some(cap) = H2_RE.captures(line) {
            // 先关闭当前表块（沿用旧 heading），再更新到新节标题；
            // 否则紧邻下一 H2 的表格会被错记为下一节标题。
            if !cur.is_empty() {
                blocks.push(TableBlock {
                    start: start.unwrap_or(i + 1),
                    heading: heading.clone(),
                    raw: std::mem::take(&mut raw),
                    rows: std::mem::take(&mut cur),
                });
                start = None;
            }
            heading = cap[1].trim().to_string();
            continue;
        }
        if TABLE_LINE_RE.is_match(line) {
            if start.is_none() {
                start = Some(i + 1);
            }
            cur.push(split_row(line));
            raw.push(line.trim().to_string());
        } else if !cur.is_empty() {
            blocks.push(TableBlock {
                start: start.unwrap_or(i + 1),
                heading: heading.clone(),
                raw: std::mem::take(&mut raw),
                rows: std::mem::take(&mut cur),
            });
            start = None;
        }
    }
    if !cur.is_empty() {
        blocks.push(TableBlock {
            start: start.unwrap_or(lines.len()),
            heading,
            raw,
            rows: cur,
        });
    }
    blocks
}

fn is_boilerplate(heading: &str) -> bool {
    let h = heading.trim().to_lowercase();
    h == "academic tools" || h == "学术工具"
}

fn strip_code_math(cell: &str) -> String {
    let s = CODE_RE.replace_all(cell, "");
    MATH_RE.replace_all(&s, "").to_string()
}

fn sorted_unique(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v.dedup();
    v
}

pub(crate) fn check_file(path: &Path, yuanwen: bool) -> Vec<(usize, &'static str, String)> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            return vec![(0, "read-error", format!("读文件失败 {}：{e}", path.display()))];
        }
    };
    let lines: Vec<&str> = text.split('\n').collect();
    let mut issues = Vec::new();
    for block in parse_tables(&lines) {
        let rows = &block.rows;
        if rows.is_empty() {
            continue;
        }
        let ncols: Vec<usize> = rows.iter().map(Vec::len).collect();
        if sorted_unique(ncols.clone()).len() > 1 {
            issues.push((
                block.start,
                "table-cols",
                format!("列数不一致 {:?}", sorted_unique(ncols)),
            ));
        }
        let sep_idx = rows.iter().position(|r| {
            r.iter().any(|c| !c.is_empty()) && r.iter().filter(|c| !c.is_empty()).all(|c| SEP_CELL_RE.is_match(c))
        });
        if sep_idx.is_none() {
            issues.push((
                block.start,
                "table-no-sep",
                "表块无分隔行，渲染不成表格（首行会被当作段落）".to_string(),
            ));
        }
        if yuanwen {
            continue;
        }
        if is_boilerplate(&block.heading) {
            issues.push((
                block.start,
                "academic-table",
                "学术工具节为表格形态，应改列表（ADR-0037）".to_string(),
            ));
        }
        for (off, rawline) in block.raw.iter().enumerate() {
            if sep_idx == Some(off) {
                continue;
            }
            let mut body = LEAD_PIPE_RE.replace(rawline, "").to_string();
            if body.ends_with('|') {
                body.pop();
            }
            for cell in body.split('|') {
                let core = cell.trim();
                if cell.contains('\u{3000}') {
                    let excerpt: String = core.chars().take(40).collect();
                    issues.push((
                        block.start + off,
                        "table-fullwidth",
                        format!("单元格含全角空格：{}", py_repr(&excerpt)),
                    ));
                    break;
                }
                let lead = cell.chars().take_while(|c| *c == ' ').count();
                let trail = cell.chars().rev().take_while(|c| *c == ' ').count();
                if !core.is_empty() && (lead >= 2 || trail >= 2) {
                    let excerpt: String = core.chars().take(40).collect();
                    issues.push((
                        block.start + off,
                        "table-compact",
                        format!("单元格多空格填充：{}", py_repr(&excerpt)),
                    ));
                    break;
                }
            }
        }
        let joined: String = rows
            .iter()
            .flat_map(|r| r.iter())
            .cloned()
            .collect::<Vec<_>>()
            .join("|");
        let cleaned = strip_code_math(&joined);
        let words: Vec<&str> = EN_WORD_RE.find_iter(&cleaned).map(|m| m.as_str()).collect();
        if words.len() >= 4 && !CJK_RE.is_match(&cleaned) {
            let head: Vec<String> = words.iter().take(4).map(|w| py_repr(w)).collect();
            issues.push((
                block.start,
                "table-en-prose",
                format!("未译候选：[{}]", head.join(", ")),
            ));
        }
    }
    let base = path.parent().unwrap_or(Path::new("."));
    let mut fence = false;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        for cap in IMG_MD_RE.captures_iter(line) {
            let alt = cap.get(1).map_or("", |m| m.as_str());
            let src = cap.get(2).map_or("", |m| m.as_str());
            if yuanwen {
                if src.starts_with("../assets/") && !base.join(src).is_file() {
                    issues.push((i + 1, "img-resolve", format!("解析不到：{src}")));
                }
                continue;
            }
            if !CJK_RE.is_match(alt) {
                let excerpt: String = alt.chars().take(40).collect();
                issues.push((i + 1, "alt-lang", format!("alt 非中文：{}", py_repr(&excerpt))));
            }
            // ADR-0115 两套制：根 assets 已注销，中文引用基座唯一合法前缀。
            if !src.starts_with("../../en/assets/") {
                issues.push((i + 1, "img-base", format!("基座违规：{src}")));
            }
            if !base.join(src).is_file() {
                issues.push((i + 1, "img-resolve", format!("解析不到：{src}")));
            }
        }
    }
    issues
}

fn dir_files_sorted(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files: Vec<PathBuf> = Vec::new();
    let rd = std::fs::read_dir(dir).map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?;
        let p = entry.path();
        if p.extension().is_some_and(|x| x == "md") {
            files.push(p);
        }
    }
    files.sort();
    Ok(files)
}

fn iter_zh(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let zh = root.join("zh");
    let rd = std::fs::read_dir(&zh).map_err(|e| format!("读目录 {} 失败：{e}", zh.display()))?;
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| format!("读目录 {} 失败：{e}", zh.display()))?;
        let p = entry.path();
        if p.is_dir() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if s.chars().count() == 1 && s.chars().next().is_some_and(char::is_alphabetic) {
                dirs.push(p);
            }
        }
    }
    dirs.sort();
    for d in dirs {
        out.extend(dir_files_sorted(&d)?);
    }
    for rel in ROOT_TABLES {
        let p = root.join(rel);
        if p.is_file() {
            out.push(p);
        }
    }
    Ok(out)
}

fn iter_yuanwen(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let en = root.join("en");
    let rd = std::fs::read_dir(&en).map_err(|e| format!("读目录 {} 失败：{e}", en.display()))?;
    let mut dirs: Vec<PathBuf> = Vec::new();
    for entry in rd {
        let entry = entry.map_err(|e| format!("读目录 {} 失败：{e}", en.display()))?;
        let p = entry.path();
        if p.is_dir() {
            dirs.push(p);
        }
    }
    dirs.sort();
    for d in dirs {
        out.extend(dir_files_sorted(&d)?);
    }
    Ok(out)
}

fn rel_display(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn rel_native(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('/', std::path::MAIN_SEPARATOR_STR)
}

fn to_indent1(v: &Value) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).expect("serialize");
    String::from_utf8(buf).expect("utf8")
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("report");
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    let res = match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) if path.exists() => std::fs::remove_file(path)
            .map_err(|e| format!("替换前删除旧文件失败 {}：{e}", path.display()))
            .and_then(|()| std::fs::rename(&tmp, path).map_err(|e| format!("替换失败 {}：{e}", path.display()))),
        Err(e) => Err(format!("替换失败 {}：{e}", path.display())),
    };
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

fn count_tables(text: &str) -> usize {
    let lines: Vec<&str> = text.split('\n').collect();
    parse_tables(&lines)
        .iter()
        .filter(|b| !b.rows.is_empty() && !is_boilerplate(&b.heading))
        .count()
}

fn corpus(root: &Path, out: &str) -> Result<usize, String> {
    let mut yw_tables: HashMap<String, usize> = HashMap::new();
    let mut yw_imgs: HashMap<String, usize> = HashMap::new();
    for p in iter_yuanwen(root)? {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let Some(slug) = p.file_stem().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        if count_tables(&text) > 0 {
            *yw_tables.entry(slug.clone()).or_insert(0) += 1;
        }
        if IMG_MD_RE.is_match(&text) {
            *yw_imgs.entry(slug).or_insert(0) += 1;
        }
    }
    let mut entries: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for p in iter_zh(root)? {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let Some(slug) = p.file_stem().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        let n_tab = count_tables(&text);
        let n_img = IMG_MD_RE.find_iter(&text).count();
        let zh_tab = yw_tables.contains_key(&slug) || n_tab > 0;
        let zh_img = yw_imgs.contains_key(&slug) || n_img > 0;
        if zh_tab || zh_img {
            seen.insert(slug.clone());
            entries.push(json!({
                "zh": rel_native(root, &p),
                "slug": slug,
                "tables": n_tab,
                "images": n_img,
                "yw_tables": yw_tables.get(&slug).copied().unwrap_or(0),
                "yw_images": yw_imgs.get(&slug).copied().unwrap_or(0),
            }));
        }
    }
    let mut extra: Vec<(String, usize)> = yw_tables
        .iter()
        .filter(|(s, _)| !seen.contains(*s))
        .map(|(s, n)| (s.clone(), *n))
        .collect();
    extra.sort_by(|a, b| a.0.cmp(&b.0));
    for (slug, n) in extra {
        entries.push(json!({
            "zh": Value::Null,
            "slug": slug,
            "tables": 0,
            "images": 0,
            "yw_tables": n,
            "yw_images": yw_imgs.get(&slug).copied().unwrap_or(0),
        }));
    }
    // 与 Python 一致：`seen` 只在 zh 阶段建立，yw 两轮追加互不去重（同一 slug 可两条）。
    let mut imgs_only: Vec<String> = yw_imgs.keys().filter(|s| !seen.contains(*s)).cloned().collect();
    imgs_only.sort();
    for slug in imgs_only {
        entries.push(json!({
            "zh": Value::Null,
            "slug": slug,
            "tables": 0,
            "images": 0,
            "yw_tables": yw_tables.get(&slug).copied().unwrap_or(0),
            "yw_images": yw_imgs.get(&slug).copied().unwrap_or(0),
        }));
    }
    entries.sort_by(|a, b| a["slug"].as_str().cmp(&b["slug"].as_str()));
    let text = to_indent1(&Value::Array(entries.clone()));
    std::fs::write(out, text.as_bytes()).map_err(|e| format!("写 {out} 失败: {e}"))?;
    Ok(entries.len())
}

pub fn run(root: &Path, yuanwen: bool, corpus_out: Option<&str>, gate: bool) -> Envelope {
    if let Some(out) = corpus_out {
        return match corpus(root, out) {
            Ok(n) => Envelope::new("check.tables-images", EXIT_OK).with_data(json!({
                "mode": "corpus", "entries": n, "out": out
            })),
            Err(err) => Envelope::new("check.tables-images", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_CORPUS", err)]),
        };
    }
    let files = match if yuanwen { iter_yuanwen(root) } else { iter_zh(root) } {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.tables-images", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_INPUT_MISSING", err)]);
        }
    };
    if files.is_empty() {
        return Envelope::new("check.tables-images", crate::EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            if yuanwen {
                "en/ 下未找到可检查的 Markdown 文件".to_string()
            } else {
                "zh/ 下未找到可检查的 Markdown 文件".to_string()
            },
        )]);
    }
    let mut issues: Vec<Value> = Vec::new();
    for p in &files {
        for (lineno, rule, msg) in check_file(p, yuanwen) {
            issues.push(json!({
                "path": rel_display(root, p),
                "line": lineno,
                "rule": rule,
                "msg": msg,
            }));
        }
    }
    let mut by_rule: BTreeMap<String, usize> = BTreeMap::new();
    let mut hard = 0usize;
    for it in &issues {
        let rule = it["rule"].as_str().unwrap_or("");
        *by_rule.entry(rule.to_string()).or_insert(0) += 1;
        if HARD_RULES.contains(&rule) {
            hard += 1;
        }
    }
    let mut report = Value::Null;
    if !yuanwen {
        let path = root.join("state/tables-images-report.json");
        let body = to_indent1(&Value::Array(issues.clone()));
        if let Err(e) = write_atomic(&path, &body) {
            return Envelope::new("check.tables-images", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", e)]);
        }
        report = json!(
            path.strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/")
        );
    }
    let code = if gate && hard > 0 { EXIT_VIOLATION } else { EXIT_OK };
    let mut env = Envelope::new("check.tables-images", code).with_data(json!({
        "mode": if yuanwen { "yuanwen" } else { "zh" },
        "files": files.len(),
        "issue_count": issues.len(),
        "items": issues,
        "by_rule": by_rule,
        "hard": hard,
        "report": report,
    }));
    if gate && hard > 0 {
        env = env.with_errors(vec![Diagnostic::error(
            "E_HARD",
            format!("{hard} 处客观项（img-base/img-resolve/read-error）未通过"),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_row_respects_escaped_pipe() {
        assert_eq!(split_row("| a \\| b | c |"), vec!["a | b", "c"]);
        assert_eq!(split_row("> | a | b |"), vec!["a", "b"]);
    }

    #[test]
    fn table_block_detection() {
        let text = "## 学术工具\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n";
        let lines: Vec<&str> = text.split('\n').collect();
        let blocks = parse_tables(&lines);
        assert_eq!(blocks.len(), 1);
        assert!(is_boilerplate(&blocks[0].heading));
        assert_eq!(blocks[0].rows.len(), 3);
    }

    #[test]
    fn quatre_words_are_flagged() {
        let cleaned = strip_code_math("| the quick brown fox | 中文 |");
        let words: Vec<&str> = EN_WORD_RE.find_iter(&cleaned).map(|m| m.as_str()).collect();
        assert!(words.len() >= 4);
        assert!(CJK_RE.is_match(&cleaned));
    }

    struct TempTree {
        root: PathBuf,
    }

    impl TempTree {
        fn new(tag: &str) -> Self {
            let root = std::env::temp_dir().join(format!("sep-tables-images-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            TempTree { root }
        }

        fn write(&self, rel: &str, text: &str) -> PathBuf {
            let p = self.root.join(rel);
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&p, text).unwrap();
            p
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn scan(tag: &str, text: &str) -> (TempTree, Vec<(usize, &'static str, String)>) {
        let tree = TempTree::new(tag);
        let p = tree.write("zh/a/slug.md", text);
        let issues = check_file(&p, false);
        (tree, issues)
    }

    fn rules_of(tag: &str, text: &str) -> Vec<&'static str> {
        let (_tree, issues) = scan(tag, text);
        issues.into_iter().map(|(_, rule, _)| rule).collect()
    }

    // ---- 表格形态 ----

    #[test]
    fn table_aligned_ok() {
        let text = "| 甲 | 乙 |\n| --- | --- |\n| 一 | 二 |\n";
        let rules = rules_of("aligned", text);
        assert!(!rules.contains(&"table-cols"), "{rules:?}");
        assert!(!rules.contains(&"table-no-sep"), "{rules:?}");
    }

    #[test]
    fn table_col_mismatch_rejected() {
        let text = "| 甲 | 乙 |\n| --- | --- |\n| 一 | 二 | 三 |\n";
        assert!(rules_of("col-mismatch", text).contains(&"table-cols"));
    }

    #[test]
    fn table_missing_separator_rejected() {
        let text = "| 甲 | 乙 |\n| 一 | 二 |\n";
        assert!(rules_of("no-sep", text).contains(&"table-no-sep"));
    }

    // ---- 表格体例 ----

    #[test]
    fn table_fullwidth_space_rejected() {
        let text = "| 甲 | 乙 |\n| --- | --- |\n| 一\u{3000} | 二 |\n";
        assert!(rules_of("fullwidth", text).contains(&"table-fullwidth"));
    }

    #[test]
    fn table_compact_padding_rejected() {
        let text = "| 甲 | 乙 |\n| --- | --- |\n| 一  | 二 |\n";
        assert!(rules_of("compact", text).contains(&"table-compact"));
    }

    #[test]
    fn table_single_space_ok() {
        let text = "| 甲 | 乙 |\n| --- | --- |\n| 一 | 二 |\n";
        assert!(!rules_of("single-space", text).contains(&"table-compact"));
    }

    #[test]
    fn academic_tools_table_rejected() {
        let text = "## 学术工具\n\n| 甲 | 乙 |\n| --- | --- |\n| 一 | 二 |\n";
        assert!(rules_of("academic-table", text).contains(&"academic-table"));
    }

    #[test]
    fn academic_tools_list_ok() {
        let text = "## 学术工具\n\n* [如何引用](https://example.org)。\n";
        assert!(!rules_of("academic-list", text).contains(&"academic-table"));
    }

    #[test]
    fn table_block_keeps_heading_when_next_h2_follows() {
        let text = "## 学术工具\n\n| 甲 | 乙 |\n| --- | --- |\n| 一 | 二 |\n\n## 下一节\n\n| 丙 | 丁 |\n| --- | --- |\n| 三 | 四 |\n";
        let lines: Vec<&str> = text.split('\n').collect();
        let blocks = parse_tables(&lines);
        assert_eq!(blocks.len(), 2);
        assert_eq!(
            blocks[0].heading, "学术工具",
            "表块 heading 被下一 H2 覆盖：{:?}",
            blocks[0].heading
        );
        assert_eq!(blocks[1].heading, "下一节");
        // 紧邻下一 H2 的表格仍按原节过闸
        assert!(rules_of("heading-next-h2", text).contains(&"academic-table"));
    }

    #[test]
    fn table_english_cell_candidate() {
        let text = "| Term | Definition |\n| --- | --- |\n| one two three four | five six seven eight |\n";
        assert!(rules_of("en-prose", text).contains(&"table-en-prose"));
    }

    #[test]
    fn table_chinese_cell_ok() {
        let text = "| 甲 | 乙 |\n| --- | --- |\n| 一二三四 | 二 |\n";
        assert!(!rules_of("zh-cell", text).contains(&"table-en-prose"));
    }

    // ---- 图片 ----

    fn scan_image(tag: &str, text: &str, make_asset: bool) -> Vec<(usize, &'static str, String)> {
        let tree = TempTree::new(tag);
        if make_asset {
            // 词条位于 zh/a/，`../assets/x.png` 解析到 zh/assets/x.png。
            tree.write("zh/assets/x.png", "");
        }
        let p = tree.write("zh/a/slug.md", text);
        check_file(&p, false)
    }

    fn image_rules(tag: &str, text: &str, make_asset: bool) -> Vec<&'static str> {
        scan_image(tag, text, make_asset)
            .into_iter()
            .map(|(_, rule, _)| rule)
            .collect()
    }

    #[test]
    fn image_alt_chinese_ok() {
        let rules = image_rules("alt-zh", "![图](../assets/x.png)\n", true);
        assert!(!rules.contains(&"alt-lang"), "{rules:?}");
    }

    #[test]
    fn image_alt_english_rejected() {
        let rules = image_rules("alt-en", "![cat](../assets/x.png)\n", true);
        assert!(rules.contains(&"alt-lang"), "{rules:?}");
    }

    #[test]
    fn image_base_rejected() {
        let rules = image_rules("base-plain", "![图](x.png)\n", false);
        assert!(rules.contains(&"img-base"), "{rules:?}");
    }

    #[test]
    fn image_base_entry_depth_ok() {
        let rules = image_rules("base-depth", "![图](../../en/assets/x.png)\n", false);
        assert!(!rules.contains(&"img-base"), "{rules:?}");
    }

    #[test]
    fn image_base_old_root_assets_rejected() {
        let rules = image_rules("base-old-root", "![图](../../assets/x.png)\n", false);
        assert!(rules.contains(&"img-base"), "{rules:?}");
    }

    #[test]
    fn iter_zh_covers_current_layout() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let files = iter_zh(repo).expect("iter_zh");
        assert!(files.len() > 1000, "iter_zh 仅 {} 件", files.len());
        for p in &files {
            let norm = p.to_string_lossy().replace('\\', "/");
            assert!(norm.contains("/zh/"), "{norm}");
        }
    }

    #[test]
    fn image_resolve_rejected() {
        let rules = image_rules("resolve-miss", "![图](../assets/missing.png)\n", false);
        assert!(rules.contains(&"img-resolve"), "{rules:?}");
    }

    #[test]
    fn image_resolve_ok() {
        let rules = image_rules("resolve-ok", "![图](../assets/x.png)\n", true);
        assert!(!rules.contains(&"img-resolve"), "{rules:?}");
    }

    #[test]
    fn unreadable_file_is_reported_not_silently_clean() {
        let tree = TempTree::new("unreadable");
        let missing = tree.root.join("zh/a/missing.md");
        let issues = check_file(&missing, false);
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(issues[0].1, "read-error");
        assert!(issues[0].2.contains("missing.md"), "{:?}", issues[0]);
        assert!(HARD_RULES.contains(&"read-error"), "read-error 须进硬规则");
    }

    #[test]
    fn run_errors_when_zh_dir_missing_or_empty() {
        let tree = TempTree::new("no-zh");
        let env = run(&tree.root, false, None, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.data);
        assert!(env.errors.iter().any(|e| e.message.contains("zh")), "{:?}", env.errors);
        // zh 存在但无任何可检查文件同样不得空集假绿
        std::fs::create_dir_all(tree.root.join("zh")).unwrap();
        let env = run(&tree.root, false, None, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.data);
        assert!(!env.errors.is_empty());
        // --yuanwen 缺 en 亦显式报错
        let env = run(&tree.root, true, None, false);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING, "{:?}", env.data);
        assert!(env.errors.iter().any(|e| e.message.contains("en")), "{:?}", env.errors);
    }

    #[test]
    fn report_write_failure_is_explicit_error() {
        let tree = TempTree::new("report-fail");
        tree.write("zh/a/slug.md", "普通正文。\n");
        // state 被普通文件占位，create_dir_all 必然失败
        tree.write("state", "not a directory");
        let env = run(&tree.root, false, None, false);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "{:?}", env.data);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
    }

    #[test]
    fn report_is_written_atomically_without_temp_residue() {
        let tree = TempTree::new("report-atomic");
        tree.write("zh/a/slug.md", "普通正文。\n");
        let env = run(&tree.root, false, None, false);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let report = tree.root.join("state/tables-images-report.json");
        assert!(report.is_file());
        let names: Vec<String> = std::fs::read_dir(tree.root.join("state"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["tables-images-report.json".to_string()], "{names:?}");
    }
}
