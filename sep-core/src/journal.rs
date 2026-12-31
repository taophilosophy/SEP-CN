//! journal 事件原语（自 `tools/journal_lib.py` 迁移，ADR-0068 W3）。
//!
//! 职责单一：事件读写与 step→event 映射；状态机逻辑由 `task` 模块承担。
//! 只追加写入，写后读回校验。

use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

/// `rules/naming.json` 的只读索引（ADR-0080 三层标识）。
pub struct Registry {
    pub by_alias: HashMap<String, String>,
    pub node_to_state: HashMap<String, String>,
    pub state_aliases: HashMap<String, String>,
}

impl Registry {
    pub fn load(root: &Path) -> Result<Self, String> {
        let p = root.join("rules").join("naming.json");
        let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        let reg: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
        let mut by_alias = HashMap::new();
        let mut node_to_state = HashMap::new();
        for n in reg["nodes"].as_array().into_iter().flatten() {
            let Some(id) = n["identifier"].as_str() else {
                continue;
            };
            by_alias.insert(id.to_string(), id.to_string());
            if let Some(name) = n["name"].as_str() {
                by_alias.insert(name.to_string(), id.to_string());
            }
            for a in n["aliases"].as_array().into_iter().flatten() {
                if let Some(a) = a.as_str() {
                    by_alias.insert(a.to_string(), id.to_string());
                }
            }
            if let Some(st) = n["state"].as_str() {
                node_to_state.insert(id.to_string(), st.to_string());
            }
        }
        let state_aliases = reg["state_aliases"]
            .as_object()
            .map(|m| {
                m.iter()
                    .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            by_alias,
            node_to_state,
            state_aliases,
        })
    }

    pub fn try_identifier(&self, value: &str) -> Option<String> {
        self.by_alias.get(value).cloned()
    }

    pub fn normalize_state(&self, state: &str) -> String {
        self.state_aliases
            .get(state)
            .cloned()
            .unwrap_or_else(|| state.to_string())
    }

    pub fn node_of_state(&self, state: &str) -> Option<String> {
        let st = self.normalize_state(state);
        self.node_to_state
            .iter()
            .find(|(_, v)| **v == st)
            .map(|(k, _)| k.clone())
    }
}

pub fn journal_path(root: &Path, slug: &str) -> PathBuf {
    // 非法 slug 不得参与路径拼接（防 ../ 穿越）；入口 read_events／append_event 另硬拒绝。
    if !crate::slug::is_valid(slug) {
        return root.join("journal").join(".invalid");
    }
    let letter = slug
        .chars()
        .next()
        .filter(|c| c.is_alphanumeric())
        .map_or_else(|| "0".to_string(), |c| c.to_string());
    root.join("journal").join(letter).join(format!("{slug}.ndjson"))
}

fn safe_journal_path(root: &Path, slug: &str) -> Result<PathBuf, String> {
    if !crate::slug::is_valid(slug) {
        return Err(format!("非法 slug：{slug:?}（须非空且仅含 ASCII 字母数字、-、_）"));
    }
    Ok(journal_path(root, slug))
}

/// 读文件为文本；NotFound 视为空日志，其余读取失败显式返回错误。
fn read_journal_text(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// 逐行解析事件；坏行带行号报错，不静默跳过。
fn parse_events(path: &Path, text: &str) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("{}: 第 {} 行非法 JSON: {e}", path.display(), idx + 1))?;
        out.push(v);
    }
    Ok(out)
}

/// 读一个条目的全部事件（无文件返回空列表；坏行报错）。
pub fn read_events(root: &Path, slug: &str) -> Result<Vec<Value>, String> {
    let path = safe_journal_path(root, slug)?;
    let text = read_journal_text(&path)?;
    parse_events(&path, &text)
}

