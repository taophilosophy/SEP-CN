//! 1.1 目录域：分类目录对应性（自 `tools/check_mulu_s.py` 迁移）。
//!
//! 六项检查：坏链、路径不在 SUMMARY、覆盖缺口分类、共有路径标题不一致、
//! 重复收录、空节（整子树无条目）。硬错误为坏链／不在 SUMMARY／标题不一致／空节。

use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

const SUMMARY: &str = "zh/SUMMARY.md";
const MULU: &str = "zh/mu-lu-s.md";

static SUMMARY_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \[(.*)\]\(([^)]*)\)\s*$").unwrap());
static MULU_LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[((?:\\.|[^\\\]])*)\]\(([^)]*)\)").unwrap());
static FAKE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+—\s*see\s+(.*)$").unwrap());
static HEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#{1,6}) (.+?)\s*$").unwrap());
static ENTRY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \[").unwrap());

fn unescape(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(&next) = chars.peek()
            && matches!(next, '*' | '[' | ']')
        {
            out.push(next);
            chars.next();
            continue;
        }
        out.push(c);
    }
    out
}

fn normalize_key(base: &[&str], rest: &str) -> Option<String> {
    let mut parts: Vec<&str> = base.to_vec();
    let floor = parts.len();
    for seg in rest.split(['/', '\\']) {
        match seg {
            "" | "." => {}
            ".." => {
                if parts.len() <= floor {
                    return None;
                }
                parts.pop();
            }
            s => {
                if s.contains(':') {
                    return None;
                }
                parts.push(s);
            }
        }
    }
    if parts.len() == floor {
        return None;
    }
    Some(parts.join("/"))
}

/// 规范化目录路径；越出仓库根（多余 `..`、绝对路径、盘符）返回 None。
fn summary_key(p: &str) -> Option<String> {
    if p.starts_with('/') || p.starts_with('\\') || p.as_bytes().get(1) == Some(&b':') {
        return None;
    }
    if let Some(rest) = p.strip_prefix("../") {
        normalize_key(&[], rest)
    } else {
        normalize_key(&["zh"], p)
    }
}

fn is_fake(title: &str) -> bool {
    let Some(m) = FAKE_RE.captures(title) else {
        return false;
    };
    let left = title[..m.get(0).map_or(0, |x| x.start())].trim();
    let right = m.get(1).map_or("", |x| x.as_str()).trim();
    left == right
}

fn read(root: &Path, rel: &str) -> Result<String, String> {
    let p = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))
}

