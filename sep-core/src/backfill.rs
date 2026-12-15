//! 强制集存量回补（073-A2.9；自 `tools/mandatory_backfill.py` 迁移，ADR-0075）。
//!
//! 对象：journal 已走到 sg-03 的件；对 ex-04／rv-01／rv-02 三节点按现行判据重算，
//! 追加 pass（gate_version 升级）或 fail；任务状态与 steps 一律不动。
//!
//! 记账：全量写主账 `backfill-YYYYMMDD.json`，局部写 `-partial`（凭证覆写教训）；
//! 幂等：已有 pass 跳过，本批已判 fail 的节点不重判（`--recheck` 显式重判）。
//! 日期取 UTC（与 070 迁移各报告一致；Python 版取本地日期）。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope, checks, journal, progress};
use rayon::prelude::*;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

const NODES: [&str; 3] = ["ex-04", "rv-01", "rv-02"];
const TARGET_NODE: &str = "sg-03";
const LEDGER_DIR: &str = "specs/052-mandatory-backfill/results";

fn gate_names(node: &str) -> Vec<&'static str> {
    match node {
        "ex-04" => vec!["en_integrity", "en_source_audit"],
        "rv-01" => vec!["check_terms", "errata_check", "check_style"],
        "rv-02" => vec![
            "check_math_zh",
            "check_quotes",
            "check_tables_images",
            "check_academic",
            "check_style",
        ],
        _ => vec![],
    }
}

/// 现行判据重算一个节点；返回 (ok, gate_list, detail)。
fn eval_node(root: &Path, slug: &str, zh: &str, node: &str) -> (bool, Vec<&'static str>, String) {
    let gate = gate_names(node);
    let docs = vec![zh.to_string()];
    let slugs = vec![slug.to_string()];
    let runs: Vec<(&str, Envelope)> = match node {
        "ex-04" => vec![
            ("en_integrity", checks::en_integrity::run(root, false, &slugs)),
            (
                "en_source_audit",
                checks::en_source::run(root, false, false, false, &slugs),
            ),
        ],
        "rv-01" => vec![
            ("check_terms", checks::terms::run(root, None, None, &docs, None)),
            ("check_pairs", checks::pairs::run(root, false, true, &docs)),
            ("check_style", checks::style::run(root, &docs, false)),
        ],
        "rv-02" => vec![
            ("check_math_zh", checks::math_zh::run(root, &docs, false)),
            ("check_academic", checks::academic::run(root, Some(&docs), false)),
            ("check_style", checks::style::run(root, &docs, false)),
        ],
        _ => vec![],
    };
    for (name, env) in runs {
        if env.exit_code != EXIT_OK {
            let msg = env
                .errors
                .iter()
                .map(|d| d.message.clone())
                .collect::<Vec<_>>()
                .join("；");
            return (false, gate, format!("{name} 退出码 {}：{}", env.exit_code, msg));
        }
    }
    // 全库判官按件归属（与 Python 的 check_quotes／check_tables_images 同视图）。
    if node == "rv-02" {
        let q = checks::quotes::scan_docs(root, &docs);
        if let Some((path, line)) = q.first() {
            return (
                false,
                gate,
                format!("check_quotes：{} 处（首处 {}:{}）", q.len(), path, line),
            );
        }
        let hits: Vec<_> = checks::tables_images::check_file(&root.join(zh), false)
            .into_iter()
            .filter(|(_, rule, _)| checks::tables_images::HARD_RULES.contains(rule))
            .collect();
        if let Some((line, rule, _)) = hits.first() {
            return (
                false,
                gate,
                format!(
                    "check_tables_images：{} 处（首处 {}:{} {}）",
                    hits.len(),
                    zh,
                    line,
                    rule
                ),
            );
        }
    }
    (true, gate, String::new())
}

