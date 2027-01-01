//! 流程 v2 校验聚合门（自 `tools/check_v2.py` 及其 6 个子检查器迁移）。
//!
//! 依次校验：TBX 样例、风险矩阵、模型登记、QA 评分卡、治理记录、T175 清单。
//! 任一子项有错即退出 1；输入缺失退出 2。

use crate::{EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap());
static SHA_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{64}$").unwrap());

const RISK_REQUIRED: [&str; 5] = ["name", "criteria", "method", "review", "publication"];
const RISK_EXPECTED: [(&str, &str); 3] = [("A", "human-led"), ("B", "llm-pe-full"), ("C", "llm-light")];
const MODEL_REQUIRED: [&str; 9] = [
    "id",
    "provider",
    "model",
    "version",
    "date",
    "params",
    "system_prompt",
    "terminology_version",
    "data_terms",
];
const QA_CATEGORIES: [&str; 7] = [
    "terminology",
    "accuracy",
    "linguistic",
    "style",
    "locale",
    "audience",
    "design",
];
const QA_SEVERITIES: [&str; 3] = ["Critical", "Major", "Minor"];
const ARCHIVE_TYPES: [&str; 8] = [
    "spec",
    "source",
    "tbx",
    "model",
    "review",
    "scorecard",
    "editing",
    "release",
];
const METRICS: [&str; 8] = [
    "critical",
    "publication_error_rate",
    "major_minor_density",
    "rework_rate",
    "pe_hours",
    "reviewer_consistency",
    "post_publication_errata",
    "cycle_cost",
];
const POST_ENTRIES: [&str; 5] = ["errata", "feedback", "upstream_update", "spot_audit", "version_record"];
const T175_SOURCES: [&str; 6] = [
    "rules/04",
    "rules/05",
    "specs/060",
    "specs/061",
    "specs/063",
    "standards.json",
];
const T175_SLUGS: [&str; 11] = [
    "h/habermas",
    "l/logic-preference",
    "e/environmental-aesthetics",
    "i/imprecise-probabilities",
    "a/action",
    "a/axiom-choice",
    "n/newton-principia",
    "l/logic-dynamic",
    "j/japanese-aesthetics",
    "k/kokugaku-school",
    "d/digital-art",
];

fn load(root: &Path, rel: &str) -> Result<Value, String> {
    let p = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    let text = std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON: {e}", p.display()))
}

fn load_text(root: &Path, rel: &str) -> Result<String, String> {
    let p = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    std::fs::read_to_string(&p).map_err(|e| format!("读 {} 失败: {e}", p.display()))
}

fn empty(v: Option<&Value>) -> bool {
    match v {
        None => true,
        Some(Value::Null) => true,
        Some(Value::String(s)) => s.is_empty(),
        Some(Value::Array(a)) => a.is_empty(),
        Some(Value::Object(o)) => o.is_empty(),
        _ => false,
    }
}

