//! 双机同步护栏（ADR-0028；自 `tools/sync_guard.py` 迁移）。
//!
//! `pull`：fetch + rebase origin/main，拉后核对判弃；`status`：未推送提交自查。
//! 退出码：0 正常；2 非判弃性丢失；3 rebase 冲突；4 git 异常／前置不满足。

use crate::{Diagnostic, EXIT_OK, Envelope};
use serde_json::json;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const EXIT_LOST: i32 = 2;
const EXIT_CONFLICT: i32 = 3;
const EXIT_GIT: i32 = 4;

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git 不可用：{e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn parse_oneline(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (sha, subject) = line.split_once(' ').unwrap_or((line, ""));
        out.push((sha.trim().to_string(), subject.to_string()));
    }
    out
}

fn parse_cherry(text: &str) -> HashMap<String, String> {
    let mut flags = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (flag, sha) = line.split_once(' ').unwrap_or((line, ""));
        flags.insert(sha.trim().to_string(), flag.to_string());
    }
    flags
}

struct Classified {
    lost: Vec<(String, String)>,
    dropped: Vec<(String, String)>,
    extra: Vec<String>,
}

fn classify(pre: &[(String, String, String)], post: &[(String, String)]) -> Classified {
    let mut remain: HashMap<String, usize> = HashMap::new();
    for (_, subject) in post {
        *remain.entry(subject.clone()).or_insert(0) += 1;
    }
    let mut lost = Vec::new();
    for (flag, sha, subject) in pre {
        if flag != "+" {
            continue;
        }
        match remain.get_mut(subject) {
            Some(n) if *n > 0 => *n -= 1,
            _ => lost.push((sha.clone(), subject.clone())),
        }
    }
    let dropped: Vec<(String, String)> = pre
        .iter()
        .filter(|(flag, _, _)| flag == "-")
        .map(|(_, sha, subject)| (sha.clone(), subject.clone()))
        .collect();
    let mut extra: Vec<String> = remain
        .into_iter()
        .flat_map(|(subject, n)| std::iter::repeat_n(subject, n))
        .collect();
    extra.sort();
    Classified { lost, dropped, extra }
}

fn rebase_in_progress(root: &Path) -> bool {
    // git worktree 中 <root>/.git 是文件而非目录：以 rev-parse --git-dir 定位真实 git 目录。
    let git_dir = git(root, &["rev-parse", "--git-dir"])
        .ok()
        .map(|s| {
            let p = PathBuf::from(s.trim());
            if p.is_absolute() { p } else { root.join(p) }
        })
        .unwrap_or_else(|| root.join(".git"));
    git_dir.join("rebase-merge").is_dir() || git_dir.join("rebase-apply").is_dir()
}

fn envelope(code: i32, action: &str, message: String, data: serde_json::Value) -> Envelope {
    let mut env = Envelope::new("sync", code).with_data(json!({
        "action": action,
        "message": message,
        "detail": data,
    }));
    if code != EXIT_OK {
        env = env.with_errors(vec![Diagnostic::error("E_SYNC", message)]);
    }
    env
}

