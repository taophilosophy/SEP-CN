//! q5 计量扫描器（064 T090；`tools/measure_audit.py` 移植）。
//! 机检做形态与白名单，人审判换算与语境；`--init` 写 `state/axis/<slug>.measure.json`。

use crate::axis;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static NUM_UNIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)\s*([A-Za-zµμ°Ω%‰′″][A-Za-z0-9µμ°Ω/·^²³⁻¹′″]*)").unwrap());
static RANGE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)\s*([-–—~～])\s*(\d+(?:[.,]\d+)?)\s*([A-Za-zµμ°Ω%‰/²³]*)").unwrap());
static BAD_M2: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Za-z]+)\s*\^\s*([23])\b|\b([a-z]+)([23])\b").unwrap());
static CITE_BEFORE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:[0-9]{3,4}[a-z]?|chaps?|chapters?|pp?\.|页)[[:space:]]*$").unwrap());

fn default_units() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    for (k, v) in [
        ("km", "length"),
        ("m", "length"),
        ("cm", "length"),
        ("mm", "length"),
        ("µm", "length"),
        ("nm", "length"),
        ("mile", "length"),
        ("mi", "length"),
        ("ft", "length"),
        ("in", "length"),
        ("yd", "length"),
        ("kg", "mass"),
        ("g", "mass"),
        ("mg", "mass"),
        ("t", "mass"),
        ("lb", "mass"),
        ("oz", "mass"),
        ("s", "time"),
        ("min", "time"),
        ("h", "time"),
        ("d", "time"),
        ("°C", "temperature"),
        ("°F", "temperature"),
        ("K", "temperature"),
        ("m²", "area"),
        ("m³", "volume"),
        ("L", "volume"),
        ("mL", "volume"),
        ("ha", "area"),
        ("acre", "area"),
        ("m/s", "speed"),
        ("km/h", "speed"),
        ("mph", "speed"),
        ("J", "energy"),
        ("kJ", "energy"),
        ("W", "power"),
        ("kW", "power"),
        ("kWh", "energy"),
        ("cal", "energy"),
        ("kcal", "energy"),
        ("Pa", "pressure"),
        ("kPa", "pressure"),
        ("bar", "pressure"),
        ("atm", "pressure"),
        ("Hz", "frequency"),
        ("kHz", "frequency"),
        ("MHz", "frequency"),
        ("GHz", "frequency"),
        ("V", "voltage"),
        ("A", "current"),
        ("Ω", "resistance"),
        ("mol", "amount"),
        ("N", "force"),
        ("%", "ratio"),
        ("‰", "ratio"),
        ("°", "angle"),
        ("′", "angle"),
        ("″", "angle"),
    ] {
        m.insert(k, v);
    }
    m
}

fn default_bad() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    for (k, v) in [
        ("KM", "km"),
        ("KG", "kg"),
        ("ML", "mL"),
        ("CM", "cm"),
        ("MM", "mm"),
        ("HZ", "Hz"),
        ("KHZ", "kHz"),
        ("MHZ", "MHz"),
        ("GHZ", "GHz"),
        ("KW", "kW"),
        ("KWH", "kWh"),
        ("PA", "Pa"),
        ("KPA", "kPa"),
    ] {
        m.insert(k, v);
    }
    m
}

struct Tables {
    units: HashMap<String, String>,
    bad: HashMap<String, String>,
    no_space: HashSet<String>,
}

fn load_tables(root: &Path) -> Tables {
    let mut units: HashMap<String, String> = default_units()
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut bad: HashMap<String, String> = default_bad()
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let mut no_space: HashSet<String> = ["%", "‰", "°", "′", "″"].iter().map(|x| x.to_string()).collect();
    let path = root.join("tools").join("data").join("units.json");
    if let Some(text) = axis::read_doc(&path)
        && let Ok(v) = serde_json::from_str::<Value>(&text)
    {
        if let Some(m) = v.get("units").and_then(|x| x.as_object()) {
            for (k, val) in m {
                if let Some(s) = val.as_str() {
                    units.insert(k.clone(), s.to_string());
                }
            }
        }
        if let Some(m) = v.get("bad_form").and_then(|x| x.as_object()) {
            for (k, val) in m {
                if let Some(s) = val.as_str() {
                    bad.insert(k.clone(), s.to_string());
                }
            }
        }
        if let Some(a) = v.get("no_space_ok").and_then(|x| x.as_array()) {
            for x in a {
                if let Some(s) = x.as_str() {
                    no_space.insert(s.to_string());
                }
            }
        }
    }
    Tables { units, bad, no_space }
}

