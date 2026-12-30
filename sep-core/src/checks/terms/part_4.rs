//! `checks/terms.rs` 子模块 part_4（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn run_docs(root: &Path, rows: &[Row], docs: &[String], ledger: Option<&str>) -> Envelope {
    use crate::termbase::coverage::translations;
    let mut misses = 0usize;
    let mut ripples = 0usize;
    let mut warnings: Vec<Diagnostic> = Vec::new();
    let mut ledger_rows: Vec<serde_json::Value> = Vec::new();
    let mut body_cache: HashMap<std::path::PathBuf, String> = HashMap::new();
    for row in rows {
        let slugs: Vec<String> = row
            .first
            .split(|c| "（()）/,、".contains(c))
            .map(str::trim)
            .filter(|s| {
                s.chars().count() > 1
                    && s.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            })
            .map(str::to_string)
            .collect();
        if slugs.is_empty() {
            continue;
        }
        for d in docs {
            let matched = slugs
                .iter()
                .any(|s| d.ends_with(&format!("{s}.md")) || d.contains(&format!("/{s}/")));
            if !matched {
                continue;
            }
            let path = if Path::new(d).is_absolute() {
                std::path::PathBuf::from(d)
            } else {
                let p = root.join(d);
                if p.is_file() { p } else { root.join("zh").join(d) }
            };
            let body = body_cache
                .entry(path.clone())
                .or_insert_with(|| std::fs::read_to_string(&path).unwrap_or_default())
                .clone();
            let vs = translations(&row.trans);
            let head = row.trans.split('（').next().unwrap_or("").trim().to_string();
            let mut found: Vec<String> = vs
                .iter()
                .filter(|v| !v.is_empty() && body.contains(v.as_str()))
                .cloned()
                .collect();
            found.sort();
            if found.is_empty() {
                misses += 1;
                let mut variants: Vec<String> = vs.iter().cloned().collect();
                variants.sort();
                let msg = format!(
                    "正文缺登记译法（告警）: {} 的「{}」未见于 {}",
                    row.term,
                    variants.join("／"),
                    d
                );
                warnings.push(Diagnostic::warn("TERM_DOC_MISS", msg));
                ledger_rows.push(ledger_row(d, &row.term, &row.trans, &variants, &head, "missing"));
            } else if row.trans.contains("亦作") && !head.is_empty() && vs.contains(&head) && !found.contains(&head) {
                ripples += 1;
                warnings.push(Diagnostic::warn(
                    "TERM_DOC_RIPPLE",
                    format!(
                        "正文主译待对齐（涟漪）: {} 于 {} 用「{}」，主译「{}」未落地",
                        row.term,
                        d,
                        found.join("／"),
                        head
                    ),
                ));
                ledger_rows.push(ledger_row(d, &row.term, &row.trans, &found, &head, "ripple"));
            }
        }
    }
    let mut ledger_path = serde_json::Value::Null;
    if let Some(p) = ledger {
        let path = if Path::new(p).is_absolute() {
            std::path::PathBuf::from(p)
        } else {
            root.join(p)
        };
        let body = json!({
            "schema": LEDGER_SCHEMA,
            "at": crate::checks::en_source::utc_now_iso(),
            "docs": docs,
            "rows": ledger_rows,
        });
        let text = match serde_json::to_string_pretty(&body) {
            Ok(t) => format!("{t}\n"),
            Err(e) => {
                return Envelope::new("check.terms.docs", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_TERMS_LEDGER",
                    format!("台账序列化失败：{e}"),
                )]);
            }
        };
        if let Err(e) = atomic_write(&path, &text) {
            return Envelope::new("check.terms.docs", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_TERMS_LEDGER", format!("写台账失败：{e}"))]);
        }
        ledger_path = json!(p);
    }
    Envelope::new("check.terms.docs", EXIT_OK)
        .with_warnings(warnings)
        .with_data(json!({
            "docs": docs.len(),
            "misses": misses,
            "ripples": ripples,
            "note": "定点核销缺译法只告警；退出码由登记册自洽硬错误决定",
            "ledger": ledger_path,
        }))
}

