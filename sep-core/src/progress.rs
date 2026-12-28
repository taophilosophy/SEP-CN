//! 进度汇总（自 `tools/progress.py` 迁移，ADR-0068 W4）。
//!
//! 数据源：`zh/SUMMARY.md`（结构）、`baseline/entries.json`（基线）、
//! `journal/`（进度事实）、`tasks/`（仅调度侧阻塞）。生成 `zh/PROGRESS.md`。

use crate::journal::Registry;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SECTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^##\s+([A-Za-z0-9])\s*$").unwrap());
static LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* \[(.*)\]\(([^)]*)\)\s*$").unwrap());
static PLAIN_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*\* (.*)$").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<!--.*?-->").unwrap());
static H1_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#\s+.*$").unwrap());
static CJK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\x{4e00}-\x{9fff}]").unwrap());

const CORE: [&str; 7] = ["tr-02", "tr-03", "tr-04", "rv-09", "sg-01", "sg-02", "sg-03"];
const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz0123456789";

fn unescape(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\\' && it.peek().is_some_and(|n| matches!(n, '*' | '[' | ']')) {
            out.push(it.next().unwrap());
        } else {
            out.push(c);
        }
    }
    out
}

struct Summary {
    per_letter: BTreeMap<String, [usize; 3]>,
    total_alias: usize,
    formal_paths: Vec<String>,
}

fn load_summary(root: &Path) -> Result<Summary, String> {
    let p = root.join("zh").join("SUMMARY.md");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let mut per_letter: BTreeMap<String, [usize; 3]> = BTreeMap::new();
    let mut total_alias = 0usize;
    let mut formal_paths = Vec::new();
    let mut section: Option<char> = None;
    for line in text.lines() {
        let s = line.trim_end_matches('\r');
        if let Some(h) = SECTION_RE.captures(s) {
            section = h[1].chars().next().map(|c| c.to_ascii_lowercase());
            continue;
        }
        if let Some(m) = LINK_RE.captures(s) {
            let title = unescape(&m[1]);
            let path = m[2].to_string();
            let top = path.split('/').next().unwrap_or("");
            // Python 用 `top not in LETTERS`（子串判定），多段前缀一律不算词条。
            if !LETTERS.contains(top) {
                continue;
            }
            let e = per_letter.entry(top.to_string()).or_default();
            if title.contains("— see") || title.contains("——见") {
                total_alias += 1;
                e[1] += 1;
            } else if title.trim_start().starts_with('*') {
                e[2] += 1;
            } else {
                e[0] += 1;
                formal_paths.push(path);
            }
            continue;
        }
        if let Some(n) = PLAIN_RE.captures(s)
            && let Some(sec) = section
        {
            let title = unescape(&n[1]);
            let e = per_letter.entry(sec.to_string()).or_default();
            if title.contains("— see") || title.contains("——见") {
                total_alias += 1;
                e[1] += 1;
            } else {
                e[2] += 1;
            }
        }
    }
    Ok(Summary {
        per_letter,
        total_alias,
        formal_paths,
    })
}

