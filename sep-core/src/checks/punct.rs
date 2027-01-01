//! q6 标点扫描器（064 T090；`tools/punct_audit.py` 移植）。
//! 形态可机判，语义类只出告警；`--init` 写 `state/axis/<slug>.punct.json`。

use crate::axis;
use crate::rule_registry::{REGISTRY_REL, RuleRegistry};
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d{4}-\d{2}-\d{2}\b").unwrap());
static RANGE_ASCII: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)-(\d+(?:[.,]\d+)?)").unwrap());
static RANGE_ENDASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)–(\d+(?:[.,]\d+)?)").unwrap());
static RANGE_TILDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+(?:[.,]\d+)?)~(\d+(?:[.,]\d+)?)").unwrap());
static HALF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u4e00-\u9fff][,;:?!]").unwrap());
static QUOTE_GAP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[“”][ \t]+[\u4e00-\u9fff]|[\u4e00-\u9fff][ \t]+[“”]").unwrap());
static KANJI_GAI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[一二三四五六七八九十]\s*、\s*[一二三四五六七八九十]").unwrap());
static BOOK_NEST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"《[^》]{0,80}《").unwrap());

const PAIRS: [(&str, &str, &str); 7] = [
    ("（", "）", "P-9"),
    ("【", "】", "P-9"),
    ("《", "》", "P-15"),
    ("〈", "〉", "P-15"),
    ("〔", "〕", "P-9"),
    ("“", "”", "P-8"),
    ("‘", "’", "P-8"),
];

#[derive(Debug, Clone, Serialize)]
struct Issue {
    rule: &'static str,
    #[serde(skip)]
    registry_id: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    clause: Option<String>,
    line: usize,
    detail: String,
    verdict: String,
}

#[derive(Debug, Clone, Serialize)]
struct Manifest {
    schema: &'static str,
    slug: String,
    issues: Vec<Issue>,
}

#[derive(Debug, Serialize)]
struct FileReport {
    path: String,
    slug: String,
    issues: usize,
    by_rule: BTreeMap<String, usize>,
    samples: Vec<Issue>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    files: Vec<FileReport>,
    problems: Vec<String>,
}

struct Rules {
    clauses: HashMap<String, String>,
    hard: HashSet<String>,
}

fn default_hard() -> HashSet<String> {
    ["P-8", "P-9", "P-11", "P-13", "P-15", "P-18", "P-20"]
        .iter()
        .map(|x| x.to_string())
        .collect()
}

fn load_rules(root: &Path) -> Result<Rules, String> {
    let mut clauses = HashMap::new();
    let mut hard = default_hard();
    let path = root.join("tools").join("data").join("punct-rules.json");
    let bytes = fs::read(&path).map_err(|e| format!("读规则文件失败 {}：{e}", path.display()))?;
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let text = String::from_utf8_lossy(bytes);
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("解析规则文件失败 {}：{e}", path.display()))?;
    if !v.is_object() {
        return Err(format!("解析规则文件失败 {}：顶层须为对象", path.display()));
    }
    if let Some(m) = v.get("clauses").and_then(|x| x.as_object()) {
        for (k, val) in m {
            if let Some(s) = val.as_str() {
                clauses.insert(k.clone(), s.to_string());
            }
        }
    }
    if let Some(a) = v.get("hard").and_then(|x| x.as_array()) {
        for x in a {
            if let Some(s) = x.as_str() {
                hard.insert(s.to_string());
            }
        }
    }
    Ok(Rules { clauses, hard })
}

fn line_of_chars(masked: &[char], pos: usize) -> usize {
    masked[..pos].iter().filter(|c| **c == '\n').count() + 1
}

fn add(
    rules: &Rules,
    masked: &[char],
    issues: &mut Vec<Issue>,
    rule: &'static str,
    registry_id: Option<&'static str>,
    pos: usize,
    detail: String,
) {
    issues.push(Issue {
        rule,
        registry_id,
        clause: Some(rules.clauses.get(rule).cloned().unwrap_or_default()),
        line: line_of_chars(masked, pos),
        detail,
        verdict: "pending".to_string(),
    });
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic()
}

fn is_word_or_dash(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-'
}