/// 台账行骨架：事实字段填好，判读字段留空（specs/031 FR-1）。
pub(crate) fn ledger_row(doc: &str, term: &str, trans: &str, variants: &[String], head: &str, status: &str) -> Value {
    let mut variants = variants.to_vec();
    variants.sort();
    json!({
        "doc": doc,
        "term": term,
        "translation": trans,
        "variants": variants,
        "head": head,
        "status": status,
        "d_class": "",
        "exit": "",
        "evidence": "",
        "source": "",
        "reviewer": "",
    })
}

/// 台账闭合校验（specs/031 FR-2）：D 类／三出口／处置依据／查证凭证／复核人。
pub(crate) fn check_ledger(root: &Path, path: &str) -> Envelope {
    let target = if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        root.join(path)
    };
    let text = match fs::read_to_string(&target) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("check.terms.ledger", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                "E_LEDGER_UNREADABLE",
                format!("台账不可读: {path}（{e}）"),
            )]);
        }
    };
    let data: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            return Envelope::new("check.terms.ledger", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
                "E_LEDGER_UNREADABLE",
                format!("台账不可读: {path}（{e}）"),
            )]);
        }
    };
    let mut errs: Vec<String> = Vec::new();
    if data.get("schema").and_then(Value::as_str) != Some(LEDGER_SCHEMA) {
        errs.push(format!("schema 应为 {LEDGER_SCHEMA}"));
    }
    let rows = data.get("rows").and_then(Value::as_array).cloned().unwrap_or_default();
    if data.get("rows").and_then(Value::as_array).is_none() {
        errs.push("rows 缺失或不是列表".to_string());
    }
    let cell =
        |row: &Value, key: &str| -> String { row.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string() };
    for (idx, row) in rows.iter().enumerate() {
        if !row.is_object() {
            errs.push(format!("第 {} 行不是对象", idx + 1));
            continue;
        }
        let term = cell(row, "term");
        let doc = cell(row, "doc");
        let d_class = cell(row, "d_class");
        let exit_ = cell(row, "exit");
        let evidence = cell(row, "evidence");
        let source = cell(row, "source");
        let reviewer = cell(row, "reviewer");
        let tag = format!(
            "第 {} 行（{} → {}）",
            idx + 1,
            if term.is_empty() { "?" } else { &term },
            if doc.is_empty() { "?" } else { &doc }
        );
        if term.is_empty() || doc.is_empty() {
            errs.push(format!("{tag} 缺 term/doc"));
        }
        if !D_CLASSES.contains(&d_class.as_str()) {
            errs.push(format!(
                "{tag} d_class 须为 {} 之一（现为 {d_class:?}）",
                D_CLASSES.join("/")
            ));
        }
        if !LEDGER_EXITS.contains(&exit_.as_str()) {
            errs.push(format!(
                "{tag} exit 须为 {} 之一（现为 {exit_:?}）",
                LEDGER_EXITS.join("/")
            ));
        }
        if evidence.is_empty() {
            errs.push(format!("{tag} 缺 evidence（处置依据）"));
        }
        if matches!(d_class.as_str(), "D3" | "D4" | "D5") && source.is_empty() {
            errs.push(format!("{tag} D3–D5 须填 source（来源+条目/URL+日期）"));
        }
        if exit_ == "exempt" && reviewer.is_empty() {
            errs.push(format!("{tag} 豁免须填 reviewer（复核人）"));
        }
    }
    let mut envelope = Envelope::new(
        "check.terms.ledger",
        if errs.is_empty() { EXIT_OK } else { EXIT_VIOLATION },
    )
    .with_data(json!({"rows": rows.len(), "violations": errs.len()}));
    if !errs.is_empty() {
        envelope = envelope.with_errors(
            errs.into_iter()
                .map(|e| Diagnostic::error("E_LEDGER", format!("台账违例: {e}")))
                .collect(),
        );
    }
    envelope
}