pub fn run(root: &Path) -> Envelope {
    let summary_text = match read(root, SUMMARY) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };
    let mulu_text = match read(root, MULU) {
        Ok(v) => v,
        Err(err) => return err_env(err),
    };

    // SUMMARY 条目：路径 → 标题（别名行不覆盖条目行）。
    let mut summary: BTreeMap<String, String> = BTreeMap::new();
    let mut broken: Vec<Value> = Vec::new();
    for (i, line) in summary_text.lines().enumerate() {
        let Some(c) = SUMMARY_LINE_RE.captures(line) else {
            continue;
        };
        let title = c.get(1).map_or("", |x| x.as_str());
        let raw_path = c.get(2).map_or("", |x| x.as_str());
        let Some(key) = summary_key(raw_path) else {
            broken.push(json!([i + 1, raw_path]));
            continue;
        };
        let alias = title.contains("— see") || title.contains("——见");
        if alias {
            summary.entry(key).or_insert_with(|| unescape(title));
        } else {
            summary.insert(key, unescape(title));
        }
    }

    // mu-lu-s 链接：路径 → 标题列表；坏链。
    let mut mulu: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (i, line) in mulu_text.lines().enumerate() {
        for c in MULU_LINK_RE.captures_iter(line) {
            let title = c.get(1).map_or("", |x| x.as_str());
            let path = c.get(2).map_or("", |x| x.as_str());
            if !path.ends_with(".md") {
                continue;
            }
            let Some(key) = summary_key(path) else {
                broken.push(json!([i + 1, path]));
                continue;
            };
            mulu.entry(key.clone()).or_default().push(unescape(title));
            if !root.join(&key).is_file() {
                broken.push(json!([i + 1, key]));
            }
        }
    }

    if summary.is_empty() {
        return err_env("zh/SUMMARY.md 无有效条目（空集或格式损坏），拒绝判绿".to_string());
    }
    if mulu.is_empty() {
        return err_env("mu-lu-s 无有效链接（空集或格式损坏），拒绝判绿".to_string());
    }
    let not_in_summary: Vec<String> = mulu.keys().filter(|p| !summary.contains_key(*p)).cloned().collect();

    let mut fake: Vec<String> = Vec::new();
    let mut alias: Vec<String> = Vec::new();
    let mut placeholder: Vec<String> = Vec::new();
    let mut real: Vec<String> = Vec::new();
    for (p, title) in &summary {
        if mulu.contains_key(p) {
            continue;
        }
        if is_fake(title) {
            fake.push(p.clone());
        } else if title.contains("— see") {
            alias.push(p.clone());
        } else if title.trim_start().starts_with('*') {
            placeholder.push(p.clone());
        } else if p != "README.md" {
            real.push(p.clone());
        }
    }

    let mut title_diff: Vec<Value> = Vec::new();
    for p in summary.keys() {
        let Some(titles) = mulu.get(p) else {
            continue;
        };
        for t in titles {
            if t.trim() != summary[p].trim() {
                title_diff.push(json!([p, t, summary[p]]));
            }
        }
    }

    let duplicates: Vec<Value> = mulu
        .iter()
        .filter(|(_, ts)| ts.len() > 1)
        .map(|(p, ts)| json!([p, ts.len()]))
        .collect();

    // 空节：标题区间内没有任何条目行。
    let mut heads: Vec<(usize, String, usize)> = Vec::new();
    let mut entry_lines: Vec<usize> = Vec::new();
    for (i, line) in mulu_text.lines().enumerate() {
        if let Some(c) = HEAD_RE.captures(line) {
            heads.push((
                c.get(1).map_or("", |x| x.as_str()).len(),
                unescape(c.get(2).map_or("", |x| x.as_str())),
                i + 1,
            ));
        }
        if ENTRY_RE.is_match(line) {
            entry_lines.push(i + 1);
        }
    }
    let mut empty_sections: Vec<Value> = Vec::new();
    for (idx, (lv, title, ln)) in heads.iter().enumerate() {
        let end = heads
            .iter()
            .skip(idx + 1)
            .find(|(lv2, _, _)| lv2 <= lv)
            .map(|(_, _, ln2)| *ln2);
        let lo = entry_lines.partition_point(|x| x <= ln);
        let hi = end.map_or(entry_lines.len(), |e| entry_lines.partition_point(|x| x < &e));
        if lo >= hi {
            empty_sections.push(json!([ln, lv, title]));
        }
    }

    let missing_total = summary.keys().filter(|p| !mulu.contains_key(*p)).count();
    let hard = broken.len() + not_in_summary.len() + title_diff.len() + empty_sections.len();
    let code = if hard == 0 { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.mulu", code).with_data(json!({
        "summary_paths": summary.len(),
        "mulu_paths": mulu.len(),
        "broken": broken,
        "not_in_summary": not_in_summary,
        "missing": {
            "total": missing_total,
            "fake": fake,
            "alias": alias,
            "placeholder": placeholder,
            "real": real,
        },
        "title_diff": title_diff,
        "duplicates": duplicates,
        "empty_sections": empty_sections,
        "hard_errors": hard,
    }))
}