fn scan_text(text: &str, slug: &str, rules: &Rules) -> Manifest {
    let masked = axis::protect(text);
    let chars: Vec<char> = masked.chars().collect();
    let mut issues = Vec::new();
    for (i, ch) in chars.iter().enumerate() {
        if matches!(ch, '「' | '」' | '『' | '』') {
            add(
                rules,
                &chars,
                &mut issues,
                "P-8",
                Some("punct.quote.curly"),
                i,
                format!("直角引号 U+{:04X}", *ch as u32),
            );
        }
    }
    for (i, ch) in chars.iter().enumerate() {
        if *ch == '"' {
            add(
                rules,
                &chars,
                &mut issues,
                "P-8",
                Some("punct.quote.curly"),
                i,
                "英文直双引号（应弯引号）".to_string(),
            );
        }
    }
    for (i, ch) in chars.iter().enumerate() {
        if *ch == '\'' && !(i > 0 && is_latin(chars[i - 1])) && !(i + 1 < chars.len() && is_latin(chars[i + 1])) {
            add(
                rules,
                &chars,
                &mut issues,
                "P-8",
                Some("punct.quote.ascii-single"),
                i,
                "孤立的英文直单引号（应弯引号）".to_string(),
            );
        }
    }
    for (i, ch) in chars.iter().enumerate() {
        if *ch == '\u{2027}' {
            add(
                rules,
                &chars,
                &mut issues,
                "P-14",
                None,
                i,
                "间隔号误用 U+2027（应 U+00B7）".to_string(),
            );
        }
    }
    for (left, right, rule) in PAIRS {
        let mut idx = Vec::new();
        let mut stack = Vec::new();
        for (i, ch) in chars.iter().enumerate() {
            if *ch == left.chars().next().unwrap() {
                stack.push(i);
            } else if *ch == right.chars().next().unwrap() {
                if right == "’" && i > 0 && i + 1 < chars.len() && is_latin(chars[i - 1]) && is_latin(chars[i + 1]) {
                    continue;
                }
                if stack.pop().is_none() {
                    idx.push(i);
                }
            }
        }
        for i in idx {
            add(
                rules,
                &chars,
                &mut issues,
                rule,
                if rule == "P-8" {
                    Some("punct.quote.paired")
                } else {
                    None
                },
                i,
                format!("{left}{right} 右先于左"),
            );
        }
        if let Some(first) = stack.first() {
            add(
                rules,
                &chars,
                &mut issues,
                rule,
                if rule == "P-8" {
                    Some("punct.quote.paired")
                } else {
                    None
                },
                *first,
                format!("{left}{right} 未闭合 {} 处", stack.len()),
            );
        }
    }
    // 省略号：`.` 连续 >=3 且两侧非 `.`，或 `。` 连续 >=3
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '.' && (i == 0 || chars[i - 1] != '.') {
            let mut j = i;
            while j < chars.len() && chars[j] == '.' {
                j += 1;
            }
            let run = j - i;
            if run >= 3 && !(j < chars.len() && chars[j] == '.') {
                let s: String = chars[i..j].iter().collect();
                add(
                    rules,
                    &chars,
                    &mut issues,
                    "P-11",
                    Some("punct.ellipsis.form"),
                    i,
                    format!("省略号应为六连点“……”：{s}"),
                );
            }
            i = j;
            continue;
        }
        if chars[i] == '。' {
            let mut j = i;
            while j < chars.len() && chars[j] == '。' {
                j += 1;
            }
            if j - i >= 3 {
                let s: String = chars[i..j].iter().collect();
                add(
                    rules,
                    &chars,
                    &mut issues,
                    "P-11",
                    Some("punct.ellipsis.form"),
                    i,
                    format!("省略号应为六连点“……”：{s}"),
                );
            }
            i = j;
            continue;
        }
        i += 1;
    }
    for c in RANGE_ASCII.captures_iter(&masked) {
        let Some(m) = c.get(0) else { continue };
        let start = masked[..m.start()].chars().count();
        let prev = masked[..m.start()].chars().next_back();
        let next = masked[m.end()..].chars().next();
        if prev.is_some_and(is_word_or_dash) || next.is_some_and(is_word_or_dash) {
            continue;
        }
        if DATE.is_match(m.as_str()) {
            continue;
        }
        add(
            rules,
            &chars,
            &mut issues,
            "P-13",
            Some("punct.connector.hyphen-range"),
            start,
            format!("数值范围用一字线“—”或浪纹线“～”：{}", m.as_str()),
        );
    }
    for c in RANGE_ENDASH.captures_iter(&masked) {
        let Some(m) = c.get(0) else { continue };
        let prev = masked[..m.start()].chars().next_back();
        if prev.is_some_and(|x| x.is_alphanumeric() || x == '_' || x == '–') {
            continue;
        }
        let start = masked[..m.start()].chars().count();
        add(
            rules,
            &chars,
            &mut issues,
            "P-13",
            Some("punct.connector.en-dash"),
            start,
            format!("数值范围（en dash）应改一字线或浪纹线：{}", m.as_str()),
        );
    }
    for c in RANGE_TILDE.captures_iter(&masked) {
        let Some(m) = c.get(0) else { continue };
        let prev = masked[..m.start()].chars().next_back();
        if prev.is_some_and(|x| x.is_alphanumeric() || x == '_' || x == '~') {
            continue;
        }
        let start = masked[..m.start()].chars().count();
        add(
            rules,
            &chars,
            &mut issues,
            "P-13",
            Some("punct.connector.tilde"),
            start,
            format!("数值范围“~”应改浪纹线“～”：{}", m.as_str()),
        );
    }
    for m in QUOTE_GAP.find_iter(&masked) {
        let start = masked[..m.start()].chars().count();
        add(
            rules,
            &chars,
            &mut issues,
            "P-18",
            Some("punct.space-near"),
            start,
            format!("引号与汉字之间不应有空格：'{}'", m.as_str()),
        );
    }
    for m in HALF.find_iter(&masked) {
        let start = masked[..m.start()].chars().count();
        add(
            rules,
            &chars,
            &mut issues,
            "P-20",
            Some("punct.halfwidth"),
            start,
            format!("正文中文旁半角标点：{}", m.as_str()),
        );
    }
    for m in KANJI_GAI.find_iter(&masked) {
        let start = masked[..m.start()].chars().count();
        add(
            rules,
            &chars,
            &mut issues,
            "P-5",
            None,
            start,
            format!("概数不用顿号：{}", m.as_str()),
        );
    }
    for (line_no, _base, sent) in axis::sentences(text) {
        if sent.matches('：').count() >= 2 {
            issues.push(Issue {
                rule: "P-7",
                registry_id: Some("punct.colon.nest"),
                clause: None,
                line: line_no,
                detail: format!(
                    "单句冒号套用 {} 处：{}",
                    sent.matches('：').count(),
                    axis::snippet(&sent, 60)
                ),
                verdict: "pending".to_string(),
            });
        }
    }
    for m in BOOK_NEST.find_iter(&masked) {
        let start = masked[..m.start()].chars().count();
        add(
            rules,
            &chars,
            &mut issues,
            "P-15",
            None,
            start,
            "书名号套用内层应改用单书名号〈〉".to_string(),
        );
    }
    Manifest {
        schema: "punct-report/v1",
        slug: slug.to_string(),
        issues,
    }
}