fn task_path(root: &Path, slug: &str) -> Option<std::path::PathBuf> {
    let letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "0".into());
    for l in [letter.as_str(), "1"] {
        let p = root.join("tasks").join(l).join(format!("{slug}.json"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn load_task(root: &Path, slug: &str) -> Option<Value> {
    let p = task_path(root, slug)?;
    let text = fs::read_to_string(p).ok()?;
    serde_json::from_str(&text).ok()
}

fn gate_version(root: &Path) -> String {
    let text = fs::read_to_string(root.join("rules/pipeline.json")).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    format!(
        "{}@{}",
        v["schema"].as_str().unwrap_or(""),
        v["date"].as_str().unwrap_or("")
    )
}

fn node_of(reg: Option<&journal::Registry>, ev: &Value) -> Option<String> {
    let raw = ev["node"].as_str()?;
    Some(
        reg.and_then(|r| r.try_identifier(raw))
            .unwrap_or_else(|| raw.to_string()),
    )
}

fn has_pass(events: &[Value], node: &str, reg: Option<&journal::Registry>) -> bool {
    events
        .iter()
        .any(|e| e["type"].as_str() == Some("pass") && node_of(reg, e).as_deref() == Some(node))
}

fn has_batch_fail(events: &[Value], node: &str, reg: Option<&journal::Registry>, date: &str) -> bool {
    events.iter().any(|e| {
        e["type"].as_str() == Some("fail")
            && node_of(reg, e).as_deref() == Some(node)
            && e["note"]
                .as_str()
                .is_some_and(|n| n.starts_with(&format!("backfill:{date}")))
    })
}

struct Batch {
    date: String,
    gate_version: String,
    ledger: String,
}

fn process(
    root: &Path,
    slug: &str,
    apply: bool,
    recheck: bool,
    batch: &Batch,
    reg: Option<&journal::Registry>,
) -> Value {
    let task = load_task(root, slug);
    let zh = task
        .as_ref()
        .and_then(|t| {
            t["zh_docs"]
                .as_array()
                .and_then(|a| a.first())
                .and_then(|v| v.as_str())
                .or_else(|| t["zh_doc"].as_str())
        })
        .unwrap_or("")
        .to_string();
    let mut rec = json!({
        "slug": slug,
        "state": task.as_ref().and_then(|t| t["state"].as_str()),
        "zh_doc": zh,
        "nodes": {},
    });
    let events = journal::read_events(root, slug).unwrap_or_default();
    let mut stopped = false;
    for node in NODES {
        if has_pass(&events, node, reg) {
            rec["nodes"][node] =
                json!({"status": "already-pass", "detail": "journal 已有该节点 pass（含本批次先行记账）"});
            continue;
        }
        if has_batch_fail(&events, node, reg, &batch.date) && !recheck {
            rec["nodes"][node] =
                json!({"status": "already-fail", "detail": "本批次已判 fail（修判官后重判须 --recheck）"});
            stopped = true;
            continue;
        }
        if stopped {
            rec["nodes"][node] = json!({"status": "skipped-after-fail"});
            continue;
        }
        if zh.is_empty() {
            rec["nodes"][node] = json!({"status": "fail", "detail": "无 zh_doc（非词条件不适用）"});
            stopped = true;
            continue;
        }
        let (ok, gate, detail) = eval_node(root, slug, &zh, node);
        rec["nodes"][node] = json!({
            "status": if ok { "pass" } else { "fail" },
            "gate": gate,
            "detail": detail,
        });
        if !ok {
            stopped = true;
        }
        if apply {
            let mut ev = json!({
                "type": if ok { "pass" } else { "fail" },
                "node": node,
                "gate": gate,
                "attempt": "main",
                "at": crate::task::now_iso(),
                "actor": format!("backfill-{}", batch.date),
                "gate_version": batch.gate_version,
                "witness": format!("{}/{}#{}:{}", LEDGER_DIR, batch.ledger, slug, node),
                "note": format!("backfill:{}（现行判据重算，状态不迁移；ADR-0075）", batch.date),
            });
            if !ok {
                ev["reason"] = json!(detail);
            }
            let _ = journal::append_event(root, slug, ev);
        }
    }
    rec
}

fn batch_counts(root: &Path, targets: &[String], date: &str, reg: Option<&journal::Registry>) -> (Value, Value) {
    let mut nodes = serde_json::Map::new();
    let mut fails = serde_json::Map::new();
    for node in NODES {
        let mut pass_n = 0usize;
        let mut fail_n = 0usize;
        for s in targets {
            let evs = journal::read_events(root, s).unwrap_or_default();
            let hit = |ty: &str| {
                evs.iter().any(|e| {
                    e["type"].as_str() == Some(ty)
                        && node_of(reg, e).as_deref() == Some(node)
                        && e["note"]
                            .as_str()
                            .is_some_and(|n| n.starts_with(&format!("backfill:{date}")))
                })
            };
            if hit("pass") {
                pass_n += 1;
            }
            if hit("fail") && !has_pass(&evs, node, reg) {
                fail_n += 1;
            }
        }
        nodes.insert(node.to_string(), json!(pass_n));
        fails.insert(node.to_string(), json!(fail_n));
    }
    (Value::Object(nodes), Value::Object(fails))
}

pub fn run(
    root: &Path,
    all: bool,
    slugs: &[String],
    limit: usize,
    apply: bool,
    recheck: bool,
    _jobs: usize,
) -> Envelope {
    if !all && slugs.is_empty() && limit == 0 {
        return Envelope::new("task.backfill", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            "须显式指定范围：--all（全量）或 --slugs/--limit（局部，只写 partial 账）",
        )]);
    }
    let passed = match progress::passed_nodes(root) {
        Ok(p) => p,
        Err(err) => {
            return Envelope::new("task.backfill", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_JOURNAL", err)]);
        }
    };
    let mut targets: Vec<String> = passed
        .iter()
        .filter(|(_, nodes)| nodes.contains(TARGET_NODE))
        .map(|(s, _)| s.clone())
        .collect();
    targets.sort();
    let mut full = true;
    if !slugs.is_empty() {
        let want: std::collections::HashSet<&str> = slugs.iter().map(String::as_str).collect();
        targets.retain(|s| want.contains(s.as_str()));
        full = false;
    }
    if limit > 0 {
        targets.truncate(limit);
        full = false;
    }
    if targets.is_empty() {
        return Envelope::new("task.backfill", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "无目标件")]);
    }
    let date = crate::task::now_iso()[..10].to_string();
    let ledger = ledger_name(&date, full);
    let batch = Batch {
        date: date.clone(),
        gate_version: gate_version(root),
        ledger: ledger.clone(),
    };
    let reg = journal::Registry::load(root).ok();
    let records: Vec<Value> = targets
        .par_iter()
        .map(|s| process(root, s, apply, recheck, &batch, reg.as_ref()))
        .collect();
    let (nodes, fails) = batch_counts(root, &targets, &date, reg.as_ref());

    let summary = json!({
        "date": date,
        "apply": apply,
        "scope": if full { "full" } else { "partial" },
        "gate_version": batch.gate_version,
        "targets": targets.len(),
        "nodes": nodes,
        "fails": fails,
    });
    let mut entries = records;
    entries.sort_by(|a, b| a["slug"].as_str().cmp(&b["slug"].as_str()));
    let out = json!({"schema": "sep-backfill/v1", "summary": summary, "entries": entries});
    let dir = root.join(LEDGER_DIR);
    let _ = fs::create_dir_all(&dir);
    let rel = format!("{LEDGER_DIR}/{ledger}");
    let text = format!(
        "{}\n",
        reindent_one(&serde_json::to_string_pretty(&out).unwrap_or_default())
    );
    if let Err(err) = fs::write(dir.join(&ledger), &text) {
        return Envelope::new("task.backfill", EXIT_VIOLATION)
            .with_errors(vec![Diagnostic::error("E_LEDGER", err.to_string())]);
    }
    let fail_total: usize = fails
        .as_object()
        .into_iter()
        .flatten()
        .map(|(_, v)| v.as_u64().unwrap_or(0) as usize)
        .sum();
    let exit = if fail_total > 0 { EXIT_VIOLATION } else { EXIT_OK };
    let envelope = Envelope::new("task.backfill", exit).with_data(json!({
        "summary": out["summary"],
        "ledger": rel,
        "fail_total": fail_total,
    }));
    if fail_total > 0 {
        envelope.with_errors(vec![Diagnostic::error(
            "E_BACKFILL",
            format!("{fail_total} 个节点存续 fail"),
        )])
    } else {
        envelope
    }
}

