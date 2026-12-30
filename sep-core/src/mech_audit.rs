//! 机械替换回溯审计（自 `tools/mech_audit.py` 迁移，specs/031 FR-3）。
//!
//! 对词条历次修复 commit 的 -U0 diff 逐行配对，按去标点后的相似度分类：
//! pure（逐字同）／conn（≥0.95 且增删 ≤4 字）／susp（0.85–0.95）。
//! 只产候选，不作定性；判读须回 html/／en/ 源句比对（ADR-0048）。

use crate::compare::{matching_blocks_autojunk, opcodes_autojunk};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static PUNCT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"[\s—–\-−:：,，、。;；!！?？\u{201c}\u{201d}\u{2018}\u{2019}'"()（）\[\]〔〕【】《》<>·…\.]"#).unwrap()
});
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{4e00}-\u{9fff}]").unwrap());

fn strip_punct(s: &str) -> String {
    PUNCT.replace_all(s, "").to_string()
}

pub(crate) fn py_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

fn chars(s: &str) -> Vec<String> {
    s.chars().map(|c| c.to_string()).collect()
}

fn classify(old: &str, new: &str) -> (Option<&'static str>, String) {
    let a = strip_punct(old);
    let b = strip_punct(new);
    if a.is_empty() || b.is_empty() {
        return (None, String::new());
    }
    let av = chars(&a);
    let bv = chars(&b);
    let blocks = matching_blocks_autojunk(&av, &bv);
    let m: usize = blocks.iter().map(|x| x.2).sum();
    let ratio = 2.0 * m as f64 / (av.len() + bv.len()) as f64;
    if ratio >= 1.0 {
        return (Some("pure"), "去标点逐字同".to_string());
    }
    let mut ins = String::new();
    let mut dele = String::new();
    // 与 Python 原实现同构：insert 取 a[i1:i2]、delete 取 b[j1:j2]（两者通常为空）。
    for (tag, i1, i2, j1, j2) in opcodes_autojunk(&av, &bv) {
        if tag == "insert" {
            for s in &av[i1..i2] {
                ins.push_str(s);
            }
        }
        if tag == "delete" {
            for s in &bv[j1..j2] {
                dele.push_str(s);
            }
        }
    }
    if ratio >= 0.95 && ins.chars().count() <= 4 && dele.chars().count() <= 4 {
        return (Some("conn"), format!("ins={} del={}", py_repr(&ins), py_repr(&dele)));
    }
    if ratio >= 0.85 {
        let i12: String = ins.chars().take(12).collect();
        let d12: String = dele.chars().take(12).collect();
        return (
            Some("susp"),
            format!("r={ratio:.2} ins={} del={}", py_repr(&i12), py_repr(&d12)),
        );
    }
    (None, String::new())
}

enum AuditError {
    NotFound(String),
    Git(String),
    Read(String),
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 启动失败（{}）：{e}", args.join(" ")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("git {} 退出 {}：{}", args.join(" "), out.status, stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn pairs_from_diff(diff: &str) -> Vec<(String, String)> {
    let mut hunks: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let mut cur_o: Vec<String> = Vec::new();
    let mut cur_n: Vec<String> = Vec::new();
    for ln in diff.lines() {
        if ln.starts_with("@@") {
            if !cur_o.is_empty() || !cur_n.is_empty() {
                hunks.push((std::mem::take(&mut cur_o), std::mem::take(&mut cur_n)));
            }
        } else if ln.starts_with("---") || ln.starts_with("+++") {
            continue;
        } else if let Some(rest) = ln.strip_prefix('-') {
            cur_o.push(rest.to_string());
        } else if let Some(rest) = ln.strip_prefix('+') {
            cur_n.push(rest.to_string());
        }
    }
    if !cur_o.is_empty() || !cur_n.is_empty() {
        hunks.push((cur_o, cur_n));
    }
    let mut out = Vec::new();
    for (o, n) in hunks {
        out.extend(o.into_iter().zip(n));
    }
    out
}