#[derive(Debug, Clone, Serialize)]
struct Issue {
    rule: &'static str,
    line: usize,
    detail: String,
    verdict: String,
}

#[derive(Debug, Clone, Serialize)]
struct Measure {
    id: String,
    loc: String,
    value: String,
    unit: String,
    quantity: String,
    canonical: String,
    verdict: String,
    reviewer: String,
    note: String,
}

#[derive(Debug, Clone, Serialize)]
struct RangeItem {
    line: usize,
    dash: String,
    text: String,
}

#[derive(Debug, Clone, Serialize)]
struct Manifest {
    schema: &'static str,
    slug: String,
    items: Vec<Measure>,
    ranges: Vec<RangeItem>,
    issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
struct FileReport {
    path: String,
    slug: String,
    measures: usize,
    issues: usize,
    samples: Vec<Issue>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    files: Vec<FileReport>,
    problems: Vec<String>,
}

fn classify(tables: &Tables, sym: &str) -> (String, Option<&'static str>) {
    if tables.units.contains_key(sym) {
        return (sym.to_string(), None);
    }
    if let Some(v) = tables.bad.get(sym) {
        return (v.clone(), Some("M-1"));
    }
    if let Some(stripped) = sym.strip_suffix('.') {
        return (stripped.to_string(), Some("M-4"));
    }
    (sym.to_string(), None)
}

fn line_of(text: &str, byte_pos: usize) -> usize {
    text[..byte_pos].matches('\n').count() + 1
}

fn scan_text(text: &str, slug: &str, tables: &Tables) -> Manifest {
    let masked = axis::protect(text);
    let mut items = Vec::new();
    let mut issues = Vec::new();
    for c in NUM_UNIT.captures_iter(&masked) {
        let Some(m) = c.get(0) else { continue };
        let prev = masked[..m.start()].chars().next_back();
        if prev.is_some_and(|ch| ch.is_alphanumeric() || ch == '_' || ch == '.') {
            continue;
        }
        let val = c.get(1).map(|x| x.as_str().to_string()).unwrap_or_default();
        let sym = c.get(2).map(|x| x.as_str().to_string()).unwrap_or_default();
        if val.len() == 4
            && val.chars().all(|x| x.is_ascii_digit())
            && sym.len() == 1
            && sym.chars().all(|x| x.is_ascii_lowercase())
        {
            continue;
        }
        let plural = sym.ends_with('s') && tables.units.contains_key(&sym[..sym.len() - 1]);
        let (mut norm, mut prob) = classify(tables, &sym);
        if plural {
            norm = sym[..sym.len() - 1].to_string();
            prob = Some("M-1");
        }
        if !tables.units.contains_key(&sym) && !tables.bad.contains_key(&sym) && !plural {
            continue;
        }
        let line_no = line_of(&masked, m.start());
        if let Some(rule) = prob {
            issues.push(Issue {
                rule,
                line: line_no,
                detail: format!("{val}{sym} → {norm}"),
                verdict: "pending".to_string(),
            });
        }
        if !tables.no_space.contains(&sym) {
            let g1 = c.get(1).map(|x| x.end()).unwrap_or(m.start());
            let g2 = c.get(2).map(|x| x.start()).unwrap_or(g1);
            let gap = &masked[g1..g2];
            if gap != " " {
                issues.push(Issue {
                    rule: "M-2",
                    line: line_no,
                    detail: format!("{val}{sym} 数值与单位间应恰一个空格"),
                    verdict: "pending".to_string(),
                });
            }
        }
        let quantity = tables.units.get(&norm).cloned().unwrap_or_default();
        let canonical = if tables.no_space.contains(&norm) {
            val.clone()
        } else {
            format!("{val} {norm}")
        };
        items.push(Measure {
            id: format!("m-{slug}-{:03}", items.len() + 1),
            loc: format!("L{line_no}"),
            value: val,
            unit: norm,
            quantity,
            canonical,
            verdict: "pending".to_string(),
            reviewer: String::new(),
            note: String::new(),
        });
    }
    for c in BAD_M2.captures_iter(&masked) {
        let Some(m) = c.get(0) else { continue };
        let mut base = "";
        let mut is_tight = false;
        if let Some(t) = c.get(3) {
            base = t.as_str();
            is_tight = true;
        }
        if let Some(s) = c.get(1) {
            base = s.as_str();
        }
        // 只在上标位候选的底是单位符号（小写）或已知误写单位时判 M-4；AC2／A2／fig2 等代号不判。
        if is_tight && !base.chars().all(|c| c.is_ascii_lowercase()) {
            continue;
        }
        if !tables.units.contains_key(base) && !tables.bad.contains_key(base) {
            continue;
        }
        let line_no = line_of(&masked, m.start());
        issues.push(Issue {
            rule: "M-4",
            line: line_no,
            detail: format!("{}（应上标）", m.as_str()),
            verdict: "pending".to_string(),
        });
    }
    let lines: Vec<&str> = text.lines().collect();
    let mut biblio_at: Vec<bool> = Vec::new();
    let mut in_biblio = false;
    for line in &lines {
        if line.trim_start().starts_with('#') {
            in_biblio =
                line.contains("参考文献") || line.contains("Bibliography") || line.contains("References（引用注释）");
        }
        biblio_at.push(in_biblio);
    }
    let mut ranges = Vec::new();
    for c in RANGE.captures_iter(&masked) {
        let Some(m) = c.get(0) else { continue };
        let line_no = line_of(&masked, m.start());
        if biblio_at.get(line_no.saturating_sub(1)).copied().unwrap_or(false) {
            continue;
        }
        // 页码引注（如“（Gaut 2010: 60–97）”“（第 240–241 页）”）不是数值范围，不入 M-6 混用比较。
        let before = masked[..m.start()].trim_end();
        let prev_ns = before.chars().next_back();
        let mut page_ref = prev_ns.is_some_and(|ch| {
            ch == ':' || ch == '：' || ch == ',' || ch == '，' || ch == '第' || ch == ';' || ch == '；'
        });
        if masked[m.end()..].trim_start().starts_with("页") || CITE_BEFORE_RE.is_match(before) {
            page_ref = true;
        }
        if page_ref {
            continue;
        }
        ranges.push(RangeItem {
            line: line_no,
            dash: c.get(2).map(|x| x.as_str().to_string()).unwrap_or_default(),
            text: m.as_str().to_string(),
        });
    }
    let dash_set: BTreeSet<String> = ranges.iter().map(|r| r.dash.clone()).collect();
    if dash_set.len() > 1 {
        issues.push(Issue {
            rule: "M-6",
            line: ranges.first().map(|r| r.line).unwrap_or(0),
            detail: format!(
                "数值范围连接号混用：{}",
                dash_set.into_iter().collect::<Vec<_>>().join("／")
            ),
            verdict: "pending".to_string(),
        });
    }
    let mut by_q: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for it in &items {
        if !it.quantity.is_empty() {
            by_q.entry(it.quantity.clone()).or_default().insert(it.unit.clone());
        }
    }
    for (q, us) in by_q {
        if us.len() > 1 {
            issues.push(Issue {
                rule: "M-5",
                line: 0,
                detail: format!("同量多单位 {q}：{}", us.into_iter().collect::<Vec<_>>().join("／")),
                verdict: "pending".to_string(),
            });
        }
    }
    Manifest {
        schema: "measure-manifest/v1",
        slug: slug.to_string(),
        items,
        ranges,
        issues,
    }
}

fn report_path(root: &Path, slug: &str) -> PathBuf {
    root.join("state").join("axis").join(format!("{slug}.measure.json"))
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("measure");
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换失败 {}：{e}", path.display()));
    }
    Ok(())
}

