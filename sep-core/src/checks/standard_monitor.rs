//! 标准状态监测表校验（自 `tools/check_standard_monitor.py` 迁移，064 T176／EP-01）。

use crate::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;

const REQUIRED: [&str; 9] = [
    "id", "std", "current", "watch", "trigger", "action", "owner", "evidence", "checked",
];

/// 按 JSON 类型判空：null、空串、空数组、空对象均视为缺值；
/// 布尔与数字（含 0）是显式值，不算缺。
fn is_blank(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        Value::Bool(_) | Value::Number(_) => false,
    }
}

fn validate(data: &Value) -> Vec<String> {
    let mut issues = Vec::new();
    if data.get("schema").and_then(|v| v.as_str()) != Some("sep-cn-standard-monitor/1") {
        issues.push("schema 非 sep-cn-standard-monitor/1".to_string());
    }
    let items = data
        .get("items")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if items.is_empty() {
        issues.push("items 为空".to_string());
    }
    let mut ids = HashSet::new();
    for item in &items {
        let iid = item.get("id").and_then(|v| v.as_str()).unwrap_or("?");
        for key in REQUIRED {
            let present = item.get(key).is_some_and(|v| !is_blank(v));
            if !present {
                issues.push(format!("{iid} 缺 {key}"));
            }
        }
        if !ids.insert(iid.to_string()) {
            issues.push(format!("id 重复：{iid}"));
        }
        let evidence = item.get("evidence").and_then(|v| v.as_str()).unwrap_or("");
        if !evidence.is_empty() && !evidence.starts_with("http") {
            issues.push(format!("{iid} evidence 非 URL"));
        }
    }
    issues
}

pub fn run(root: &Path) -> Envelope {
    let path = root.join("rules").join("standard-monitor.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(v) => v,
        Err(_) => {
            return Envelope::new("check.standard-monitor", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_INPUT",
                "输入缺失：rules/standard-monitor.json",
            )]);
        }
    };
    let data: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.standard-monitor", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_JSON",
                format!("rules/standard-monitor.json 非法 JSON：{err}"),
            )]);
        }
    };
    let issues = validate(&data);
    let code = if issues.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.standard-monitor", code).with_data(json!({
        "ok": issues.is_empty(),
        "issues": issues,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str) -> Value {
        json!({
            "id": id,
            "std": "ISO 1",
            "current": "现行",
            "watch": "w",
            "trigger": "t",
            "action": "a",
            "owner": "o",
            "evidence": "https://example.com",
            "checked": "2026-12-03"
        })
    }

    #[test]
    fn valid_items_pass() {
        let data = json!({"schema": "sep-cn-standard-monitor/1", "items": [item("S1")]});
        assert!(validate(&data).is_empty());
    }

    #[test]
    fn missing_field_is_issue() {
        let mut it = item("S1");
        it.as_object_mut().unwrap().remove("owner");
        let data = json!({"schema": "sep-cn-standard-monitor/1", "items": [it]});
        assert!(validate(&data).iter().any(|s| s.contains("缺 owner")));
    }

    #[test]
    fn duplicate_id_is_issue() {
        let data = json!({"schema": "sep-cn-standard-monitor/1", "items": [item("S1"), item("S1")]});
        assert!(validate(&data).iter().any(|s| s.contains("id 重复")));
    }

    #[test]
    fn non_url_evidence_is_issue() {
        let mut it = item("S1");
        it["evidence"] = json!("not-url");
        let data = json!({"schema": "sep-cn-standard-monitor/1", "items": [it]});
        assert!(validate(&data).iter().any(|s| s.contains("evidence 非 URL")));
    }

    #[test]
    fn empty_items_is_issue() {
        let data = json!({"schema": "sep-cn-standard-monitor/1", "items": []});
        assert!(validate(&data).iter().any(|s| s == "items 为空"));
    }

    #[test]
    fn null_and_empty_containers_count_as_missing() {
        for (key, val) in [
            ("owner", json!(null)),
            ("watch", json!([])),
            ("trigger", json!({})),
            ("std", json!("  ")),
        ] {
            let mut it = item("S1");
            it.as_object_mut().expect("obj").insert(key.to_string(), val);
            let data = json!({"schema": "sep-cn-standard-monitor/1", "items": [it]});
            let issues = validate(&data);
            assert!(
                issues.iter().any(|s| s.contains(&format!("缺 {key}"))),
                "{key} 应判缺值：{issues:?}"
            );
        }
        // 显式数字 0 与布尔是有效值
        let mut it = item("S1");
        it["checked"] = json!(0);
        it["watch"] = json!(false);
        let data = json!({"schema": "sep-cn-standard-monitor/1", "items": [it]});
        assert!(validate(&data).is_empty(), "数字 0／布尔不应判缺");
    }
}