/// 选 zh/ 词条；无 zh 时回退首个命中。
/// 2026-11-27 S16 互换 en/yuanwen 后，`git ls-files '**/<slug>.md'` 先返回 `en/`，
/// 原器取首行会误审英文镜像（单条初始提交）而恒得 0 候选；此处优先 zh/。
fn pick_path(files: &str) -> Option<String> {
    let mut fallback = None;
    for line in files.lines().filter(|l| !l.is_empty()) {
        if line.starts_with("zh/") {
            return Some(line.to_string());
        }
        if fallback.is_none() {
            fallback = Some(line.to_string());
        }
    }
    fallback
}

fn audit(root: &Path, slug: &str, since: &str, marker: &str) -> Result<Vec<Value>, AuditError> {
    let mut spots = Vec::new();
    let files = git(root, &["ls-files", &format!("**/{slug}.md")]).map_err(AuditError::Git)?;
    let Some(path) = pick_path(&files) else {
        return Err(AuditError::NotFound(format!("未找到词条文件：{slug}")));
    };
    let path = path.to_string();
    let cur_text =
        std::fs::read_to_string(root.join(&path)).map_err(|e| AuditError::Read(format!("读 {path} 失败：{e}")))?;
    let cur_lines: Vec<&str> = cur_text.lines().collect();
    let mut log_args: Vec<String> = vec!["log".into(), "--format=%H|%ad|%s".into(), "--date=short".into()];
    if !since.is_empty() {
        log_args.push(format!("--since={since}"));
    }
    log_args.push("--".into());
    log_args.push(path.clone());
    let args: Vec<&str> = log_args.iter().map(String::as_str).collect();
    let log = git(root, &args).map_err(AuditError::Git)?;
    for line in log.lines().filter(|l| !l.is_empty()) {
        let mut parts = line.splitn(3, '|');
        let (Some(sha), Some(date)) = (parts.next(), parts.next()) else {
            continue;
        };
        let diff = git(root, &["show", "-U0", sha, "--", &path]).map_err(AuditError::Git)?;
        for (old, new) in pairs_from_diff(&diff) {
            if !CJK_RE.is_match(&old) || !CJK_RE.is_match(&new) {
                continue;
            }
            if !marker.is_empty() && old.matches(marker).count() == new.matches(marker).count() {
                continue;
            }
            let (cat, why) = classify(&old, &new);
            let Some(cat) = cat else {
                continue;
            };
            let hits: Vec<usize> = cur_lines
                .iter()
                .enumerate()
                .filter(|(_, ln)| !new.trim().is_empty() && ln.contains(&new))
                .map(|(i, _)| i + 1)
                .collect();
            let cur_line = hits
                .first()
                .and_then(|&i| cur_lines.get(i - 1))
                .map(|s| json!(s))
                .unwrap_or(Value::Null);
            spots.push(json!({
                "slug": slug,
                "commit": &sha[..sha.len().min(9)],
                "date": date,
                "cat": cat,
                "why": why,
                "old": old,
                "new": new,
                "path": path,
                "cur_lineno": hits,
                "cur_line": cur_line,
            }));
        }
    }
    Ok(spots)
}

fn to_indent1(v: &Value) -> Result<String, String> {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&buf).to_string())
}

