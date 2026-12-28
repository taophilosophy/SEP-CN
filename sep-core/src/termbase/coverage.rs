//! 术语落地全覆盖核验（自 `tools/term_coverage.py` 迁移，T068／specs/008）。
//!
//! 对每个非存根词条：扫英文源（`en/` 镜像，References 尾部裁剪）中出现的登记册术语
//! （词边界、变音符折叠、允许尾 s 复数），再查中文译文是否含任一登记变体；英文出现而
//! 中文零变体 → 「未落实」缺口（只报告不修改）。路径按 ADR-0009 的 `zh/<letter>/<slug>`
//! 布局解析（Python 原实现的根级 `[a-z1]/` 已随布局迁移失效，此处修正）。

use crate::checks::terms::registry_rows;
use crate::termbase::fold::norm_key;
use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::json;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use unicode_casefold::UnicodeCaseFold;

static FENCE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)```.*?```").unwrap());
static TAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\n## (?:References|Bibliography|Academic Tools|Other Internet Resources|Related Entries)[^\n]*\n")
        .unwrap()
});
static SPLIT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[/／；、;，]").unwrap());
static PREFIX_PAREN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^（[^）]*）").unwrap());
static ALSO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?:亦作|译作)[“"]([^”"]{1,40})[”"]"#).unwrap());
static QUOTE_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^[“"]([^”"]{1,40})[”"]"#).unwrap());
static BOOK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"《([^《》]{1,60})》").unwrap());

/// 译法集合：主形按 / ／ ； 、 ; ， 拆分变体；并吸收注记里的亦作/译作引号变体与书名号主形。
pub fn translations(cell: &str) -> HashSet<String> {
    let body = PREFIX_PAREN_RE.replace(cell, "").to_string();
    let head = body.split('（').next().unwrap_or("").trim();
    let mut variants: HashSet<String> = SPLIT_RE
        .split(head)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect();
    for cap in ALSO_RE.captures_iter(cell) {
        for v in SPLIT_RE.split(&cap[1]).map(str::trim).filter(|v| !v.is_empty()) {
            variants.insert(v.to_string());
        }
        let mut rest = &cell[cap.get(0).map_or(0, |m| m.end())..];
        loop {
            let t = rest.trim_start();
            let Some(m2) = QUOTE_PREFIX_RE.captures(t) else {
                break;
            };
            for v in SPLIT_RE.split(&m2[1]).map(str::trim).filter(|v| !v.is_empty()) {
                variants.insert(v.to_string());
            }
            rest = &t[m2.get(0).map_or(0, |m| m.end())..];
        }
    }
    for cap in BOOK_RE.captures_iter(cell) {
        let v = cap[1].trim();
        if !v.is_empty() {
            variants.insert(v.to_string());
        }
    }
    variants
}

pub(crate) fn nonstub_docs(root: &Path) -> Vec<String> {
    let zh = root.join("zh");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&zh)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| {
                    p.is_dir()
                        && p.file_name().is_some_and(|n| {
                            let s = n.to_string_lossy();
                            s.chars().count() == 1
                                && s.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c == '1')
                        })
                })
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();
    let mut docs = Vec::new();
    for d in dirs {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&d)
            .map(|rd| {
                rd.filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "md"))
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        for p in files {
            let Some(text) = std::fs::read_to_string(&p).ok() else {
                continue;
            };
            let body = text.lines().filter(|l| !l.trim().is_empty()).count();
            if body > 10 {
                docs.push(p.strip_prefix(root).unwrap_or(&p).to_string_lossy().replace('\\', "/"));
            }
        }
    }
    docs
}

fn resolve_doc(root: &Path, doc: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(doc);
    let candidates = if p.is_absolute() {
        vec![p]
    } else {
        vec![root.join(doc), root.join("zh").join(doc)]
    };
    candidates
        .into_iter()
        .find(|c| c.is_file())
        .ok_or_else(|| format!("词条文件不存在：{doc}"))
}

