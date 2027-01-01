//! 目录标题层独立复算（自 `specs/059-toc-title-normalize/bin/recheck.py` 迁移；073-A3.6）。
//!
//! 按原则谓词全量复扫 `zh/SUMMARY.md` 与 `zh/mu-lu-s.md`：P1–P8、P11a／P11b（含旧影子）、
//! P12 报告面、P13 作者栏分隔符、P14 根层残留；任何 zero_keys 非 0 即退出码 1。
//! 判官只读；字段与 Python 版同名同义，输出供 `sep --json check toc-titles` 取用。

use crate::html_entities::unescape;
use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static ALIAS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \\\*").unwrap());
static ENTRY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \[").unwrap());
static P3_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\S ——见").unwrap());
static P5_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"——见.*?： ").unwrap());
static P6_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \\\*[A-Za-z]").unwrap());
static P7_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#{1,6} ").unwrap());
static P12_HEAD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#{1,6} .*[0-9][\u{2013}\u{2014}\u{2015}][0-9]").unwrap());
static AUTHOR_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \[(.*)\]\([^)]*\)\s*$").unwrap());
static AUTHOR_SEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\band\b|&|;|,|，|；").unwrap());
static FRAG_LEAD_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[）)》)\s]+").unwrap());
static UP_LI_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<li>\s*([^<]*?)\s*&mdash;\s*see\s*<a[^>]*>([^<]*)</a>").unwrap());

/// P11a／P11b／P13 样本列表最多保留的条目数；总数另用独立计数，不得由样本长度截断。
const SAMPLE_LIMIT: usize = 10;

fn norm(s: &str) -> String {
    let low = s.to_lowercase();
    let mut out = String::new();
    let mut pending_space = false;
    for ch in low.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_space && !out.is_empty() {
                out.push(' ');
            }
            pending_space = false;
            out.push(ch);
        } else {
            pending_space = true;
        }
    }
    out
}

fn load_json_with_entries(root: &Path) -> Result<Value, String> {
    let p = root.join("baseline").join("entries.json");
    let text = fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON: {e}", p.display()))
}

fn load_titles(root: &Path) -> Result<HashSet<String>, String> {
    let v = load_json_with_entries(root)?;
    let mut out = HashSet::new();
    if let Some(items) = v.get("entries").and_then(|x| x.as_array()) {
        for e in items {
            if let Some(t) = e.get("title").and_then(|x| x.as_str()) {
                let t = t.trim();
                if !t.is_empty() {
                    out.insert(norm(t));
                }
            }
        }
    }
    Ok(out)
}

fn load_upstream_index(root: &Path) -> (HashSet<String>, HashSet<String>) {
    let dir = root.join("html").join("_catalog");
    let Ok(rd) = fs::read_dir(&dir) else {
        return (HashSet::new(), HashSet::new());
    };
    let mut snaps: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with("-contents.html"))
        })
        .collect();
    snaps.sort();
    let Some(path) = snaps.last() else {
        return (HashSet::new(), HashSet::new());
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return (HashSet::new(), HashSet::new());
    };
    let mut text = raw;
    for tag in ["em", "i", "strong", "b", "span"] {
        text = text.replace(&format!("<{tag}>"), "").replace(&format!("</{tag}>"), "");
    }
    let mut lefts = HashSet::new();
    let mut rights = HashSet::new();
    for c in UP_LI_RE.captures_iter(&text) {
        let l = c.get(1).map_or("", |m| m.as_str());
        let r = c.get(2).map_or("", |m| m.as_str());
        lefts.insert(norm(&unescape(l.trim())));
        rights.insert(norm(&unescape(r.trim())));
    }
    (lefts, rights)
}

fn load_p11_variants(root: &Path) -> HashSet<String> {
    let p = root.join("baseline").join("p11-variants.tsv");
    let Ok(text) = fs::read_to_string(&p) else {
        return HashSet::new();
    };
    let mut out = HashSet::new();
    for line in text.split('\n').skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let first = line.split('\t').next().unwrap_or("");
        out.insert(norm(first));
    }
    out
}

/// 条目行行末配平括号组（作者栏）；无作者栏返回 None（与 Python `author_field` 同口径）。
fn author_field(line: &str) -> Option<String> {
    let caps = AUTHOR_LINE_RE.captures(line)?;
    let t = caps.get(1)?.as_str().trim_end();
    if !t.ends_with(')') {
        return None;
    }
    let chars: Vec<char> = t.chars().collect();
    let mut depth = 0i32;
    for i in (0..chars.len()).rev() {
        if chars[i] == ')' {
            depth += 1;
        } else if chars[i] == '(' {
            depth -= 1;
            if depth == 0 {
                let inner: String = chars[i + 1..chars.len() - 1].iter().collect();
                return Some(inner);
            }
        }
    }
    None
}

