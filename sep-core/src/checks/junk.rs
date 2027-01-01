use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::json;
use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;

const PATTERNS: [(&str, &str); 22] = [
    (r"(^|/)__pycache__/", "Python 字节码缓存"),
    (r"\.(pyc|pyo)$", "Python 字节码"),
    (r"\.log$", "日志"),
    (
        r"(^|/)\.screenshots/",
        "本地截图缓存（会话运行态；ADR-0147 与 clean-policy 同源）",
    ),
    (r"\.tmp$", "临时文件"),
    (r"\.bak$", "备份文件"),
    (r"\.swp$", "编辑器交换文件"),
    (r"~$", "编辑器备份"),
    (r"(^|/)\.DS_Store$", "macOS 桌面杂物"),
    (r"(^|/)Thumbs\.db$", "Windows 缩略图缓存"),
    (r"(^|/)desktop\.ini$", "Windows 桌面配置"),
    (r"^node_modules/", "Node 依赖（构建产物）"),
    (r"^\.vitepress/(cache|dist)/", "VitePress 构建产物"),
    (r"^\.astro/", "Astro 构建产物"),
    (r"^\.turbo/", "Turbo 缓存"),
    (r"^dist/", "构建输出"),
    (r"^coverage/", "测试覆盖率输出"),
    (r"^\.(pytest_cache|mypy_cache|ruff_cache)/", "工具缓存"),
    (r"^\.github/sep-sync-report/", "同步检查运行时报告"),
    (
        r"^[^/]+\.html$",
        "根级 HTML 残留（站点页面误抓，仓库无合法根级 html；2026-10-27 audit 教训）",
    ),
    (
        r"^_[^/]",
        "根级 `_` 前缀散件（会话脚手架不入库，批次工件归 specs/005/bin；2026-11-05 D24，add -A 扫入教训）",
    ),
    (
        r"^tasks/[a-z]/_",
        "任务目录内 `_` 前缀散件（非 <slug>.json 命名约定；2026-11-05 D24）",
    ),
];

#[derive(Debug, Serialize)]
struct Hit {
    path: String,
    why: String,
}

#[derive(Debug, Serialize)]
struct RootHit {
    name: String,
    why: String,
}

#[derive(Debug, Serialize)]
struct Report {
    tracked: usize,
    hits: Vec<Hit>,
    root_hits: Vec<RootHit>,
    ok: bool,
}

fn root_allow(root: &Path) -> Result<(HashSet<String>, String), String> {
    let path = root.join("rules").join("layout.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("rules/layout.json 缺失或不可读（ADR-0067）：{e}"))?;
    let layout: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("layout.json 解析失败：{e}"))?;
    let mut allow = HashSet::new();
    if let Some(entries) = layout.get("entries").and_then(|v| v.as_array()) {
        for entry in entries {
            if let Some(path) = entry.get("path").and_then(|v| v.as_str()) {
                allow.insert(path.to_string());
            }
        }
    }
    // letter_dirs.match 只授权"单字符目录"（zh/<letter>），不得把单字符散件放进根白名单（089 SEP-040）。
    let letters = layout
        .get("letter_dirs")
        .and_then(|v| v.get("match"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Ok((allow, letters))
}

fn git_tracked(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err("git ls-files 失败".to_string());
    }
    Ok(out
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).to_string())
        .collect())
}