fn str_of(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn check_risk(d: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let levels = d.get("levels").and_then(|x| x.as_object()).cloned().unwrap_or_default();
    for (key, expected) in RISK_EXPECTED {
        let Some(rec) = levels.get(key).and_then(|x| x.as_object()) else {
            errors.push(format!("缺风险级 {key}"));
            continue;
        };
        for f in RISK_REQUIRED {
            if empty(rec.get(f)) {
                errors.push(format!("{key} 缺 {f}"));
            }
        }
        if rec.get("method").and_then(|x| x.as_str()) != Some(expected) {
            errors.push(format!("{key} 方法应为 {expected}，实际 {:?}", rec.get("method")));
        }
    }
    if levels
        .get("C")
        .and_then(|x| x.get("publication"))
        .and_then(|x| x.as_bool())
        != Some(false)
    {
        errors.push("C 级不得出版".to_string());
    }
    let pub_meta = d
        .get("publication")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    if pub_meta.get("pe_level").and_then(|x| x.as_str()) != Some("full") {
        errors.push("出版件 pe_level 须为 full".to_string());
    }
    let forbid: Vec<String> = pub_meta
        .get("forbid")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();
    for item in ["raw", "light"] {
        if !forbid.iter().any(|x| x == item) {
            errors.push(format!("出版禁项缺 {item}"));
        }
    }
    if pub_meta.get("critical").and_then(|x| x.as_i64()) != Some(0) {
        errors.push("Critical 须为 0".to_string());
    }
    errors
}

fn check_model(d: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let models = d.get("models").and_then(|x| x.as_array()).cloned().unwrap_or_default();
    if models.is_empty() {
        return vec!["models 为空".to_string()];
    }
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (i, rec) in models.iter().enumerate() {
        let id = str_of(rec, "id");
        let label = if id.is_empty() { format!("#{i}") } else { id.clone() };
        for f in MODEL_REQUIRED {
            if empty(rec.get(f)) {
                errors.push(format!("{label} 缺 {f}"));
            }
        }
        if !seen.insert(id.clone()) {
            errors.push(format!("重复模型 id: {id}"));
        }
        if !DATE_RE.is_match(&str_of(rec, "date")) {
            errors.push(format!("{label} date 非 YYYY-MM-DD"));
        }
        if !rec.get("params").map(|x| x.is_object()).unwrap_or(false) {
            errors.push(format!("{label} params 须为对象"));
        }
    }
    errors
}

fn check_qa(card: &Value, ev: &Value) -> Vec<String> {
    let mut errors = check_qa_card(card);
    errors.extend(check_qa_evaluator(ev));
    errors
}

fn check_qa_card(card: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let cats = card
        .get("categories")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    for key in QA_CATEGORIES {
        let Some(rec) = cats.get(key).and_then(|x| x.as_object()) else {
            errors.push(format!("缺类别 {key}"));
            continue;
        };
        if empty(rec.get("process")) {
            errors.push(format!("{key} 缺 process"));
        }
        if !QA_SEVERITIES.contains(&rec.get("severity").and_then(|x| x.as_str()).unwrap_or("")) {
            errors.push(format!("{key} severity 非法"));
        }
        let w = rec.get("weight").and_then(|x| x.as_i64()).unwrap_or(0);
        if w <= 0 {
            errors.push(format!("{key} weight 须为正整数"));
        }
    }
    let sev = card
        .get("severity")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    for key in QA_SEVERITIES {
        let n = sev.get(key).and_then(|x| x.as_i64()).unwrap_or(0);
        if n <= 0 {
            errors.push(format!("severity.{key} 须为正整数"));
        }
    }
    if empty(card.get("formula")) {
        errors.push("缺 formula".to_string());
    }
    let metrics = card
        .get("metrics")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    let pub_metrics = metrics.get("publication").cloned().unwrap_or(Value::Null);
    let svc = metrics.get("service").cloned().unwrap_or(Value::Null);
    if pub_metrics.get("limit").and_then(|x| x.as_str()) != Some("1/10000") {
        errors.push("publication.limit 须为 1/10000".to_string());
    }
    if svc.get("limit").and_then(|x| x.as_str()) != Some("1.5‰") {
        errors.push("service.limit 须为 1.5‰".to_string());
    }
    if pub_metrics.get("limit") == svc.get("limit") {
        errors.push("出版与服务口径不得混用".to_string());
    }
    let th = card
        .get("thresholds")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    if th
        .get("publication")
        .and_then(|x| x.get("critical"))
        .and_then(|x| x.as_i64())
        != Some(0)
    {
        errors.push("publication.critical 须为 0".to_string());
    }
    let sampling = card
        .get("sampling")
        .and_then(|x| x.get("manual"))
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    if sampling.get("strata").and_then(|x| x.as_str()) != Some("H2") {
        errors.push("sampling.manual.strata 须为 H2".to_string());
    }
    if sampling.get("min_per_stratum").and_then(|x| x.as_i64()).unwrap_or(0) < 1 {
        errors.push("sampling.manual.min_per_stratum 须 >=1".to_string());
    }
    let ratio = sampling.get("min_ratio").and_then(|x| x.as_f64()).unwrap_or(0.0);
    if !(ratio > 0.0 && ratio <= 1.0) {
        errors.push("sampling.manual.min_ratio 须在 (0,1]".to_string());
    }
    if sampling.get("min_segments").and_then(|x| x.as_i64()).unwrap_or(0) < 1 {
        errors.push("sampling.manual.min_segments 须 >=1".to_string());
    }
    if !str_of(&Value::Object(sampling.clone()), "order").contains("sha256") {
        errors.push("sampling.manual.order 须含 sha256".to_string());
    }
    if sampling.get("critical_escalation").and_then(|x| x.as_str()) != Some("full") {
        errors.push("sampling.manual.critical_escalation 须为 full".to_string());
    }

    errors
}

fn check_qa_evaluator(ev: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let roles = ev.get("roles").and_then(|x| x.as_object()).cloned().unwrap_or_default();
    for key in ["evaluator", "arbiter"] {
        let Some(rec) = roles.get(key).and_then(|x| x.as_object()) else {
            errors.push(format!("缺角色 {key}"));
            continue;
        };
        for f in ["required", "independence", "calibration"] {
            if empty(rec.get(f)) {
                errors.push(format!("{key} 缺 {f}"));
            }
        }
    }
    let cal = ev
        .get("calibration")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    let method = cal.get("method").and_then(|x| x.as_str()).unwrap_or("");
    if method != "single" && method != "double" {
        errors.push("calibration.method 须为 single 或 double".to_string());
    }
    if empty(cal.get("agreement_metric")) {
        errors.push("calibration.agreement_metric 缺失".to_string());
    }
    let threshold = cal.get("threshold").cloned().unwrap_or(Value::Null);
    let status = cal.get("threshold_status").and_then(|x| x.as_str()).unwrap_or("");
    if threshold.is_null() && status != "pending_pilot" && status != "pending_data" {
        errors.push("阈值未测时 threshold_status 须为 pending_pilot 或 pending_data".to_string());
    }
    if !threshold.is_null() && !threshold.is_number() {
        errors.push("threshold 须为数值或 null".to_string());
    }
    let fields: Vec<String> = cal
        .get("record_fields")
        .and_then(|x| x.as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();
    if fields.is_empty() {
        errors.push("calibration.record_fields 缺失".to_string());
    } else if method == "single" {
        for f in ["method", "sample", "limitations", "disclosure"] {
            if !fields.iter().any(|x| x == f) {
                errors.push(format!("单评记录缺字段 {f}"));
            }
        }
    }
    errors
}

/// ISO 5060 计分（自 `tools/check_qa_scorecard.py` 的 `score()` 迁移）。
pub fn score(card: &Value, words: i64, items: &[Value]) -> Result<Value, String> {
    if words <= 0 {
        return Err("words 须为正数".to_string());
    }
    let cats = card
        .get("categories")
        .and_then(|x| x.as_object())
        .ok_or("评分卡缺 categories")?;
    let sev = card
        .get("severity")
        .and_then(|x| x.as_object())
        .ok_or("评分卡缺 severity")?;
    let mut penalty: i64 = 0;
    let mut critical: i64 = 0;
    for item in items {
        let cat_name = item.get("category").and_then(|x| x.as_str()).unwrap_or("");
        let Some(cat) = cats.get(cat_name) else {
            return Err(format!("未知类别: {cat_name:?}"));
        };
        let level = item.get("severity").and_then(|x| x.as_str()).unwrap_or("");
        let Some(sev_weight) = sev.get(level).and_then(|x| x.as_i64()) else {
            return Err(format!("未知严重度: {level:?}"));
        };
        let count = item.get("count").and_then(|x| x.as_i64()).unwrap_or(0);
        if count < 0 {
            return Err("count 不得为负".to_string());
        }
        let weight = cat.get("weight").and_then(|x| x.as_i64()).unwrap_or(0);
        let term = weight
            .checked_mul(sev_weight)
            .and_then(|v| v.checked_mul(count))
            .ok_or_else(|| format!("计分溢出：{cat_name}×{level}×{count} 超出 i64 范围"))?;
        penalty = penalty
            .checked_add(term)
            .ok_or_else(|| "计分溢出：惩罚分累加超出 i64 范围".to_string())?;
        if level == "Critical" {
            critical = critical
                .checked_add(count)
                .ok_or_else(|| "计分溢出：Critical 计数超出 i64 范围".to_string())?;
        }
    }
    let normed = penalty as f64 / words as f64 * 1000.0;
    let cal = card
        .get("calibration")
        .and_then(|x| x.get("parameters"))
        .cloned()
        .unwrap_or(Value::Null);
    let pt = cal.get("passing_threshold").and_then(|x| x.as_f64()).unwrap_or(90.0);
    let app = cal
        .get("acceptable_penalty_points")
        .and_then(|x| x.as_f64())
        .unwrap_or(10.0);
    let mut score_value = if pt > 0.0 && pt < 100.0 && app > 0.0 {
        pt + (1.0 - normed / app) * (100.0 - pt)
    } else {
        100.0 - normed
    };
    if score_value < 0.0 {
        score_value = 0.0;
    }
    let th = card
        .get("thresholds")
        .and_then(|x| x.as_object())
        .ok_or("评分卡缺 thresholds")?;
    let pub_th = th
        .get("publication")
        .and_then(|x| x.as_object())
        .ok_or("评分卡缺 thresholds.publication")?;
    let svc_th = th
        .get("service")
        .and_then(|x| x.as_object())
        .ok_or("评分卡缺 thresholds.service")?;
    let pub_crit = pub_th.get("critical").and_then(|x| x.as_i64()).unwrap_or(0);
    let pub_min = pub_th.get("min_score").and_then(|x| x.as_f64()).unwrap_or(0.0);
    let svc_crit = svc_th.get("critical").and_then(|x| x.as_i64()).unwrap_or(0);
    let svc_min = svc_th.get("min_score").and_then(|x| x.as_f64()).unwrap_or(0.0);
    let rounded = (score_value * 100.0).round() / 100.0;
    Ok(json!({
        "words": words,
        "penalty": penalty,
        "score": rounded,
        "critical": critical,
        "pass_publication": critical <= pub_crit && score_value >= pub_min,
        "pass_service": critical <= svc_crit && score_value >= svc_min,
        "scorecard_version": card.get("version").cloned().unwrap_or(Value::Null),
    }))
}

/// `sep check v2 --score <findings>`：校验评分卡与评估者登记后按 findings 计分。
pub fn score_file(root: &Path, findings_rel: &str) -> Envelope {
    let card = match load(root, "rules/qa-scorecard.json") {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.v2", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_INPUT", e)]);
        }
    };
    let mut errors = check_qa_card(&card);
    match load(root, "rules/evaluator-registry.json") {
        Ok(ev) => errors.extend(check_qa_evaluator(&ev)),
        Err(e) => errors.push(format!("evaluator registry: {e}")),
    }
    let findings = match load(root, findings_rel) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.v2", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_INPUT", e)]);
        }
    };
    let Some(words) = findings.get("words").and_then(|x| x.as_i64()) else {
        return Envelope::new("check.v2", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![crate::Diagnostic::error("E_INPUT", "findings.words 缺失或非整数")]);
    };
    let items: Vec<Value> = findings
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let mut result = match score(&card, words, &items) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.v2", crate::EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_SCORE", e)]);
        }
    };
    let err_count = errors.len();
    result["errors"] = json!(errors);
    let code = if err_count == 0 { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("check.v2", code).with_data(result);
    if code != EXIT_OK {
        env = env.with_errors(vec![crate::Diagnostic::error(
            "E_V2_SCORE",
            format!("评分卡校验存在 {err_count} 项错误"),
        )]);
    }
    env
}

