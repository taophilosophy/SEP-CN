//! 机检稳定误报词表（073-C2／064 G31）。
//!
//! logic／register／measure／punct 四器共用一份版本化清单；命中即抑制该条诊断，
//! 并在报告 `false_positive_list` 里带 version／updated／suppressed，供 rv 记录引用。
//! 词表变更须改 `updated` 并在条目上留 `date`／`reason`，不得只写“已知误报”散记。

use crate::Diagnostic;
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
    /// 读词表；文件缺失、非法条目、缺 reason／date 或坏正则均记入 errors 并在报告里显式列出；四器据此判红。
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
            let reason = e.get("reason").and_then(Value::as_str).unwrap_or("");
            let date = e.get("date").and_then(Value::as_str).unwrap_or("");
            let missing = match (reason.trim().is_empty(), date.trim().is_empty()) {
                (true, true) => "reason／date",
                (true, false) => "reason",
                (false, true) => "date",
                _ => "",
            };
            if !missing.is_empty() {
                list.errors.push(format!("条目 {i} 缺 {missing}"));
                continue;
            }
            match Regex::new(pattern) {
                Ok(re) => list.entries.push(Entry {
                    detector: detector.to_string(),
                    rule: rule.to_string(),
                    scope: scope.to_string(),
                    pattern: re,
                    reason: reason.to_string(),
                    date: date.to_string(),
                }),
                Err(err) => list.errors.push(format!("条目 {i} 正则非法：{err}")),
            }
        }
        list
    }

    /// 该诊断是否命中词表。`detector`／`rule` 支持 `*` 通配；`detail` 为诊断文本，`line` 为源行全文。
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

    /// 词表加载错误转成信封错误诊断；非空时四器须判红并透出 errors。
    pub fn error_diagnostics(&self) -> Vec<Diagnostic> {
        self.errors
            .iter()
            .map(|e| Diagnostic::error("E_FALSE_POSITIVES", e.clone()))
            .collect()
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
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("sep-fp-{}-{}-{}", std::process::id(), seq, rand_suffix()));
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
    fn wildcards_match_detector_and_rule() {
        let root = root_with(
            r#"{"detector":"*","rule":"P-13","scope":"detail","pattern":"页码","reason":"r","date":"2026-12-05"},
               {"detector":"punct","rule":"*","scope":"detail","pattern":"孤引号","reason":"r","date":"2026-12-05"},
               {"detector":"*","rule":"*","scope":"detail","pattern":"双通配","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        assert!(list.suppress("logic", "P-13", "页码 en dash", ""));
        assert!(!list.suppress("logic", "P-11", "页码 en dash", ""));
        assert!(list.suppress("punct", "P-11", "孤引号", ""));
        assert!(!list.suppress("measure", "P-11", "孤引号", ""));
        assert!(list.suppress("measure", "M-2", "双通配", ""));
        assert!(!list.suppress("logic", "L-1", "其他", ""));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn any_scope_matches_detail_or_line() {
        let root = root_with(
            r#"{"detector":"logic","rule":"L-1","scope":"any","pattern":"命中","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        assert!(list.suppress("logic", "L-1", "detail 命中", ""));
        assert!(list.suppress("logic", "L-1", "", "line 也命中"));
        assert!(list.suppress("logic", "L-1", "detail 命中", "line 也命中"));
        assert!(!list.suppress("logic", "L-1", "detail 无", "line 无"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn detail_and_line_scopes_are_exclusive() {
        let root = root_with(
            r#"{"detector":"punct","rule":"P-13","scope":"detail","pattern":"^页码","reason":"r","date":"2026-12-05"},
               {"detector":"measure","rule":"M-6","scope":"line","pattern":"公元前","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert!(list.errors.is_empty(), "{:?}", list.errors);
        assert!(list.suppress("punct", "P-13", "页码 en dash", "公元前 500—400 年"));
        assert!(!list.suppress("punct", "P-13", "en dash", "页码 12–34"));
        assert!(list.suppress("measure", "M-6", "数值范围", "公元前 500—400 年"));
        assert!(!list.suppress("measure", "M-6", "公元前 detail", "温度 10—20 °C"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn bad_regex_is_recorded_and_entry_skipped() {
        let root = root_with(
            r#"{"detector":"punct","rule":"P-13","scope":"detail","pattern":"[","reason":"r","date":"2026-12-05"},
               {"detector":"punct","rule":"P-11","scope":"detail","pattern":"省略","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert_eq!(list.entries.len(), 1, "{:?}", list.errors);
        assert_eq!(list.version, 7);
        assert!(list.errors.iter().any(|e| e.contains("正则非法")), "{:?}", list.errors);
        assert!(!list.suppress("punct", "P-13", "[", ""));
        assert!(list.suppress("punct", "P-11", "省略号", ""));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_scope_is_recorded_and_entry_skipped() {
        let root = root_with(
            r#"{"detector":"logic","rule":"L-1","scope":"sentence","pattern":"a","reason":"r","date":"2026-12-05"}"#,
        );
        let list = List::load(&root);
        assert_eq!(list.entries.len(), 0, "{:?}", list.errors);
        assert!(
            list.errors.iter().any(|e| e.contains("scope 非法")),
            "{:?}",
            list.errors
        );
        assert!(!list.suppress("logic", "L-1", "a", "a"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_reason_or_date_is_rejected() {
        let root = root_with(
            r#"{"detector":"logic","rule":"L-1","scope":"detail","pattern":"a","date":"2026-12-05"},
               {"detector":"logic","rule":"L-2","scope":"detail","pattern":"b","reason":"r"},
               {"detector":"logic","rule":"L-3","scope":"detail","pattern":"c","reason":"","date":""}"#,
        );
        let list = List::load(&root);
        assert_eq!(list.entries.len(), 0, "{:?}", list.errors);
        assert_eq!(list.errors.len(), 3, "{:?}", list.errors);
        assert!(
            list.errors[0].contains("条目 0") && list.errors[0].contains("reason"),
            "{:?}",
            list.errors
        );
        assert!(
            list.errors[1].contains("条目 1") && list.errors[1].contains("date"),
            "{:?}",
            list.errors
        );
        assert!(
            list.errors[2].contains("条目 2") && list.errors[2].contains("reason／date"),
            "{:?}",
            list.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_list_is_explicit_and_does_not_suppress() {
        let root = std::env::temp_dir().join(format!("sep-fp-missing-{}", std::process::id()));
        let list = List::load(&root);
        assert_eq!(list.version, 0);
        assert!(list.errors.iter().any(|e| e.contains("词表缺失")), "{:?}", list.errors);
        assert_eq!(list.error_diagnostics().len(), list.errors.len());
        assert!(!list.suppress("logic", "L-3/4/5/6", "each", ""));
    }
}
