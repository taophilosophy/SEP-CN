//! 机检稳定误报词表（073-C2／064 G31）。
//!
//! logic／register／measure／punct 四器共用一份版本化清单；命中即抑制该条诊断，
//! 并在报告 `false_positive_list` 里带 version／updated／suppressed，供 rv 记录引用。
//! 词表变更须改 `updated` 并在条目上留 `date`／`reason`，不得只写“已知误报”散记。

use regex::Regex;
use serde_json::{Value, json};
use std::path::Path;

pub const LIST_REL: &str = "tools/data/inspection-false-positives.json";

struct Entry {
    detector: String,
    rule: String,
    scope: String,
    pattern: Regex,
    reason: String,
    date: String,
}

pub struct List {
    pub version: u64,
    pub updated: String,
    pub path: String,
    entries: Vec<Entry>,
    pub errors: Vec<String>,
}

impl List {
    /// 读词表；文件缺失或条目坏正则不阻断检查，记入 errors 并在报告里显式列出。
    pub fn load(root: &Path) -> Self {
        let path = root.join(LIST_REL);
        let mut list = Self {
            version: 0,
            updated: String::new(),
            path: LIST_REL.to_string(),
            entries: Vec::new(),
            errors: Vec::new(),
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            list.errors.push(format!("词表缺失：{LIST_REL}（本次不抑制）"));
            return list;
        };
        let Ok(v) = serde_json::from_str::<Value>(&text) else {
            list.errors.push(format!("词表非合法 JSON：{LIST_REL}（本次不抑制）"));
            return list;
        };
        list.version = v.get("version").and_then(Value::as_u64).unwrap_or(0);
        list.updated = v.get("updated").and_then(Value::as_str).unwrap_or("").to_string();
        let Some(entries) = v.get("entries").and_then(Value::as_array) else {
            list.errors.push("词表缺 entries 数组".to_string());
            return list;
        };
        for (i, e) in entries.iter().enumerate() {
            let detector = e.get("detector").and_then(Value::as_str).unwrap_or("");
            let rule = e.get("rule").and_then(Value::as_str).unwrap_or("");
            let scope = e.get("scope").and_then(Value::as_str).unwrap_or("detail");
            let pattern = e.get("pattern").and_then(Value::as_str).unwrap_or("");
            if detector.is_empty() || rule.is_empty() || pattern.is_empty() {
                list.errors.push(format!("条目 {i} 缺 detector／rule／pattern"));
                continue;
            }
            if !matches!(scope, "detail" | "line" | "any") {
                list.errors.push(format!("条目 {i} scope 非法：{scope}"));
                continue;
            }
            match Regex::new(pattern) {
                Ok(re) => list.entries.push(Entry {
                    detector: detector.to_string(),
                    rule: rule.to_string(),
                    scope: scope.to_string(),
                    pattern: re,
                    reason: e.get("reason").and_then(Value::as_str).unwrap_or("").to_string(),
                    date: e.get("date").and_then(Value::as_str).unwrap_or("").to_string(),
                }),
                Err(err) => list.errors.push(format!("条目 {i} 正则非法：{err}")),
            }
        }
        list
    }

    /// 该诊断是否命中词表。`rule` 支持 `*` 通配；`detail` 为诊断文本，`line` 为源行全文。
    pub fn suppress(&self, detector: &str, rule: &str, detail: &str, line: &str) -> bool {
        self.entries.iter().any(|e| {
            (e.detector == detector || e.detector == "*")
                && (e.rule == rule || e.rule == "*")
                && match e.scope.as_str() {
                    "line" => e.pattern.is_match(line),
                    "any" => e.pattern.is_match(detail) || e.pattern.is_match(line),
                    _ => e.pattern.is_match(detail),
                }
        })
    }

    /// 报告用摘要；rv 记录引用 version 即可对齐同一清单（rules 带逐条依据便于追溯）。
    pub fn summary(&self, suppressed: usize) -> Value {
        let rules: Vec<Value> = self
            .entries
            .iter()
            .map(|e| {
                json!({
                    "detector": e.detector,
                    "rule": e.rule,
                    "scope": e.scope,
                    "date": e.date,
                    "reason": e.reason,
                })
            })
            .collect();
        json!({
            "version": self.version,
            "updated": self.updated,
            "path": self.path,
            "entries": self.entries.len(),
            "rules": rules,
            "suppressed": suppressed,
            "errors": self.errors,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn root_with(entries: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("sep-fp-{}-{}", std::process::id(), rand_suffix()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tools/data")).expect("dir");
        fs::write(
            root.join(LIST_REL),
            format!("{{\"version\": 7, \"updated\": \"2026-12-05\", \"entries\": [{entries}]}}"),
        )
        .expect("write");
        root
    }

    fn rand_suffix() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    }

    #[test]
    fn loads_and_suppresses_by_detector_rule_and_detail() {
        let root = root_with(
            r#"{"detector":"punct","rule":"P-13","scope":"detail","pattern":"^页码","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert_eq!(list.version, 7);
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        assert!(list.suppress("punct", "P-13", "页码 en dash", ""));
        assert!(!list.suppress("punct", "P-11", "页码 en dash", ""));
        assert!(!list.suppress("measure", "P-13", "页码 en dash", ""));
    }

    #[test]
    fn line_scope_uses_source_line() {
        let root = root_with(
            r#"{"detector":"measure","rule":"M-6","scope":"line","pattern":"公元前","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert!(list.suppress("measure", "M-6", "数值范围连接号混用", "公元前 500—400 年"));
        assert!(!list.suppress("measure", "M-6", "数值范围连接号混用", "温度 10—20 °C"));
    }

    #[test]
    fn missing_list_is_explicit_and_does_not_suppress() {
        let root = std::env::temp_dir().join(format!("sep-fp-missing-{}", std::process::id()));
        let list = List::load(&root);
        assert_eq!(list.version, 0);
        assert!(!list.errors.is_empty());
        assert!(!list.suppress("logic", "L-3/4/5/6", "each", ""));
    }
}