fn merge(root: &Path, fresh: &mut Manifest) {
    let Some(text) = axis::read_doc(&report_path(root, &fresh.slug)) else {
        return;
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    let mut old: HashMap<(String, u64, String), String> = HashMap::new();
    for it in data.get("issues").and_then(|x| x.as_array()).into_iter().flatten() {
        let k = (
            it.get("rule").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            it.get("line").and_then(|x| x.as_u64()).unwrap_or(0),
            it.get("detail").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        );
        old.insert(k, it.get("verdict").and_then(|x| x.as_str()).unwrap_or("").to_string());
    }
    for it in &mut fresh.issues {
        let k = (it.rule.to_string(), it.line as u64, it.detail.clone());
        if let Some(v) = old.get(&k)
            && !v.is_empty()
            && v != "pending"
        {
            it.verdict = v.clone();
        }
    }
}

fn gate(root: &Path, slug: &str) -> Vec<String> {
    let Some(text) = axis::read_doc(&report_path(root, slug)) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let mut probs = Vec::new();
    for it in data.get("issues").and_then(|x| x.as_array()).into_iter().flatten() {
        let rule = it.get("rule").and_then(|x| x.as_str()).unwrap_or("");
        let verdict = it.get("verdict").and_then(|x| x.as_str()).unwrap_or("");
        if ["M-1", "M-2", "M-4", "M-5"].contains(&rule) && (verdict.is_empty() || verdict == "pending") {
            probs.push(format!(
                "{rule}@{} 未处置",
                it.get("line").map(|x| x.to_string()).unwrap_or_default()
            ));
        }
    }
    probs.truncate(80);
    probs
}

pub fn run(root: &Path, paths: Option<&[String]>, init: bool, gate_flag: bool, out: Option<&str>) -> Envelope {
    if let Some(paths) = paths {
        let missing: Vec<String> = paths
            .iter()
            .filter(|p| {
                let path = Path::new(p.as_str());
                let full = if path.is_absolute() {
                    path.to_path_buf()
                } else {
                    root.join(path)
                };
                !full.is_file()
            })
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Envelope::new("audit.measure", EXIT_INPUT_MISSING).with_errors(
                missing
                    .into_iter()
                    .map(|p| Diagnostic::error("E_READ", format!("读取失败：{p}")))
                    .collect(),
            );
        }
    }
    let targets = axis::target_paths(root, paths);
    if targets.is_empty() && paths.is_some() {
        return Envelope::new("audit.measure", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let tables = load_tables(root);
    let fp_list = super::false_positives::List::load(root);
    let mut fp_suppressed = 0usize;
    let mut loaded: Vec<(PathBuf, String, String)> = Vec::with_capacity(targets.len());
    let mut read_errors: Vec<String> = Vec::new();
    for p in targets {
        let rel = p
            .strip_prefix(root)
            .map(|x| x.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
        match axis::read_doc(&p) {
            Some(text) => loaded.push((p, rel, text)),
            None => read_errors.push(format!("读取失败：{rel}")),
        }
    }
    if !read_errors.is_empty() {
        return Envelope::new("audit.measure", EXIT_INPUT_MISSING).with_errors(
            read_errors
                .into_iter()
                .map(|e| Diagnostic::error("E_READ", e))
                .collect(),
        );
    }
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut init_errors: Vec<String> = Vec::new();
    for (p, rel, text) in loaded {
        let slug = axis::slug_of(&p);
        let mut data = scan_text(&text, &slug, &tables);
        let lines: Vec<&str> = text.lines().collect();
        let before = data.issues.len();
        data.issues.retain(|it| {
            let line_text = it.line.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("");
            !fp_list.suppress("measure", it.rule, &it.detail, line_text)
        });
        let suppressed_here = before - data.issues.len();
        fp_suppressed += suppressed_here;
        if init {
            merge(root, &mut data);
            let mut payload = serde_json::to_value(&data).unwrap_or(json!({}));
            payload["false_positive_list"] = fp_list.summary(suppressed_here);
            match serde_json::to_string_pretty(&payload) {
                Ok(text) => {
                    if let Err(err) = write_atomic(&report_path(root, &slug), &(text + "\n")) {
                        init_errors.push(format!("{slug}: {err}"));
                    }
                }
                Err(err) => init_errors.push(format!("{slug}: 序列化失败：{err}")),
            }
        }
        if gate_flag {
            for x in gate(root, &slug) {
                problems.push(format!("{slug}: {x}"));
            }
        }
        files.push(FileReport {
            path: rel,
            slug,
            measures: data.items.len(),
            issues: data.issues.len(),
            samples: data.issues.iter().take(6).cloned().collect(),
        });
    }
    let report = Report {
        schema: "measure-audit/v1",
        files,
        problems: problems.clone(),
    };
    let mut out_error: Option<String> = None;
    if let Some(out) = out {
        let path = root.join(out);
        match serde_json::to_string_pretty(&report) {
            Ok(text) => {
                if let Err(err) = write_atomic(&path, &(text + "\n")) {
                    out_error = Some(format!("--out 写入失败：{err}"));
                }
            }
            Err(err) => out_error = Some(format!("--out 序列化失败：{err}")),
        }
    }
    let fp_errors = fp_list.error_diagnostics();
    let gate_failed = gate_flag && !problems.is_empty();
    let init_failed = !init_errors.is_empty();
    let exit = if out_error.is_some() {
        EXIT_DATA_ERROR
    } else if !fp_errors.is_empty() || gate_failed || init_failed {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let mut payload = serde_json::to_value(&report).unwrap_or(json!({}));
    payload["false_positive_list"] = fp_list.summary(fp_suppressed);
    let mut envelope = Envelope::new("audit.measure", exit).with_data(payload);
    let mut diagnostics = fp_errors;
    if let Some(err) = out_error {
        diagnostics.push(Diagnostic::error("E_WRITE", err));
    }
    if gate_failed {
        diagnostics.push(Diagnostic::error("E_MEASURE", format!("{} 项未处置", problems.len())));
    }
    if init_failed {
        let detail = init_errors.iter().take(3).cloned().collect::<Vec<_>>().join("；");
        diagnostics.push(Diagnostic::error(
            "E_WRITE",
            format!("{} 项 init 写入失败：{detail}", init_errors.len()),
        ));
    }
    if !diagnostics.is_empty() {
        envelope = envelope.with_errors(diagnostics);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tables() -> Tables {
        Tables {
            units: default_units()
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            bad: default_bad()
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            no_space: ["%", "‰", "°", "′", "″"].iter().map(|x| x.to_string()).collect(),
        }
    }

    #[test]
    fn citation_key_not_measure() {
        let m = scan_text("这里引用 1992a 与 1971c，均非量值。", "demo", &tables());
        assert!(m.items.is_empty(), "{:?}", m.items);
        assert!(m.issues.is_empty(), "{:?}", m.issues);
    }

    #[test]
    fn units_and_spacing() {
        let m = scan_text("距离 5km，温度 25 °C，比例 25%。", "demo", &tables());
        let units: Vec<String> = m.items.iter().map(|i| i.unit.clone()).collect();
        assert_eq!(units, vec!["km", "°C", "%"]);
        let rules: Vec<(&str, usize)> = m.issues.iter().map(|i| (i.rule, i.line)).collect();
        assert!(rules.contains(&("M-2", 1)), "{rules:?}");
        assert_eq!(rules.iter().filter(|(r, _)| *r == "M-2").count(), 1);
    }

    #[test]
    fn plural_unit() {
        let m = scan_text("路程约 30 miles。", "demo", &tables());
        assert_eq!(m.items[0].unit, "mile");
        assert!(m.issues.iter().any(|i| i.rule == "M-1"));
    }

    #[test]
    fn non_unit_token_skipped() {
        let m = scan_text("5G 网络与 3D 打印都不是量值。", "demo", &tables());
        assert!(m.items.is_empty(), "{:?}", m.items);
    }

    #[test]
    fn space_ok_no_m2() {
        let m = scan_text("速度达到 5 km。", "demo", &tables());
        assert!(!m.issues.iter().any(|i| i.rule == "M-2"), "{:?}", m.issues);
    }

    #[test]
    fn m4_unit_only_not_codes() {
        let m = scan_text("面积 5 m2，代号 AC2 与图 fig2 和 A2 标签。", "demo", &tables());
        let m4: Vec<String> = m
            .issues
            .iter()
            .filter(|i| i.rule == "M-4")
            .map(|i| i.detail.clone())
            .collect();
        assert!(m4.iter().any(|d| d.contains("m2")), "{m4:?}");
        assert!(
            !m4.iter()
                .any(|d| d.contains("AC2") || d.contains("fig2") || d.contains("A2")),
            "{m4:?}"
        );
    }

    #[test]
    fn trial_g5_false_positives_skipped() {
        let m = scan_text("1920s 与 No. 5 以及 2nd 均非量值。", "demo", &tables());
        assert!(m.issues.is_empty(), "{:?}", m.issues);
        assert!(m.items.is_empty(), "{:?}", m.items);
    }

    #[test]
    fn page_citation_ranges_not_mixed_with_value_ranges() {
        let m = scan_text(
            "见（Gaut 2010: 60–97）与（第 240–241 页）；生卒 1929—2026，数值 0—50。",
            "demo",
            &tables(),
        );
        assert!(!m.issues.iter().any(|i| i.rule == "M-6"), "{:?}", m.issues);
    }

    #[test]
    fn biblio_ranges_excluded_from_m6() {
        let m = scan_text("数值 0—50。\n\n## 参考文献\n\nBook 1990: 111–115.\n", "demo", &tables());
        assert!(!m.issues.iter().any(|i| i.rule == "M-6"), "{:?}", m.issues);
    }

    use std::fs;
    use std::path::Path;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-measure-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("root");
        root
    }

    fn write_list(root: &Path, entries: &str) {
        fs::create_dir_all(root.join("tools/data")).expect("data dir");
        fs::write(
            root.join("tools/data/inspection-false-positives.json"),
            format!("{{\"version\": 3, \"updated\": \"2026-12-17\", \"entries\": [{entries}]}}"),
        )
        .expect("write list");
    }

    #[test]
    fn false_positive_list_suppresses_m2_citation_and_m6_range() {
        let root = temp_root("fp");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        fs::write(
            root.join("zh/m/test.md"),
            "## 1. 节\n\n参见 467c–8d。\n\n公元前 500—400 年，公元 100–200 年。\n\n距离 5km。\n",
        )
        .expect("write zh");
        write_list(
            &root,
            r#"{"detector":"measure","rule":"M-2","scope":"line","pattern":"[0-9]{2,4}[a-z][–—~～-][0-9]{1,2}[a-z]","reason":"fixture","date":"2026-12-17"},
               {"detector":"measure","rule":"M-6","scope":"line","pattern":"(公元前|公元|BCE|BC|AD|CE)[^。；]*[0-9][^。；]{0,20}[-–—~～][^。；]{0,20}[0-9]","reason":"fixture","date":"2026-12-05"}"#,
        );
        let paths = ["zh/m/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["false_positive_list"]["version"].as_u64(), Some(3));
        assert_eq!(env.data["false_positive_list"]["entries"].as_u64(), Some(2));
        assert_eq!(env.data["false_positive_list"]["suppressed"].as_u64(), Some(2));
        assert!(
            env.data["false_positive_list"]["errors"]
                .as_array()
                .is_some_and(|a| a.is_empty())
        );
        assert_eq!(env.data["files"][0]["issues"].as_u64(), Some(1));
        let samples = env.data["files"][0]["samples"].as_array().expect("samples");
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0]["rule"].as_str(), Some("M-2"));
        assert!(samples[0]["detail"].as_str().is_some_and(|s| s.contains("5km")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_false_positive_list_is_red() {
        let root = temp_root("fp-missing");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        fs::write(root.join("zh/m/test.md"), "## 1. 节\n\n距离 5km。\n").expect("write zh");
        let paths = ["zh/m/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "缺词表应判红");
        assert!(
            env.errors
                .iter()
                .any(|e| { e.code == "E_FALSE_POSITIVES" && e.message.contains("词表缺失") }),
            "{:?}",
            env.errors
        );
        assert!(
            env.data["false_positive_list"]["errors"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_str().is_some_and(|s| s.contains("词表缺失"))))
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    struct FileLock {
        _file: fs::File,
    }

    #[cfg(windows)]
    fn lock_read_denied(path: &Path) -> FileLock {
        use std::os::windows::fs::OpenOptionsExt;
        let file = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("锁定文件失败");
        FileLock { _file: file }
    }

    #[cfg(unix)]
    struct FileLock {
        path: std::path::PathBuf,
    }

    #[cfg(unix)]
    fn lock_read_denied(path: &Path) -> FileLock {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("修改权限失败");
        FileLock {
            path: path.to_path_buf(),
        }
    }

    #[cfg(unix)]
    impl Drop for FileLock {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o644));
        }
    }

    #[cfg(any(windows, unix))]
    #[test]
    fn measure_read_failure_is_explicit_error() {
        let root = temp_root("unreadable");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        let file = root.join("zh/m/test.md");
        fs::write(&file, "## 1. 节\n\n距离 5km。\n").expect("write zh");
        write_list(&root, "");
        let paths = ["zh/m/test.md".to_string()];
        let lock = lock_read_denied(&file);
        let env = run(&root, Some(&paths[..]), false, false, None);
        drop(lock);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "读失败应显式报错：{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_READ" && e.message.contains("zh/m/test.md")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn measure_init_write_failure_is_reported() {
        let root = temp_root("init-fail");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        fs::write(root.join("zh/m/test.md"), "## 1. 节\n\n距离 5km。\n").expect("write zh");
        write_list(&root, "");
        // state/axis 位置被普通文件占据 → create_dir_all 失败
        fs::create_dir_all(root.join("state")).expect("state dir");
        fs::write(root.join("state/axis"), "阻塞目录").expect("blocker");
        let paths = ["zh/m/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), true, false, None);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "init 写入失败必须报错，不得假绿");
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_WRITE" && e.message.contains("init")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn measure_init_write_is_atomic_and_leaves_no_tmp() {
        let root = temp_root("init-atomic");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        fs::write(root.join("zh/m/test.md"), "## 1. 节\n\n距离 5km。\n").expect("write zh");
        write_list(&root, "");
        let paths = ["zh/m/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), true, false, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let report = root.join("state/axis/test.measure.json");
        let text = fs::read_to_string(&report).expect("read report");
        let value: Value = serde_json::from_str(&text).expect("report json");
        assert_eq!(value["schema"], "measure-manifest/v1");
        let leftovers: Vec<String> = fs::read_dir(root.join("state/axis"))
            .expect("list state")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn measure_explicit_missing_path_is_error_not_silently_skipped() {
        let root = temp_root("partial-missing");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        fs::write(root.join("zh/m/test.md"), "## 1. 节\n\n距离 5 km。\n").expect("write zh");
        write_list(&root, "");
        let paths = ["zh/m/test.md".to_string(), "zh/m/nope.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, None);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_READ" && e.message.contains("zh/m/nope.md")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn measure_out_write_is_atomic_and_reports_failure() {
        let root = temp_root("out");
        fs::create_dir_all(root.join("zh/m")).expect("zh dir");
        fs::write(root.join("zh/m/test.md"), "## 1. 节\n\n距离 5 km。\n").expect("write zh");
        write_list(&root, "");
        let paths = ["zh/m/test.md".to_string()];
        fs::write(root.join("blocked"), "file blocks dir").expect("blocker");
        let env = run(&root, Some(&paths[..]), false, false, Some("blocked/report.json"));
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_WRITE" && e.message.contains("--out")),
            "{:?}",
            env.errors
        );
        fs::remove_file(root.join("blocked")).unwrap();
        let env = run(&root, Some(&paths[..]), false, false, Some("blocked/report.json"));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let text = fs::read_to_string(root.join("blocked/report.json")).expect("out report");
        assert!(text.contains("\"schema\": \"measure-audit/v1\""), "{text}");
        assert!(
            fs::read_dir(root.join("blocked"))
                .expect("list out")
                .filter_map(Result::ok)
                .all(|e| !e.file_name().to_string_lossy().contains(".tmp")),
            "残留临时文件"
        );
        let _ = fs::remove_dir_all(&root);
    }
}