fn check_archive(root: &Path, schema: &Value, manifest: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let required: Vec<String> = schema
        .get("required_types")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_else(|| ARCHIVE_TYPES.iter().map(|s| s.to_string()).collect());
    let fields: Vec<String> = schema
        .get("item_fields")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_else(|| {
            ["type", "path", "sha256", "date", "owner", "status"]
                .iter()
                .map(|s| s.to_string())
                .collect()
        });
    let status_values: Vec<String> = schema
        .get("status_values")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_else(|| vec!["present".to_string(), "missing".to_string()]);
    let items = manifest
        .get("items")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for item in &items {
        let typ = str_of(item, "type");
        seen.insert(typ.clone());
        for f in &fields {
            if !item.as_object().map(|o| o.contains_key(f)).unwrap_or(false) {
                errors.push(format!(
                    "{} 缺字段 {f}",
                    if typ.is_empty() { "<无 type>" } else { &typ }
                ));
            }
        }
        let status = str_of(item, "status");
        if !status_values.iter().any(|x| x == &status) {
            errors.push(format!("{typ} status 非法: {status:?}"));
        }
        if status == "missing" {
            errors.push(format!("缺归档项 {typ}"));
        }
        if status == "present" {
            let path = str_of(item, "path");
            if path.is_empty() {
                errors.push(format!("{typ} 缺 path"));
            } else if !root.join(&path).exists() {
                errors.push(format!("{typ} path 不存在: {path}"));
            } else if !SHA_RE.is_match(&str_of(item, "sha256")) {
                errors.push(format!("{typ} sha256 非 64 位十六进制"));
            } else {
                // 089 SEP-004：读快照失败必须显式报错，不得 unwrap_or_default 当空字节
                // （否则不可读文件在 sha256 恰为空串摘要时会假绿）。
                match std::fs::read(root.join(&path)) {
                    Ok(bytes) => {
                        let actual = Sha256::digest(&bytes)
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>();
                        if actual != str_of(item, "sha256") {
                            errors.push(format!("{typ} sha256 与文件不符"));
                        }
                    }
                    Err(e) => errors.push(format!("{typ} 读取文件失败（IO 错误，拒绝按空字节处理）: {path}：{e}")),
                }
            }
            if !DATE_RE.is_match(&str_of(item, "date")) {
                errors.push(format!("{typ} date 非 YYYY-MM-DD"));
            }
            if str_of(item, "owner").trim().is_empty() {
                errors.push(format!("{typ} 缺 owner"));
            }
        }
    }
    for typ in required {
        if !seen.contains(&typ) {
            errors.push(format!("缺归档类型 {typ}"));
        }
    }
    errors
}

fn check_retention(d: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let items = d.get("items").and_then(|x| x.as_object()).cloned().unwrap_or_default();
    for typ in ARCHIVE_TYPES {
        let Some(rec) = items.get(typ).and_then(|x| x.as_object()) else {
            errors.push(format!("留存缺 {typ}"));
            continue;
        };
        for f in ["retention", "destruction", "access", "owner"] {
            if empty(rec.get(f)) {
                errors.push(format!("{typ} 缺 {f}"));
            }
        }
    }
    errors
}