fn load_baseline(root: &Path) -> Result<(usize, HashSet<String>), String> {
    let p = root.join("baseline").join("entries.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("解析 {} 失败：{e}", p.display()))?;
    let entries = v["entries"]
        .as_array()
        .ok_or_else(|| format!("{} 缺 entries 数组", p.display()))?;
    let slugs: HashSet<String> = entries
        .iter()
        .filter_map(|e| e["slug"].as_str())
        .map(str::to_string)
        .collect();
    Ok((slugs.len(), slugs))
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

struct Tasks {
    entries: Vec<Value>,
    routine: usize,
}

fn load_tasks(root: &Path) -> Tasks {
    let mut files = Vec::new();
    walk_tasks(&root.join("tasks"), &mut files);
    let mut entries = Vec::new();
    let mut routine = 0usize;
    for p in files {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let Ok(t) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if !t.is_object() {
            continue;
        }
        if t.get("state").is_none_or(Value::is_null)
            && t.get("steps").is_none_or(|s| s.as_array().is_none_or(|a| a.is_empty()))
        {
            continue;
        }
        if t["slug"].as_str().is_none() {
            continue;
        }
        // 073-A5.6 兼容：优先 zh_docs[0]，回落 zh_doc。
        let zh_doc = t["zh_docs"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .or_else(|| t["zh_doc"].as_str())
            .unwrap_or("")
            .trim();
        if zh_doc.is_empty() || t["kind"].as_str() == Some("glossary-maintenance") {
            routine += 1;
        } else {
            entries.push(t);
        }
    }
    Tasks { entries, routine }
}

fn load_pipeline(root: &Path) -> Result<(BTreeSet<String>, BTreeSet<String>), String> {
    let p = root.join("rules").join("pipeline.json");
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    let nodes = v["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n["id"].as_str())
        .map(str::to_string)
        .collect();
    let mand = v["mandatory_minimum"]["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    Ok((nodes, mand))
}

type Passed = BTreeMap<String, BTreeSet<String>>;
type JournalLoad = (Passed, BTreeMap<String, usize>, HashSet<String>);

/// 073-A2.9：journal 的 slug → 已 pass 节点集合（含别名的 identifier 归一）。
pub(crate) fn passed_nodes(root: &Path) -> Result<Passed, String> {
    Ok(load_journal(root)?.0)
}

fn load_journal(root: &Path) -> Result<JournalLoad, String> {
    let reg = Registry::load(root)?;
    let mut passed: Passed = BTreeMap::new();
    let mut node_count: BTreeMap<String, usize> = BTreeMap::new();
    let mut backfilled = HashSet::new();
    let mut files = Vec::new();
    walk_ndjson(&root.join("journal"), &mut files)?;
    files.sort();
    for p in files {
        let Some(slug) = p.file_stem().map(|s| s.to_string_lossy().to_string()) else {
            continue;
        };
        let text = std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败：{e}", p.display()))?;
        let mut done = BTreeSet::new();
        let mut backfill = false;
        for (idx, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() {
                continue;
            }
            let ev: Value =
                serde_json::from_str(line).map_err(|e| format!("{} 第 {} 行非法 JSON：{e}", p.display(), idx + 1))?;
            if ev["type"].as_str() == Some("pass")
                && let Some(n) = ev["node"].as_str().filter(|s| !s.is_empty())
            {
                done.insert(reg.try_identifier(n).unwrap_or_else(|| n.to_string()));
                if ev["note"].as_str().is_some_and(|x| x.starts_with("backfill:")) {
                    backfill = true;
                }
            }
        }
        for n in &done {
            *node_count.entry(n.clone()).or_default() += 1;
        }
        if backfill {
            backfilled.insert(slug.clone());
        }
        passed.insert(slug, done);
    }
    Ok((passed, node_count, backfilled))
}

fn walk_ndjson(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("读目录 {} 失败：{e}", dir.display())),
    };
    for e in rd {
        let e = e.map_err(|e| format!("读目录 {} 失败：{e}", dir.display()))?;
        let p = e.path();
        if p.is_dir() {
            walk_ndjson(&p, out)?;
        } else if p.extension().is_some_and(|x| x == "ndjson") {
            out.push(p);
        }
    }
    Ok(())
}

struct Skeleton {
    skeleton: usize,
    body: usize,
    skeleton_offledger: usize,
    skeleton_onledger: usize,
}

fn count_skeletons(root: &Path, paths: &[String], journal_slugs: &HashSet<String>) -> Skeleton {
    let mut skel = 0usize;
    let mut body = 0usize;
    let mut skel_off = 0usize;
    let mut skel_on = 0usize;
    for path in paths {
        let fp = root.join("zh").join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let Ok(text) = std::fs::read_to_string(&fp) else {
            continue;
        };
        let text = COMMENT_RE.replace_all(&text, "");
        let rest = H1_RE.replace(&text, "");
        let is_skel = CJK_RE.find_iter(&rest).count() < 50;
        let slug = Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if is_skel {
            skel += 1;
            if journal_slugs.contains(&slug) {
                skel_on += 1;
            } else {
                skel_off += 1;
            }
        } else {
            body += 1;
        }
    }
    Skeleton {
        skeleton: skel,
        body,
        skeleton_offledger: skel_off,
        skeleton_onledger: skel_on,
    }
}

fn join_blockers(t: &Value) -> String {
    match &t["blockers"] {
        Value::Array(a) => a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("；"),
        Value::String(s) => s.clone(),
        _ => String::new(),
    }
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if path.is_dir() {
        return Err(format!("目标路径是目录，拒绝覆盖：{}", path.display()));
    }
    let dir = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(dir).map_err(|e| format!("建目录 {} 失败：{e}", dir.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "progress".to_string());
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut f = match std::fs::File::create(&tmp) {
        Ok(f) => f,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("写临时文件 {} 失败：{e}", tmp.display()));
        }
    };
    if let Err(e) = f.write_all(text.as_bytes()).and_then(|()| f.sync_all()) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("写临时文件 {} 失败：{e}", tmp.display()));
    }
    drop(f);
    let back = match std::fs::read_to_string(&tmp) {
        Ok(back) => back,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("回读临时文件 {} 失败：{e}", tmp.display()));
        }
    };
    if back != text {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("临时文件回读不一致：{}", tmp.display()));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("替换 {} 失败：{e}", path.display()));
    }
    Ok(())
}