fn load_en(root: &Path, doc: &Path) -> Result<String, String> {
    let Some(letter) = doc
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
    else {
        return Err("无法从路径推导 zh 字母目录".to_string());
    };
    let Some(slug) = doc.file_stem().map(|n| n.to_string_lossy().to_string()) else {
        return Err("无法从路径推导 zh 词条 slug".to_string());
    };
    let p = root.join("en").join(&letter).join(format!("{slug}.md"));
    let text = std::fs::read_to_string(&p).map_err(|e| {
        format!(
            "en 镜像缺失或不可读 {}：{e}",
            p.strip_prefix(root).unwrap_or(&p).display()
        )
    })?;
    let text = FENCE_RE.replace_all(&text, " ").to_string();
    let text: String = text
        .lines()
        .filter(|l| !l.contains("plato.stanford.edu"))
        .collect::<Vec<_>>()
        .join("\n");
    let out = TAIL_RE.split(&text).next().unwrap_or("").to_string();
    if out.trim().is_empty() {
        return Err(format!("en 正文为空 {}", p.strip_prefix(root).unwrap_or(&p).display()));
    }
    Ok(out)
}

fn en_pattern(key: &str) -> String {
    let body = key
        .split_whitespace()
        .map(regex::escape)
        .collect::<Vec<_>>()
        .join(r"\s+");
    format!("{body}s?")
}

fn is_latin_boundary(c: char) -> bool {
    c.is_ascii_alphabetic() || ('\u{C0}'..='\u{24F}').contains(&c)
}

/// 词界检索：等价 Python `(?<![A-Za-z\u00C0-\u024F])…s?(?![A-Za-z])`；
/// 用线性 regex + 手工邻界判定，避免 fancy-regex 在大语料上的回溯开销。
fn find_worded(re: &Regex, hay: &str) -> Option<(usize, usize)> {
    for m in re.find_iter(hay) {
        let before_ok = hay[..m.start()]
            .chars()
            .next_back()
            .is_none_or(|c| !is_latin_boundary(c));
        let after_ok = hay[m.end()..].chars().next().is_none_or(|c| !c.is_ascii_alphabetic());
        if before_ok && after_ok {
            return Some((m.start(), m.end()));
        }
    }
    None
}

struct Entry {
    en_key: String,
    variants: HashSet<String>,
    term: String,
    label: &'static str,
    first: String,
    pattern: Option<Regex>,
}

fn entries(root: &Path) -> Vec<Entry> {
    let mut out = Vec::new();
    for (rel, label) in [("zh/shu-yu-biao.md", "术语"), ("zh/ren-ming-biao.md", "人名")] {
        for row in registry_rows(&root.join(rel)) {
            let key = norm_key(&row.term);
            if key.chars().count() < 2 {
                continue;
            }
            let has_diacritic = row.term.chars().any(|c| c as u32 > 127);
            let pattern = Regex::new(&en_pattern(if has_diacritic { &row.term } else { &key })).ok();
            out.push(Entry {
                en_key: key,
                variants: translations(&row.trans),
                term: row.term,
                label,
                first: row.first,
                pattern,
            });
        }
    }
    out.sort_by_key(|e| std::cmp::Reverse(e.en_key.chars().count()));
    out
}