fn root_strays(root: &Path) -> Vec<String> {
    ["SUMMARY.md", "mu-lu-s.md"]
        .iter()
        .filter(|f| root.join(f).exists())
        .map(|f| f.to_string())
        .collect()
}

fn read_lines(path: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读 {} 失败: {e}", path.display()))?;
    Ok(text.split('\n').map(|s| s.replace('\r', "")).collect())
}

fn compute(root: &Path) -> Result<Value, String> {
    let summary = read_lines(&root.join("zh").join("SUMMARY.md"))?;
    let mulu = read_lines(&root.join("zh").join("mu-lu-s.md"))?;

    let mut res = Map::new();
    let count_in = |text: &str, token: &str| text.matches(token).count();

    // P1/P2：字符层，全两文件
    let p1: usize = summary
        .iter()
        .chain(mulu.iter())
        .map(|l| l.matches('\u{2027}').count())
        .sum();
    let p2: usize = summary
        .iter()
        .chain(mulu.iter())
        .map(|l| count_in(l, "&ndash;") + count_in(l, "&mdash;") + count_in(l, "&amp;"))
        .sum();
    res.insert("P1_U2027".into(), json!(p1));
    res.insert("P2_html_entity".into(), json!(p2));

    // 别名行／分组行／条目行
    let mut alias_lines: Vec<(&str, usize, &str)> = Vec::new();
    let mut group_lines: Vec<(&str, usize, &str)> = Vec::new();
    let mut entry_lines: Vec<(&str, usize, &str)> = Vec::new();
    for (fname, lines) in [("SUMMARY.md", &summary), ("mu-lu-s.md", &mulu)] {
        for (i, line) in lines.iter().enumerate() {
            if ALIAS_RE.is_match(line) {
                if line.contains("— see") {
                    alias_lines.push((fname, i + 1, line.as_str()));
                } else {
                    group_lines.push((fname, i + 1, line.as_str()));
                }
            } else if ENTRY_RE.is_match(line) {
                entry_lines.push((fname, i + 1, line.as_str()));
            }
        }
    }

    res.insert(
        "P3_jian_leading_space".into(),
        json!(alias_lines.iter().filter(|(_, _, l)| P3_RE.is_match(l)).count()),
    );
    res.insert(
        "P4_colon_jian".into(),
        json!(alias_lines.iter().filter(|(_, _, l)| l.contains("：见")).count()),
    );
    res.insert(
        "P5_colon_space_after_jian".into(),
        json!(alias_lines.iter().filter(|(_, _, l)| P5_RE.is_match(l)).count()),
    );
    res.insert(
        "P6_group_en_first".into(),
        json!(group_lines.iter().filter(|(_, _, l)| P6_RE.is_match(l)).count()),
    );
    res.insert(
        "P7_mulu_en_dash_heading".into(),
        json!(
            mulu.iter()
                .filter(|l| P7_RE.is_match(l) && (l.contains('\u{2013}') || l.contains('\u{2015}')))
                .count()
        ),
    );
    res.insert(
        "P8_alias_missing_zh_link".into(),
        json!(
            alias_lines
                .iter()
                .filter(|(_, _, l)| !l.contains("——见") && !l.contains("：见"))
                .count()
        ),
    );

    res.insert("N_lines_SUMMARY".into(), json!(summary.len()));
    res.insert("N_lines_mulu".into(), json!(mulu.len()));
    res.insert("N_entries".into(), json!(entry_lines.len()));
    res.insert("N_alias".into(), json!(alias_lines.len()));
    res.insert("N_group".into(), json!(group_lines.len()));

    // P11：别名行左段 vs 上游索引 ∪ baseline 标题（ADR-0116 新硬门＋旧影子）
    match load_titles(root) {
        Ok(full) => {
            let (up_lefts, up_rights) = load_upstream_index(root);
            let variants = load_p11_variants(root);
            let mut a_bad: Vec<Value> = Vec::new();
            let mut b_bad: Vec<Value> = Vec::new();
            let mut legacy: Vec<Value> = Vec::new();
            let mut n_legacy = 0usize;
            let mut n_a = 0usize;
            let mut n_b = 0usize;
            for (fname, lineno, line) in &alias_lines {
                let Some((left, right)) = line.split_once("— see") else {
                    continue;
                };
                let k = left
                    .char_indices()
                    .filter(|(_, c)| ('\u{4e00}'..='\u{9fff}').contains(c))
                    .map(|(i, _)| i)
                    .next_back()
                    .map(|i| i + left[i..].chars().next().unwrap().len_utf8())
                    .unwrap_or(0);
                let frag_raw = left.get(k..).unwrap_or("").trim().replace("\\*", "");
                let frag = FRAG_LEAD_RE.replace(frag_raw.trim(), "").to_string();
                let nf = norm(&frag);
                let nr = norm(right);
                if !frag.is_empty() && !full.contains(&nf) && nf != nr {
                    n_legacy += 1;
                    if legacy.len() < SAMPLE_LIMIT {
                        legacy.push(json!({"file": fname, "line": lineno, "frag": frag}));
                    }
                }
                if !frag.is_empty() && !up_lefts.contains(&nf) && !full.contains(&nf) && !variants.contains(&nf) {
                    n_a += 1;
                    if a_bad.len() < SAMPLE_LIMIT {
                        a_bad.push(json!({"file": fname, "line": lineno, "frag": frag}));
                    }
                    if !full.contains(&nr) && !up_rights.contains(&nr) && !variants.contains(&nf) {
                        n_b += 1;
                        if b_bad.len() < SAMPLE_LIMIT {
                            b_bad.push(json!({"file": fname, "line": lineno, "frag": frag}));
                        }
                    }
                }
            }
            res.insert("P11a_upstream_or_title".into(), json!(n_a));
            res.insert("P11b_orphan_left".into(), json!(n_b));
            res.insert("P11_legacy_shadow".into(), json!(n_legacy));
            res.insert("P11_alias_left_not_baseline_title".into(), json!(n_legacy));
            res.insert("P11a_samples".into(), Value::Array(a_bad));
            res.insert("P11b_samples".into(), Value::Array(b_bad));
        }
        Err(err) => {
            for key in [
                "P11a_upstream_or_title",
                "P11b_orphan_left",
                "P11_legacy_shadow",
                "P11_alias_left_not_baseline_title",
            ] {
                res.insert(key.into(), json!(format!("ERROR: {err}")));
            }
        }
    }

    // P12：全库同类缺陷扫描（报告面）
    res.insert(
        "P12_entry_u2027".into(),
        json!(entry_lines.iter().filter(|(_, _, l)| l.contains('\u{2027}')).count()),
    );
    res.insert(
        "P12_entry_entity".into(),
        json!(entry_lines.iter().filter(|(_, _, l)| l.contains("&ndash;")).count()),
    );
    let p12_dash: Vec<usize> = mulu
        .iter()
        .enumerate()
        .filter(|(_, l)| P12_HEAD_RE.is_match(l))
        .map(|(i, _)| i + 1)
        .collect();
    res.insert("P12_mulu_heading_digit_dash".into(), json!(p12_dash));

    // P13：作者栏并列分隔符
    let mut bad_author: Vec<Value> = Vec::new();
    for (fname, lineno, line) in &entry_lines {
        if let Some(a) = author_field(line)
            && AUTHOR_SEP_RE.is_match(&a)
        {
            bad_author.push(json!({"file": fname, "line": lineno, "author": a}));
        }
    }
    res.insert("P13_author_separator".into(), json!(bad_author.len()));
    res.insert(
        "P13_samples".into(),
        Value::Array(bad_author.into_iter().take(SAMPLE_LIMIT).collect()),
    );

    // P14：根层残留
    let strays = root_strays(root);
    res.insert("P14_root_stray".into(), json!(strays.len()));
    res.insert("P14_samples".into(), json!(strays));

    Ok(Value::Object(res))
}

