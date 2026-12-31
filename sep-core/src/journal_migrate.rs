//! 事件日志一次性迁移（自 `tools/journal_migrate.py` 迁移，ADR-0068 W1）。
//!
//! 只读 `tasks/*.json` 的 steps+state，派生 journal 事件。默认干跑；`--go` 才清空并重写
//! `journal/**/*.ndjson`（保留 README.md）。这是历史迁移工具，日常链路不使用。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static REVERT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"回退到\s*([A-Za-z0-9._]+)").unwrap());

const NODE_MAP: &[(&str, &str)] = &[
    ("s0", "s0"),
    ("draft", "draft"),
    ("s1", "s1"),
    ("s2", "s2"),
    ("s24", "s2.4"),
    ("s25", "global"),
    ("audit", "global"),
    ("s3", "S3"),
    ("r1", "R1"),
    ("r2", "R2"),
    ("r3", "R3"),
];

#[derive(Clone, Copy)]
enum Mapped {
    Pass(&'static str),
    Rework(Option<&'static str>),
}

fn map_step(step: &str, evidence: &str) -> Option<Mapped> {
    if let Some((_, node)) = NODE_MAP.iter().find(|(k, _)| *k == step) {
        return Some(Mapped::Pass(node));
    }
    if step == "revert-state" {
        let to = REVERT_RE
            .captures(evidence)
            .and_then(|c| match c.get(1).map(|m| m.as_str()) {
                Some("s2.4_termchecked") => Some("s2.4"),
                Some("s2.5_checked") => Some("global"),
                _ => None,
            });
        return Some(Mapped::Rework(to));
    }
    if step == "reopen" || step.starts_with("rework") {
        return Some(Mapped::Rework(None));
    }
    None
}

fn derive(task: &Value) -> Vec<Value> {
    let mut events = Vec::new();
    let mut seq = 0u64;
    if let Some(sha) = task["version_pin"]["sha256"].as_str() {
        seq += 1;
        events.push(json!({
            "seq": seq,
            "at": task["created_at"].as_str().unwrap_or(""),
            "actor": "migrate",
            "type": "lock",
            "attempt": "main",
            "sha256": sha,
            "pubinfo_date": task["version_pin"]["pubinfo_date"],
            "edition": task["version_pin"]["archive_edition"],
        }));
    }
    let mut has_node = false;
    for s in task["steps"].as_array().into_iter().flatten() {
        let step = s["step"].as_str().unwrap_or("");
        let evidence = s["evidence"].as_str().unwrap_or("");
        let Some(mapped) = map_step(step, evidence) else {
            continue;
        };
        seq += 1;
        let mut ev = json!({
            "seq": seq,
            "at": s["at"].as_str().unwrap_or(""),
            "actor": s["actor"].as_str().unwrap_or("migrate"),
            "type": match mapped { Mapped::Pass(_) => "pass", Mapped::Rework(_) => "rework" },
            "attempt": "main",
        });
        match mapped {
            Mapped::Pass(node) => {
                ev["node"] = json!(node);
                ev["gate"] = json!([]);
                has_node = true;
            }
            Mapped::Rework(from) => {
                ev["from_node"] = json!(from);
                ev["reason"] = json!(truncate_chars(evidence, 200));
            }
        }
        events.push(ev);
    }
    if !has_node {
        seq += 1;
        events.push(json!({
            "seq": seq,
            "at": task["created_at"].as_str().unwrap_or(""),
            "actor": "migrate",
            "type": "import",
            "synthetic": true,
            "basis": format!("state:{}", task["state"].as_str().unwrap_or("?")),
            "attempt": "main",
        }));
    }
    events
}

fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn walk_tasks(dir: &Path, out: &mut Vec<PathBuf>) {
    if dir.file_name().is_some_and(|n| n == "manifests") {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.filter_map(Result::ok) {
        let p = e.path();
        if p.is_dir() {
            walk_tasks(&p, out);
        } else if p.extension().is_some_and(|x| x == "json") {
            out.push(p);
        }
    }
}

fn unique_stamp() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{nanos}", std::process::id())
}

fn write_synced(path: &Path, data: &[u8]) -> Result<(), String> {
    let mut f = std::fs::File::create(path).map_err(|e| format!("建文件失败 {}: {e}", path.display()))?;
    f.write_all(data)
        .map_err(|e| format!("写文件失败 {}: {e}", path.display()))?;
    f.sync_all()
        .map_err(|e| format!("fsync 失败 {}: {e}", path.display()))?;
    Ok(())
}

fn copy_non_ndjson(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| format!("建暂存目录 {} 失败：{e}", dst.display()))?;
    let rd = std::fs::read_dir(src).map_err(|e| format!("读原 journal 目录 {} 失败：{e}", src.display()))?;
    for entry in rd {
        let entry = entry.map_err(|e| format!("读目录项 {} 失败：{e}", src.display()))?;
        let p = entry.path();
        let q = dst.join(entry.file_name());
        let ft = entry
            .file_type()
            .map_err(|e| format!("读文件类型 {} 失败：{e}", p.display()))?;
        if ft.is_dir() {
            copy_non_ndjson(&p, &q)?;
        } else if ft.is_file() && !p.extension().is_some_and(|x| x == "ndjson") {
            let data = std::fs::read(&p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
            write_synced(&q, &data)?;
            let back = std::fs::read(&q).map_err(|e| format!("读回 {} 失败：{e}", q.display()))?;
            if back != data {
                return Err(format!("暂存复制校验失败：{} 内容不符", q.display()));
            }
        }
    }
    Ok(())
}

fn stage_journal(old: &Path, stage: &Path, derived: &[(String, Vec<Value>)]) -> Result<(), String> {
    if old.is_dir() {
        copy_non_ndjson(old, stage)?;
    } else {
        std::fs::create_dir_all(stage).map_err(|e| format!("建暂存目录 {} 失败：{e}", stage.display()))?;
    }
    for (slug, events) in derived {
        if !crate::slug::is_valid(slug) {
            return Err(format!("非法 slug，拒绝迁移：{slug:?}"));
        }
        let dir = stage.join(letter_of(slug));
        std::fs::create_dir_all(&dir).map_err(|e| format!("建暂存目录 {} 失败：{e}", dir.display()))?;
        let mut text = String::new();
        for e in events {
            let line = serde_json::to_string(e).map_err(|e| format!("序列化事件失败：{e}"))?;
            text.push_str(&line);
            text.push('\n');
        }
        let dest = dir.join(format!("{slug}.ndjson"));
        write_synced(&dest, text.as_bytes())?;
        let back = std::fs::read(&dest).map_err(|e| format!("读回暂存 {} 失败：{e}", dest.display()))?;
        if back != text.as_bytes() {
            return Err(format!("暂存读回校验失败：{} 内容不符", dest.display()));
        }
        for (i, line) in text.lines().enumerate() {
            serde_json::from_str::<Value>(line)
                .map_err(|e| format!("暂存校验 {} 第 {} 行失败：{e}", dest.display(), i + 1))?;
        }
    }
    Ok(())
}

/// 先在暂存目录完整生成并校验，再把原 journal 移作备份、暂存目录原子换入；
/// 任一步失败都保留原目录或恢复备份（D-15）。
fn migrate_go(root: &Path, derived: &[(String, Vec<Value>)]) -> Result<Option<PathBuf>, String> {
    let jdir = root.join("journal");
    let stamp = unique_stamp();
    let state_dir = root.join("state");
    std::fs::create_dir_all(&state_dir).map_err(|e| format!("建 state 目录 {} 失败：{e}", state_dir.display()))?;
    let stage = state_dir.join(format!("journal-migrate-stage-{stamp}"));
    if let Err(e) = stage_journal(&jdir, &stage, derived) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(e);
    }
    let backup = if jdir.exists() {
        let b = state_dir.join(format!("journal-migrate-backup-{stamp}"));
        if let Err(e) = std::fs::rename(&jdir, &b) {
            let _ = std::fs::remove_dir_all(&stage);
            return Err(format!("备份原 journal 目录 {} 失败：{e}", jdir.display()));
        }
        Some(b)
    } else {
        None
    };
    if let Err(e) = std::fs::rename(&stage, &jdir) {
        let _ = std::fs::remove_dir_all(&stage);
        return Err(match &backup {
            Some(b) => match std::fs::rename(b, &jdir) {
                Ok(()) => format!("替换 journal 目录失败（已恢复原目录）：{e}"),
                Err(re) => format!("替换 journal 目录失败（{e}），且恢复原目录失败：{re}"),
            },
            None => format!("替换 journal 目录失败：{e}"),
        });
    }
    Ok(backup)
}

fn letter_of(slug: &str) -> String {
    slug.chars()
        .next()
        .filter(|c| c.is_alphanumeric())
        .map_or_else(|| "0".to_string(), |c| c.to_string())
}

/// CLI 入口：`sep journal migrate [--go] [--report PATH]`。
pub fn run(root: &Path, go: bool, report_path: Option<&str>) -> Envelope {
    let tasks_dir = root.join("tasks");
    if !tasks_dir.is_dir() {
        return Envelope::new("journal.migrate", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_TASKS", "输入缺失: tasks/")]);
    }
    let mut files = Vec::new();
    walk_tasks(&tasks_dir, &mut files);
    files.sort();

    let mut derived: Vec<(String, Vec<Value>)> = Vec::new();
    let mut done_slugs = Vec::new();
    let mut synthetic_slugs = Vec::new();
    let mut total_events = 0usize;
    let mut bad_files: Vec<String> = Vec::new();
    for p in files {
        let text = match std::fs::read_to_string(&p) {
            Ok(t) => t,
            Err(e) => {
                bad_files.push(format!("{}: {e}", p.display()));
                continue;
            }
        };
        let task = match serde_json::from_str::<Value>(&text) {
            Ok(v) => v,
            Err(e) => {
                bad_files.push(format!("{}: {e}", p.display()));
                continue;
            }
        };
        if task["slug"].as_str().is_none() || !matches!(task["kind"].as_str(), Some("retranslate" | "update")) {
            continue;
        }
        let slug = task["slug"].as_str().unwrap_or_default().to_string();
        let events = derive(&task);
        total_events += events.len();
        if task["steps"]
            .as_array()
            .is_some_and(|a| a.iter().any(|s| s["step"].as_str() == Some("done")))
        {
            done_slugs.push(slug.clone());
        }
        if events.iter().any(|e| e["synthetic"].as_bool() == Some(true)) {
            synthetic_slugs.push(slug.clone());
        }
        derived.push((slug, events));
    }
    done_slugs.sort();
    synthetic_slugs.sort();
    if !bad_files.is_empty() {
        return Envelope::new("journal.migrate", EXIT_DATA_ERROR)
            .with_errors(vec![Diagnostic::error(
                "E_TASKS",
                format!("{} 个任务 JSON 不可读或非法：{}", bad_files.len(), bad_files.join("；")),
            )])
            .with_data(json!({"bad_files": bad_files}));
    }

    let mut backup_rel = Value::Null;
    if go {
        match migrate_go(root, &derived) {
            Ok(Some(b)) => {
                backup_rel = json!(b.strip_prefix(root).unwrap_or(&b).to_string_lossy().replace('\\', "/"));
            }
            Ok(None) => {}
            Err(e) => {
                return Envelope::new("journal.migrate", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_WRITE", e)]);
            }
        }
    }

    let report = json!({
        "tasks": derived.len(),
        "events": total_events,
        "done": done_slugs.len(),
        "synthetic": synthetic_slugs.len(),
        "done_slugs": done_slugs,
        "synthetic_slugs": synthetic_slugs,
        "backup": backup_rel,
    });
    if let Some(p) = report_path {
        let pb = Path::new(p);
        let dst = if pb.is_absolute() {
            pb.to_path_buf()
        } else {
            root.join(pb)
        };
        if let Some(parent) = dst.parent()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            return Envelope::new("journal.migrate", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", format!("建报告目录失败：{e}"))]);
        }
        let text = match serde_json::to_string_pretty(&report) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("journal.migrate", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_WRITE", format!("序列化迁移报告失败：{e}"))]);
            }
        };
        if let Err(e) = crate::atomic_file::write_atomic_str(&dst, &text) {
            return Envelope::new("journal.migrate", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_WRITE",
                format!("写 {} 失败：{e}", dst.display()),
            )]);
        }
    }