fn check_metrics(d: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let metrics = d
        .get("metrics")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    for key in METRICS {
        let Some(rec) = metrics.get(key).and_then(|x| x.as_object()) else {
            errors.push(format!("缺指标 {key}"));
            continue;
        };
        if empty(rec.get("source")) {
            errors.push(format!("{key} 缺 source"));
        }
        let baseline = rec.get("baseline").cloned().unwrap_or(Value::Null);
        let threshold = rec.get("threshold").cloned().unwrap_or(Value::Null);
        if d.get("status").and_then(|x| x.as_str()) == Some("pending_pilot")
            && (!baseline.is_null() || !threshold.is_null())
        {
            errors.push(format!("{key} pending_pilot 时 baseline／threshold 须为 null"));
        }
        if !threshold.is_null() && baseline.is_null() {
            errors.push(format!("{key} 未测基线不得设阈值"));
        }
    }
    errors
}

fn check_ai(d: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let risks = d
        .get("risk_register")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();
    if risks.is_empty() {
        errors.push("risk_register 为空".to_string());
    }
    for rec in &risks {
        for f in ["id", "risk", "likelihood", "impact", "mitigation", "owner", "status"] {
            if empty(rec.get(f)) {
                errors.push(format!("{} 缺 {f}", {
                    let id = str_of(rec, "id");
                    if id.is_empty() { "<无 id>".to_string() } else { id }
                }));
            }
        }
    }
    for key in [
        "impact_assessment",
        "model_change_regression",
        "vendor_data_terms",
        "incident_handling",
    ] {
        if empty(d.get(key)) {
            errors.push(format!("缺 {key}"));
        }
    }
    if d.get("disclosure").is_some() {
        errors.push("不设公开 AI 披露（T174 裁定）".to_string());
    }
    if d.get("incident_handling")
        .and_then(|x| x.get("steps"))
        .map(|x| empty(Some(x)))
        .unwrap_or(true)
    {
        errors.push("incident_handling 缺 steps".to_string());
    }
    errors
}

fn check_postpub(d: &Value) -> Vec<String> {
    let mut errors = Vec::new();
    let entries = d
        .get("entries")
        .and_then(|x| x.as_object())
        .cloned()
        .unwrap_or_default();
    for key in POST_ENTRIES {
        let Some(rec) = entries.get(key).and_then(|x| x.as_object()) else {
            errors.push(format!("缺发布后项 {key}"));
            continue;
        };
        for f in ["owner", "trigger", "evidence"] {
            if empty(rec.get(f)) {
                errors.push(format!("{key} 缺 {f}"));
            }
        }
    }
    errors
}

fn rows(text: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    for line in text.lines() {
        if !line.trim_start().starts_with('|') {
            continue;
        }
        let cells: Vec<String> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().to_string())
            .collect();
        if cells.is_empty() || cells.concat().chars().all(|c| matches!(c, '-' | ':' | ' ')) {
            continue;
        }
        out.push(cells);
    }
    out
}

fn check_t175(root: &Path) -> Result<Value, String> {
    let dir = "specs/064-flow-spec-audit/results";
    let read = |name: &str| load_text(root, &format!("{dir}/{name}"));
    let sync = read("t175-rule-sync.md")?;
    let pilot = read("t175-pilot-plan.md")?;
    let g5 = read("t175-g5-checklist.md")?;
    let closure = read("t175-closure.md")?;

    let mut rule_sync = Vec::new();
    let sync_rows = rows(&sync);
    for source in T175_SOURCES {
        let hit: Vec<&Vec<String>> = sync_rows
            .iter()
            .filter(|r| r.first().map(|x| x.starts_with(source)).unwrap_or(false))
            .collect();
        if hit.is_empty() {
            rule_sync.push(format!("差异表缺源 {source}"));
            continue;
        }
        for row in hit {
            if row.len() < 5 {
                rule_sync.push(format!("{source} 行字段不足（需差异／落点／优先级）"));
                continue;
            }
            let landing = &row[3];
            let priority = &row[4];
            if landing.is_empty() || landing == "—" || landing == "TBD" || landing == "待定" {
                rule_sync.push(format!("{source} 有悬空落点"));
            }
            if !["P1", "P2", "P3", "已同步"].contains(&priority.as_str()) {
                rule_sync.push(format!("{source} 优先级非法: {priority:?}"));
            }
        }
    }

    let mut pilot_errors = Vec::new();
    if !(0..7).all(|i| pilot.contains(&format!("P{i}"))) {
        pilot_errors.push("pilot 计划缺 P0–P6 表头".to_string());
    }
    let pilot_rows = rows(&pilot);
    for slug in T175_SLUGS {
        let hit: Vec<&Vec<String>> = pilot_rows
            .iter()
            .filter(|r| r.first().map(|x| x == slug).unwrap_or(false))
            .collect();
        if hit.is_empty() {
            pilot_errors.push(format!("pilot 计划缺件 {slug}"));
        } else if hit[0].len() < 9 {
            pilot_errors.push(format!("{slug} 行缺证据清单"));
        }
    }

    let mut g5_errors = Vec::new();
    for item in ["T170–T175", "11 件", "差异表"] {
        if !g5.contains(item) {
            g5_errors.push(format!("G5 缺项 {item}"));
        }
    }
    if !g5.contains("G5 通过") && !g5.contains("G5 未通过") {
        g5_errors.push("G5 当前结论须为“G5 通过”或“G5 未通过”".to_string());
    }

    let mut closure_errors = Vec::new();
    for item in ["不执行翻译", "不改任务状态", "不新增 T 号", "不整体勾选"] {
        if !closure.contains(item) {
            closure_errors.push(format!("收口声明缺 {item}"));
        }
    }

    Ok(json!({
        "rule_sync": rule_sync,
        "pilot_plan": pilot_errors,
        "g5": g5_errors,
        "closure": closure_errors,
    }))
}

