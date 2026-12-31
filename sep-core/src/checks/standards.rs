//! 规范对齐公理化判定器（自 `specs/046-standards-compliance/bin/verify_standards.py` 迁移）。
//!
//! 三性质＋V5：充分性（owner+tool）、一致性（id 唯一）、完备性（五类覆盖）、
//! 规则正文标准号可解析到登记册（cited.std_key／not_adopted.std）。

use crate::{EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static STD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:^|[^A-Za-z0-9])((?:(?:ASTM|SAE)\s*[A-Z]\s*\d+(?:\.\d+)?(?:[.\-]\d+)?(?:_\d+)?|(?:GB/T|GB|CY/T|DA/T|ISO/IEC/IEEE|ISO/IEC|ISO)\s*\d+(?:\.\d+)?(?:[.\-]\d+)?))",
    )
    .unwrap()
});
static STD_BASE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(ISO/IEC/IEEE|ISO/IEC|ISO|GB/T|GB|CY/T|DA/T|ASTM|SAE)\s*([A-Z]?\s*[0-9]+(?:\.[0-9]+)?)").unwrap()
});
static YEAR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.*?)[-:](\d{4})$").unwrap());
static DOT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.*?)\.\d+(-\d+)?$").unwrap());
static DASH_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(.*?)-\d+$").unwrap());
static LOCAL_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|[^A-Za-z0-9_./-])((?:rules|specs|sep-core|baseline|tools|state)/[A-Za-z0-9_./-]+)").unwrap()
});

const FLOW_STAGES: [&str; 5] = ["翻译质量", "校对", "参考文献", "工具链安全", "合规"];