/// `serde_json::to_string_pretty` 是 2 空格；Python 账本用 `indent=1`。
/// 这里把每行前导空格数减半（2→1、4→2…），使账本与 `specs/052` 既有文件同形。
fn reindent_one(text: &str) -> String {
    text.lines()
        .map(|line| {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            format!("{}{}", " ".repeat(spaces / 2), line.trim_start())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn ledger_name(date: &str, full: bool) -> String {
    format!(
        "backfill-{}{}.json",
        date.replace('-', ""),
        if full { "" } else { "-partial" }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture(tag: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-backfill-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("journal/a")).unwrap();
        fs::create_dir_all(root.join("tasks/a")).unwrap();
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::write(
            root.join("journal/a/a.ndjson"),
            "{\"type\":\"pass\",\"node\":\"sg-03\"}\n",
        )
        .unwrap();
        fs::write(
            root.join("tasks/a/a.json"),
            serde_json::to_string(&json!({"slug":"a","zh_doc":"zh/a/a.md","state":"done"})).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("rules/naming.json"),
            serde_json::to_string(&json!({"nodes":[],"state_aliases":{},"revert_checkpoints":[]})).unwrap(),
        )
        .unwrap();
        root
    }

    #[test]
    fn fail_stops_downstream_and_is_idempotent() {
        let root = fixture("fail");
        let batch = Batch {
            date: "2026-12-06".into(),
            gate_version: "test@1".into(),
            ledger: "backfill-20261206-partial.json".into(),
        };
        let reg = journal::Registry::load(&root).ok();
        let first = process(&root, "a", true, false, &batch, reg.as_ref());
        assert_eq!(first["nodes"]["ex-04"]["status"], "fail");
        assert_eq!(first["nodes"]["rv-01"]["status"], "skipped-after-fail");
        let events = journal::read_events(&root, "a").unwrap();
        assert!(events.iter().any(|e| e["type"] == "fail" && e["node"] == "ex-04"));
        // 同批次再跑：已判 fail 的节点不重判。
        let second = process(&root, "a", true, false, &batch, reg.as_ref());
        assert_eq!(second["nodes"]["ex-04"]["status"], "already-fail");
        // --recheck：重判。
        let third = process(&root, "a", true, true, &batch, reg.as_ref());
        assert_eq!(third["nodes"]["ex-04"]["status"], "fail");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reindent_matches_python_indent_one() {
        let text = "{\n  \"a\": 1,\n  \"b\": {\n    \"c\": 2\n  }\n}";
        assert_eq!(reindent_one(text), "{\n \"a\": 1,\n \"b\": {\n  \"c\": 2\n }\n}");
    }

    #[test]
    fn ledger_names_separate_full_and_partial() {
        let full = ledger_name("2026-12-06", true);
        let partial = ledger_name("2026-12-06", false);
        assert!(full.ends_with(".json"));
        assert!(!full.contains("-partial"));
        assert!(partial.contains("-partial"));
        assert_ne!(full, partial);
    }

    #[test]
    fn dry_run_writes_no_events_and_missing_zh_doc_fails() {
        let root = fixture("dry");
        let batch = Batch {
            date: "2026-12-06".into(),
            gate_version: "test@1".into(),
            ledger: "backfill-20261206-partial.json".into(),
        };
        let reg = journal::Registry::load(&root).ok();
        let before = fs::read_to_string(root.join("journal/a/a.ndjson")).unwrap();
        let rec = process(&root, "a", false, false, &batch, reg.as_ref());
        let after = fs::read_to_string(root.join("journal/a/a.ndjson")).unwrap();
        assert_eq!(before, after, "干跑不得写事件");
        assert!(rec["nodes"].as_object().is_some());
        let mut task: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        task["zh_doc"] = json!("");
        fs::write(root.join("tasks/a/a.json"), serde_json::to_string(&task).unwrap()).unwrap();
        let bad = process(&root, "a", true, true, &batch, reg.as_ref());
        assert_eq!(bad["nodes"]["ex-04"]["status"], "fail");
        let _ = fs::remove_dir_all(&root);
    }
}