fn root_hits(root: &Path, tracked: &[String], allow: &HashSet<String>, letters: &str) -> Vec<RootHit> {
    let mut root_hits = Vec::new();
    let tracked_tops: HashSet<String> = tracked
        .iter()
        .filter_map(|p| p.split('/').next().map(|s| s.to_string()))
        .collect();
    let mut tops: Vec<String> = tracked_tops.difference(allow).cloned().collect();
    tops.sort();
    for top in tops {
        let is_dir = root.join(&top).is_dir();
        root_hits.push(RootHit {
            name: if is_dir { format!("{top}/") } else { top },
            why: if is_dir {
                "根目录未登记目录（已入库）"
            } else {
                "根目录散件（已入库）"
            }
            .to_string(),
        });
    }
    if let Ok(entries) = fs::read_dir(root) {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        for name in names {
            if allow.contains(&name) {
                continue;
            }
            let is_dir = root.join(&name).is_dir();
            if is_dir && name.chars().count() == 1 && name.chars().next().is_some_and(|c| letters.contains(c)) {
                continue;
            }
            root_hits.push(RootHit {
                name,
                why: if is_dir {
                    "根目录未登记目录（工作区）"
                } else {
                    "根目录散件（工作区）"
                }
                .to_string(),
            });
        }
    }
    root_hits
}

/// I 组波次契约：`specs/**/results/az/**/gates.log` 是可跟踪证据日志；
/// 仅此路径豁免“日志”规则，其余 *.log 仍禁。
fn is_az_gates_log(path: &str) -> bool {
    path.starts_with("specs/") && path.contains("/results/az/") && path.ends_with("/gates.log")
}