fn report_path(root: &Path, slug: &str) -> PathBuf {
    root.join("state").join("axis").join(format!("{slug}.punct.json"))
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("punct");
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件失败 {}：{e}", tmp.display()));
    }
    let res = match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) if path.exists() => fs::remove_file(path)
            .map_err(|e| format!("替换前删除旧文件失败 {}：{e}", path.display()))
            .and_then(|()| fs::rename(&tmp, path).map_err(|e| format!("替换失败 {}：{e}", path.display()))),
        Err(e) => Err(format!("替换失败 {}：{e}", path.display())),
    };
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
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

fn gate(root: &Path, slug: &str, rules: &Rules) -> Vec<String> {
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
        if rules.hard.contains(rule) && (verdict.is_empty() || verdict == "pending") {
            let detail = it.get("detail").and_then(|x| x.as_str()).unwrap_or("");
            probs.push(format!(
                "{rule}@{} 未处置：{}",
                it.get("line").map(|x| x.to_string()).unwrap_or_default(),
                detail.chars().take(60).collect::<String>()
            ));
        }
    }
    probs.truncate(80);
    probs
}

pub fn run(root: &Path, paths: Option<&[String]>, init: bool, gate_flag: bool, out: Option<&str>) -> Envelope {
    let targets = axis::target_paths(root, paths);
    if targets.is_empty() && paths.is_some() {
        return Envelope::new("audit.punct", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let rules = match load_rules(root) {
        Ok(r) => r,
        Err(err) => {
            return Envelope::new("audit.punct", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_RULES", err)]);
        }
    };
    let fp_list = super::false_positives::List::load(root);
    let mut fp_suppressed = 0usize;
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut docs: Vec<(PathBuf, String, String)> = Vec::with_capacity(targets.len());
    let mut read_errors = Vec::new();
    for p in targets {
        let rel = p
            .strip_prefix(root)
            .map(|x| x.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
        match axis::read_doc(&p) {
            Some(text) => docs.push((p, rel, text)),
            None => read_errors.push(format!("读取失败：{rel}")),
        }
    }
    if !read_errors.is_empty() {
        return Envelope::new("audit.punct", EXIT_INPUT_MISSING).with_errors(
            read_errors
                .into_iter()
                .map(|e| Diagnostic::error("E_READ", e))
                .collect(),
        );
    }
    for (p, rel, text) in docs {
        let slug = axis::slug_of(&p);
        let mut data = scan_text(&text, &slug, &rules);
        let lines: Vec<&str> = text.lines().collect();
        let before = data.issues.len();
        data.issues.retain(|it| {
            let line_text = it.line.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("");
            !fp_list.suppress("punct", it.rule, &it.detail, line_text)
        });
        let suppressed_here = before - data.issues.len();
        fp_suppressed += suppressed_here;
        if init {
            merge(root, &mut data);
            let mut payload = serde_json::to_value(&data).unwrap_or(json!({}));
            payload["false_positive_list"] = fp_list.summary(suppressed_here);
            let text = match serde_json::to_string_pretty(&payload) {
                Ok(t) => format!("{t}\n"),
                Err(err) => {
                    return Envelope::new("audit.punct", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                        "E_WRITE",
                        format!("{slug}: 报告序列化失败：{err}"),
                    )]);
                }
            };
            if let Err(err) = write_atomic(&report_path(root, &slug), &text) {
                return Envelope::new("audit.punct", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "E_WRITE",
                    format!("{slug}: 报告写入失败：{err}"),
                )]);
            }
        }
        if gate_flag {
            for x in gate(root, &slug, &rules) {
                problems.push(format!("{slug}: {x}"));
            }
        }
        let mut by_rule = BTreeMap::new();
        for it in &data.issues {
            *by_rule.entry(it.rule.to_string()).or_insert(0) += 1;
        }
        files.push(FileReport {
            path: rel,
            slug,
            issues: data.issues.len(),
            by_rule,
            samples: data.issues.iter().take(6).cloned().collect(),
        });
    }
    let report = Report {
        schema: "punct-audit/v1",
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
    let exit = if out_error.is_some() {
        EXIT_DATA_ERROR
    } else if !fp_errors.is_empty() || gate_failed {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let mut payload = serde_json::to_value(&report).unwrap_or(json!({}));
    payload["false_positive_list"] = fp_list.summary(fp_suppressed);
    if let Some(files_arr) = payload["files"].as_array_mut() {
        for (fi, fval) in files_arr.iter_mut().enumerate() {
            let Some(frep) = report.files.get(fi) else { continue };
            if let Some(sarr) = fval.get_mut("samples").and_then(Value::as_array_mut) {
                for (si, sval) in sarr.iter_mut().enumerate() {
                    if let Some(sample) = frep.samples.get(si)
                        && let Some(id) = sample.registry_id
                    {
                        sval["registry_rule"] = json!(id);
                    }
                }
            }
        }
    }
    payload["registry"] = json!({
        "path": REGISTRY_REL,
        "found": RuleRegistry::load(root, None).is_ok(),
    });
    let mut envelope = Envelope::new("audit.punct", exit).with_data(payload);
    let mut diagnostics = fp_errors;
    if let Some(err) = out_error {
        diagnostics.push(Diagnostic::error("E_WRITE", err));
    }
    if gate_failed {
        diagnostics.push(Diagnostic::error("E_PUNCT", format!("{} 项未处置", problems.len())));
    }
    if !diagnostics.is_empty() {
        envelope = envelope.with_errors(diagnostics);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Rules {
        Rules {
            clauses: HashMap::new(),
            hard: default_hard(),
        }
    }

    fn has(m: &Manifest, rule: &str) -> bool {
        m.issues.iter().any(|i| i.rule == rule)
    }

    #[test]
    fn apostrophe_not_quote_pair() {
        let m = scan_text("法语 point d’appui 不是单引号对。", "demo", &rules());
        assert!(!has(&m, "P-8"), "{:?}", m.issues);
    }

    #[test]
    fn paragraph_break_not_quote_gap() {
        let m = scan_text("段落一结束。\n\n“段落二以引文开头。”", "demo", &rules());
        assert!(!has(&m, "P-18"), "{:?}", m.issues);
    }

    #[test]
    fn inline_quote_gap_flagged() {
        let m = scan_text("他说 “你好”，随后离开。", "demo", &rules());
        assert!(has(&m, "P-18"), "{:?}", m.issues);
    }

    #[test]
    fn english_quote_space_not_flagged() {
        let m = scan_text("> a product of “reeducation” in English.", "demo", &rules());
        assert!(!has(&m, "P-18"), "{:?}", m.issues);
    }

    #[test]
    fn half_width_after_han() {
        let m = scan_text("第 5 章, 101–105。", "demo", &rules());
        assert!(has(&m, "P-20"), "{:?}", m.issues);
    }

    #[test]
    fn ascii_quote_and_ellipsis() {
        let m = scan_text("他说\"好\"，然后走了...", "demo", &rules());
        let hit: Vec<&str> = m.issues.iter().map(|i| i.rule).collect();
        assert!(hit.contains(&"P-8"), "{hit:?}");
        assert!(hit.contains(&"P-11"), "{hit:?}");
    }

    use std::fs;
    use std::path::{Path, PathBuf};

    fn temp_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-punct-{}-{tag}-{nanos}", std::process::id()));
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

    fn write_rules(root: &Path, body: &str) {
        fs::create_dir_all(root.join("tools/data")).expect("data dir");
        fs::write(root.join("tools/data/punct-rules.json"), body).expect("write rules");
    }

    #[test]
    fn false_positive_list_suppresses_page_and_isbn_ranges() {
        let root = temp_root("fp");
        fs::create_dir_all(root.join("zh/p")).expect("zh dir");
        fs::write(
            root.join("zh/p/test.md"),
            "## 1. 节\n\n见 pp. 12–34。\n\nISBN 978–0–300–12345–6。\n\n见 12-34。\n",
        )
        .expect("write zh");
        write_list(
            &root,
            r#"{"detector":"punct","rule":"P-13","scope":"line","pattern":"(pp?\\.|页)[^。；]{0,12}[0-9]+[[:space:]]*[–—-][[:space:]]*[0-9]+","reason":"fixture","date":"2026-12-05"},
               {"detector":"punct","rule":"P-13","scope":"line","pattern":"(ISBN|书号)[^。；]{0,50}","reason":"fixture","date":"2026-12-17"}"#,
        );
        write_rules(&root, "{}");
        let paths = ["zh/p/test.md".to_string()];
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
        assert_eq!(samples[0]["rule"].as_str(), Some("P-13"));
        assert!(samples[0]["detail"].as_str().is_some_and(|s| s.contains("12-34")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_false_positive_list_is_red() {
        let root = temp_root("fp-missing");
        fs::create_dir_all(root.join("zh/p")).expect("zh dir");
        fs::write(root.join("zh/p/test.md"), "## 1. 节\n\n见 12-34。\n").expect("write zh");
        write_rules(&root, "{}");
        let paths = ["zh/p/test.md".to_string()];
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

    fn punct_fixture(tag: &str) -> (PathBuf, String) {
        let root = temp_root(tag);
        fs::create_dir_all(root.join("zh/p")).expect("zh dir");
        fs::write(root.join("zh/p/test.md"), "## 1. 节\n\n见 12-34。\n").expect("write zh");
        write_list(&root, "");
        write_rules(&root, "{}");
        (root, "zh/p/test.md".to_string())
    }

    #[cfg(windows)]
    struct PunctFileLock {
        _file: fs::File,
    }

    #[cfg(windows)]
    fn lock_read_denied_p(path: &Path) -> PunctFileLock {
        use std::os::windows::fs::OpenOptionsExt;
        let file = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(path)
            .expect("锁定文件失败");
        PunctFileLock { _file: file }
    }

    #[cfg(unix)]
    struct PunctFileLock {
        path: PathBuf,
    }

    #[cfg(unix)]
    fn lock_read_denied_p(path: &Path) -> PunctFileLock {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o000)).expect("修改权限失败");
        PunctFileLock {
            path: path.to_path_buf(),
        }
    }

    #[cfg(unix)]
    impl Drop for PunctFileLock {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o644));
        }
    }

    #[cfg(any(windows, unix))]
    #[test]
    fn read_failure_is_explicit_and_preserves_report() {
        let (root, rel) = punct_fixture("unreadable");
        let mp = root.join("state/axis/test.punct.json");
        fs::create_dir_all(mp.parent().unwrap()).unwrap();
        let old = "{\"schema\":\"punct-report/v1\",\"slug\":\"test\",\"issues\":[{\"rule\":\"P-13\",\"line\":1,\"detail\":\"旧\",\"verdict\":\"waived\"}]}";
        fs::write(&mp, old).unwrap();
        let lock = lock_read_denied_p(&root.join(&rel));
        let paths = [rel];
        let env = run(&root, Some(&paths[..]), true, false, None);
        drop(lock);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_READ" && e.message.contains("读取失败")),
            "{:?}",
            env.errors
        );
        assert_eq!(fs::read_to_string(&mp).unwrap(), old, "读失败不得清空既有报告");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn init_write_failure_is_reported_and_leaves_no_tmp() {
        let (root, rel) = punct_fixture("write-fail");
        let mp = root.join("state/axis/test.punct.json");
        fs::create_dir_all(&mp).unwrap();
        let paths = [rel];
        let env = run(&root, Some(&paths[..]), true, false, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(env.errors.iter().any(|e| e.code == "E_WRITE"), "{:?}", env.errors);
        assert!(
            fs::read_dir(root.join("state/axis"))
                .unwrap()
                .filter_map(Result::ok)
                .all(|e| !e.file_name().to_string_lossy().contains(".tmp")),
            "残留临时文件"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_punct_rules_is_error_not_default_fallback() {
        let root = temp_root("rules-missing");
        fs::create_dir_all(root.join("zh/p")).expect("zh dir");
        fs::write(root.join("zh/p/test.md"), "## 1. 节\n\n普通正文。\n").expect("write zh");
        write_list(&root, "");
        let paths = ["zh/p/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_RULES" && e.message.contains("读规则文件失败")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_punct_rules_is_error_not_default_fallback() {
        let root = temp_root("rules-invalid");
        fs::create_dir_all(root.join("zh/p")).expect("zh dir");
        fs::write(root.join("zh/p/test.md"), "## 1. 节\n\n普通正文。\n").expect("write zh");
        write_list(&root, "");
        write_rules(&root, "{broken");
        let paths = ["zh/p/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, None);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_RULES" && e.message.contains("解析规则文件失败")),
            "{:?}",
            env.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn punct_out_write_is_atomic_and_reports_failure() {
        let (root, rel) = punct_fixture("out");
        let paths = [rel];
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
        assert!(text.contains("\"schema\": \"punct-audit/v1\""), "{text}");
        assert!(
            fs::read_dir(root.join("blocked"))
                .expect("list out")
                .filter_map(Result::ok)
                .all(|e| !e.file_name().to_string_lossy().contains(".tmp")),
            "残留临时文件"
        );
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn registry_crosswalk_targets_exist_and_manifest_schema_unchanged() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let registry = RuleRegistry::load(&root, None).expect("读取仓库规则登记册失败");
        let sample = "「直角」 \"直双\" 孤立'单 见 \u{2027} 符。（未闭合 （叠 （深 内层“ 空 。。。 甲：乙：丙 《书《套》 三、四 之间，12-34 与 12–34 和 3~5，汉字,混排";
        let m = scan_text(sample, "demo", &rules());
        assert!(!m.issues.is_empty());
        let mut mapped_cnt = 0usize;
        let mut unmapped_cnt = 0usize;
        for it in &m.issues {
            let v = serde_json::to_value(it).unwrap();
            assert!(v.get("registry_id").is_none(), "Issue 序列化不应泄露内部字段");
            assert!(v.get("registry_rule").is_none(), "持久化 Manifest 不含 registry_rule");
            match it.registry_id {
                Some(id) => {
                    assert!(registry.find(id).is_some(), "跨表目标不在登记册：{id}");
                    mapped_cnt += 1;
                }
                None => unmapped_cnt += 1,
            }
        }
        assert!(
            mapped_cnt > 0 && unmapped_cnt > 0,
            "既要有精确映射，也要保留不映射项：mapped={mapped_cnt} unmapped={unmapped_cnt}"
        );
    }

    #[test]
    fn run_samples_carry_registry_rule_but_out_report_does_not() {
        let (root, rel) = punct_fixture("reg-out");
        let paths = [rel.clone()];
        let env = run(&root, Some(&paths[..]), false, false, Some("report.json"));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let sample0 = &env.data["files"][0]["samples"][0];
        assert_eq!(sample0["rule"], json!("P-13"));
        assert_eq!(sample0["registry_rule"], json!("punct.connector.hyphen-range"));
        assert_eq!(env.data["registry"]["found"], json!(false));
        let written = fs::read_to_string(root.join("report.json")).unwrap();
        assert!(!written.contains("registry_rule"), "--out 报告结构不变");
        let _ = fs::remove_dir_all(&root);
    }
}