pub fn pull(root: &Path) -> Envelope {
    if let Err(err) = git(root, &["fetch", "origin"]) {
        return envelope(EXIT_GIT, "pull", format!("fetch 失败：{err}"), json!({}));
    }
    let pre_head = match git(root, &["rev-parse", "HEAD"]) {
        Ok(v) => v.trim().to_string(),
        Err(err) => return envelope(EXIT_GIT, "pull", format!("rev-parse 失败：{err}"), json!({})),
    };
    let log = match git(root, &["log", "--format=%H %s", "origin/main..HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "pull", format!("log 失败：{err}"), json!({})),
    };
    let pre = parse_oneline(&log);
    if pre.is_empty() {
        let tip = match git(root, &["rev-parse", "origin/main"]) {
            Ok(v) => v.trim().to_string(),
            Err(err) => {
                return envelope(EXIT_GIT, "pull", format!("rev-parse 失败：{err}"), json!({}));
            }
        };
        if pre_head == tip {
            return envelope(EXIT_OK, "pull", "本地与远端一致，已是最新。".to_string(), json!({}));
        }
        return match git(root, &["merge", "--ff-only", "origin/main"]) {
            Ok(_) => envelope(EXIT_OK, "pull", "fast-forward 完成。".to_string(), json!({})),
            Err(err) => envelope(
                EXIT_GIT,
                "pull",
                format!("fast-forward 失败（工作区改动可能与之相撞）：{err}"),
                json!({}),
            ),
        };
    }
    let cherry = match git(root, &["cherry", "origin/main", "HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "pull", format!("cherry 失败：{err}"), json!({})),
    };
    let flags = parse_cherry(&cherry);
    let pre_flagged: Vec<(String, String, String)> = pre
        .iter()
        .map(|(sha, subject)| {
            (
                flags.get(sha).cloned().unwrap_or_else(|| "+".to_string()),
                sha.clone(),
                subject.clone(),
            )
        })
        .collect();
    let rebase = git(root, &["rebase", "origin/main"]);
    if rebase.is_err() || rebase_in_progress(root) {
        if rebase_in_progress(root) {
            return envelope(
                EXIT_CONFLICT,
                "pull",
                "rebase 停台（冲突）：人工解决后 git rebase --continue；放弃则 git rebase --abort。".to_string(),
                json!({}),
            );
        }
        return envelope(
            EXIT_GIT,
            "pull",
            format!("rebase 前置不满足：{}", rebase.err().unwrap_or_default()),
            json!({}),
        );
    }
    let log2 = match git(root, &["log", "--format=%H %s", "origin/main..HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "pull", format!("log 失败：{err}"), json!({})),
    };
    let post = parse_oneline(&log2);
    let Classified { lost, dropped, extra } = classify(&pre_flagged, &post);
    let head = git(root, &["rev-parse", "--short", "HEAD"])
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    let mut parts = Vec::new();
    if !dropped.is_empty() {
        parts.push(format!("判弃 {} 件（patch-identical，内容已在远程）", dropped.len()));
    }
    if !extra.is_empty() {
        parts.push(format!("rebase 后多出 {} 件", extra.len()));
    }
    if !lost.is_empty() {
        parts.push("事故：非 patch-identical 提交被判弃！先 git reflog 核对，确认后 git reset --hard 回到 rebase 前，再按 rules/06 上报，禁止静默。".to_string());
    }
    let message = if parts.is_empty() {
        format!("同步完成：放行 {} 件，HEAD={head}。", pre.len() - dropped.len())
    } else {
        parts.join("；")
    };
    let code = if lost.is_empty() { EXIT_OK } else { EXIT_LOST };
    envelope(
        code,
        "pull",
        message,
        json!({
            "pre_head": pre_head,
            "head": head,
            "lost": lost,
            "dropped": dropped,
            "extra": extra,
        }),
    )
}

pub fn status(root: &Path) -> Envelope {
    if let Err(err) = git(root, &["fetch", "origin"]) {
        return envelope(
            EXIT_GIT,
            "status",
            format!("fetch 失败：{err}（无法更新 origin/main，拒绝判定收工）"),
            json!({"fetch_warning": err}),
        );
    }
    let log = match git(root, &["log", "--oneline", "origin/main..HEAD"]) {
        Ok(v) => v,
        Err(err) => return envelope(EXIT_GIT, "status", format!("log 失败：{err}"), json!({})),
    };
    let items = parse_oneline(&log);
    let message = if items.is_empty() {
        "收工判据满足：origin/main..main 为空（ADR-0059）。".to_string()
    } else {
        format!(
            "存在未推送提交 {} 件：提交即推（ADR-0059）；收工以 `git log origin/main..main` 为空为准。",
            items.len()
        )
    };
    envelope(
        EXIT_OK,
        "status",
        message,
        json!({
            "count": items.len(),
            "items": items,
            "fetch_warning": serde_json::Value::Null,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_oneline_basic() {
        let text = "abc123 固定第一条\ndef456 第二条 带空格\n";
        assert_eq!(
            parse_oneline(text),
            vec![
                ("abc123".to_string(), "固定第一条".to_string()),
                ("def456".to_string(), "第二条 带空格".to_string())
            ]
        );
    }

    #[test]
    fn parse_oneline_blank_and_empty() {
        assert_eq!(
            parse_oneline("\n  \nxyz789 唯一\n"),
            vec![("xyz789".to_string(), "唯一".to_string())]
        );
        assert!(parse_oneline("").is_empty());
    }

    #[test]
    fn parse_cherry_flags() {
        let flags = parse_cherry("- 1111111\n+ 2222222\n");
        assert_eq!(flags.get("1111111").map(String::as_str), Some("-"));
        assert_eq!(flags.get("2222222").map(String::as_str), Some("+"));
        assert!(parse_cherry("").is_empty());
    }

    fn pre(items: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
        items
            .iter()
            .map(|(f, s, t)| (f.to_string(), s.to_string(), t.to_string()))
            .collect()
    }

    fn post(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items.iter().map(|(s, t)| (s.to_string(), t.to_string())).collect()
    }

    #[test]
    fn status_fetch_failure_is_nonzero() {
        let dir = std::env::temp_dir().join(format!("sep-sync-guard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let env = status(&dir);
        assert_eq!(env.exit_code, EXIT_GIT, "{env:?}");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_SYNC" && e.message.contains("fetch 失败")),
            "{env:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn classify_all_kept() {
        let c = classify(
            &pre(&[("+", "a1", "甲"), ("+", "a2", "乙")]),
            &post(&[("b1", "甲"), ("b2", "乙")]),
        );
        assert!(c.lost.is_empty() && c.dropped.is_empty() && c.extra.is_empty());
    }

    #[test]
    fn classify_patch_identical_dropped_is_ok() {
        let c = classify(
            &pre(&[("+", "a1", "甲"), ("-", "a2", "乙（已在远程）")]),
            &post(&[("b1", "甲")]),
        );
        assert!(c.lost.is_empty());
        assert_eq!(c.dropped, vec![("a2".to_string(), "乙（已在远程）".to_string())]);
        assert!(c.extra.is_empty());
    }

    #[test]
    fn classify_plus_dropped_is_lost() {
        let c = classify(&pre(&[("+", "a1", "甲"), ("+", "a2", "乙")]), &post(&[("b1", "甲")]));
        assert_eq!(c.lost, vec![("a2".to_string(), "乙".to_string())]);
        assert!(c.dropped.is_empty());
    }

    #[test]
    fn classify_duplicate_subjects() {
        let c = classify(
            &pre(&[("+", "a1", "同题"), ("+", "a2", "同题")]),
            &post(&[("b1", "同题")]),
        );
        assert_eq!(c.lost.len(), 1);
    }

    #[test]
    fn classify_extra_detected() {
        let c = classify(&pre(&[("+", "a1", "甲")]), &post(&[("b1", "甲"), ("b2", "来历不明")]));
        assert_eq!(c.extra, vec!["来历不明".to_string()]);
    }

    #[test]
    fn classify_only_dash_all_dropped() {
        let c = classify(&pre(&[("-", "a1", "一"), ("-", "a2", "二")]), &post(&[]));
        assert!(c.lost.is_empty() && c.extra.is_empty());
        assert_eq!(c.dropped.len(), 2);
    }
}