pub fn run(root: &Path) -> Envelope {
    let (allow, letters) = match root_allow(root) {
        Ok(a) => a,
        Err(err) => {
            return Envelope::new("check.junk", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_LAYOUT", err)]);
        }
    };
    let tracked = match git_tracked(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("check.junk", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_GIT", err)]);
        }
    };
    let patterns: Vec<(Regex, &str)> = PATTERNS
        .iter()
        .filter_map(|(pat, why)| Regex::new(pat).ok().map(|re| (re, *why)))
        .collect();
    // 每条 tracked 路径独立匹配；按 tracked 原序收集，hit 顺序不变。
    let per_path: Vec<Vec<Hit>> = tracked
        .par_iter()
        .map(|path| {
            if is_az_gates_log(path) {
                return Vec::new();
            }
            patterns
                .iter()
                .filter(|(re, _)| re.is_match(path))
                .map(|(_, why)| Hit {
                    path: path.clone(),
                    why: (*why).to_string(),
                })
                .collect()
        })
        .collect();
    let hits: Vec<Hit> = per_path.into_iter().flatten().collect();
    let root_hits = root_hits(root, &tracked, &allow, &letters);
    let ok = hits.is_empty() && root_hits.is_empty();
    let report = Report {
        tracked: tracked.len(),
        hits,
        root_hits,
        ok,
    };
    let exit = if ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut envelope = Envelope::new("check.junk", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if !ok {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_JUNK",
            format!(
                "{} 个垃圾文件、{} 项根目录越界",
                report.hits.len(),
                report.root_hits.len()
            ),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("sep-core 的父目录是仓库根")
            .to_path_buf()
    }

    fn tmp_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-junk-test-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("建临时目录失败");
        root
    }

    fn hits_of(root: &Path, tracked: &[String]) -> HashMap<String, String> {
        let (allow, letters) = root_allow(&repo_root()).expect("读 layout.json 失败");
        root_hits(root, tracked, &allow, &letters)
            .into_iter()
            .map(|h| (h.name, h.why))
            .collect()
    }

    fn owned(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn allowlisted_entries_pass() {
        let root = tmp_root("allow");
        fs::create_dir_all(root.join("zh")).expect("建 zh 失败");
        fs::create_dir_all(root.join("rules")).expect("建 rules 失败");
        let hits = hits_of(&root, &owned(&["zh/SUMMARY.md", "rules/x.md", "zh/a/b.md"]));
        assert!(hits.is_empty(), "{hits:?}");
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn stray_root_file_is_flagged() {
        let root = tmp_root("stray");
        fs::write(root.join("dev_null.json"), "").expect("写散件失败");
        let hits = hits_of(&root, &[]);
        assert!(
            hits.get("dev_null.json")
                .is_some_and(|why| why.contains("根目录散件（工作区）"))
        );
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn stray_tracked_file_is_flagged_even_when_cleaned() {
        let root = tmp_root("tracked");
        let hits = hits_of(&root, &owned(&["trans_p1.json"]));
        assert!(hits.get("trans_p1.json").is_some_and(|why| why.contains("已入库")));
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn ignored_junk_dir_is_flagged() {
        let root = tmp_root("pycache");
        fs::create_dir_all(root.join("__pycache__")).expect("建 __pycache__ 失败");
        let hits = hits_of(&root, &[]);
        assert!(hits.contains_key("__pycache__"));
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn underscore_scaffolding_is_flagged() {
        let root = tmp_root("underscore");
        fs::create_dir_all(root.join("_f_pipe")).expect("建 _f_pipe 失败");
        let hits = hits_of(&root, &[]);
        assert!(hits.contains_key("_f_pipe"));
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn letter_and_digit_dirs_are_allowed() {
        let root = tmp_root("letters");
        for ch in "abcdefghijklmnopqrstuvwxyz1".chars() {
            fs::create_dir_all(root.join(ch.to_string())).expect("建字母目录失败");
        }
        let hits = hits_of(&root, &[]);
        assert!(hits.is_empty(), "{hits:?}");
        fs::remove_dir_all(&root).expect("清理临时目录失败");
    }

    #[test]
    fn allowlist_equals_layout_declaration() {
        let root = repo_root();
        let text = fs::read_to_string(root.join("rules/layout.json")).expect("读 layout.json 失败");
        let layout: serde_json::Value = serde_json::from_str(&text).expect("解析 layout.json 失败");
        let declared: HashSet<String> = layout
            .get("entries")
            .and_then(|v| v.as_array())
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(|e| e.get("path").and_then(|v| v.as_str()))
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default();
        let letters = layout
            .get("letter_dirs")
            .and_then(|v| v.get("match"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let (allow, got_letters) = root_allow(&root).expect("读 layout.json 失败");
        assert_eq!(declared, allow);
        assert_eq!(letters, got_letters);
        assert!(!allow.contains("a"), "letter_dirs 不得混入根白名单");
    }

    #[test]
    fn single_letter_files_are_not_allowlisted() {
        let root = tmp_root("letter-file");
        fs::write(root.join("a"), "").expect("write stray letter file");
        let hits = hits_of(&root, &[]);
        assert!(hits.contains_key("a"), "单字符根散件必须报越界：{hits:?}");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn clean_policy_junk_lists_are_covered_by_patterns() {
        let p = crate::clean_policy::policy();
        let patterns: Vec<(Regex, &str)> = PATTERNS
            .iter()
            .filter_map(|(pat, why)| Regex::new(pat).ok().map(|re| (re, *why)))
            .collect();
        let hits = |sample: &str| patterns.iter().any(|(re, _)| re.is_match(sample));
        for d in &p.junk.dirs {
            assert!(
                hits(&format!("{d}/a")) || hits(&format!("x/{d}/a")),
                "clean-policy 垃圾目录未被 check junk PATTERNS 覆盖：{d}"
            );
        }
        for f in &p.junk.files {
            assert!(
                hits(f) || hits(&format!("x/{f}")),
                "clean-policy 垃圾文件未被 check junk PATTERNS 覆盖：{f}"
            );
        }
        for suffix in &p.junk.suffixes {
            assert!(
                hits(&format!("a{suffix}")) || hits(&format!("x/a{suffix}")),
                "clean-policy 垃圾后缀未被 check junk PATTERNS 覆盖：{suffix}"
            );
        }
    }

    #[test]
    fn az_gates_log_exempt_only() {
        assert!(is_az_gates_log(
            "specs/073-residual-consolidation/results/az/c/gates.log"
        ));
        assert!(!is_az_gates_log(
            "specs/073-residual-consolidation/results/az/c/debug.log"
        ));
        assert!(!is_az_gates_log("tools/gates.log"));
    }
}