fn excerpt(en_text: &str, start: usize, end: usize) -> String {
    let chars: Vec<char> = en_text.chars().collect();
    let s = start.saturating_sub(50);
    let e = (end + 50).min(chars.len());
    let slice: String = chars[s.min(chars.len())..e].iter().collect();
    slice.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn run(root: &Path, docs: &[String]) -> Envelope {
    let explicit = !docs.is_empty();
    let targets: Vec<String> = if docs.is_empty() {
        nonstub_docs(root)
    } else {
        docs.to_vec()
    };
    let entries = entries(root);
    let mut gaps = Vec::new();
    let mut missing = Vec::new();
    let mut errors = Vec::new();
    let mut checked = 0usize;
    for doc in &targets {
        let zh_path = match resolve_doc(root, doc) {
            Ok(p) => p,
            Err(e) => {
                if explicit {
                    errors.push(Diagnostic::error("E_DOC", e));
                } else {
                    missing.push(json!({"doc": doc, "reason": e}));
                }
                continue;
            }
        };
        let zh_text = match std::fs::read_to_string(&zh_path) {
            Ok(t) => t,
            Err(e) => {
                missing.push(json!({"doc": doc, "reason": format!("zh 不可读：{e}")}));
                continue;
            }
        };
        let en_raw_text = match load_en(root, &zh_path) {
            Ok(t) => t,
            Err(e) => {
                missing.push(json!({"doc": doc, "reason": e}));
                continue;
            }
        };
        let en_text = norm_key(&en_raw_text);
        let en_raw: String = en_raw_text.case_fold().collect();
        checked += 1;
        let mut seen: HashSet<&str> = HashSet::new();
        for e in &entries {
            if seen.contains(e.en_key.as_str()) {
                continue;
            }
            let Some(re) = e.pattern.as_ref() else {
                continue;
            };
            let has_diacritic = e.term.chars().any(|c| c as u32 > 127);
            let hay = if has_diacritic { &en_raw } else { &en_text };
            let Some((m_start, m_end)) = find_worded(re, hay) else {
                continue;
            };
            seen.insert(e.en_key.as_str());
            if !e.variants.iter().any(|v| zh_text.contains(v.as_str())) {
                let mut variants: Vec<&str> = e.variants.iter().map(String::as_str).collect();
                variants.sort();
                let joined: String = variants.join("／");
                // Python 用匹配串（hay）的字符位置，却在折叠文本 en_text 上取窗口；此处照搬。
                let start = hay[..m_start].chars().count();
                let end = hay[..m_end].chars().count();
                gaps.push(json!({
                    "doc": doc,
                    "label": e.label,
                    "term": e.term,
                    "variants": joined.chars().take(60).collect::<String>(),
                    "first_seen": e.first,
                    "ctx": excerpt(&en_text, start, end),
                }));
            }
        }
    }
    if !errors.is_empty() {
        return Envelope::new("termbase.coverage", EXIT_INPUT_MISSING).with_errors(errors);
    }
    Envelope::new("termbase.coverage", EXIT_OK).with_data(json!({
        "docs_checked": checked,
        "registry_rows": entries.len(),
        "gaps": gaps,
        "missing": missing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tcov-{}-{tag}-{nanos}", std::process::id()));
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
    fn translations_split_and_notes() {
        let t = translations("构造主义；建构主义（亦作“构成主义”）");
        assert!(t.contains("构造主义"));
        assert!(t.contains("建构主义"));
        assert!(t.contains("构成主义"));
        let b = translations("《数学原理》");
        assert!(b.contains("数学原理"));
    }

    #[test]
    fn en_pattern_boundaries() {
        let p = en_pattern("a fortiori argument");
        assert!(p.contains(r"\s+"));
        assert!(p.ends_with("s?"));
    }

    #[test]
    fn translations_handles_prefix_paren_and_quote_variants() {
        let t = translations("（限定语）主形／别名；又一名");
        assert!(t.contains("主形"));
        assert!(t.contains("别名"));
        assert!(t.contains("又一名"));
        assert!(!t.iter().any(|v| v.contains("限定语")));
        // 连续引号变体吸收
        let t2 = translations("主形（亦作“甲”“乙”）");
        assert!(t2.contains("甲"));
        assert!(t2.contains("乙"));
        // 拆分标点覆盖 ／ ; ， ； 、
        let t3 = translations("a／b；c、d;e，f");
        for v in ["a", "b", "c", "d", "e", "f"] {
            assert!(t3.contains(v), "{t3:?}");
        }
    }

    #[test]
    fn find_worded_enforces_latin_boundaries_and_plural() {
        let re = Regex::new(&en_pattern("term")).expect("re");
        assert!(find_worded(&re, "a term here").is_some());
        assert!(find_worded(&re, "terms").is_some());
        // 前置拉丁字母 → 不是词界
        assert!(find_worded(&re, "xterm").is_none());
        // 后置 ascii 字母 → 不是词界
        assert!(find_worded(&re, "terminal").is_none());
        // 非拉丁前置（中文）允许
        assert!(find_worded(&re, "术语term").is_some());
    }

    #[test]
    fn excerpt_centers_window_and_normalizes_spaces() {
        let text =
            "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore.";
        let e = excerpt(text, 30, 40);
        assert!(e.contains("consectetur") || e.contains("dolor"), "{e}");
        assert!(!e.contains("  "));
    }

    #[test]
    fn nonstub_docs_skips_short_and_non_letter_dirs() {
        let root = unique("nonstub");
        // a/ 下长文与短文；_x/ 非字母目录
        write(
            &root,
            "zh/a/long.md",
            "# T\n\nl1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n",
        );
        write(&root, "zh/a/short.md", "# T\n\n只有一行\n");
        write(
            &root,
            "zh/_x/skip.md",
            "# T\n\nl1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n",
        );
        let docs = nonstub_docs(&root);
        assert_eq!(docs, vec!["zh/a/long.md".to_string()]);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn load_en_strips_fences_and_reference_tail() {
        let root = unique("loaden");
        write(
            &root,
            "en/a/demo.md",
            "# Demo\n\nA term appears. `code` here.\n\n```\nterm in fence\n```\n\n## References\n\n- term in refs\n",
        );
        let doc = root.join("zh/a/demo.md");
        let text = load_en(&root, &doc).expect("load_en");
        assert!(text.contains("A term appears."));
        assert!(!text.contains("term in fence"));
        assert!(!text.contains("term in refs"));
        // 缺 en 文件 → 显式错误（不再静默返回空）
        let err = load_en(&root, &root.join("zh/z/none.md")).expect_err("缺 en 应报错");
        assert!(err.contains("en 镜像缺失"), "{err}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_gap_for_untranslated_registered_term() {
        let root = unique("run");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n| supervenience | — | 随附性 | a/demo | ADR | 2026-12-01 |\n",
        );
        write(
            &root,
            "zh/a/demo.md",
            "# 演示\n\n这里完全没有对应的中文译法。\n\n一\n二\n三\n四\n五\n六\n七\n八\n九\n十\n",
        );
        write(
            &root,
            "en/a/demo.md",
            "# Demo\n\nThe notion of supervenience is central.\n",
        );
        let env = run(&root, &[]);
        assert_eq!(env.data["docs_checked"], 1);
        let gaps = env.data["gaps"].as_array().expect("gaps");
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0]["term"], "supervenience");
        // 译文含变体 → 无缺口
        write(
            &root,
            "zh/a/demo.md",
            "# 演示\n\n随附性是核心。\n\n一\n二\n三\n四\n五\n六\n七\n八\n九\n十\n",
        );
        let env = run(&root, &[]);
        assert!(env.data["gaps"].as_array().expect("gaps").is_empty());
        // 显式 docs 清单
        let env = run(&root, &["zh/a/demo.md".to_string()]);
        assert_eq!(env.data["docs_checked"], 1);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_missing_en_and_rejects_unknown_explicit_doc() {
        let root = unique("missing");
        write(
            &root,
            "zh/shu-yu-biao.md",
            "| 键 | 原文 | 译法 | 首现 | 依据 | 裁定日期 |\n| --- | --- | --- | --- | --- | --- |\n",
        );
        write(
            &root,
            "zh/a/demo.md",
            "# 演示\n\n一\n二\n三\n四\n五\n六\n七\n八\n九\n十\n",
        );
        // 无 en 镜像：计入 missing，不计入 docs_checked
        let env = run(&root, &[]);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["docs_checked"], 0);
        let missing = env.data["missing"].as_array().expect("missing 数组");
        assert_eq!(missing.len(), 1, "{missing:?}");
        assert_eq!(missing[0]["doc"], "zh/a/demo.md");
        assert!(
            missing[0]["reason"].as_str().unwrap_or("").contains("en 镜像缺失"),
            "{missing:?}"
        );
        // 显式 docs 路径不存在：硬错（旧实现静默 checked=0 仍绿）
        let bad = run(&root, &["zh/a/nonexistent.md".to_string()]);
        assert_eq!(bad.exit_code, EXIT_INPUT_MISSING, "{:?}", bad.data);
        assert!(bad.errors.iter().any(|e| e.code == "E_DOC"), "{:?}", bad.errors);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