/// CLI 入口：`sep mech-audit <slug>... [--since DATE] [--marker CHAR] [--out PATH]`。
pub fn run(root: &Path, slugs: &[String], since: &str, marker: &str, out: Option<&str>) -> Envelope {
    if slugs.is_empty() {
        return Envelope::new("mech-audit", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_NO_SLUG", "至少给一个 slug")]);
    }
    let mut spots = Vec::new();
    for slug in slugs {
        match audit(root, slug, since, marker) {
            Ok(found) => spots.extend(found),
            Err(AuditError::NotFound(msg)) => {
                return Envelope::new("mech-audit", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_NO_ENTRY", msg)]);
            }
            Err(AuditError::Git(msg)) => {
                return Envelope::new("mech-audit", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_GIT", msg)]);
            }
            Err(AuditError::Read(msg)) => {
                return Envelope::new("mech-audit", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_READ", msg)]);
            }
        }
    }
    let dst: PathBuf = match out {
        Some(p) => {
            let pb = Path::new(p);
            if pb.is_absolute() {
                pb.to_path_buf()
            } else {
                root.join(pb)
            }
        }
        None => root.join("state").join("mech-audit-latest.json"),
    };
    if let Some(dir) = dst.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let body = match to_indent1(&Value::Array(spots.clone())) {
        Ok(s) => s + "\n",
        Err(e) => {
            return Envelope::new("mech-audit", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_JSON", e)]);
        }
    };
    if let Err(e) = crate::atomic_file::write_atomic_str(&dst, &body) {
        return Envelope::new("mech-audit", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error("E_WRITE", e.to_string())]);
    }
    let count = |cat: &str| spots.iter().filter(|s| s["cat"].as_str() == Some(cat)).count();
    Envelope::new("mech-audit", EXIT_OK).with_data(json!({
        "spots": spots,
        "pure": count("pure"),
        "conn": count("conn"),
        "susp": count("susp"),
        "out": dst.strip_prefix(root).unwrap_or(&dst).to_string_lossy().replace('\\', "/"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare::{matching_blocks, matching_blocks_autojunk};
    use std::process::Command;

    #[test]
    fn classify_pure_when_only_punctuation_changes() {
        let (cat, _) = classify("他来了——然后走了", "他来了：然后走了");
        assert_eq!(cat, Some("pure"));
    }

    #[test]
    fn classify_conn_when_small_word_patch() {
        let (cat, why) = classify(
            "这一论证依赖前提的必然性，因此结论成立且无可置疑地稳固。",
            "这一论证依赖前提之必然性，因此结论成立且无可置疑地稳固。",
        );
        assert_eq!(cat, Some("conn"));
        assert!(why.contains("ins="));
    }

    #[test]
    fn classify_susp_for_term_swap() {
        let (cat, _) = classify(
            "在这一语境中，作者主张意志薄弱是可克服的，并给出三点理由与反例。",
            "在这一语境中，作者主张不能自制是可克服的，并给出三点理由与反例。",
        );
        assert_eq!(cat, Some("susp"));
    }

    #[test]
    fn classify_susp_for_mid_similarity_rewrite() {
        let (cat, _) = classify(
            "这一论证依赖前提的必然性，因此结论成立且无可置疑地稳固。",
            "这一论证依赖前提的必然性，因此结论成立且无可置疑地牢靠。",
        );
        assert_eq!(cat, Some("susp"));
    }

    #[test]
    fn classify_none_for_unrelated_lines() {
        let (cat, _) = classify("这是一段完全无关的中文", "另起一句讲别的主题内容");
        assert_eq!(cat, None);
    }

    #[test]
    fn classify_none_when_stripped_text_empty() {
        let (cat, _) = classify("——", "：");
        assert_eq!(cat, None);
    }

    #[test]
    fn pairs_from_diff_groups_hunks() {
        let diff = "@@ -1 +1 @@\n-old\n+new\n@@ -5 +5 @@\n-a\n+b\n";
        let pairs = pairs_from_diff(diff);
        assert_eq!(pairs.len(), 2);
        assert_eq!(pairs[0], ("old".into(), "new".into()));
        assert_eq!(pairs[1], ("a".into(), "b".into()));
    }

    #[test]
    fn pairs_from_diff_skips_file_headers() {
        let diff = "--- a/x.md\n+++ b/x.md\n@@ -1 +1 @@\n-甲\n+乙\n";
        assert_eq!(pairs_from_diff(diff), vec![("甲".into(), "乙".into())]);
    }

    #[test]
    fn pick_path_prefers_zh() {
        assert_eq!(pick_path("en/a/demo.md\nzh/a/demo.md\n"), Some("zh/a/demo.md".into()));
        assert_eq!(pick_path("en/a/demo.md\n"), Some("en/a/demo.md".into()));
        assert_eq!(pick_path(""), None);
    }

    #[test]
    fn autojunk_filters_popular_elements() {
        // b 长 200：'a' 出现 10 次、'b' 190 次，二者均超过 n//100+1=3，
        // autojunk=True 时不再作锚点；a 只含 'a'，故匹配数降为 0。
        let a = chars("a");
        let mut b = vec!["b".to_string(); 200];
        for i in (50..150).step_by(10) {
            b[i] = "a".into();
        }
        assert_eq!(matching_blocks(&a, &b).iter().map(|x| x.2).sum::<usize>(), 1);
        assert_eq!(matching_blocks_autojunk(&a, &b).iter().map(|x| x.2).sum::<usize>(), 0);
    }

    #[test]
    fn no_slug_is_input_missing() {
        let env = run(Path::new("."), &[], "", "", None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert_eq!(env.errors[0].code, "E_NO_SLUG");
    }

    #[test]
    fn audit_pipeline_picks_zh_and_locates_line() {
        let root = std::env::temp_dir().join(format!(
            "sep-mech-audit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("zh/a")).unwrap();
        std::fs::create_dir_all(root.join("en/a")).unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git").args(args).current_dir(&root).output().expect("git");
            assert!(out.status.success(), "git {args:?}: {:?}", out);
        };
        git(&["init", "-q"]);
        git(&["config", "user.name", "sep-test"]);
        git(&["config", "user.email", "sep-test@example.invalid"]);
        git(&["config", "commit.gpgsign", "false"]);
        git(&["config", "core.autocrlf", "false"]);
        std::fs::write(
            root.join("zh/a/demo.md"),
            "这一论证依赖前提的必然性，因此结论成立且无可置疑地稳固。\n",
        )
        .unwrap();
        std::fs::write(root.join("en/a/demo.md"), "English mirror\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "init"]);
        std::fs::write(
            root.join("zh/a/demo.md"),
            "这一论证依赖前提的必然性，因此结论成立且无可置疑地稳固！\n",
        )
        .unwrap();
        git(&["add", "."]);
        git(&["commit", "-q", "-m", "punct"]);

        let spots = match audit(&root, "demo", "", "") {
            Ok(v) => v,
            Err(AuditError::NotFound(e)) | Err(AuditError::Git(e)) | Err(AuditError::Read(e)) => panic!("audit: {e}"),
        };
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(spots.len(), 1);
        assert_eq!(spots[0]["cat"], "pure");
        assert_eq!(spots[0]["path"], "zh/a/demo.md");
        assert_eq!(spots[0]["cur_lineno"], json!([1]));
        assert_eq!(
            spots[0]["cur_line"],
            "这一论证依赖前提的必然性，因此结论成立且无可置疑地稳固！"
        );
    }

    #[test]
    fn indent1_and_newline() {
        let v = json!([{"a": 1}]);
        assert_eq!(to_indent1(&v).unwrap(), "[\n {\n  \"a\": 1\n }\n]");
    }

    fn unique_root(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "sep-mech-audit-{}-{tag}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn non_git_directory_is_explicit_error() {
        let root = unique_root("nogit");
        std::fs::create_dir_all(root.join("zh/a")).unwrap();
        std::fs::write(root.join("zh/a/demo.md"), "内容\n").unwrap();
        let out = root.join("state/out.json");
        let env = run(&root, &["demo".into()], "", "", Some(out.to_str().unwrap()));
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert_eq!(env.errors[0].code, "E_GIT");
        assert!(!out.exists(), "失败时不得写出空结果");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_slug_is_input_error_not_empty_success() {
        let root = unique_root("noslug");
        std::fs::create_dir_all(root.join("zh/a")).unwrap();
        std::fs::write(root.join("zh/a/other.md"), "内容\n").unwrap();
        let git = |args: &[&str]| {
            let out = Command::new("git").args(args).current_dir(&root).output().expect("git");
            assert!(out.status.success(), "git {args:?}: {out:?}");
        };
        git(&["init", "-q"]);
        git(&["add", "."]);
        let out = root.join("state/out.json");
        let env = run(&root, &["demo".into()], "", "", Some(out.to_str().unwrap()));
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert_eq!(env.errors[0].code, "E_NO_ENTRY");
        assert!(!out.exists(), "无匹配词条不得写空结果");
        let _ = std::fs::remove_dir_all(&root);
    }
}