/// 规则正文标准号 token（V5 与 check stages ST13 共用同一解析）。
pub(crate) fn std_tokens(text: &str) -> Vec<String> {
    STD_RE
        .captures_iter(text)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

/// 标准号规范化基：前缀＋编号（去年版／修订后缀）；V5 与 ST13 共用。
pub(crate) fn std_base(s: &str) -> String {
    if let Some(c) = STD_BASE_RE.captures(s) {
        format!("{} {}", &c[1], c[2].replace(' ', ""))
    } else {
        s.trim().to_string()
    }
}

fn variants(tok: &str) -> BTreeSet<String> {
    let mut t = tok.trim().to_string();
    let mut out = BTreeSet::new();
    out.insert(t.clone());
    if let Some(c) = YEAR_RE.captures(&t) {
        let g = c.get(1).map_or("", |x| x.as_str()).to_string();
        out.insert(g.clone());
        t = g;
    }
    if let Some(c) = DOT_RE.captures(&t) {
        out.insert(c.get(1).map_or("", |x| x.as_str()).to_string());
    }
    if let Some(c) = DASH_RE.captures(&t) {
        out.insert(c.get(1).map_or("", |x| x.as_str()).to_string());
    }
    out.into_iter().map(|x| x.replace(' ', "")).collect()
}

fn rules_texts(root: &Path) -> Result<Vec<(String, String)>, String> {
    let base = root.join("rules");
    if !base.is_dir() {
        return Err(format!("规则目录缺失：{}", base.display()));
    }
    let mut out = Vec::new();
    walk(&base, &base, &mut out)?;
    if out.is_empty() {
        return Err(format!("规则目录无 md 文件：{}", base.display()));
    }
    Ok(out)
}

fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, String)>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("读规则目录 {} 失败：{e}", dir.display()))?;
    let mut entries: Vec<_> = rd
        .map(|e| {
            e.map(|e| e.path())
                .map_err(|err| format!("遍历规则目录 {} 失败：{err}", dir.display()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    entries.sort();
    for p in entries {
        if p.is_dir() {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            if name == "adr" || name == "reference" {
                continue;
            }
            walk(base, &p, out)?;
        } else if p.extension().is_some_and(|x| x == "md") {
            let text = std::fs::read_to_string(&p).map_err(|e| format!("读规则文件 {} 失败：{e}", p.display()))?;
            let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            out.push((rel, text));
        }
    }
    Ok(())
}

fn citation_resolution(cited: &[Value], not_adopted: &[Value], texts: &[(String, String)]) -> Vec<String> {
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for c in cited {
        for k in c["std_key"].as_array().into_iter().flatten() {
            if let Some(s) = k.as_str() {
                keys.insert(s.replace(' ', ""));
            }
        }
    }
    for n in not_adopted {
        let std = n["std"].as_str().unwrap_or("");
        let first = std.split('（').next().unwrap_or(std);
        keys.extend(variants(first));
    }
    let mut unresolved: BTreeSet<String> = BTreeSet::new();
    for (name, text) in texts {
        for tok in std_tokens(text) {
            let vs = variants(&tok);
            if vs.is_disjoint(&keys) {
                unresolved.insert(format!("{name}:{tok}"));
            }
        }
    }
    unresolved.into_iter().collect()
}

/// 本地路径存在性：逐段精确匹配；缺失时允许同级唯一前缀匹配（`rules/04` → `rules/04-*.md`）。
fn local_path_exists(root: &Path, token: &str) -> bool {
    let mut cur = root.to_path_buf();
    for seg in token.split('/') {
        if seg.is_empty() {
            return false;
        }
        let exact = cur.join(seg);
        if exact.exists() {
            cur = exact;
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&cur) else {
            return false;
        };
        let prefix = format!("{seg}-");
        let mut matches: Vec<PathBuf> = rd
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
            .map(|e| e.path())
            .collect();
        matches.sort();
        match matches.as_slice() {
            [p] => cur = p.clone(),
            _ => return false,
        }
    }
    cur.exists()
}

/// adopted 条目 owner／tool 中的本地路径 token（089 SEP-059：adopted 引用的本地路径必须存在）。
fn adopted_local_paths(adopted: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for a in adopted {
        for key in ["owner", "tool"] {
            let text = a[key].as_str().unwrap_or("");
            for c in LOCAL_PATH_RE.captures_iter(text) {
                if let Some(m) = c.get(1) {
                    let tok = m.as_str().trim_end_matches(['.', ';', ',', ':', ')', '）']).to_string();
                    if !tok.is_empty() && !out.contains(&tok) {
                        out.push(tok);
                    }
                }
            }
        }
    }
    out
}

pub fn run(root: &Path) -> Envelope {
    let p = root.join("rules").join("standards.json");
    let text = match std::fs::read_to_string(&p) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.standards", EXIT_INPUT_MISSING).with_errors(vec![crate::Diagnostic::error(
                "E_STANDARDS",
                format!("读 {} 失败: {err}", p.display()),
            )]);
        }
    };
    let d: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(err) => {
            return Envelope::new("check.standards", EXIT_INPUT_MISSING).with_errors(vec![crate::Diagnostic::error(
                "E_STANDARDS",
                format!("{} 非法 JSON: {err}", p.display()),
            )]);
        }
    };
    let adopted: Vec<Value> = d["adopted"].as_array().cloned().unwrap_or_default();
    let categories: Value = d["categories"].clone();

    let bad_suff: Vec<String> = adopted
        .iter()
        .filter(|a| {
            a["owner"].as_str().map(|x| x.is_empty()).unwrap_or(true)
                || a["tool"].as_str().map(|x| x.is_empty()).unwrap_or(true)
        })
        .map(|a| a["id"].as_str().unwrap_or("").to_string())
        .collect();
    let mut ids: Vec<String> = adopted
        .iter()
        .map(|a| a["id"].as_str().unwrap_or("").to_string())
        .collect();
    let missing_id: Vec<usize> = adopted
        .iter()
        .enumerate()
        .filter(|(_, a)| a["id"].as_str().map(|s| s.trim().is_empty()).unwrap_or(true))
        .map(|(i, _)| i)
        .collect();
    ids.sort();
    let dup: Vec<String> = ids.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0].clone()).collect();
    let cats = categories.as_object().cloned().unwrap_or_default();
    let empty: Vec<String> = cats
        .iter()
        .filter(|(_, v)| v.as_array().map(|a| a.is_empty()).unwrap_or(true))
        .map(|(k, _)| k.clone())
        .collect();
    let missing_stage: Vec<String> = FLOW_STAGES
        .iter()
        .filter(|k| !cats.contains_key(**k))
        .map(|k| k.to_string())
        .collect();
    let texts = match rules_texts(root) {
        Ok(t) => t,
        Err(err) => {
            return Envelope::new("check.standards", EXIT_INPUT_MISSING)
                .with_errors(vec![crate::Diagnostic::error("E_STANDARDS", err)]);
        }
    };
    let unresolved = citation_resolution(
        d["cited"].as_array().map(|x| x.as_slice()).unwrap_or(&[]),
        d["not_adopted"].as_array().map(|x| x.as_slice()).unwrap_or(&[]),
        &texts,
    );
    // 089 SEP-059：cited 条目的 source／checked 必填（外部标准须可溯源＋有核验日期）。
    let cited_list = d["cited"].as_array().cloned().unwrap_or_default();
    let missing_prov: Vec<String> = cited_list
        .iter()
        .filter(|c| {
            c["source"].as_str().map(|s| s.trim().is_empty()).unwrap_or(true)
                || c["checked"].as_str().map(|s| s.trim().is_empty()).unwrap_or(true)
        })
        .map(|c| c["id"].as_str().unwrap_or("").to_string())
        .collect();
    // 089 SEP-059：status 不得同时写“待核”与“现行／废止”（不确定项入 note）。
    let mut status_conflicts: Vec<String> = Vec::new();
    for arr in ["adopted", "cited", "not_adopted"] {
        for c in d[arr].as_array().into_iter().flatten() {
            let status = c["status"].as_str().unwrap_or("");
            if status.contains("待核") && (status.contains("现行") || status.contains("废止")) {
                status_conflicts.push(format!("{}: {status}", c["id"].as_str().unwrap_or("?")));
            }
        }
    }
    // 089 SEP-059：adopted 引用的本地路径必须存在。
    let mut adopted_paths = adopted_local_paths(&adopted);
    adopted_paths.sort();
    let missing_local_paths: Vec<String> = adopted_paths
        .iter()
        .filter(|t| !local_path_exists(root, t))
        .cloned()
        .collect();

    let mut rows = Vec::new();
    rows.push(json!({
        "prop": "充分性", "name": "每条采纳项有 owner+tool 承接",
        "ok": bad_suff.is_empty(),
        "detail": if bad_suff.is_empty() { "缺承接=无".to_string() } else { format!("缺承接={bad_suff:?}") },
    }));
    rows.push(json!({
        "prop": "一致性", "name": "登记 id 非空且唯一（单射）",
        "ok": dup.is_empty() && missing_id.is_empty(),
        "detail": if dup.is_empty() && missing_id.is_empty() {
            "重复=无；缺id=无".to_string()
        } else {
            format!("重复={dup:?}；缺id下标={missing_id:?}")
        },
    }));
    rows.push(json!({
        "prop": "完备性", "name": "五类规范覆盖流程环节",
        "ok": empty.is_empty() && missing_stage.is_empty(),
        "detail": json!({"empty": empty, "missing_stage": missing_stage}).to_string(),
    }));
    rows.push(json!({
        "prop": "V5", "name": "规则正文标准号可解析到登记册",
        "ok": unresolved.is_empty(),
        "detail": if unresolved.is_empty() {
            "未解析=无".to_string()
        } else {
            format!("未解析={:?}", unresolved.iter().take(8).collect::<Vec<_>>())
        },
    }));
    rows.push(json!({
        "prop": "V6", "name": "cited 条目 source／checked 必填",
        "ok": missing_prov.is_empty(),
        "detail": if missing_prov.is_empty() {
            "缺溯源=无".to_string()
        } else {
            format!("缺溯源={missing_prov:?}")
        },
    }));
    rows.push(json!({
        "prop": "V7", "name": "status 不得同时含“待核”与“现行／废止”",
        "ok": status_conflicts.is_empty(),
        "detail": if status_conflicts.is_empty() {
            "冲突=无".to_string()
        } else {
            format!("冲突={status_conflicts:?}")
        },
    }));
    rows.push(json!({
        "prop": "V8", "name": "adopted 引用的本地路径存在",
        "ok": missing_local_paths.is_empty(),
        "detail": if missing_local_paths.is_empty() {
            format!("已核路径={}", adopted_paths.len())
        } else {
            format!("缺失={missing_local_paths:?}")
        },
    }));
    let failed = rows.iter().filter(|r| !r["ok"].as_bool().unwrap_or(false)).count();
    let code = if failed == 0 { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.standards", code).with_data(json!({
        "total": rows.len(),
        "passed": rows.len() - failed,
        "failed": failed,
        "adopted": adopted.len(),
        "results": rows,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-std-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn variants_strip_year_dot_and_dash() {
        let v = variants("ISO 30300:2025");
        assert!(v.contains("ISO30300:2025"));
        assert!(v.contains("ISO30300"));
        let v = variants("GB/T 1234-2020");
        assert!(v.contains("GB/T1234-2020"));
        assert!(v.contains("GB/T1234"));
        let v = variants("GB/T 15834.1-2011");
        assert!(v.contains("GB/T15834.1-2011"));
        assert!(v.contains("GB/T15834.1"));
        assert!(v.contains("GB/T15834"));
    }

    #[test]
    fn citation_resolution_flags_unknown_standard() {
        let cited = vec![json!({"std_key": ["GB/T 15834-2011"]})];
        let not_adopted = Vec::new();
        let texts = vec![(
            "01.md".to_string(),
            "适用 GB/T 15834-2011 与 ISO 99999:2025。".to_string(),
        )];
        let un = citation_resolution(&cited, &not_adopted, &texts);
        assert_eq!(un.len(), 1);
        assert!(un[0].contains("ISO 99999"), "{un:?}");
    }

    #[test]
    fn citation_resolution_resolves_not_adopted_and_variants() {
        let cited = Vec::new();
        let not_adopted = vec![json!({"std": "ISO 860:2007（待核）"})];
        let texts = vec![(
            "02.md".to_string(),
            "参考 ISO 860-2007 与 GB/T 15834-2011。".to_string(),
        )];
        let un = citation_resolution(&cited, &not_adopted, &texts);
        // ISO 860 命中 not_adopted；GB/T 15834 未登记 → 未解析
        assert!(un.iter().any(|x| x.contains("GB/T 15834-2011")));
        assert!(!un.iter().any(|x| x.contains("ISO 860")));
    }

    fn fixture(tag: &str, standards_json: &str, rules_md: &str) -> std::path::PathBuf {
        let root = unique(tag);
        fs::create_dir_all(root.join("rules")).expect("rules dir");
        fs::write(root.join("rules/standards.json"), standards_json).expect("standards.json");
        fs::write(root.join("rules/example.md"), rules_md).expect("rules md");
        // 夹具里的 adopted 路径 token（rules/04、rules/03）按前缀匹配需要对应文件存在。
        fs::write(root.join("rules/04-fixture.md"), "# fixture\n").expect("rules/04 fixture");
        fs::write(root.join("rules/03-fixture.md"), "# fixture\n").expect("rules/03 fixture");
        root
    }

    fn valid_json() -> String {
        json!({
            "adopted": [
                {"id": "A1", "owner": "rules/04", "tool": "sep"},
                {"id": "A2", "owner": "rules/03", "tool": "sep termbase"}
            ],
            "categories": {
                "翻译质量": ["A1"],
                "校对": ["A1"],
                "参考文献": ["A2"],
                "工具链安全": ["A2"],
                "合规": ["A1"]
            },
            "cited": [{"id": "K1", "std_key": ["GB/T 15834-2011"], "status": "现行", "source": "example", "checked": "2026-12-31"}],
            "not_adopted": [{"std": "ISO 860:2007"}]
        })
        .to_string()
    }

    #[test]
    fn run_passes_on_well_formed_fixture() {
        let root = fixture("ok", &valid_json(), "本规则引用 GB/T 15834-2011。\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["failed"], 0);
        assert_eq!(env.data["total"], 7);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_flags_missing_provenance_status_conflict_and_missing_path() {
        let mut v: Value = serde_json::from_str(&valid_json()).expect("json");
        v["cited"][0]["source"] = json!("");
        v["cited"][0]["status"] = json!("现行（复审结论待核）");
        v["adopted"][0]["tool"] = json!("specs/999-missing/result.json");
        let root = fixture("prov", &v.to_string(), "本规则引用 GB/T 15834-2011。\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["failed"], 3, "{:?}", env.data);
        let rows = env.data["results"].as_array().expect("results");
        for prop in ["V6", "V7", "V8"] {
            let row = rows.iter().find(|r| r["prop"] == prop).expect(prop);
            assert_eq!(row["ok"], false, "{prop}: {row}");
        }
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_fails_on_missing_owner_and_duplicate_id() {
        let mut v: Value = serde_json::from_str(&valid_json()).expect("json");
        v["adopted"][0]["owner"] = json!("");
        v["adopted"][1]["id"] = json!("A1");
        let root = fixture("bad", &v.to_string(), "GB/T 15834-2011\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["failed"], 2, "{:?}", env.data);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_fails_on_missing_category_and_unresolved_citation() {
        let mut v: Value = serde_json::from_str(&valid_json()).expect("json");
        v["categories"].as_object_mut().expect("obj").remove("合规");
        let root = fixture("miss", &v.to_string(), "引用 ISO 99999-2025。\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert!(env.data["failed"].as_u64().expect("failed") >= 2);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_missing_and_invalid_standards_json() {
        let root = unique("missing");
        fs::create_dir_all(root.join("rules")).expect("rules dir");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::write(root.join("rules/standards.json"), "not json").expect("bad json");
        let env2 = run(&root);
        assert_eq!(env2.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn std_tokens_and_base_cover_da_t_astm_sae() {
        let toks = std_tokens("DA/T 22-2015、ASTM F2575-25、SAE J2450_201608、GB/T 15834.1-2011");
        assert!(toks.iter().any(|t| t == "DA/T 22-2015"), "{toks:?}");
        assert!(toks.iter().any(|t| t == "ASTM F2575-25"), "{toks:?}");
        assert!(toks.iter().any(|t| t == "SAE J2450_201608"), "{toks:?}");
        assert_eq!(std_base("DA/T 22-2015"), "DA/T 22");
        assert_eq!(std_base("ASTM F2575-25"), "ASTM F2575");
        assert_eq!(std_base("SAE J2450_201608"), "SAE J2450");
        assert_eq!(std_base("ISO/IEC/IEEE 12207:2026"), "ISO/IEC/IEEE 12207");
        assert_eq!(std_base("GB/T 15834.1-2011"), "GB/T 15834.1");
    }

    #[test]
    fn run_reports_rules_dir_without_markdown() {
        let root = unique("no-md");
        fs::create_dir_all(root.join("rules")).expect("rules dir");
        fs::write(root.join("rules/standards.json"), valid_json()).expect("standards.json");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.data);
        let msg = env
            .errors
            .iter()
            .map(|e| e.message.as_str())
            .collect::<Vec<_>>()
            .join("；");
        assert!(msg.contains("无 md"), "{msg}");
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