/// 只追加一个事件（seq 自动递增；写后全量读回校验）。
pub fn append_event(root: &Path, slug: &str, mut event: Value) -> Result<Value, String> {
    let path = safe_journal_path(root, slug)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // 跨进程文件锁包住“读—算—追加—读回校验”，防止并发 seq 重复/读回误报（090 A18）。
    f.lock().map_err(|e| format!("{}: 加锁失败: {e}", path.display()))?;
    let mut existing = String::new();
    f.read_to_string(&mut existing)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !existing.is_empty() && !existing.ends_with('\n') {
        return Err(format!("{}: 既有日志末行缺换行，拒绝追加", path.display()));
    }
    let parsed = parse_events(&path, &existing)?;
    let mut max_seq = 0u64;
    for (idx, v) in parsed.iter().enumerate() {
        let Some(seq) = v.get("seq").and_then(Value::as_u64) else {
            return Err(format!("{}: 第 {} 条事件缺合法 seq", path.display(), idx + 1));
        };
        max_seq = max_seq.max(seq);
    }
    if event.get("seq").is_none() {
        event["seq"] = json!(max_seq + 1);
    }
    let line = serde_json::to_string(&event).map_err(|e| e.to_string())? + "\n";
    f.seek(SeekFrom::End(0))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(line.as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.seek(SeekFrom::Start(0))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut after = String::new();
    f.read_to_string(&mut after)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if after != format!("{existing}{line}") {
        return Err(format!("{}: 追加后读回校验失败", path.display()));
    }
    Ok(event)
}

/// task_ops 的 step 名 → journal 事件；非节点动作返回 None。
pub fn step_to_event(
    reg: &Registry,
    step: &str,
    evidence: &str,
    at: &str,
    actor: &str,
    attempt: &str,
) -> Option<Value> {
    if let Some(node) = reg.try_identifier(step) {
        return Some(json!({
            "type": "pass",
            "node": node,
            "gate": [],
            "at": at,
            "actor": actor,
            "attempt": attempt,
        }));
    }
    if step == "revert-state" {
        let to = regex::Regex::new(r"回退到\s*([A-Za-z0-9._\-]+)")
            .ok()
            .and_then(|re| {
                re.captures(evidence)
                    .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
            })
            .and_then(|s| reg.node_of_state(&s));
        return Some(json!({
            "type": "rework",
            "from_node": to,
            "reason": truncate_chars(evidence, 200),
            "at": at,
            "actor": actor,
            "attempt": attempt,
        }));
    }
    if step == "reopen" || step.starts_with("rework") {
        return Some(json!({
            "type": "rework",
            "from_node": Value::Null,
            "reason": truncate_chars(evidence, 200),
            "at": at,
            "actor": actor,
            "attempt": attempt,
        }));
    }
    None
}

fn truncate_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-journal-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("rules")).unwrap();
        let naming = json!({
            "nodes": [
                {"identifier": "tr-02", "name": "translate.draft", "aliases": ["P2"], "state": "tr-02_checked"}
            ],
            "state_aliases": {"old_state": "tr-02_checked"}
        });
        std::fs::write(
            root.join("rules").join("naming.json"),
            serde_json::to_string(&naming).unwrap(),
        )
        .unwrap();
        root
    }

    #[test]
    fn append_sets_seq_and_preserves_previous_lines() {
        let root = setup("append");
        let e1 = append_event(&root, "a", json!({"type": "pass", "node": "tr-02"})).unwrap();
        assert_eq!(e1["seq"], 1);
        let first = std::fs::read_to_string(journal_path(&root, "a")).unwrap();
        let e2 = append_event(&root, "a", json!({"type": "rework"})).unwrap();
        assert_eq!(e2["seq"], 2);
        let after = std::fs::read_to_string(journal_path(&root, "a")).unwrap();
        assert!(after.starts_with(&first));
        assert_eq!(after.lines().count(), 2);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn read_events_roundtrip() {
        let root = setup("read");
        append_event(&root, "a", json!({"type": "pass", "node": "tr-02"})).unwrap();
        append_event(&root, "a", json!({"type": "rework"})).unwrap();
        let ev = read_events(&root, "a").unwrap();
        assert_eq!(ev.len(), 2);
        assert_eq!(ev[0]["node"], "tr-02");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn step_to_event_maps_pass_rework_and_skips_others() {
        let root = setup("step");
        let reg = Registry::load(&root).unwrap();
        let pass = step_to_event(&reg, "P2", "", "t", "actor", "main").unwrap();
        assert_eq!(pass["type"], "pass");
        assert_eq!(pass["node"], "tr-02");
        let reopen = step_to_event(&reg, "reopen", "", "t", "actor", "main").unwrap();
        assert_eq!(reopen["type"], "rework");
        assert!(reopen["from_node"].is_null());
        assert!(step_to_event(&reg, "clear", "", "t", "actor", "main").is_none());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn revert_state_maps_old_state_to_identifier() {
        let root = setup("revert");
        let reg = Registry::load(&root).unwrap();
        let ev = step_to_event(&reg, "revert-state", "回退到 old_state 重做", "t", "actor", "main").unwrap();
        assert_eq!(ev["type"], "rework");
        assert_eq!(ev["from_node"], "tr-02");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn normalize_state_uses_alias() {
        let root = setup("norm");
        let reg = Registry::load(&root).unwrap();
        assert_eq!(reg.normalize_state("old_state"), "tr-02_checked");
        assert_eq!(reg.normalize_state("pending"), "pending");
        assert_eq!(reg.node_of_state("old_state").as_deref(), Some("tr-02"));
        std::fs::remove_dir_all(&root).ok();
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
    }

    fn repo_naming() -> Value {
        let text = std::fs::read_to_string(repo_root().join("rules/naming.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn repo_registry_counts_and_state_derivation() {
        let reg = repo_naming();
        let nodes = reg["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), 22);
        let count_prefix = |p: &str| {
            nodes
                .iter()
                .filter(|n| n["identifier"].as_str().unwrap_or("").starts_with(p))
                .count()
        };
        assert_eq!(count_prefix("ex-"), 5);
        assert_eq!(count_prefix("tr-"), 5);
        assert_eq!(count_prefix("rv-"), 9);
        assert_eq!(count_prefix("sg-"), 3);
        for n in nodes {
            if let Some(st) = n["state"].as_str() {
                let id = n["identifier"].as_str().unwrap();
                assert_eq!(st, format!("{id}_checked"));
            }
        }
        let rv03 = nodes.iter().find(|n| n["identifier"] == "rv-03").unwrap();
        assert_eq!(rv03["name"], "review.cite");
    }

    #[test]
    fn historical_aliases_resolve_to_identifiers() {
        let r = Registry::load(&repo_root()).unwrap();
        let cases = [
            ("P1", "ex-01"),
            ("s0", "ex-04"),
            ("draft", "tr-02"),
            ("s2.4", "rv-01"),
            ("s24", "rv-01"),
            ("global", "rv-02"),
            ("s25", "rv-02"),
            ("audit", "rv-02"),
            ("q1", "rv-03"),
            ("q6", "rv-08"),
            ("S3", "rv-09"),
            ("s3", "rv-09"),
            ("R1", "sg-01"),
            ("r3", "sg-03"),
        ];
        for (old, new) in cases {
            assert_eq!(r.try_identifier(old).as_deref(), Some(new), "{old}");
        }
        assert_eq!(r.try_identifier("rv-03").as_deref(), Some("rv-03"));
        assert_eq!(r.try_identifier("review.cite").as_deref(), Some("rv-03"));
        assert_eq!(r.try_identifier("no-such-node"), None);
    }

    #[test]
    fn state_aliases_cover_legacy_states() {
        let r = Registry::load(&repo_root()).unwrap();
        for st in [
            "drafted",
            "s0_source_checked",
            "s1_checked",
            "s2_checked",
            "s2.4_termchecked",
            "s2.5_checked",
            "q1_cite_checked",
            "q6_punct_checked",
            "s3_checked",
            "r1_reviewed",
            "r3_reviewed",
        ] {
            assert!(r.normalize_state(st).ends_with("_checked"), "{st}");
        }
        assert_eq!(r.normalize_state("pending"), "pending");
    }

    #[test]
    fn every_step_spelling_has_identifier_and_state() {
        let r = Registry::load(&repo_root()).unwrap();
        for spelling in ["s0", "rv-04", "review.punctuation", "R3", "q1"] {
            let id = r
                .try_identifier(spelling)
                .unwrap_or_else(|| panic!("{spelling} 应可解析"));
            assert!(r.node_to_state.contains_key(&id), "{spelling} → {id} 无状态");
        }
    }

    #[test]
    fn journal_entries_reject_path_traversal_slugs() {
        let root = setup("traversal");
        for bad in ["../../../x", "a/../../x", "../evil", "a/b", "..", "a.b"] {
            assert!(read_events(&root, bad).is_err(), "{bad:?} 应被 read_events 拒绝");
            assert!(
                append_event(&root, bad, json!({"type": "pass"})).is_err(),
                "{bad:?} 应被 append_event 拒绝"
            );
            let p = journal_path(&root, bad);
            assert!(
                p.starts_with(root.join("journal")),
                "{bad:?} 的路径不得越出 journal/：{}",
                p.display()
            );
        }
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn append_event_rejects_corrupt_history_without_appending() {
        let root = setup("corrupt");
        let path = journal_path(&root, "a");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bad = "not-json\n";
        std::fs::write(&path, bad).unwrap();
        let err = append_event(&root, "a", json!({"type": "pass"})).expect_err("坏行须报错");
        assert!(err.contains("第 1 行非法 JSON"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), bad, "坏日志不得被追加改写");

        // 合法 JSON 但缺 seq：同样不得把新事件重置为 1。
        let missing_seq = "{\"type\":\"lock\"}\n";
        std::fs::write(&path, missing_seq).unwrap();
        let err = append_event(&root, "a", json!({"type": "pass"})).expect_err("缺 seq 须报错");
        assert!(err.contains("seq"), "{err}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), missing_seq);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn append_event_rejects_unreadable_history_instead_of_treating_as_empty() {
        let root = setup("non-utf8");
        let path = journal_path(&root, "a");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let bytes = [0xffu8, 0xfe, 0x00];
        std::fs::write(&path, bytes).unwrap();
        let err = append_event(&root, "a", json!({"type": "pass"})).expect_err("不可读历史须报错");
        assert!(err.contains("a.ndjson"), "{err}");
        assert_eq!(std::fs::read(&path).unwrap(), bytes.to_vec(), "读失败不得追加改写历史");
        std::fs::remove_dir_all(&root).ok();
    }
}