    // W1 历史判据：事件 ≥4993、done 在位 ≥385、synthetic ≥766。
    let ok = total_events >= 4993 && done_slugs.len() >= 385 && synthetic_slugs.len() >= 766;
    let code = if ok { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("journal.migrate", code).with_data(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_step_covers_pass_rework_and_skip() {
        assert!(matches!(map_step("s24", ""), Some(Mapped::Pass("s2.4"))));
        assert!(matches!(map_step("audit", ""), Some(Mapped::Pass("global"))));
        assert!(matches!(
            map_step("revert-state", "回退到 s2.4_termchecked"),
            Some(Mapped::Rework(Some("s2.4")))
        ));
        assert!(matches!(map_step("reopen", ""), Some(Mapped::Rework(None))));
        assert!(maps_to_none("clear"));
        assert!(maps_to_none("done"));
    }

    fn maps_to_none(step: &str) -> bool {
        map_step(step, "").is_none()
    }

    #[test]
    fn derive_adds_lock_and_synthetic_import() {
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "state": "cleared",
            "created_at": "2026-01-01",
            "version_pin": {"sha256": "abc", "pubinfo_date": "2024", "archive_edition": "e1"},
            "steps": []
        });
        let ev = derive(&task);
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0]["type"], "lock");
        assert_eq!(ev[1]["type"], "import");
        assert_eq!(ev[1]["basis"], "state:cleared");
    }

    #[test]
    fn derive_pass_avoids_synthetic() {
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "state": "s0_checked",
            "steps": [{"step": "s0", "at": "t", "actor": "x", "evidence": ""}]
        });
        let ev = derive(&task);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0]["type"], "pass");
        assert_eq!(ev[0]["node"], "s0");
    }

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-jmig-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        std::fs::create_dir_all(root.join("journal").join("a")).unwrap();
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "state": "s0_checked",
            "steps": [{"step": "s0", "at": "t", "actor": "x", "evidence": ""}]
        });
        std::fs::write(
            root.join("tasks").join("a").join("a.json"),
            serde_json::to_string(&task).unwrap(),
        )
        .unwrap();
        std::fs::write(root.join("journal").join("README.md"), "index").unwrap();
        std::fs::write(root.join("journal").join("a").join("old.ndjson"), "{}\n").unwrap();
        root
    }

    #[test]
    fn dry_run_leaves_journal_untouched() {
        let root = setup("dry");
        let env = run(&root, false, None);
        assert!(env.data["events"].as_u64().unwrap() >= 1);
        assert!(root.join("journal").join("a").join("old.ndjson").is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn go_rewrites_ndjson_and_keeps_readme() {
        let root = setup("go");
        let _ = run(&root, true, None);
        assert!(!root.join("journal").join("a").join("old.ndjson").exists());
        assert!(root.join("journal").join("README.md").is_file());
        let text = std::fs::read_to_string(root.join("journal").join("a").join("a.ndjson")).unwrap();
        assert!(text.contains("\"type\":\"pass\""));
        std::fs::remove_dir_all(&root).ok();
    }

    /// D-15：暂存/写入失败必须中止并保留原 journal，不得静默丢事件。
    #[test]
    fn go_write_failure_preserves_original_journal() {
        let root = setup("go-fail");
        std::fs::create_dir_all(root.join("journal").join("a").join("a.ndjson")).unwrap();
        let env = run(&root, true, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{env:?}");
        assert!(!env.errors.is_empty(), "{env:?}");
        assert!(
            root.join("journal").join("a").join("old.ndjson").is_file(),
            "失败时原事件不得被删除"
        );
        assert!(root.join("journal").join("README.md").is_file());
        std::fs::remove_dir_all(&root).ok();
    }

    /// D-15：--go 自动快照并在报告登记备份路径，替换后不遗留暂存目录。
    #[test]
    fn go_keeps_backup_snapshot_and_reports_path() {
        let root = setup("go-backup");
        let env = run(&root, true, None);
        let backup = env.data["backup"].as_str().expect("报告应登记 backup 路径");
        let bdir = root.join(backup);
        assert_eq!(
            std::fs::read_to_string(bdir.join("a").join("old.ndjson")).unwrap(),
            "{}\n",
            "备份须保存旧事件原文"
        );
        assert!(root.join("journal").join("a").join("a.ndjson").is_file());
        assert!(!root.join("journal").join("a").join("old.ndjson").exists());
        let stages: Vec<String> = std::fs::read_dir(root.join("state"))
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .filter(|n| n.contains("stage"))
                    .collect()
            })
            .unwrap_or_default();
        assert!(stages.is_empty(), "不得遗留暂存目录：{stages:?}");
        std::fs::remove_dir_all(&root).ok();
    }
}