fn check_tbx_sample(root: &Path) -> Vec<String> {
    static CE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)<conceptEntry\b([^>]*)>(.*?)</conceptEntry>").unwrap());
    static ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bid="([^"]*)""#).unwrap());
    static D_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?s)<descrip\b[^>]*\btype="([^"]*)"[^>]*>(.*?)</descrip>"#).unwrap());
    static LS_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?s)<langSec\b[^>]*\bxml:lang="([^"]*)"[^>]*>(.*?)</langSec>"#).unwrap());
    static TERM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<term>(.*?)</term>").unwrap());
    static TAG_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());

    fn unescape(t: &str) -> String {
        t.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&")
    }

    let path = root.join("baseline").join("termbase-sample.tbx");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return vec![format!("输入缺失: {}", path.display())];
    };
    let mut errors = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut entry_count = 0usize;
    for ce in CE_RE.captures_iter(&text) {
        entry_count += 1;
        let attrs = ce.get(1).map_or("", |x| x.as_str());
        let body = ce.get(2).map_or("", |x| x.as_str());
        let id = ID_RE
            .captures(attrs)
            .and_then(|c| c.get(1))
            .map_or("", |x| x.as_str())
            .trim()
            .to_string();
        let label = if id.is_empty() {
            "<无 id>".to_string()
        } else {
            id.clone()
        };
        if id.is_empty() {
            errors.push("缺 conceptEntry/@id".to_string());
        } else if !seen.insert(id.clone()) {
            errors.push(format!("重复 conceptEntry/@id: {id}"));
        }
        let mut status = String::new();
        let mut date = String::new();
        let mut owner = String::new();
        let mut view = String::new();
        for d in D_RE.captures_iter(body) {
            let typ = d.get(1).map_or("", |x| x.as_str());
            let val = TAG_RE.replace_all(d.get(2).map_or("", |x| x.as_str()), "").to_string();
            let val = unescape(val.trim());
            match typ {
                "status" => status = val,
                "date" => date = val,
                "owner" => owner = val,
                "view" => view = val,
                _ => {}
            }
        }
        let mut source = String::new();
        let mut target = String::new();
        for ls in LS_RE.captures_iter(body) {
            let lang = ls.get(1).map_or("", |x| x.as_str());
            let inner = ls.get(2).map_or("", |x| x.as_str());
            let Some(term) = TERM_RE.captures(inner) else {
                continue;
            };
            let val = unescape(TAG_RE.replace_all(term.get(1).map_or("", |x| x.as_str()), "").trim());
            if lang.starts_with("zh") {
                target = val;
            } else {
                source = val;
            }
        }
        if source.trim().is_empty() && target.trim().is_empty() {
            errors.push(format!("{label} 缺 term"));
        }
        // ADR-0144：状态四值（`isolate` 为「已裁定、译法已定、暂不启用」）。
        if !["candidate", "current", "isolate", "deprecated"].contains(&status.as_str()) {
            errors.push(format!("{label} 状态非法: {status:?}"));
        }
        if !DATE_RE.is_match(&date) {
            errors.push(format!("{label} 日期缺失或非 YYYY-MM-DD"));
        }
        if owner.trim().is_empty() {
            errors.push(format!("{label} 缺 owner"));
        }
        if !["shu-yu", "ren-ming"].contains(&view.as_str()) {
            errors.push(format!("{label} view 非法: {view:?}"));
        }
    }
    if entry_count == 0 {
        errors.push("termbase-sample.tbx 无 conceptEntry 条目".to_string());
    }
    errors
}