fn err_env(msg: String) -> Envelope {
    Envelope::new("check.mulu", crate::EXIT_DATA_ERROR).with_errors(vec![crate::Diagnostic::error("E_MULU", msg)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-mulu-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    #[test]
    fn helpers_unescape_and_fake() {
        assert_eq!(unescape(r"\*甲 \[x\] \* 乙"), "*甲 [x] * 乙");
        assert_eq!(summary_key("a/b.md").as_deref(), Some("zh/a/b.md"));
        assert_eq!(summary_key("../a/b.md").as_deref(), Some("a/b.md"));
        assert_eq!(summary_key("../../x.md"), None);
        assert_eq!(summary_key("..\\..\\x.md"), None);
        assert_eq!(summary_key("/etc/x.md"), None);
        assert!(is_fake("递归 — see 递归"));
        assert!(!is_fake("递归 — see recursion"));
        assert!(!is_fake("普通标题"));
    }

    #[test]
    fn run_passes_on_consistent_fixture() {
        let root = unique("ok");
        write(&root, "zh/a/alpha.md", "# Alpha\n");
        write(&root, "zh/b/beta.md", "# Beta\n");
        write(
            &root,
            "zh/SUMMARY.md",
            "# Table of contents\n\n* [Alpha](a/alpha.md)\n* [Beta](b/beta.md)\n",
        );
        write(
            &root,
            "zh/mu-lu-s.md",
            "# 分类目录\n\n## 分类\n\n* [Alpha](a/alpha.md)\n* [Beta](b/beta.md)\n",
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["hard_errors"], 0);
        assert_eq!(env.data["summary_paths"], 2);
        assert_eq!(env.data["mulu_paths"], 2);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_flags_broken_not_in_summary_title_diff_and_empty_section() {
        let root = unique("bad");
        write(&root, "zh/a/alpha.md", "# Alpha\n");
        write(&root, "zh/z/ghost.md", "# Ghost\n");
        write(&root, "zh/SUMMARY.md", "* [Alpha](a/alpha.md)\n");
        write(
            &root,
            "zh/mu-lu-s.md",
            "# 分类目录\n\n## 空节\n\n## 分类\n\n* [Alpha 改名](a/alpha.md)\n* [Ghost](z/ghost.md)\n* [Missing](a/missing.md)\n",
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.data);
        assert_eq!(env.data["broken"].as_array().expect("broken").len(), 1);
        assert_eq!(env.data["not_in_summary"].as_array().expect("not_in_summary").len(), 2);
        assert_eq!(env.data["title_diff"].as_array().expect("title_diff").len(), 1);
        assert!(!env.data["empty_sections"].as_array().expect("empty").is_empty());
        assert!(env.data["hard_errors"].as_u64().expect("hard") > 0);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_missing_files() {
        let root = unique("missing");
        let env = run(&root);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        assert!(env.errors[0].message.contains("zh"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn escaping_paths_are_flagged_broken_not_probed() {
        let root = unique("escape");
        fs::create_dir_all(&root).expect("mkdir");
        let outside_name = format!("{}-outside.md", root.file_name().expect("name").to_string_lossy());
        let outside = root.parent().expect("parent").join(&outside_name);
        fs::write(&outside, "# Outside\n").expect("write outside");
        write(&root, "zh/a/alpha.md", "# Alpha\n");
        write(
            &root,
            "zh/SUMMARY.md",
            &format!("* [Alpha](a/alpha.md)\n* [Escape](../../{outside_name})\n"),
        );
        write(
            &root,
            "zh/mu-lu-s.md",
            &format!("# 分类目录\n\n## 分类\n\n* [Alpha](a/alpha.md)\n* [Escape](../../{outside_name})\n"),
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.data);
        let broken = env.data["broken"].as_array().expect("broken");
        assert_eq!(broken.len(), 2, "{:?}", env.data);
        assert_eq!(env.data["summary_paths"], 1, "{:?}", env.data);
        assert!(
            env.data["not_in_summary"].as_array().expect("nis").is_empty(),
            "{:?}",
            env.data
        );
        let _ = fs::remove_file(&outside);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
