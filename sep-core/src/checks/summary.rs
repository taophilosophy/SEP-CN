use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const CJK_MIN: char = '\u{4e00}';
const CJK_MAX: char = '\u{9fff}';
const PUNCT_MIN: char = '\u{3000}';
const PUNCT_MAX: char = '\u{303f}';
const FULL_MIN: char = '\u{ff00}';
const FULL_MAX: char = '\u{ffef}';

#[derive(Debug, Serialize)]
struct Mismatch {
    path: String,
    summary: String,
    h1: String,
}

#[derive(Debug, Serialize)]
struct Dup {
    path: String,
    count: usize,
}

#[derive(Debug, Serialize)]
struct AliasFrag {
    line: usize,
    fragment: String,
}

#[derive(Debug, Serialize)]
struct NavEmpty {
    line: usize,
    title: String,
}

#[derive(Debug, Serialize)]
struct Report {
    entries: usize,
    nav_groups: usize,
    paths_by_top_dir: BTreeMap<String, usize>,
    indent_levels: BTreeMap<String, usize>,
    missing: Vec<String>,
    orphans: Vec<String>,
    bad_names: Vec<String>,
    duplicates: Vec<Dup>,
    frontmatter: Vec<String>,
    near_empty: usize,
    h1_mismatch: Vec<Mismatch>,
    alias_fragments: Vec<AliasFrag>,
    empty_nav_groups: Vec<NavEmpty>,
    unparsed: usize,
    hard: usize,
    ok: bool,
}

fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn is_cjk(ch: char) -> bool {
    (CJK_MIN..=CJK_MAX).contains(&ch)
        || (PUNCT_MIN..=PUNCT_MAX).contains(&ch)
        || (FULL_MIN..=FULL_MAX).contains(&ch)
}

fn unescape_title(t: &str) -> String {
    t.replace("\\[", "[")
        .replace("\\]", "]")
        .replace("\\*", "*")
        .trim()
        .to_string()
}

fn is_alias(t: &str) -> bool {
    t.contains("— see") || t.contains("——见") || t.trim_start().starts_with('*')
}

fn norm_title(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_space = false;
        } else if !last_space {
            out.push(' ');
            last_space = true;
        }
    }
    out.trim().to_string()
}

fn resolve(root: &Path, p: &str) -> PathBuf {
    if let Some(rest) = p.strip_prefix("../") {
        root.join(rest)
    } else {
        root.join("zh").join(p)
    }
}

fn load_baseline_titles(root: &Path) -> HashMap<String, String> {
    let path = root.join("baseline").join("entries.json");
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return HashMap::new();
    };
    let mut out = HashMap::new();
    let entries = value.get("entries").unwrap_or(&value);
    match entries {
        serde_json::Value::Array(items) => {
            for item in items {
                if let (Some(slug), Some(title)) = (
                    item.get("slug").and_then(|v| v.as_str()),
                    item.get("title").and_then(|v| v.as_str()),
                ) {
                    out.insert(slug.to_string(), title.to_string());
                }
            }
        }
        serde_json::Value::Object(map) => {
            for (slug, item) in map {
                if let Some(title) = item.get("title").and_then(|v| v.as_str()) {
                    out.insert(slug.clone(), title.to_string());
                }
            }
        }
        _ => {}
    }
    out
}

fn first_line(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    Some(text.split('\n').next().unwrap_or_default().to_string())
}