/// CLI 入口：`sep progress [--out PATH]`。
pub fn run(root: &Path, out: Option<&str>) -> Envelope {
    let summary = match load_summary(root) {
        Ok(s) => s,
        Err(e) => {
            return Envelope::new("progress", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_SUMMARY", e)]);
        }
    };
    let (baseline_n, baseline_slugs) = match load_baseline(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("progress", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_BASELINE", e)]);
        }
    };
    let tasks = load_tasks(root);
    let (nodes, mand) = match load_pipeline(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("progress", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_PIPELINE", e)]);
        }
    };
    let (passed, node_count, backfilled) = match load_journal(root) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("progress", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_NAMING", e)]);
        }
    };
    let core: BTreeSet<String> = CORE.iter().map(|s| (*s).to_string()).collect();
    let full: BTreeSet<String> = nodes.union(&mand).cloned().collect();

    let core_done: Vec<&String> = passed
        .iter()
        .filter(|(_, d)| core.is_subset(d))
        .map(|(s, _)| s)
        .collect();
    let mut core_done_sorted = core_done.clone();
    core_done_sorted.sort();
    let wip: Vec<&String> = passed
        .iter()
        .filter(|(_, d)| !d.is_empty() && !core.is_subset(d))
        .map(|(s, _)| s)
        .collect();
    let not_started = passed.values().filter(|d| d.is_empty()).count();
    let mand_ok = passed.values().filter(|d| mand.is_subset(d)).count();
    let mand_backfill = passed
        .iter()
        .filter(|(s, d)| mand.is_subset(d) && backfilled.contains(*s))
        .count();
    let saturate = passed.values().filter(|d| full.is_subset(d)).count();
    let blocked: Vec<&Value> = tasks
        .entries
        .iter()
        .filter(|t| match &t["blockers"] {
            Value::Array(a) => !a.is_empty(),
            Value::String(s) => !s.is_empty(),
            _ => false,
        })
        .collect();
    let total_formal: usize = summary.per_letter.values().map(|v| v[0]).sum();
    let skeleton = count_skeletons(root, &summary.formal_paths, &passed.keys().cloned().collect());
    let inv = crate::checks::taskfile::run(root, false)
        .data
        .get("total")
        .and_then(Value::as_u64);
    let untracked = total_formal.saturating_sub(passed.len());

    let now = crate::summary_sync::utcnow_iso();
    let ts = if now.len() >= 16 {
        format!("{} {}", &now[0..10], &now[11..16])
    } else {
        now.clone()
    };
    let placeholder: usize = summary.per_letter.values().map(|v| v[2]).sum();

    let mut lines: Vec<String> = vec![
        "# 项目进度".into(),
        String::new(),
        "<!-- 本文件由 `sep progress` 自动生成，不手改。数据源：SUMMARY.md（结构）、baseline/entries.json（基线）、journal/（进度事实）、tasks/（仅调度侧阻塞）。 -->".into(),
        String::new(),
        format!("生成时间：{ts}（UTC）"),
        String::new(),
        "## 总览".into(),
        String::new(),
        "|指标|数值|".into(),
        "|---|---|".into(),
        format!("|SUMMARY 正式词条（重译对象）|{total_formal}|"),
        format!("|别名词条（— see，不建任务）|{}|", summary.total_alias),
        format!("|占位母词条（* 前缀，不建任务）|{placeholder}|"),
        format!("|已建英文基线|{baseline_n}|"),
        format!("|已建任务（journal 词条）|{}|", passed.len()),
        format!("|例行/维护任务（不计状态机）|{}|", tasks.routine),
        format!("|**账外词条（无 journal，未建任务）**|**{untracked}**|"),
        format!("|全库仅标题骨架（H1 之外无正文）|{}|", skeleton.skeleton),
        format!("|其中：骨架且在账内（有任务未开工）|{}|", skeleton.skeleton_onledger),
        format!("|其中：骨架且在账外（无任务）|{}|", skeleton.skeleton_offledger),
        format!("|全库有正文（已译出内容）|{}|", skeleton.body),
        format!(
            "|**账实不符（cleared 有正文／有正文零过程记录）**|**{}**|",
            inv.map_or_else(|| "判据未跑".to_string(), |n| n.to_string())
        ),
        format!("|核心段完成（tr-02..sg-03 七节点）|{}|", core_done_sorted.len()),
        format!("|强制集完成（ex-04/rv-01/rv-02/rv-03–08/sg-01–03）|{mand_ok}|"),
        format!("|其中：依赖回补重算（specs/052）|{mand_backfill}|"),
        format!("|完整饱和（16 节点全过）|{saturate}|"),
        format!("|在途（已开工未走完核心段）|{}|", wip.len()),
        format!("|未开工（journal 内无 pass 事件）|{not_started}|"),
        format!("|阻塞（调度侧，journal 未迁移）|{}|", blocked.len()),
        String::new(),
        format!(
            "> **分母口径**：完成／强制集／饱和／在途／未开工五项的分母是 **journal 词条 {} 件**，不是全库正式词条 {total_formal} 件。差额 {untracked} 件无 journal 记录（全部为仅标题骨架，`rules/01` 约定未翻译条目为仅含 H1 的骨架）；骨架合计 {} 件（账内 {} ＋ 账外 {}），这些页已随 SUMMARY 上站但对读者为空。要把账外件计入进度，须先建任务（`sep task create`）。",
            passed.len(),
            skeleton.skeleton,
            skeleton.skeleton_onledger,
            skeleton.skeleton_offledger
        ),
        String::new(),
        format!(
            "> **强制集口径**：强制集完成 {mand_ok} 件中，{mand_backfill} 件的 s0/s2.4/global 是 2026-11-19 按现行判据重算所得（`specs/052` 回补批次，journal 事件 note 以 `backfill:` 标记，状态不迁移）。回补证明\"内容过现行判据\"，不证明\"该件已完成 s2.5 人审\"——读强制集完成数时须连同此行一起读。"
        ),
        String::new(),
        format!("## 节点通过数（journal 口径，共 {} 节点）", full.len()),
        String::new(),
        "|节点|通过数|".into(),
        "|---|---|".into(),
    ];
    for n in &full {
        lines.push(format!("|{n}|{}|", node_count.get(n).copied().unwrap_or(0)));
    }
    lines.extend([
        String::new(),
        "## 按首字母（正式词条 / 基线 / 任务 / 核心段完成）".into(),
        String::new(),
        "|字母|正式词条|已建基线|已建任务|核心段完成|".into(),
        "|---|---|---|---|---|".into(),
    ]);
    for ch in "abcdefghijklmnopqrstuvwxyz".chars() {
        let formal = summary.per_letter.get(&ch.to_string()).map_or(0, |v| v[0]);
        if formal == 0 {
            continue;
        }
        let base_n = baseline_slugs.iter().filter(|s| s.starts_with(ch)).count();
        let task_n = passed.keys().filter(|s| s.starts_with(ch)).count();
        let done_n = core_done_sorted.iter().filter(|s| s.starts_with(ch)).count();
        lines.push(format!(
            "|{}|{formal}|{base_n}|{task_n}|{done_n}|",
            ch.to_ascii_uppercase()
        ));
    }
    if !wip.is_empty() {
        lines.extend([
            String::new(),
            "## 在途词条（已开工未走完核心段）".into(),
            String::new(),
            "|slug|已过节点数|已过节点|".into(),
            "|---|---|---|".into(),
        ]);
        let mut wip_sorted = wip.clone();
        wip_sorted.sort();
        for s in wip_sorted {
            let d = &passed[s];
            let nodes: Vec<&str> = d.iter().map(String::as_str).collect();
            lines.push(format!("|{s}|{}|{}|", d.len(), nodes.join(" ")));
        }
    }
    if !blocked.is_empty() {
        lines.extend([
            String::new(),
            "## 阻塞任务（调度侧，journal 未迁移 blockers）".into(),
            String::new(),
            "|slug|阻塞原因|".into(),
            "|---|---|".into(),
        ]);
        let mut blocked_sorted = blocked.clone();
        blocked_sorted.sort_by_key(|t| t["slug"].as_str().unwrap_or("").to_string());
        for t in blocked_sorted {
            lines.push(format!(
                "|{}|{}|",
                t["slug"].as_str().unwrap_or(""),
                join_blockers(t).replace('|', "\\|")
            ));
        }
    }
    lines.push(String::new());

    let out_path = match out {
        Some(p) => {
            let pb = Path::new(p);
            if pb.is_absolute() {
                pb.to_path_buf()
            } else {
                root.join(pb)
            }
        }
        None => root.join("zh").join("PROGRESS.md"),
    };
    if let Err(e) = write_atomic(&out_path, &lines.join("\n")) {
        return Envelope::new("progress", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "E_WRITE",
            format!("{}: {e}", out_path.display()),
        )]);
    }
    let rel = out_path.strip_prefix(root).unwrap_or(&out_path);
    Envelope::new("progress", EXIT_OK).with_data(json!({
        "out": rel.to_string_lossy(),
        "formal": total_formal,
        "core_done": core_done_sorted.len(),
        "wip": wip.len(),
        "mandatory_ok": mand_ok,
        "saturate": saturate,
        "blocked": blocked.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-progress-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn unescape_removes_backslashes() {
        assert_eq!(unescape(r"a\*b\[c\]"), "a*b[c]");
        assert_eq!(unescape(r"a\nb"), r"a\nb");
    }

    #[test]
    fn summary_counts_formal_alias_placeholder() {
        let root = tmp("summary");
        std::fs::create_dir_all(root.join("zh")).unwrap();
        std::fs::write(
            root.join("zh").join("SUMMARY.md"),
            "## A\n* [A](a/x.md)\n* [旧](a/y.md) — see [A](a/x.md)\n* *集群\n",
        )
        .unwrap();
        let s = load_summary(&root).unwrap();
        assert_eq!(s.per_letter.get("a"), Some(&[1, 1, 1]));
        assert_eq!(s.total_alias, 1);
        assert_eq!(s.formal_paths, vec!["a/x.md"]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn skeleton_threshold_is_50_cjk() {
        let root = tmp("skeleton");
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        std::fs::write(root.join("zh").join("a").join("skel.md"), "# 标题\n短。").unwrap();
        std::fs::write(
            root.join("zh").join("a").join("body.md"),
            format!("# 标题\n{}\n", "汉".repeat(50)),
        )
        .unwrap();
        let s = count_skeletons(
            &root,
            &["a/skel.md".to_string(), "a/body.md".to_string()],
            &HashSet::new(),
        );
        assert_eq!(s.skeleton, 1);
        assert_eq!(s.body, 1);
        assert_eq!(s.skeleton_offledger, 1);
        std::fs::remove_dir_all(&root).ok();
    }

    fn write_naming(root: &Path) {
        std::fs::create_dir_all(root.join("rules")).unwrap();
        let naming = r#"{
  "nodes": [
    {"identifier": "tr-02", "name": "translate.draft", "aliases": ["draft"], "state": "tr-02_checked"},
    {"identifier": "tr-03", "name": "translate.accuracy", "aliases": ["s1"], "state": "tr-03_checked"},
    {"identifier": "tr-04", "name": "translate.fluency", "aliases": ["s2"], "state": "tr-04_checked"},
    {"identifier": "rv-09", "name": "review.style", "aliases": ["S3", "s3"], "state": "rv-09_checked"},
    {"identifier": "sg-01", "name": "signoff.verity", "aliases": ["R1", "r1"], "state": "sg-01_checked"},
    {"identifier": "sg-02", "name": "signoff.coherence", "aliases": ["R2", "r2"], "state": "sg-02_checked"},
    {"identifier": "sg-03", "name": "signoff.acceptance", "aliases": ["R3", "r3"], "state": "sg-03_checked"}
  ]
}"#;
        std::fs::write(root.join("rules").join("naming.json"), naming).unwrap();
    }

    fn write_ndjson(root: &Path, slug: &str, events: &[Value]) {
        let letter = slug
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "0".to_string());
        let dir = root.join("journal").join(letter);
        std::fs::create_dir_all(&dir).unwrap();
        let text: String = events.iter().map(|e| format!("{e}\n")).collect();
        std::fs::write(dir.join(format!("{slug}.ndjson")), text).unwrap();
    }

    #[test]
    fn journal_core_done_folds_pass_set() {
        let root = tmp("journal-core");
        write_naming(&root);
        write_ndjson(
            &root,
            "a-full",
            &[
                json!({"type": "lock", "sha256": "0".repeat(64)}),
                json!({"type": "pass", "node": "draft"}),
                json!({"type": "pass", "node": "s1"}),
                json!({"type": "pass", "node": "s2"}),
                json!({"type": "pass", "node": "S3"}),
                json!({"type": "pass", "node": "R1"}),
                json!({"type": "pass", "node": "R2"}),
                json!({"type": "pass", "node": "R3"}),
            ],
        );
        write_ndjson(
            &root,
            "b-part",
            &[
                json!({"type": "pass", "node": "draft"}),
                json!({"type": "pass", "node": "s1"}),
            ],
        );
        write_ndjson(
            &root,
            "c-idle",
            &[json!({"type": "import", "synthetic": true, "basis": "state:pending"})],
        );
        let (passed, node_count, _) = load_journal(&root).unwrap();
        let keys: Vec<&str> = passed.keys().map(String::as_str).collect();
        assert_eq!(keys, vec!["a-full", "b-part", "c-idle"]);
        let core: BTreeSet<String> = CORE.iter().map(|s| (*s).to_string()).collect();
        let core_done: Vec<&str> = passed
            .iter()
            .filter(|(_, d)| core.is_subset(d))
            .map(|(s, _)| s.as_str())
            .collect();
        assert_eq!(core_done, vec!["a-full"]);
        assert_eq!(node_count.get("tr-03"), Some(&2));
        assert_eq!(node_count.get("sg-03"), Some(&1));
        assert!(passed["c-idle"].is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn journal_empty_dir_returns_empty() {
        let root = tmp("journal-empty");
        write_naming(&root);
        std::fs::create_dir_all(root.join("journal")).unwrap();
        let (passed, node_count, backfilled) = load_journal(&root).unwrap();
        assert!(passed.is_empty());
        assert!(node_count.is_empty());
        assert!(backfilled.is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn journal_ignores_non_pass_events() {
        let root = tmp("journal-mixed");
        write_naming(&root);
        write_ndjson(
            &root,
            "x-mixed",
            &[
                json!({"type": "rework", "from_node": "s2.4"}),
                json!({"type": "pass", "node": "draft"}),
                json!({"type": "lock", "sha256": "1".repeat(64)}),
            ],
        );
        let (passed, _, _) = load_journal(&root).unwrap();
        let done: Vec<&str> = passed["x-mixed"].iter().map(String::as_str).collect();
        assert_eq!(done, vec!["tr-02"]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn backfill_marks_only_backfill_passes() {
        let root = tmp("backfill");
        write_naming(&root);
        write_ndjson(
            &root,
            "a-bf",
            &[json!({"type": "pass", "node": "s0", "note": "backfill:2026-11-19（现行判据重算）"})],
        );
        write_ndjson(
            &root,
            "b-plain",
            &[
                json!({"type": "pass", "node": "s0"}),
                json!({"type": "pass", "node": "s1", "note": "常规推进"}),
            ],
        );
        write_ndjson(
            &root,
            "c-fail",
            &[json!({"type": "fail", "node": "s0", "note": "backfill:2026-11-19", "reason": "x"})],
        );
        let (_, _, backfilled) = load_journal(&root).unwrap();
        assert_eq!(backfilled.into_iter().collect::<Vec<_>>(), vec!["a-bf".to_string()]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn backfill_missing_journal_dir_is_empty() {
        let root = tmp("backfill-missing");
        write_naming(&root);
        let (_, _, backfilled) = load_journal(&root).unwrap();
        assert!(backfilled.is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    fn skeleton_fixture(tag: &str) -> PathBuf {
        let root = tmp(tag);
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        let mut lines = vec![
            "# SUMMARY".to_string(),
            String::new(),
            "## a".to_string(),
            String::new(),
        ];
        let body = format!(
            "{}{}",
            "# 标题 Title (Author)\n\n",
            "哲学论证的内容段落，足够长以过阈值，".repeat(12)
        );
        let cases: [(&str, bool, &str); 5] = [
            ("a-inledger-skel", false, "linked"),
            ("a-offledger-skel", false, "linked"),
            ("a-with-body", true, "linked"),
            ("a-alias", true, "alias"),
            ("a-mother", true, "mother"),
        ];
        for (slug, has_body, kind) in cases {
            let text = if has_body {
                body.clone()
            } else {
                "# 标题 Title (Author)\n\n".to_string()
            };
            std::fs::write(root.join("zh").join("a").join(format!("{slug}.md")), text).unwrap();
            match kind {
                "linked" => lines.push(format!("* [标题 Title (Author)](a/{slug}.md)")),
                "alias" => lines.push("* \\*标题——见别处 (X — see Y)".to_string()),
                _ => lines.push("* \\*分类名".to_string()),
            }
        }
        std::fs::write(root.join("zh").join("SUMMARY.md"), format!("{}\n", lines.join("\n"))).unwrap();
        root
    }

    fn skeleton_stats(root: &Path, journal_slugs: HashSet<String>) -> (usize, Skeleton) {
        let summary = load_summary(root).unwrap();
        let formal = summary.formal_paths.len();
        let s = count_skeletons(root, &summary.formal_paths, &journal_slugs);
        (formal, s)
    }

    #[test]
    fn skeleton_counts_only_linked_nonalias() {
        let root = skeleton_fixture("skel-formal");
        let (formal, _) = skeleton_stats(&root, HashSet::new());
        assert_eq!(formal, 3);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn skeleton_and_body_split() {
        let root = skeleton_fixture("skel-split");
        let (_, s) = skeleton_stats(&root, HashSet::new());
        assert_eq!(s.skeleton, 2);
        assert_eq!(s.body, 1);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn skeleton_onledger_offledger_split() {
        let root = skeleton_fixture("skel-ledger");
        let slugs: HashSet<String> = ["a-inledger-skel".to_string()].into_iter().collect();
        let (_, s) = skeleton_stats(&root, slugs);
        assert_eq!(s.skeleton_onledger, 1);
        assert_eq!(s.skeleton_offledger, 1);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn skeleton_identity_sum() {
        let root = skeleton_fixture("skel-identity");
        let (formal, s) = skeleton_stats(&root, HashSet::new());
        assert_eq!(s.skeleton, s.skeleton_onledger + s.skeleton_offledger);
        assert_eq!(formal, s.skeleton + s.body);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn progress_fixture(tag: &str) -> PathBuf {
        let root = tmp(tag);
        std::fs::create_dir_all(root.join("zh").join("a")).unwrap();
        std::fs::write(root.join("zh").join("SUMMARY.md"), "## a\n\n* [标题](a/x.md)\n").unwrap();
        std::fs::write(root.join("zh").join("a").join("x.md"), "# 标题\n\n短。\n").unwrap();
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(
            root.join("baseline").join("entries.json"),
            r#"{"entries":[{"slug":"a-x"}]}"#,
        )
        .unwrap();
        std::fs::create_dir_all(root.join("rules")).unwrap();
        std::fs::write(
            root.join("rules").join("pipeline.json"),
            r#"{"nodes":[{"id":"tr-02"}],"mandatory_minimum":{"nodes":["tr-02"]}}"#,
        )
        .unwrap();
        write_naming(&root);
        std::fs::create_dir_all(root.join("tasks")).unwrap();
        root
    }

    /// D-21：基线事实源缺失/损坏不得静默按 0 生成报告并退出 0。
    #[test]
    fn baseline_missing_or_corrupt_is_data_error() {
        let root = progress_fixture("baseline-corrupt");
        let baseline = root.join("baseline").join("entries.json");
        std::fs::remove_file(&baseline).unwrap();
        let env = run(&root, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_BASELINE"), "{:?}", env.errors);
        std::fs::write(&baseline, "{broken").unwrap();
        let env = run(&root, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_BASELINE"), "{:?}", env.errors);
        assert!(!root.join("zh").join("PROGRESS.md").exists(), "失败时不得写出进度报告");
        std::fs::write(&baseline, r#"{"entries":[{"slug":"a-x"}]}"#).unwrap();
        let env = run(&root, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// D-21：journal 非法 JSON 行或不可读文件必须显式报错，不得整件静默丢弃。
    #[test]
    fn journal_malformed_line_and_unreadable_file_are_errors() {
        let root = tmp("journal-errors");
        write_naming(&root);
        write_ndjson(&root, "a-badjson", &[json!({"type":"pass","node":"draft"})]);
        let bad = root.join("journal").join("a").join("a-badjson.ndjson");
        std::fs::write(&bad, "{\"type\":\"pass\",\"node\":\"draft\"}\nnot-json\n").unwrap();
        let err = load_journal(&root).unwrap_err();
        assert!(err.contains("非法 JSON"), "{err}");
        std::fs::remove_file(&bad).unwrap();
        let unreadable = root.join("journal").join("a").join("b-unreadable.ndjson");
        std::fs::write(&unreadable, b"\xff\xfe\x00").unwrap();
        let err = load_journal(&root).unwrap_err();
        assert!(err.contains("b-unreadable"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// D-32：PROGRESS.md 写回须经同目录临时文件＋rename，成功不残留临时文件。
    #[test]
    fn write_is_atomic_and_leaves_no_tmp() {
        let root = progress_fixture("write-atomic");
        let out = root.join("zh").join("PROGRESS.md");
        std::fs::write(&out, "old-report").unwrap();
        let link = root.join("zh").join("PROGRESS.link.md");
        std::fs::hard_link(&out, &link).unwrap();
        let env = run(&root, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(text.starts_with("# 项目进度"), "{text}");
        assert_eq!(
            std::fs::read_to_string(&link).unwrap(),
            "old-report",
            "原子替换不得原地改旧 inode"
        );
        let leftovers: Vec<String> = std::fs::read_dir(root.join("zh"))
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "不得残留临时文件：{leftovers:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// D-32：--out 指向尚不存在的父目录时须显式创建并写出；写入失败报 E_WRITE。
    #[test]
    fn out_creates_missing_parent_dirs_and_reports_write_failure() {
        let root = progress_fixture("out-parent");
        let env = run(&root, Some("reports/nested/PROGRESS.md"));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let out = root.join("reports").join("nested").join("PROGRESS.md");
        assert!(out.is_file());
        assert!(std::fs::read_to_string(&out).unwrap().starts_with("# 项目进度"));
        std::fs::write(root.join("blocked"), "not a dir").unwrap();
        let env = run(&root, Some("blocked/PROGRESS.md"));
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        let _ = std::fs::remove_dir_all(&root);
    }
}