pub fn run(root: &Path) -> Envelope {
    let mut checks: Vec<(&'static str, Vec<String>)> = Vec::new();
    checks.push(("tbx", check_tbx_sample(root)));
    for (name, rel) in [
        ("risk_matrix", "rules/risk-matrix.json"),
        ("model_registry", "baseline/model-registry.json"),
    ] {
        match load(root, rel) {
            Ok(d) => checks.push((
                name,
                if name == "risk_matrix" {
                    check_risk(&d)
                } else {
                    check_model(&d)
                },
            )),
            Err(e) => checks.push((name, vec![e])),
        }
    }
    match (
        load(root, "rules/qa-scorecard.json"),
        load(root, "rules/evaluator-registry.json"),
    ) {
        (Ok(card), Ok(ev)) => checks.push(("qa_scorecard", check_qa(&card, &ev))),
        (a, b) => {
            let mut errs = Vec::new();
            if let Err(e) = a {
                errs.push(e);
            }
            if let Err(e) = b {
                errs.push(format!("evaluator registry: {e}"));
            }
            checks.push(("qa_scorecard", errs));
        }
    }
    match (
        load(root, "rules/archive-schema.json"),
        load(root, "specs/064-flow-spec-audit/results/t174-archive-template.json"),
        load(root, "rules/retention.json"),
        load(root, "rules/metrics-baseline.json"),
        load(root, "rules/ai-governance.json"),
        load(root, "rules/post-publication.json"),
    ) {
        (Ok(schema), Ok(manifest), Ok(ret), Ok(met), Ok(ai), Ok(post)) => {
            checks.push(("archive", check_archive(root, &schema, &manifest)));
            checks.push(("retention", check_retention(&ret)));
            checks.push(("metrics", check_metrics(&met)));
            checks.push(("ai", check_ai(&ai)));
            checks.push(("postpub", check_postpub(&post)));
        }
        _ => checks.push(("governance", vec!["治理输入缺失".to_string()])),
    }
    match check_t175(root) {
        Ok(v) => {
            for key in ["rule_sync", "pilot_plan", "g5", "closure"] {
                let errs: Vec<String> = v[key]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect();
                checks.push((key, errs));
            }
        }
        Err(e) => checks.push(("t175", vec![e])),
    }

    let total: usize = checks.iter().map(|(_, e)| e.len()).sum();
    let mut out = serde_json::Map::new();
    for (name, errs) in &checks {
        out.insert(name.to_string(), json!(errs));
    }
    out.insert("ok".into(), json!(total == 0));
    let code = if total == 0 { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("check.v2", code).with_data(Value::Object(out));
    if code != EXIT_OK {
        // ADR-0149 §5：非零 envelope 不得只把错误放在 data 子对象里。
        env = env.with_errors(vec![crate::Diagnostic::error(
            "E_V2",
            format!("{total} 项 v2 校验未通过"),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn level(method: &str, publication: bool) -> Value {
        json!({"name": "n", "criteria": ["c"], "method": method, "review": ["r"], "publication": publication})
    }

    fn valid_risk() -> Value {
        json!({
            "levels": {"A": level("human-led", true), "B": level("llm-pe-full", true), "C": level("llm-light", false)},
            "publication": {"pe_level": "full", "forbid": ["raw", "light"], "critical": 0}
        })
    }

    fn model_rec(id: &str) -> Value {
        json!({"id": id, "provider": "p", "model": "m", "version": "1", "date": "2026-12-01",
               "params": {"temperature": 0}, "system_prompt": "s",
               "terminology_version": "v", "data_terms": "d"})
    }

    fn valid_model() -> Value {
        json!({"models": [model_rec("m1")]})
    }

    // 073-A3.1：对齐 `test_qa_scorecard.py`（ISO 5060 校验与计分）。

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf()
    }

    fn repo_card() -> Value {
        load(&repo_root(), "rules/qa-scorecard.json").unwrap()
    }

    fn repo_evaluator() -> Value {
        load(&repo_root(), "rules/evaluator-registry.json").unwrap()
    }

    #[test]
    fn qa_repo_scorecard_valid() {
        assert!(
            check_qa_card(&repo_card()).is_empty(),
            "{:?}",
            check_qa_card(&repo_card())
        );
    }

    #[test]
    fn qa_missing_category_rejected() {
        let mut d = repo_card();
        d["categories"].as_object_mut().unwrap().remove("design");
        assert!(check_qa_card(&d).iter().any(|e| e.contains("缺类别 design")));
    }

    #[test]
    fn qa_severity_and_metric_rules() {
        let mut d = repo_card();
        d["categories"]["accuracy"]["severity"] = json!("Fatal");
        assert!(!check_qa_card(&d).is_empty());
        let mut d = repo_card();
        d["metrics"]["publication"]["limit"] = json!("1.5‰");
        assert!(check_qa_card(&d).iter().any(|e| e.contains("publication.limit")));
    }

    #[test]
    fn qa_sampling_rules() {
        let mut d = repo_card();
        d["sampling"]["manual"]["order"] = json!("manual");
        assert!(check_qa_card(&d).iter().any(|e| e.contains("sha256")));
    }

    #[test]
    fn qa_score_zero_findings() {
        let r = score(&repo_card(), 10000, &[]).unwrap();
        assert_eq!(r["score"], 100.0);
        assert_eq!(r["pass_publication"], true);
    }

    #[test]
    fn qa_critical_fails_publication() {
        let r = score(
            &repo_card(),
            1_000_000_000,
            &[json!({"category": "accuracy", "severity": "Critical", "count": 1})],
        )
        .unwrap();
        assert_eq!(r["critical"], 1);
        assert_eq!(r["pass_publication"], false);
    }

    #[test]
    fn qa_penalty_math() {
        let r = score(
            &repo_card(),
            1000,
            &[json!({"category": "accuracy", "severity": "Critical", "count": 1})],
        )
        .unwrap();
        assert_eq!(r["penalty"], 100);
        assert_eq!(r["score"], 0.0);
    }

    #[test]
    fn qa_calibrated_formula() {
        let mut d = repo_card();
        d["calibration"]["parameters"] = json!({"passing_threshold": 80, "acceptable_penalty_points": 10});
        let r = score(
            &d,
            1000,
            &[json!({"category": "linguistic", "severity": "Minor", "count": 1})],
        )
        .unwrap();
        assert_eq!(r["penalty"], 5);
        assert_eq!(r["score"], 90.0);
    }

    #[test]
    fn qa_unknown_category_rejected() {
        let err = score(
            &repo_card(),
            1000,
            &[json!({"category": "bogus", "severity": "Minor", "count": 1})],
        )
        .unwrap_err();
        assert!(err.contains("未知类别"), "{err}");
    }

    #[test]
    fn qa_evaluator_registry_valid_and_negative() {
        assert!(check_qa_evaluator(&repo_evaluator()).is_empty());
        let mut d = repo_evaluator();
        d["calibration"]["threshold"] = Value::Null;
        d["calibration"]["threshold_status"] = json!("set");
        assert!(!check_qa_evaluator(&d).is_empty());
        let mut d = repo_evaluator();
        d["roles"].as_object_mut().unwrap().remove("arbiter");
        assert!(!check_qa_evaluator(&d).is_empty());
    }

    #[test]
    fn qa_single_evaluator_requires_disclosure_fields() {
        let mut d = repo_evaluator();
        d["calibration"]["method"] = json!("single");
        assert!(check_qa_evaluator(&d).is_empty(), "{:?}", check_qa_evaluator(&d));
        d["calibration"]["record_fields"]
            .as_array_mut()
            .unwrap()
            .retain(|x| x.as_str() != Some("disclosure"));
        assert!(check_qa_evaluator(&d).iter().any(|e| e.contains("disclosure")));
    }

    #[test]
    fn risk_valid_passes() {
        assert!(check_risk(&valid_risk()).is_empty(), "{:?}", check_risk(&valid_risk()));
    }

    #[test]
    fn risk_missing_level_flagged() {
        let d = json!({"levels": {"A": level("human-led", true)}, "publication": {"pe_level": "full", "forbid": ["raw", "light"], "critical": 0}});
        let errs = check_risk(&d);
        assert!(errs.iter().any(|e| e.contains("缺风险级 B")), "{errs:?}");
    }

    #[test]
    fn risk_wrong_method_flagged() {
        let mut d = valid_risk();
        d["levels"]["A"]["method"] = json!("llm-light");
        let errs = check_risk(&d);
        assert!(errs.iter().any(|e| e.contains("方法应为 human-led")), "{errs:?}");
    }

    #[test]
    fn risk_c_cannot_publish() {
        let mut d = valid_risk();
        d["levels"]["C"]["publication"] = json!(true);
        let errs = check_risk(&d);
        assert!(errs.iter().any(|e| e.contains("C 级不得出版")), "{errs:?}");
    }

    #[test]
    fn model_valid_passes() {
        assert!(
            check_model(&valid_model()).is_empty(),
            "{:?}",
            check_model(&valid_model())
        );
    }

    #[test]
    fn model_empty_flagged() {
        let errs = check_model(&json!({"models": []}));
        assert!(errs.iter().any(|e| e.contains("models 为空")), "{errs:?}");
    }

    #[test]
    fn model_duplicate_id_and_bad_date_flagged() {
        let d = json!({"models": [model_rec("dup"), model_rec("dup")]});
        let errs = check_model(&d);
        assert!(errs.iter().any(|e| e.contains("重复模型 id")), "{errs:?}");
        let bad = json!({"models": [{"id": "x", "date": "2026/12/01", "params": {}}]});
        let errs2 = check_model(&bad);
        assert!(errs2.iter().any(|e| e.contains("date 非 YYYY-MM-DD")), "{errs2:?}");
    }

    #[test]
    fn qa_missing_categories_flagged() {
        let errs = check_qa(&json!({}), &json!({}));
        assert_eq!(
            errs.iter().filter(|e| e.starts_with("缺类别")).count(),
            QA_CATEGORIES.len(),
            "{errs:?}"
        );
    }

    #[test]
    fn qa_bad_severity_flagged() {
        let mut card = json!({});
        for key in QA_CATEGORIES {
            card["categories"][key] = json!({"process": "p", "severity": "weird", "weight": 1});
        }
        let errs = check_qa(&card, &json!({}));
        assert!(errs.iter().any(|e| e.contains("severity 非法")), "{errs:?}");
    }

    #[test]
    fn retention_missing_type_flagged() {
        let errs = check_retention(&json!({}));
        assert_eq!(errs.len(), ARCHIVE_TYPES.len(), "{errs:?}");
        assert!(errs[0].starts_with("留存缺"));
    }

    #[test]
    fn metrics_pending_pilot_requires_null_baseline() {
        let mut d = json!({"status": "pending_pilot"});
        for key in METRICS {
            d["metrics"][key] = json!({"source": "s", "baseline": null, "threshold": null});
        }
        assert!(check_metrics(&d).is_empty(), "{:?}", check_metrics(&d));
        d["metrics"][METRICS[0]]["baseline"] = json!(3);
        let errs = check_metrics(&d);
        assert!(errs.iter().any(|e| e.contains("pending_pilot")), "{errs:?}");
    }

    #[test]
    fn ai_disclosure_is_rejected() {
        let mutate = |d: &mut Value| {
            d["risk_register"] = json!([{"id": "r1", "risk": "x", "likelihood": "l", "impact": "i",
                "mitigation": "m", "owner": "o", "status": "s"}]);
            d["impact_assessment"] = json!({"note": "x"});
            d["model_change_regression"] = json!({"note": "x"});
            d["vendor_data_terms"] = json!({"note": "x"});
            d["incident_handling"] = json!({"steps": ["s"]});
        };
        let mut ok = json!({});
        mutate(&mut ok);
        assert!(check_ai(&ok).is_empty(), "{:?}", check_ai(&ok));
        ok["disclosure"] = json!({"public": true});
        assert!(
            check_ai(&ok).iter().any(|e| e.contains("不设公开 AI 披露")),
            "{:?}",
            check_ai(&ok)
        );
    }

    #[test]
    fn postpub_missing_entry_flagged() {
        let errs = check_postpub(&json!({}));
        assert_eq!(errs.len(), POST_ENTRIES.len(), "{errs:?}");
        let mut d = json!({});
        for key in POST_ENTRIES {
            d["entries"][key] = json!({"owner": "o", "trigger": "t", "evidence": "e"});
        }
        assert!(check_postpub(&d).is_empty(), "{:?}", check_postpub(&d));
    }

    // ---- K2 覆盖率补测（2026-12-27） ----

    fn k2_temp(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-v2-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn k2_score_and_score_file() {
        let card = repo_card();
        assert!(score(&card, 0, &[]).is_err());
        assert!(
            score(
                &card,
                10,
                &[json!({"category": "nope", "severity": "Minor", "count": 1})]
            )
            .is_err()
        );
        assert!(
            score(
                &card,
                10,
                &[json!({"category": "accuracy", "severity": "Fatal", "count": 1})]
            )
            .is_err()
        );
        assert!(
            score(
                &card,
                10,
                &[json!({"category": "accuracy", "severity": "Minor", "count": -1})]
            )
            .is_err()
        );
        let ok = score(
            &card,
            1000,
            &[json!({"category": "accuracy", "severity": "Major", "count": 1})],
        )
        .unwrap();
        assert!(ok["pass_publication"].is_boolean());
        let ok0 = score(&card, 1000, &[]).unwrap();
        assert_eq!(ok0["critical"], json!(0));
        assert_eq!(ok0["score"], json!(100.0));
        let mut plain = card.clone();
        plain.as_object_mut().unwrap().remove("calibration");
        let p = score(
            &plain,
            1000,
            &[json!({"category": "accuracy", "severity": "Minor", "count": 1})],
        )
        .unwrap();
        assert!(p["score"].as_f64().unwrap() < 100.0);

        let root = k2_temp("score");
        std::fs::create_dir_all(root.join("rules")).unwrap();
        std::fs::write(
            root.join("rules/qa-scorecard.json"),
            serde_json::to_string(&card).unwrap(),
        )
        .unwrap();
        std::fs::write(
            root.join("rules/evaluator-registry.json"),
            serde_json::to_string(&repo_evaluator()).unwrap(),
        )
        .unwrap();
        std::fs::write(
            root.join("f.json"),
            serde_json::to_string(&json!({"words": 1000, "items": []})).unwrap(),
        )
        .unwrap();
        let env = score_file(&root, "f.json");
        assert_eq!(env.exit_code, EXIT_OK, "{env:?}");
        std::fs::write(root.join("bad.json"), "{\"items\": []}").unwrap();
        assert_eq!(score_file(&root, "bad.json").exit_code, crate::EXIT_INPUT_MISSING);
        assert_eq!(score_file(&root, "missing.json").exit_code, crate::EXIT_INPUT_MISSING);
        std::fs::remove_file(root.join("rules/qa-scorecard.json")).unwrap();
        assert_eq!(score_file(&root, "f.json").exit_code, crate::EXIT_INPUT_MISSING);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k3_score_overflow_is_error_not_wrap_or_panic() {
        let card = repo_card();
        let err = score(
            &card,
            1000,
            &[json!({"category": "accuracy", "severity": "Minor", "count": i64::MAX})],
        )
        .unwrap_err();
        assert!(err.contains("计分溢出"), "{err}");
        let items = vec![
            json!({"category": "accuracy", "severity": "Minor", "count": 900_000_000_000_000_000i64}),
            json!({"category": "accuracy", "severity": "Minor", "count": 900_000_000_000_000_000i64}),
        ];
        let err = score(&card, 1000, &items).unwrap_err();
        assert!(err.contains("计分溢出"), "{err}");
    }

    #[test]
    fn k2_check_archive_rules() {
        use sha2::{Digest, Sha256};
        let root = k2_temp("archive");
        std::fs::write(root.join("doc.md"), "hello").unwrap();
        let sha: String = Sha256::digest(b"hello").iter().map(|b| format!("{b:02x}")).collect();
        let schema = json!({
            "required_types": ["spec"],
            "item_fields": ["type", "path", "sha256", "date", "owner", "status"],
            "status_values": ["present", "missing"]
        });
        let manifest = json!({"items": [{
            "type": "spec", "path": "doc.md", "sha256": sha,
            "date": "2026-12-27", "owner": "me", "status": "present"
        }]});
        assert!(
            check_archive(&root, &schema, &manifest).is_empty(),
            "{:?}",
            check_archive(&root, &schema, &manifest)
        );
        let mut m = manifest.clone();
        m["items"][0]["sha256"] = json!("0".repeat(64));
        assert!(check_archive(&root, &schema, &m).iter().any(|e| e.contains("不符")));
        let mut m = manifest.clone();
        m["items"][0]["status"] = json!("weird");
        assert!(check_archive(&root, &schema, &m).iter().any(|e| e.contains("非法")));
        let mut m = manifest.clone();
        m["items"][0]["status"] = json!("missing");
        assert!(check_archive(&root, &schema, &m).iter().any(|e| e.contains("缺归档项")));
        let mut m = manifest.clone();
        m["items"][0]["path"] = json!("nope.md");
        assert!(check_archive(&root, &schema, &m).iter().any(|e| e.contains("不存在")));
        // SEP-004：路径存在但 fs::read 失败（目录）时，即使 sha256 恰为空字节摘要也不得判绿。
        std::fs::create_dir_all(root.join("adir")).unwrap();
        let mut m = manifest.clone();
        m["items"][0]["path"] = json!("adir");
        m["items"][0]["sha256"] = json!("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert!(
            check_archive(&root, &schema, &m)
                .iter()
                .any(|e| e.contains("读取文件失败")),
            "目录不可读必须显式报 IO 错误"
        );
        let mut m = manifest.clone();
        m["items"][0]["date"] = json!("2026/12/27");
        assert!(check_archive(&root, &schema, &m).iter().any(|e| e.contains("date 非")));
        let mut m = manifest.clone();
        m["items"][0]["owner"] = json!("");
        assert!(check_archive(&root, &schema, &m).iter().any(|e| e.contains("缺 owner")));
        let mut m = manifest.clone();
        m["items"][0].as_object_mut().unwrap().remove("path");
        assert!(
            check_archive(&root, &schema, &m)
                .iter()
                .any(|e| e.contains("缺字段 path"))
        );
        assert!(
            check_archive(&root, &schema, &json!({"items": []}))
                .iter()
                .any(|e| e.contains("缺归档类型"))
        );
        let fallback = check_archive(&root, &json!({}), &manifest);
        assert!(!fallback.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn k2_check_t175_docs() {
        let root = k2_temp("t175");
        let dir = root.join("specs/064-flow-spec-audit/results");
        std::fs::create_dir_all(&dir).unwrap();
        let mut sync = String::from("| 源 | a | b | 落点 | 优先级 |\n| --- | --- | --- | --- | --- |\n");
        for s in T175_SOURCES {
            sync.push_str(&format!("| {s} | d | x | 已同步 | P1 |\n"));
        }
        std::fs::write(dir.join("t175-rule-sync.md"), sync).unwrap();
        let mut pilot = String::from(
            "P0 P1 P2 P3 P4 P5 P6\n| slug | a | b | c | d | e | f | g | h |\n|---|---|---|---|---|---|---|---|---|\n",
        );
        for s in T175_SLUGS {
            pilot.push_str(&format!("| {s} | a | b | c | d | e | f | g | h |\n"));
        }
        std::fs::write(dir.join("t175-pilot-plan.md"), pilot).unwrap();
        std::fs::write(dir.join("t175-g5-checklist.md"), "T170–T175 11 件 差异表 G5 通过").unwrap();
        std::fs::write(
            dir.join("t175-closure.md"),
            "不执行翻译 不改任务状态 不新增 T 号 不整体勾选",
        )
        .unwrap();
        let v = check_t175(&root).unwrap();
        for k in ["rule_sync", "pilot_plan", "g5", "closure"] {
            assert!(v[k].as_array().unwrap().is_empty(), "{k}: {v}");
        }
        // 负例：缺源 + 悬空落点
        let mut bad = String::from("| 源 | a | b | 落点 | 优先级 |\n| --- | --- | --- | --- | --- |\n");
        bad.push_str("| rules/04 | d | x | — | P9 |\n");
        std::fs::write(dir.join("t175-rule-sync.md"), bad).unwrap();
        let v = check_t175(&root).unwrap();
        assert!(!v["rule_sync"].as_array().unwrap().is_empty());
        let empty = k2_temp("t175-empty");
        assert!(check_t175(&empty).is_err());
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&empty);
    }

    #[test]
    fn k2_tbx_sample_and_run() {
        let root = k2_temp("tbx");
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        let tbx = r#"<conceptEntry id="c1"><descrip type="status">current</descrip><descrip type="date">2026-12-27</descrip><descrip type="owner">me</descrip><descrip type="view">shu-yu</descrip><langSec xml:lang="en"><term>alpha</term></langSec><langSec xml:lang="zh"><term>甲</term></langSec></conceptEntry>
<conceptEntry id="c1"><descrip type="status">bogus</descrip><descrip type="date">bad</descrip><descrip type="owner"></descrip><descrip type="view">xx</descrip></conceptEntry>"#;
        std::fs::write(root.join("baseline/termbase-sample.tbx"), tbx).unwrap();
        let errs = check_tbx_sample(&root);
        assert!(errs.iter().any(|e| e.contains("重复 conceptEntry")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("状态非法")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("日期缺失")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("缺 owner")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("view 非法")), "{errs:?}");
        assert!(errs.iter().any(|e| e.contains("缺 term")), "{errs:?}");

        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["ok"], json!(false));
        assert!(env.data.get("tbx").is_some());
        assert!(env.data.get("t175").is_some());
        assert!(env.data.get("governance").is_some());

        let empty = k2_temp("tbx-empty");
        let errs = check_tbx_sample(&empty);
        assert!(errs[0].contains("输入缺失"), "{errs:?}");
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&empty);
    }

    /// B-70：零条 conceptEntry 不得空集假绿。
    #[test]
    fn k2_tbx_sample_requires_concept_entry() {
        let root = k2_temp("tbx-zero");
        std::fs::create_dir_all(root.join("baseline")).unwrap();
        std::fs::write(
            root.join("baseline/termbase-sample.tbx"),
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tbx></tbx>\n",
        )
        .unwrap();
        let errs = check_tbx_sample(&root);
        assert!(
            errs.iter().any(|e| e.contains("无 conceptEntry")),
            "零条目应报错：{errs:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