pub fn run(root: &Path) -> Envelope {
    let summary_path = root.join("zh").join("SUMMARY.md");
    let Ok(text) = fs::read_to_string(&summary_path) else {
        return Envelope::new("check.summary", 2)
            .with_errors(vec![Diagnostic::error("E_INPUT", "zh/SUMMARY.md 缺失")]);
    };
    let line_re = Regex::new(r"^\s*\*\s+(.*)$").unwrap();
    let title_re = Regex::new(r"\[([^]]*)\]").unwrap();
    let path_re = Regex::new(r"\]\(([^)]*)\)").unwrap();
    let header_re = Regex::new(r"^\s*\* \[(.*)\]\(([^)]*)\)\s*$").unwrap();
    let func_start = Regex::new(r"^(and|of|in|on|to|for|with|is|are)\b").unwrap();
    let func_end = Regex::new(r"\b(and|or|of|in|on|to|for|with)$").unwrap();

    let mut entries: Vec<(String, String, usize)> = Vec::new();
    let mut navs: Vec<(usize, usize, String)> = Vec::new();
    let mut rows_meta: Vec<(usize, usize)> = Vec::new();
    let mut unparsed = 0usize;
    for (idx, raw) in text.split('\n').enumerate() {
        let line_no = idx + 1;
        let s = raw.trim_end_matches('\r');
        let Some(caps) = line_re.captures(s) else {
            continue;
        };
        let content = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let indent = s.chars().take_while(|c| c.is_whitespace()).count();
        let mt = title_re.captures(content);
        let mp = path_re.captures(content);
        match (mt, mp) {
            (Some(t), Some(p)) => {
                let title = t.get(1).map(|m| m.as_str()).unwrap_or_default().to_string();
                let path = p.get(1).map(|m| m.as_str()).unwrap_or_default().to_string();
                entries.push((title, path, indent));
                rows_meta.push((line_no, indent));
            }
            _ => {
                if content.contains("](") || content.starts_with('[') {
                    unparsed += 1;
                } else {
                    navs.push((line_no, indent, content.trim().to_string()));
                    rows_meta.push((line_no, indent));
                }
            }
        }
    }

    // 空分组行：无子行
    let mut nav_empty = Vec::new();
    for (line_no, indent, title) in &navs {
        if title.contains("— see") || title.contains("——见") {
            continue;
        }
        let next = rows_meta.iter().find(|(n, _)| n > line_no).map(|(_, i)| *i);
        if next.is_none_or(|i| i <= *indent) {
            nav_empty.push(NavEmpty {
                line: *line_no,
                title: title.clone(),
            });
        }
    }

    // H1 一致性
    let mut mismatch = Vec::new();
    for raw in text.split('\n') {
        let s = raw.trim_end_matches('\r');
        let Some(caps) = header_re.captures(s) else {
            continue;
        };
        let title = caps.get(1).map(|m| m.as_str()).unwrap_or_default();
        let path = caps.get(2).map(|m| m.as_str()).unwrap_or_default();
        if path == "../README.md" || is_alias(title) {
            continue;
        }
        let full = resolve(root, path);
        if !full.is_file() {
            continue;
        }
        let Some(first) = first_line(&full) else {
            continue;
        };
        if first.trim() == "---" {
            continue;
        }
        let want = unescape_title(title);
        let have = first.trim_start_matches('#').trim().to_string();
        if want.is_empty() {
            return Envelope::new("check.summary", 3).with_errors(vec![Diagnostic::error(
                "E_EMPTY_TITLE",
                format!("SUMMARY 条目文字为空：{path}"),
            )]);
        }
        if want != have {
            mismatch.push(Mismatch {
                path: path.to_string(),
                summary: want,
                h1: have,
            });
        }
    }

    // 别名片段
    let titles = load_baseline_titles(root);
    let full_set: HashSet<String> = titles
        .values()
        .filter(|v| !v.is_empty())
        .map(|v| norm_title(v))
        .collect();
    let mut alias_bad = Vec::new();
    if !titles.is_empty() {
        for (_line_no, _indent, t) in &navs {
            if !t.contains(" — see") {
                continue;
            }
            let (left, right) = t.split_once(" — see").unwrap();
            let idx = left
                .char_indices()
                .filter(|(_, ch)| is_cjk(*ch))
                .map(|(i, ch)| i + ch.len_utf8())
                .next_back();
            let frag = idx
                .map(|i| left[i..].trim())
                .unwrap_or("")
                .replace("\\*", "");
            let frag = frag.trim();
            let nf = norm_title(frag);
            let nr = norm_title(right);
            if frag.is_empty() || nf == nr || full_set.contains(&nf) {
                continue;
            }
            if func_start.is_match(frag) || func_end.is_match(frag) {
                alias_bad.push(AliasFrag {
                    line: *_line_no,
                    fragment: frag.to_string(),
                });
            }
        }
    }

    // 缺失、孤儿、坏名、重复
    let mut missing = Vec::new();
    let mut ref_set = HashSet::new();
    let mut top_dirs: BTreeMap<String, usize> = BTreeMap::new();
    let mut indent_levels: BTreeMap<String, usize> = BTreeMap::new();
    // 存在性与后续正文抽检均按条目并行；结果按 entries 原序归并。
    let existence: Vec<bool> = entries
        .par_iter()
        .map(|(_t, p, _i)| resolve(root, p).is_file())
        .collect();
    for ((_t, p, indent), exists) in entries.iter().zip(existence) {
        *top_dirs
            .entry(p.split('/').next().unwrap_or_default().to_string())
            .or_insert(0) += 1;
        *indent_levels.entry(indent.to_string()).or_insert(0) += 1;
        ref_set.insert(p.clone());
        if !exists {
            missing.push(p.clone());
        }
    }

    let mut orphans = Vec::new();
    fn walk_orphans(dir: &Path, base: &Path, ref_set: &HashSet<String>, out: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                if matches!(name.as_ref(), ".git" | "node_modules" | "script") {
                    continue;
                }
                walk_orphans(&path, base, ref_set, out);
            } else if path.extension().is_some_and(|e| e == "md") {
                let rel = posix(path.strip_prefix(base).unwrap_or(&path));
                if !ref_set.contains(&rel) {
                    out.push(rel);
                }
            }
        }
    }
    walk_orphans(&root.join("zh"), &root.join("zh"), &ref_set, &mut orphans);
    orphans.sort();

    let mut bad_names = Vec::new();
    for (_t, p, _i) in &entries {
        let name = p.rsplit('/').next().unwrap_or(p);
        let bad = name.chars().any(|c| {
            c.is_whitespace()
                || c == ':'
                || is_cjk(c)
                || matches!(c, '<' | '>' | '|' | '?' | '*' | '"')
        });
        if bad {
            bad_names.push(p.clone());
        }
    }

    let mut counts: HashMap<String, usize> = HashMap::new();
    for (t, p, _i) in &entries {
        if !(t.contains("— see") || t.contains("——见") || p == "../README.md") {
            *counts.entry(p.clone()).or_insert(0) += 1;
        }
    }
    let mut duplicates: Vec<Dup> = counts
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(path, count)| Dup { path, count })
        .collect();
    duplicates.sort_by(|a, b| a.path.cmp(&b.path));

    let inspected: Vec<(Option<String>, bool)> = entries
        .par_iter()
        .map(|(_t, p, _i)| {
            let full = resolve(root, p);
            let Ok(content) = fs::read_to_string(&full) else {
                return (None, false);
            };
            let content = content.strip_prefix('\u{feff}').unwrap_or(&content);
            let lines: Vec<&str> = content.split('\n').collect();
            let fm = lines
                .first()
                .is_some_and(|l| l.trim() == "---")
                .then(|| p.clone());
            let near = lines.iter().filter(|l| !l.trim().is_empty()).count() <= 1;
            (fm, near)
        })
        .collect();
    let mut frontmatter = Vec::new();
    let mut near_empty = 0usize;
    for (fm, near) in inspected {
        if let Some(p) = fm {
            frontmatter.push(p);
        }
        if near {
            near_empty += 1;
        }
    }

    let hard = unparsed
        + missing.len()
        + bad_names.len()
        + duplicates.len()
        + mismatch.len()
        + alias_bad.len()
        + nav_empty.len();
    let report = Report {
        entries: entries.len(),
        nav_groups: navs.len(),
        paths_by_top_dir: top_dirs,
        indent_levels,
        missing,
        orphans,
        bad_names,
        duplicates,
        frontmatter,
        near_empty,
        h1_mismatch: mismatch,
        alias_fragments: alias_bad,
        empty_nav_groups: nav_empty,
        unparsed,
        hard,
        ok: hard == 0,
    };
    let exit = if hard == 0 { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("check.summary", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if hard > 0 {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_SUMMARY",
            format!("{hard} 项硬错误"),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_title_collapses_non_alnum() {
        assert_eq!(norm_title("Kant, Immanuel!"), "kant immanuel");
    }

    #[test]
    fn unescape_handles_brackets() {
        assert_eq!(unescape_title("\\[Abailard\\] *x*"), "[Abailard] *x*");
    }
}
