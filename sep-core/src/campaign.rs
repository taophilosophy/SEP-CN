//! 全局统计表与批次调度（自 `tools/campaign.py` 迁移，T038／specs/005）。
//!
//! 账本 `specs/005-translation-campaign/ledger.json` 只存意图与认领
//! （phase／claimed_by／at／note），计数从仓库实时推导——账本与事实零漂移。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

const PHASES: [&str; 6] = ["pending", "intake", "fetch", "convert", "translate", "done"];
const BATCHES: [&str; 27] = [
    "1", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v",
    "w", "x", "y", "z",
];
const STALE_DAYS: i64 = 7;

static ENTRY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\* \[(.+)\]\(([a-z0-9]/[A-Za-z0-9][A-Za-z0-9.\-]*)\.md\)$").unwrap());
static BATCH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z0-9]$").unwrap());

#[derive(Debug, Clone, Serialize)]
pub struct Counts {
    total: usize,
    baseline: usize,
    yuanwen: usize,
    done: usize,
}

#[derive(Debug, Clone, clap::Subcommand)]
pub enum CampaignCommand {
    /// 建／补账本（幂等，不覆盖已有认领）
    Init,
    /// 全局统计表（计数实时推导）
    Status {
        #[arg(long)]
        batch: Option<String>,
    },
    /// 认领批次
    Claim {
        batch: String,
        #[arg(long)]
        session: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// 释放认领
    Release { batch: String },
    /// 推进阶段（只进不退）
    Advance {
        batch: String,
        phase: String,
        #[arg(long)]
        note: Option<String>,
    },
    /// 建议下一批次（可选阶段过滤）
    Next { phase: Option<String> },
    /// 批次词条清单（SUMMARY 实时推导）
    Slugs { batch: String },
}

fn ledger_path(root: &Path) -> PathBuf {
    root.join("specs/005-translation-campaign/ledger.json")
}

fn load_ledger(path: &Path) -> Result<Value, String> {
    if !path.is_file() {
        return Ok(json!({"version": 1, "batches": {}}));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

fn to_indent1<T: Serialize>(v: &T) -> String {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    v.serialize(&mut ser).expect("serialize");
    String::from_utf8(buf).expect("utf8")
}

/// 同目录临时文件写入后 rename；rename 失败时清理临时文件，不留半截目标。
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    std::fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("ledger");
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

fn save_ledger(path: &Path, d: &mut Value) -> Result<(), String> {
    d["updated_at"] = Value::String(crate::task::now_iso());
    let text = format!("{}\n", to_indent1(d));
    write_atomic(path, &text)
}

fn batches_mut(d: &mut Value) -> &mut Map<String, Value> {
    if !d.get("batches").is_some_and(Value::is_object) {
        d["batches"] = json!({});
    }
    d["batches"].as_object_mut().expect("batches object")
}

fn batch_of(slug: &str) -> String {
    let Some(c) = slug.chars().next() else {
        return "1".to_string();
    };
    let c = c.to_lowercase().next().unwrap_or(c);
    if c.is_alphabetic() || c.is_numeric() {
        c.to_string()
    } else {
        "1".to_string()
    }
}

fn summary_entries(root: &Path) -> Result<Vec<(String, String)>, String> {
    let p = root.join("zh/SUMMARY.md");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(m) = ENTRY_RE.captures(line) else { continue };
        let title = m[1].to_string();
        let path = m[2].to_string();
        if title.contains("— see") || title.contains("——见") {
            continue;
        }
        let slug = path.split('/').nth(1).unwrap_or("").to_string();
        out.push((slug, title));
    }
    Ok(out)
}

fn baseline_slugs(root: &Path) -> Result<HashSet<String>, String> {
    let p = root.join("baseline/entries.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(v["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["slug"].as_str().map(str::to_string))
        .collect())
}

fn batch_counts(
    root: &Path,
    letter: &str,
    entries: &[(String, String)],
    base: &HashSet<String>,
    warnings: &mut Vec<Diagnostic>,
) -> Counts {
    let mut total = 0;
    let mut baseline = 0;
    let mut yuanwen = 0;
    let mut done = 0;
    for (slug, _title) in entries {
        if batch_of(slug) != letter {
            continue;
        }
        total += 1;
        if base.contains(slug) {
            baseline += 1;
        }
        if root.join("en").join(letter).join(format!("{slug}.md")).is_file() {
            yuanwen += 1;
        }
        let tp = root.join("tasks").join(letter).join(format!("{slug}.json"));
        match std::fs::read_to_string(&tp) {
            Ok(text) => match serde_json::from_str::<Value>(&text) {
                Ok(v) => match v.get("state").and_then(Value::as_str) {
                    Some("done") => done += 1,
                    Some(_) => {}
                    None => warnings.push(Diagnostic::warn(
                        "W_TASK_PARSE",
                        format!("{}: 任务状态缺少 state 字段", rel(root, &tp)),
                    )),
                },
                Err(e) => warnings.push(Diagnostic::warn(
                    "W_TASK_PARSE",
                    format!("{}: 任务状态 JSON 不可解析：{e}", rel(root, &tp)),
                )),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => warnings.push(Diagnostic::warn(
                "W_TASK_READ",
                format!("{}: 任务状态读取失败：{e}", rel(root, &tp)),
            )),
        }
    }
    Counts {
        total,
        baseline,
        yuanwen,
        done,
    }
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn parse_iso_seconds(s: &str) -> Option<i64> {
    let base = s.strip_suffix('Z').or_else(|| s.strip_suffix("+00:00")).unwrap_or(s);
    let (date, time) = base.split_once('T')?;
    let mut dp = date.split('-');
    let y: i64 = dp.next()?.parse().ok()?;
    let m: i64 = dp.next()?.parse().ok()?;
    let d: i64 = dp.next()?.parse().ok()?;
    let mut tp = time.split(':');
    let hh: i64 = tp.next()?.parse().ok()?;
    let mm: i64 = tp.next()?.parse().ok()?;
    let ss: i64 = tp.next()?.parse().ok()?;
    Some(days_from_civil(y, m, d) * 86_400 + hh * 3_600 + mm * 60 + ss)
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn err(command: &str, code: i32, msg: String) -> Envelope {
    Envelope::new(command, code).with_errors(vec![Diagnostic::error("E_CAMPAIGN", msg)])
}

fn error_json(command: &str, code: i32, msg: String) -> Envelope {
    Envelope::new(command, code)
        .with_data(json!({"error": msg}))
        .with_errors(vec![Diagnostic::error("E_CAMPAIGN", "见 data.error")])
}

pub fn run(root: &Path, command: CampaignCommand) -> Envelope {
    let path = ledger_path(root);
    match command {
        CampaignCommand::Init => {
            let mut d = match load_ledger(&path) {
                Ok(v) => v,
                Err(e) => return err("campaign.init", EXIT_DATA_ERROR, e),
            };
            let mut added = 0;
            {
                let batches = batches_mut(&mut d);
                for b in BATCHES {
                    if !batches.contains_key(b) {
                        batches.insert(
                            b.to_string(),
                            json!({"phase": "pending", "claimed_by": null, "claimed_at": null, "note": ""}),
                        );
                        added += 1;
                    }
                }
            }
            if let Err(e) = save_ledger(&path, &mut d) {
                return err("campaign.init", EXIT_DATA_ERROR, e);
            }
            Envelope::new("campaign.init", EXIT_OK).with_data(json!({
                "batches": BATCHES.len(),
                "added": added,
                "ledger": rel(root, &path),
            }))
        }
        CampaignCommand::Status { batch } => {
            let d = match load_ledger(&path) {
                Ok(v) => v,
                Err(e) => return err("campaign.status", EXIT_DATA_ERROR, e),
            };
            let entries = match summary_entries(root) {
                Ok(v) => v,
                Err(e) => return err("campaign.status", EXIT_INPUT_MISSING, e),
            };
            let base = match baseline_slugs(root) {
                Ok(v) => v,
                Err(e) => return err("campaign.status", EXIT_INPUT_MISSING, e),
            };
            let keys: Vec<String> = match batch {
                Some(b) => vec![b],
                None => {
                    let present: Vec<String> = BATCHES
                        .iter()
                        .filter(|b| d["batches"].get(**b).is_some())
                        .map(|b| b.to_string())
                        .collect();
                    if present.is_empty() {
                        BATCHES.iter().map(|b| b.to_string()).collect()
                    } else {
                        present
                    }
                }
            };
            let mut rows = Vec::new();
            let mut total_all = 0usize;
            let mut done_all = 0usize;
            let mut warnings: Vec<Diagnostic> = Vec::new();
            for b in &keys {
                let meta = d["batches"].get(b).cloned().unwrap_or(json!({}));
                let c = batch_counts(root, b, &entries, &base, &mut warnings);
                total_all += c.total;
                done_all += c.done;
                rows.push(json!({
                    "batch": b,
                    "phase": meta.get("phase").and_then(Value::as_str).unwrap_or("pending"),
                    "total": c.total,
                    "baseline": c.baseline,
                    "yuanwen": c.yuanwen,
                    "done": c.done,
                    "claimed_by": meta.get("claimed_by").cloned().unwrap_or(Value::Null),
                    "claimed_at": meta.get("claimed_at").cloned().unwrap_or(Value::Null),
                }));
            }
            let pct = if total_all > 0 {
                100.0 * done_all as f64 / total_all as f64
            } else {
                0.0
            };
            Envelope::new("campaign.status", EXIT_OK)
                .with_warnings(warnings)
                .with_data(json!({
                    "rows": rows,
                    "batches": keys.len(),
                    "total": total_all,
                    "done": done_all,
                    "pct": format!("{pct:.1}"),
                }))
        }
        CampaignCommand::Claim { batch, session, force } => {
            if !BATCH_RE.is_match(&batch) {
                return error_json("campaign.claim", 2, "批次必须是 1 或 a–z".to_string());
            }
            let mut d = match load_ledger(&path) {
                Ok(v) => v,
                Err(e) => return err("campaign.claim", EXIT_DATA_ERROR, e),
            };
            let (blocked, next_phase, claimed_by, claimed_at) = {
                let batches = batches_mut(&mut d);
                let meta = batches
                    .entry(batch.clone())
                    .or_insert_with(|| json!({"phase": "pending", "claimed_by": null, "claimed_at": null, "note": ""}));
                let claimed = meta.get("claimed_by").and_then(Value::as_str).map(str::to_string);
                let at = meta.get("claimed_at").and_then(Value::as_str).map(str::to_string);
                let stale = at
                    .as_deref()
                    .and_then(parse_iso_seconds)
                    .is_none_or(|t| now_seconds() - t < STALE_DAYS * 86_400);
                if claimed.is_some() && !force && stale {
                    return error_json(
                        "campaign.claim",
                        EXIT_VIOLATION,
                        format!(
                            "批次已认领 by {}（{}）；抢占用 --force",
                            claimed.unwrap_or_default(),
                            at.unwrap_or_default()
                        ),
                    );
                }
                meta["claimed_by"] = json!(session.clone().unwrap_or_else(|| "anonymous".to_string()));
                meta["claimed_at"] = json!(crate::task::now_iso());
                (
                    false,
                    meta.get("phase")
                        .and_then(Value::as_str)
                        .unwrap_or("pending")
                        .to_string(),
                    meta["claimed_by"].clone(),
                    meta["claimed_at"].clone(),
                )
            };
            debug_assert!(!blocked);
            if let Err(e) = save_ledger(&path, &mut d) {
                return err("campaign.claim", EXIT_DATA_ERROR, e);
            }
            Envelope::new("campaign.claim", EXIT_OK).with_data(json!({
                "claimed": batch,
                "session": claimed_by,
                "claimed_at": claimed_at,
                "next_phase": next_phase,
            }))
        }
        CampaignCommand::Release { batch } => {
            if !BATCH_RE.is_match(&batch) {
                return error_json("campaign.release", 2, "批次必须是 1 或 a–z".to_string());
            }
            let mut d = match load_ledger(&path) {
                Ok(v) => v,
                Err(e) => return err("campaign.release", EXIT_DATA_ERROR, e),
            };
            {
                let batches = batches_mut(&mut d);
                let Some(meta) = batches.get_mut(&batch) else {
                    return error_json("campaign.release", EXIT_VIOLATION, "批次未认领".to_string());
                };
                if meta.get("claimed_by").and_then(Value::as_str).is_none() {
                    return error_json("campaign.release", EXIT_VIOLATION, "批次未认领".to_string());
                }
                meta["claimed_by"] = Value::Null;
                meta["claimed_at"] = Value::Null;
            }
            if let Err(e) = save_ledger(&path, &mut d) {
                return err("campaign.release", EXIT_DATA_ERROR, e);
            }
            Envelope::new("campaign.release", EXIT_OK).with_data(json!({"released": batch}))
        }
        CampaignCommand::Advance { batch, phase, note } => {
            if !BATCH_RE.is_match(&batch) {
                return error_json("campaign.advance", 2, "批次必须是 1 或 a–z".to_string());
            }
            if !PHASES.contains(&phase.as_str()) {
                return error_json("campaign.advance", 2, format!("phase 必须是 {}", PHASES.join("/")));
            }
            let mut d = match load_ledger(&path) {
                Ok(v) => v,
                Err(e) => return err("campaign.advance", EXIT_DATA_ERROR, e),
            };
            let note_out;
            {
                let batches = batches_mut(&mut d);
                let meta = batches
                    .entry(batch.clone())
                    .or_insert_with(|| json!({"phase": "pending", "claimed_by": null, "claimed_at": null, "note": ""}));
                let cur_phase = meta.get("phase").and_then(Value::as_str).unwrap_or("pending");
                let cur = PHASES.iter().position(|p| *p == cur_phase).unwrap_or(0);
                let new = PHASES.iter().position(|p| *p == phase).unwrap_or(0);
                if new < cur {
                    return error_json(
                        "campaign.advance",
                        EXIT_VIOLATION,
                        format!("阶段只能前进：当前 {cur_phase}"),
                    );
                }
                meta["phase"] = json!(phase);
                let existing = meta.get("note").and_then(Value::as_str).unwrap_or("").to_string();
                let n = note.filter(|n| !n.is_empty()).unwrap_or(existing);
                meta["note"] = json!(n);
                meta["advanced_at"] = json!(crate::task::now_iso());
                note_out = n;
            }
            if let Err(e) = save_ledger(&path, &mut d) {
                return err("campaign.advance", EXIT_DATA_ERROR, e);
            }
            Envelope::new("campaign.advance", EXIT_OK).with_data(json!({
                "batch": batch,
                "phase": phase,
                "note": note_out,
            }))
        }
        CampaignCommand::Next { phase } => {
            let d = match load_ledger(&path) {
                Ok(v) => v,
                Err(e) => return err("campaign.next", EXIT_DATA_ERROR, e),
            };
            let entries = match summary_entries(root) {
                Ok(v) => v,
                Err(e) => return err("campaign.next", EXIT_INPUT_MISSING, e),
            };
            let base = match baseline_slugs(root) {
                Ok(v) => v,
                Err(e) => return err("campaign.next", EXIT_INPUT_MISSING, e),
            };
            let want = phase.filter(|p| PHASES.contains(&p.as_str()));
            let mut warnings: Vec<Diagnostic> = Vec::new();
            for b in BATCHES {
                let meta = d["batches"].get(b).cloned().unwrap_or(json!({}));
                if meta.get("claimed_by").and_then(Value::as_str).is_some() {
                    continue;
                }
                if meta.get("phase").and_then(Value::as_str) == Some("done") {
                    continue;
                }
                let c = batch_counts(root, b, &entries, &base, &mut warnings);
                if c.done >= c.total && c.total > 0 {
                    continue;
                }
                if let Some(w) = &want {
                    let cur = meta.get("phase").and_then(Value::as_str).unwrap_or("pending");
                    if PHASES.iter().position(|p| *p == cur) != PHASES.iter().position(|p| *p == w.as_str()) {
                        continue;
                    }
                }
                return Envelope::new("campaign.next", EXIT_OK)
                    .with_warnings(warnings)
                    .with_data(json!({
                        "batch": b,
                        "phase": meta.get("phase").and_then(Value::as_str).unwrap_or("pending"),
                        "counts": c,
                        "tool": "见 specs/005/parallel-design.md 阶段-工具表",
                    }));
            }
            Envelope::new("campaign.next", EXIT_OK)
                .with_warnings(warnings)
                .with_data(json!({"note": "无可建议批次（全部完成或已认领）"}))
        }
        CampaignCommand::Slugs { batch } => {
            if !BATCH_RE.is_match(&batch) {
                return error_json("campaign.slugs", 2, "批次必须是 1 或 a–z".to_string());
            }
            let entries = match summary_entries(root) {
                Ok(v) => v,
                Err(e) => return err("campaign.slugs", EXIT_INPUT_MISSING, e),
            };
            let slugs: Vec<String> = entries
                .into_iter()
                .filter(|(slug, _)| batch_of(slug) == batch)
                .map(|(slug, _)| slug)
                .collect();
            Envelope::new("campaign.slugs", EXIT_OK).with_data(json!({
                "batch": batch,
                "slugs": slugs,
                "count": slugs.len(),
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn batch_of_letters_digits_other() {
        assert_eq!(batch_of("abduction"), "a");
        assert_eq!(batch_of("18thGerman-preKant"), "1");
        assert_eq!(batch_of("—dash"), "1");
    }

    #[test]
    fn iso_roundtrip_epoch() {
        assert_eq!(parse_iso_seconds("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_iso_seconds("2026-11-29T12:00:00Z"), Some(1_795_953_600));
        assert_eq!(parse_iso_seconds("bogus"), None);
        assert_eq!(parse_iso_seconds("1970-01-01T00:00:00+00:00"), Some(0));
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos();
        let root = std::env::temp_dir().join(format!("sep-camp-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(p, content).expect("write");
    }

    fn fixture(tag: &str) -> std::path::PathBuf {
        let root = unique(tag);
        write(
            &root,
            "zh/SUMMARY.md",
            "# Table of contents\n\n* [Alpha 阿尔法](a/alpha.md)\n* [别名词条](b/beta.md) — see a/alpha.md\n* [Beta 贝塔](b/beta.md)\n",
        );
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha"}, {"slug": "beta"}]}).to_string(),
        );
        write(&root, "en/a/alpha.md", "# Alpha\n");
        write(&root, "tasks/a/alpha.json", &json!({"state": "done"}).to_string());
        root
    }

    #[test]
    fn summary_entries_skips_aliases_and_strips_slug() {
        let root = fixture("entries");
        let e = summary_entries(&root).expect("entries");
        assert_eq!(e.len(), 2, "{e:?}");
        assert_eq!(e[0], ("alpha".to_string(), "Alpha 阿尔法".to_string()));
        assert_eq!(e[1].0, "beta");
        // 缺 SUMMARY → 错误
        fs::remove_file(root.join("zh/SUMMARY.md")).expect("rm");
        assert!(summary_entries(&root).is_err());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn init_status_claim_release_advance_slugs() {
        let root = fixture("flow");
        let env = run(&root, CampaignCommand::Init);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["added"], 27);
        // 幂等：再跑 added=0
        let env = run(&root, CampaignCommand::Init);
        assert_eq!(env.data["added"], 0);
        // Status
        let env = run(&root, CampaignCommand::Status { batch: None });
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["total"], 2);
        assert_eq!(env.data["done"], 1);
        let rows = env.data["rows"].as_array().expect("rows");
        let a = rows.iter().find(|r| r["batch"] == "a").expect("a row");
        assert_eq!(a["total"], 1);
        assert_eq!(a["baseline"], 1);
        assert_eq!(a["yuanwen"], 1);
        assert_eq!(a["done"], 1);
        // Status 指定批次
        let env = run(
            &root,
            CampaignCommand::Status {
                batch: Some("b".to_string()),
            },
        );
        assert_eq!(env.data["batches"], 1);
        assert_eq!(env.data["total"], 1);
        // Claim / 抢占
        let env = run(
            &root,
            CampaignCommand::Claim {
                batch: "a".to_string(),
                session: Some("sess-1".to_string()),
                force: false,
            },
        );
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["session"], "sess-1");
        let again = run(
            &root,
            CampaignCommand::Claim {
                batch: "a".to_string(),
                session: Some("sess-2".to_string()),
                force: false,
            },
        );
        assert_eq!(again.exit_code, EXIT_VIOLATION);
        let forced = run(
            &root,
            CampaignCommand::Claim {
                batch: "a".to_string(),
                session: Some("sess-2".to_string()),
                force: true,
            },
        );
        assert_eq!(forced.exit_code, EXIT_OK);
        // 非法批次
        let bad = run(
            &root,
            CampaignCommand::Claim {
                batch: "ab".to_string(),
                session: None,
                force: false,
            },
        );
        assert_eq!(bad.exit_code, 2);
        // Release
        let env = run(&root, CampaignCommand::Release { batch: "a".to_string() });
        assert_eq!(env.exit_code, EXIT_OK);
        let err = run(&root, CampaignCommand::Release { batch: "a".to_string() });
        assert_eq!(err.exit_code, EXIT_VIOLATION);
        // Advance 只进不退
        let env = run(
            &root,
            CampaignCommand::Advance {
                batch: "a".to_string(),
                phase: "fetch".to_string(),
                note: Some("n1".to_string()),
            },
        );
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["note"], "n1");
        let back = run(
            &root,
            CampaignCommand::Advance {
                batch: "a".to_string(),
                phase: "pending".to_string(),
                note: None,
            },
        );
        assert_eq!(back.exit_code, EXIT_VIOLATION);
        let bad = run(
            &root,
            CampaignCommand::Advance {
                batch: "a".to_string(),
                phase: "bogus".to_string(),
                note: None,
            },
        );
        assert_eq!(bad.exit_code, 2);
        // Slugs
        let env = run(&root, CampaignCommand::Slugs { batch: "b".to_string() });
        assert_eq!(env.data["slugs"], json!(["beta"]));
        let bad = run(
            &root,
            CampaignCommand::Slugs {
                batch: "zz".to_string(),
            },
        );
        assert_eq!(bad.exit_code, 2);
        // Next：跳过已完成／已认领
        let env = run(&root, CampaignCommand::Next { phase: None });
        assert_eq!(env.exit_code, EXIT_OK);
        assert_ne!(env.data["batch"], "a");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn status_and_next_require_inputs() {
        let root = unique("missing");
        let env = run(&root, CampaignCommand::Status { batch: None });
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        let env = run(&root, CampaignCommand::Next { phase: None });
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn write_atomic_replaces_and_leaves_no_temp() {
        let root = unique("atomic");
        let p = root.join("ledger.json");
        write_atomic(&p, "{\"v\":1}\n").expect("first write");
        write_atomic(&p, "{\"v\":2}\n").expect("replace");
        assert_eq!(fs::read_to_string(&p).expect("read"), "{\"v\":2}\n");
        let names: Vec<String> = fs::read_dir(&root)
            .expect("dir")
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["ledger.json".to_string()], "{names:?}");
        // 目标为目录时应显式失败，并清掉临时文件
        let dir_target = root.join("as-dir");
        fs::create_dir_all(&dir_target).expect("mkdir");
        assert!(write_atomic(&dir_target, "x").is_err());
        let leftovers: Vec<String> = fs::read_dir(&root)
            .expect("dir")
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn save_ledger_roundtrips_without_temp_residue() {
        let root = fixture("ledger-atomic");
        let env = run(&root, CampaignCommand::Init);
        assert_eq!(env.exit_code, EXIT_OK);
        let dir = root.join("specs/005-translation-campaign");
        let ledger = dir.join("ledger.json");
        let v: Value = serde_json::from_str(&fs::read_to_string(&ledger).expect("ledger")).expect("valid json");
        assert_eq!(v["version"], 1);
        assert!(v["updated_at"].is_string());
        let mut d = v;
        d["batches"]["a"]["phase"] = json!("fetch");
        save_ledger(&ledger, &mut d).expect("save");
        let names: Vec<String> = fs::read_dir(&dir)
            .expect("dir")
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["ledger.json".to_string()], "{names:?}");
        let saved: Value = serde_json::from_str(&fs::read_to_string(&ledger).expect("re-read")).expect("valid");
        assert_eq!(saved["batches"]["a"]["phase"], "fetch");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_and_release_reject_invalid_batch() {
        let root = fixture("batch-validate");
        let env = run(&root, CampaignCommand::Init);
        assert_eq!(env.exit_code, EXIT_OK);
        let bad = run(
            &root,
            CampaignCommand::Advance {
                batch: "bogus".to_string(),
                phase: "fetch".to_string(),
                note: None,
            },
        );
        assert_eq!(bad.exit_code, 2);
        let bad = run(
            &root,
            CampaignCommand::Release {
                batch: "bogus".to_string(),
            },
        );
        assert_eq!(bad.exit_code, 2);
        let ledger_text = fs::read_to_string(root.join("specs/005-translation-campaign/ledger.json")).expect("ledger");
        let ledger: Value = serde_json::from_str(&ledger_text).expect("json");
        assert!(ledger["batches"].get("bogus").is_none(), "{ledger}");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn status_surfaces_corrupt_or_unreadable_task_files() {
        let root = unique("task-errors");
        write(
            &root,
            "zh/SUMMARY.md",
            "# Table of contents\n\n* [Alpha](a/alpha.md)\n* [A-two](a/a-two.md)\n",
        );
        write(
            &root,
            "baseline/entries.json",
            &json!({"entries": [{"slug": "alpha"}, {"slug": "a-two"}]}).to_string(),
        );
        write(&root, "tasks/a/alpha.json", "{not json");
        fs::create_dir_all(root.join("tasks/a/a-two.json")).expect("mkdir");
        let env = run(
            &root,
            CampaignCommand::Status {
                batch: Some("a".to_string()),
            },
        );
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["total"], 2);
        assert_eq!(env.data["done"], 0);
        assert_eq!(env.warnings.len(), 2, "{:?}", env.warnings);
        assert!(
            env.warnings
                .iter()
                .any(|w| w.code == "W_TASK_PARSE" && w.message.contains("alpha.json")),
            "{:?}",
            env.warnings
        );
        assert!(
            env.warnings
                .iter()
                .any(|w| w.code == "W_TASK_READ" && w.message.contains("a-two.json")),
            "{:?}",
            env.warnings
        );
        fs::remove_dir_all(&root).ok();
    }
}