fn zero_keys() -> [&'static str; 12] {
    [
        "P1_U2027",
        "P2_html_entity",
        "P3_jian_leading_space",
        "P4_colon_jian",
        "P5_colon_space_after_jian",
        "P6_group_en_first",
        "P7_mulu_en_dash_heading",
        "P8_alias_missing_zh_link",
        "P11a_upstream_or_title",
        "P11b_orphan_left",
        "P13_author_separator",
        "P14_root_stray",
    ]
}

pub fn run(root: &Path) -> Envelope {
    let data = match compute(root) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.toc-titles", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_INPUT", err)]);
        }
    };
    let ok = zero_keys()
        .iter()
        .all(|k| data.get(*k).and_then(Value::as_u64) == Some(0));
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.toc-titles", code).with_data(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn tmp(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-toc-titles-{}-{tag}-{n}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, text).unwrap();
    }

    fn fixture(root: &Path, summary: &str, mulu: &str) {
        write(root, "zh/SUMMARY.md", summary);
        write(root, "zh/mu-lu-s.md", mulu);
        write(
            root,
            "baseline/entries.json",
            r#"{"entries":[{"slug":"alpha","title":"Alpha Beta"}]}"#,
        );
        write(root, "html/_catalog/20260101T000000Z-contents.html", "");
    }

    #[test]
    fn clean_fixture_passes() {
        let root = tmp("clean");
        fixture(
            &root,
            "# T\n\n* [Alpha Beta (Author)](a/alpha.md)\n* \\*偶然属性——见本质属性与偶然属性 accidental properties — see essential vs. accidental properties\n",
            "# T\n\n## A\n",
        );
        write(
            &root,
            "html/_catalog/20260101T000000Z-contents.html",
            "<li>accidental properties&mdash;see <a>essential vs. incidental properties</a></li>\n",
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{}", env.data);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn p1_to_p8_violations_are_counted() {
        let root = tmp("p18");
        fixture(
            &root,
            "# T\n\n* [Alpha Beta (A, B)](a/alpha.md)\n* \\*同——见同目标 same frag：见 X — see Same F\n* \\*en group\n",
            "# T\n\n## 1\u{2013}2 X\n",
        );
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["P1_U2027"], 0);
        assert!(env.data["P4_colon_jian"].as_u64().unwrap() >= 1);
        assert!(env.data["P7_mulu_en_dash_heading"].as_u64().unwrap() >= 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn p11_alias_orphan_and_variant() {
        let root = tmp("p11");
        fixture(
            &root,
            "# T\n\n* [Alpha Beta (Author)](a/alpha.md)\n* \\*未知——见某目标 unknown fragment — see Missing Target\n",
            "# T\n\n## A\n",
        );
        write(&root, "baseline/p11-variants.tsv", "path\tnote\nKnown Frag\tx\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(
            env.data["P11a_upstream_or_title"].as_u64().unwrap() >= 1,
            "{}",
            env.data
        );
        assert!(env.data["P11b_orphan_left"].as_u64().unwrap() >= 1, "{}", env.data);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn p11_counts_are_not_truncated_by_sample_limit() {
        let root = tmp("p11-counts");
        let mut summary = String::from("# T\n\n");
        for i in 0..12 {
            summary.push_str(&format!("* \\*未知{i}——见某目标 frag {i} — see Missing Target {i}\n"));
        }
        fixture(&root, &summary, "# T\n\n## A\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{}", env.data);
        assert_eq!(env.data["P11a_upstream_or_title"].as_u64().unwrap(), 12, "{}", env.data);
        assert_eq!(env.data["P11b_orphan_left"].as_u64().unwrap(), 12, "{}", env.data);
        assert_eq!(
            env.data["P11a_samples"].as_array().unwrap().len(),
            SAMPLE_LIMIT,
            "{}",
            env.data
        );
        assert_eq!(
            env.data["P11b_samples"].as_array().unwrap().len(),
            SAMPLE_LIMIT,
            "{}",
            env.data
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn p13_author_separator_detected() {
        let root = tmp("p13");
        fixture(&root, "# T\n\n* [Alpha Beta (A, B)](a/alpha.md)\n", "# T\n\n## A\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["P13_author_separator"], 1, "{}", env.data);
        assert_eq!(env.data["P13_samples"][0]["author"], "A, B");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn p14_root_stray_detected() {
        let root = tmp("p14");
        fixture(&root, "# T\n\n* [Alpha Beta](a/alpha.md) (Author)\n", "# T\n\n## A\n");
        write(&root, "SUMMARY.md", "# stray\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["P14_root_stray"], 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_repo_passes_with_expected_counts() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("仓库根")
            .to_path_buf();
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{}", env.data);
        assert_eq!(env.data["P1_U2027"], 0);
        assert_eq!(env.data["P11a_upstream_or_title"], 0);
        assert_eq!(env.data["P11b_orphan_left"], 0);
        assert_eq!(env.data["P13_author_separator"], 0);
        assert_eq!(env.data["P14_root_stray"], 0);
        assert!(env.data["N_entries"].as_u64().unwrap() > 3000);
    }
}
