//! q4 语域扫描器（064 T093；`tools/register_audit.py` 移植）。
//! 语义判断归人审，机检只产候选；`--init` 写 `state/axis/<slug>.register.json`。

use crate::axis;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

struct Lexicon {
    classical: Vec<(Regex, String)>,
    colloquial: Vec<String>,
    address: Vec<(String, String)>,
}

fn load_lexicon(root: &Path) -> Result<Lexicon, String> {
    let path = root.join("tools").join("data").join("register-lexicon.json");
    let text = axis::read_doc(&path)
        .ok_or_else(|| "语域词表缺失或不可读：tools/data/register-lexicon.json（不得静默回落内置词表）".to_string())?;
    let v: Value = serde_json::from_str(&text)
        .map_err(|e| format!("语域词表非法 JSON：tools/data/register-lexicon.json（{e}）"))?;
    let classical_arr = v
        .get("classical")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "语域词表缺 classical 数组：tools/data/register-lexicon.json".to_string())?;
    let mut classical = Vec::with_capacity(classical_arr.len());
    for (i, x) in classical_arr.iter().enumerate() {
        let p = x
            .get("pattern")
            .and_then(|y| y.as_str())
            .ok_or_else(|| format!("语域词表 classical[{i}] 缺 pattern"))?;
        let l = x
            .get("label")
            .and_then(|y| y.as_str())
            .ok_or_else(|| format!("语域词表 classical[{i}] 缺 label"))?;
        let re = Regex::new(p).map_err(|e| format!("语域词表 classical[{i}] 正则非法：{e}"))?;
        classical.push((re, l.to_string()));
    }
    let colloquial_arr = v
        .get("colloquial")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "语域词表缺 colloquial 数组：tools/data/register-lexicon.json".to_string())?;
    let mut colloquial = Vec::with_capacity(colloquial_arr.len());
    for (i, x) in colloquial_arr.iter().enumerate() {
        let s = x.as_str().ok_or_else(|| format!("语域词表 colloquial[{i}] 非字符串"))?;
        colloquial.push(s.to_string());
    }
    let address_arr = v
        .get("address")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "语域词表缺 address 数组：tools/data/register-lexicon.json".to_string())?;
    let mut address = Vec::with_capacity(address_arr.len());
    for (i, x) in address_arr.iter().enumerate() {
        let arr = x
            .as_array()
            .filter(|a| a.len() >= 2)
            .ok_or_else(|| format!("语域词表 address[{i}] 须为 [词, 标签]"))?;
        let word = arr[0]
            .as_str()
            .ok_or_else(|| format!("语域词表 address[{i}][0] 非字符串"))?;
        let label = arr[1]
            .as_str()
            .ok_or_else(|| format!("语域词表 address[{i}][1] 非字符串"))?;
        address.push((word.to_string(), label.to_string()));
    }
    Ok(Lexicon {
        classical,
        colloquial,
        address,
    })
}

#[derive(Debug, Serialize)]
struct FileReport {
    path: String,
    slug: String,
    sections: usize,
    issues: usize,
    samples: Vec<Value>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema: &'static str,
    files: Vec<FileReport>,
    problems: Vec<String>,
}

fn scan_text(text: &str, slug: &str, lex: &Lexicon) -> (Vec<Value>, Vec<Value>) {
    let mut issues = Vec::new();
    let mut sections = Vec::new();
    let text_lines: Vec<&str> = text.lines().collect();
    for (head, body) in axis::h2_sections(text) {
        let offset = text_lines.iter().position(|l| *l == head).unwrap_or(0);
        sections.push(json!({"section": head, "register": "", "verdict": "pending"}));
        for (line_no, _base, sent) in axis::sentences(&body) {
            let abs_line = line_no + offset;
            for (re, label) in &lex.classical {
                if re.is_match(&sent) {
                    issues.push(json!({
                        "rule": "R-d",
                        "line": abs_line,
                        "label": label,
                        "detail": axis::snippet(&sent, 90),
                        "verdict": "pending",
                    }));
                }
            }
            for w in &lex.colloquial {
                if sent.contains(w) {
                    issues.push(json!({
                        "rule": "R-e",
                        "line": abs_line,
                        "label": format!("口语/网络词：{w}"),
                        "detail": axis::snippet(&sent, 60),
                        "verdict": "pending",
                    }));
                }
            }
            for (w, label) in &lex.address {
                if sent.contains(w) {
                    issues.push(json!({
                        "rule": "R-f",
                        "line": abs_line,
                        "label": label,
                        "detail": axis::snippet(&sent, 60),
                        "verdict": "pending",
                    }));
                }
            }
        }
    }
    let _ = slug;
    (sections, issues)
}

fn report_path(root: &Path, slug: &str) -> std::path::PathBuf {
    root.join("state").join("axis").join(format!("{slug}.register.json"))
}

fn merge(root: &Path, slug: &str, fresh: &mut Value) {
    let Some(text) = axis::read_doc(&report_path(root, slug)) else {
        return;
    };
    let Ok(old) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    let mut old_sections: HashMap<String, Value> = HashMap::new();
    for s in old.get("sections").and_then(|x| x.as_array()).into_iter().flatten() {
        if let Some(name) = s.get("section").and_then(|x| x.as_str()) {
            old_sections.insert(name.to_string(), s.clone());
        }
    }
    let mut old_issues: HashMap<(String, i64, String), Value> = HashMap::new();
    for it in old.get("issues").and_then(|x| x.as_array()).into_iter().flatten() {
        let k = (
            it.get("rule").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            it.get("line").and_then(|x| x.as_i64()).unwrap_or(0),
            it.get("label").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        );
        old_issues.insert(k, it.clone());
    }
    if let Some(arr) = fresh.get_mut("sections").and_then(|x| x.as_array_mut()) {
        for s in arr {
            if let Some(name) = s.get("section").and_then(|x| x.as_str())
                && let Some(prev) = old_sections.get(name)
                && prev
                    .get("register")
                    .and_then(|x| x.as_str())
                    .is_some_and(|v| !v.is_empty())
            {
                s["register"] = prev.get("register").cloned().unwrap_or_default();
                s["verdict"] = prev.get("verdict").cloned().unwrap_or(json!("pending"));
                s["note"] = prev.get("note").cloned().unwrap_or(json!(""));
            }
        }
    }
    if let Some(arr) = fresh.get_mut("issues").and_then(|x| x.as_array_mut()) {
        for it in arr {
            let k = (
                it.get("rule").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                it.get("line").and_then(|x| x.as_i64()).unwrap_or(0),
                it.get("label").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            );
            if let Some(prev) = old_issues.get(&k) {
                let verdict = prev.get("verdict").and_then(|x| x.as_str()).unwrap_or("");
                if !verdict.is_empty() && verdict != "pending" {
                    it["verdict"] = json!(verdict);
                }
            }
        }
    }
}

fn gate(root: &Path, slug: &str) -> Vec<String> {
    let Some(text) = axis::read_doc(&report_path(root, slug)) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let Ok(saved) = serde_json::from_str::<Value>(&text) else {
        return vec!["报告缺失：先跑 --init".to_string()];
    };
    let mut probs = Vec::new();
    for s in saved.get("sections").and_then(|x| x.as_array()).into_iter().flatten() {
        if s.get("register").and_then(|x| x.as_str()).unwrap_or("").is_empty() {
            probs.push(format!(
                "R-a 节未定档位：{}",
                s.get("section").and_then(|x| x.as_str()).unwrap_or("")
            ));
        }
    }
    for it in saved.get("issues").and_then(|x| x.as_array()).into_iter().flatten() {
        let verdict = it.get("verdict").and_then(|x| x.as_str()).unwrap_or("");
        if verdict.is_empty() || verdict == "pending" {
            probs.push(format!(
                "R-b/d/e/f {}@{} 未处置",
                it.get("rule").and_then(|x| x.as_str()).unwrap_or(""),
                it.get("line").map(|x| x.to_string()).unwrap_or_default()
            ));
        }
    }
    probs.truncate(80);
    probs
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or_else(|| format!("无父目录：{}", path.display()))?;
    fs::create_dir_all(dir).map_err(|e| format!("建目录 {} 失败：{e}", dir.display()))?;
    let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("register");
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写临时文件 {} 失败：{e}", tmp.display()));
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("替换 {} 失败：{e}", path.display()));
    }
    Ok(())
}

fn scan_target(
    root: &Path,
    p: &Path,
    lex: &Lexicon,
    fp_list: &super::false_positives::List,
    init: bool,
) -> Result<(String, String, Value, usize), String> {
    let rel = p
        .strip_prefix(root)
        .map(|x| x.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| p.to_string_lossy().replace('\\', "/"));
    let text = axis::read_doc(p).ok_or_else(|| format!("读 {rel} 失败：{}", p.display()))?;
    let slug = axis::slug_of(p);
    let (sections, mut issues) = scan_text(&text, &slug, lex);
    let lines: Vec<&str> = text.lines().collect();
    let before = issues.len();
    issues.retain(|it| {
        let rule = it.get("rule").and_then(Value::as_str).unwrap_or("");
        let detail = it.get("detail").and_then(Value::as_str).unwrap_or("");
        let line = it.get("line").and_then(Value::as_u64).unwrap_or(0) as usize;
        let line_text = line.checked_sub(1).and_then(|i| lines.get(i)).copied().unwrap_or("");
        !fp_list.suppress("register", rule, detail, line_text)
    });
    let suppressed = before - issues.len();
    let mut data = json!({"schema": "register-report/v1", "slug": slug, "sections": sections, "issues": issues});
    data["false_positive_list"] = fp_list.summary(suppressed);
    if init {
        merge(root, &slug, &mut data);
        let text = serde_json::to_string_pretty(&data).map_err(|e| format!("序列化 {slug} 报告失败：{e}"))?;
        let path = report_path(root, &slug);
        write_atomic(&path, &(text + "\n")).map_err(|e| format!("写 {} 失败：{e}", path.display()))?;
    }
    Ok((slug, rel, data, suppressed))
}

pub fn run(root: &Path, paths: Option<&[String]>, init: bool, gate_flag: bool, out: Option<&str>) -> Envelope {
    let targets = axis::target_paths(root, paths);
    if targets.is_empty() && paths.is_some() {
        return Envelope::new("audit.register", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let lex = match load_lexicon(root) {
        Ok(lex) => lex,
        Err(err) => {
            return Envelope::new("audit.register", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_DATA", err)]);
        }
    };
    let fp_list = super::false_positives::List::load(root);
    let scanned: Vec<Result<(String, String, Value, usize), String>> = targets
        .par_iter()
        .map(|p| scan_target(root, p, &lex, &fp_list, init))
        .collect();
    let mut io_errors = Vec::new();
    let mut scanned_ok = Vec::new();
    for item in scanned {
        match item {
            Ok(v) => scanned_ok.push(v),
            Err(err) => io_errors.push(err),
        }
    }
    if !io_errors.is_empty() {
        return Envelope::new("audit.register", EXIT_DATA_ERROR)
            .with_errors(io_errors.into_iter().map(|m| Diagnostic::error("E_DATA", m)).collect());
    }
    let mut files = Vec::new();
    let mut problems = Vec::new();
    let mut fp_suppressed = 0usize;
    for (slug, rel, data, suppressed) in scanned_ok {
        fp_suppressed += suppressed;
        if gate_flag {
            for x in gate(root, &slug) {
                problems.push(format!("{slug}: {x}"));
            }
        }
        let sections_n = data
            .get("sections")
            .and_then(|x| x.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let issues = data
            .get("issues")
            .and_then(|x| x.as_array())
            .cloned()
            .unwrap_or_default();
        files.push(FileReport {
            path: rel,
            slug,
            sections: sections_n,
            issues: issues.len(),
            samples: issues.iter().take(6).cloned().collect(),
        });
    }
    let report = Report {
        schema: "register-audit/v1",
        files,
        problems: problems.clone(),
    };
    let fp_errors = fp_list.error_diagnostics();
    let gate_failed = gate_flag && !problems.is_empty();
    let exit = if !fp_errors.is_empty() || gate_failed {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    if let Some(out) = out {
        let text = match serde_json::to_string_pretty(&report) {
            Ok(t) => t,
            Err(err) => {
                return Envelope::new("audit.register", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_WRITE", format!("序列化报告失败：{err}"))]);
            }
        };
        let out_path = root.join(out);
        if let Err(err) = write_atomic(&out_path, &(text + "\n")) {
            return Envelope::new("audit.register", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_WRITE", format!("写 {out} 失败：{err}"))]);
        }
    }
    let mut payload = serde_json::to_value(&report).unwrap_or(json!({}));
    payload["false_positive_list"] = fp_list.summary(fp_suppressed);
    let mut envelope = Envelope::new("audit.register", exit).with_data(payload);
    let mut diagnostics = fp_errors;
    if gate_failed {
        diagnostics.push(Diagnostic::error("E_REGISTER", format!("{} 项未处置", problems.len())));
    }
    if !diagnostics.is_empty() {
        envelope = envelope.with_errors(diagnostics);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::path::Path;

    #[test]
    fn absolute_line_numbers() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let lex = load_lexicon(root).expect("repo lexicon");
        let text =
            "## 1. Alpha\n\n这是第一段，长度足够进入扫描范围。\n\n## 2. Beta\n\n这里出现“您”这个称谓，句子也足够长。\n";
        let (sections, issues) = scan_text(text, "demo", &lex);
        let hits: Vec<&Value> = issues
            .iter()
            .filter(|i| i.get("rule").and_then(|r| r.as_str()) == Some("R-f"))
            .collect();
        assert_eq!(hits.len(), 1, "{issues:?}");
        assert_eq!(hits[0].get("line").and_then(|l| l.as_u64()), Some(7), "{:?}", hits[0]);
        assert_eq!(sections.len(), 2, "{sections:?}");
    }

    #[test]
    fn address_hit_and_academic_ok() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let lex = load_lexicon(root).expect("repo lexicon");
        let (_s, issues) = scan_text("## 1. 节\n\n您认为此事可行。\n", "demo", &lex);
        assert!(issues.iter().any(|i| i["rule"] == "R-f"), "{issues:?}");
        let (_s, issues) = scan_text("## 1. 节\n\n本文认为此说可行。\n", "demo", &lex);
        assert!(!issues.iter().any(|i| i["rule"] == "R-f"), "{issues:?}");
    }

    use std::fs;

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-register-{}-{tag}-{nanos}", std::process::id()));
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

    const TEST_LEXICON: &str = r#"{
 "classical": [
  {"pattern": "矣[。，；]?$", "label": "句末“矣”"},
  {"pattern": "然则", "label": "文言连词“然则”"},
  {"pattern": "是以", "label": "文言连词“是以”"}
 ],
 "colloquial": ["搞", "弄"],
 "address": [["您", "第二人称敬称“您”（本库用“你”）"]]
}"#;

    fn write_lexicon(root: &Path) {
        fs::create_dir_all(root.join("tools/data")).expect("data dir");
        fs::write(root.join("tools/data/register-lexicon.json"), TEST_LEXICON).expect("write lexicon");
    }

    #[test]
    fn false_positive_list_suppresses_shi_yi_construction() {
        let root = temp_root("fp");
        fs::create_dir_all(root.join("zh/r")).expect("zh dir");
        fs::write(
            root.join("zh/r/test.md"),
            "## 1. 节\n\n这是以实验为基础的说明。\n\n然则此事可行也。\n",
        )
        .expect("write zh");
        write_list(
            &root,
            r#"{"detector":"register","rule":"R-d","scope":"detail","pattern":"是[^，。；]{0,8}以","reason":"fixture","date":"2026-12-05"}"#,
        );
        write_lexicon(&root);
        let paths = ["zh/r/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["false_positive_list"]["version"].as_u64(), Some(3));
        assert_eq!(env.data["false_positive_list"]["entries"].as_u64(), Some(1));
        assert_eq!(env.data["false_positive_list"]["suppressed"].as_u64(), Some(1));
        assert!(
            env.data["false_positive_list"]["errors"]
                .as_array()
                .is_some_and(|a| a.is_empty())
        );
        assert_eq!(env.data["files"][0]["issues"].as_u64(), Some(1));
        let samples = env.data["files"][0]["samples"].as_array().expect("samples");
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0]["label"].as_str(), Some("文言连词“然则”"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_false_positive_list_is_red() {
        let root = temp_root("fp-missing");
        fs::create_dir_all(root.join("zh/r")).expect("zh dir");
        fs::write(root.join("zh/r/test.md"), "## 1. 节\n\n这是以实验为基础的说明。\n").expect("write zh");
        write_lexicon(&root);
        let paths = ["zh/r/test.md".to_string()];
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

    #[test]
    fn unreadable_target_is_explicit_error() {
        let root = temp_root("unreadable");
        write_lexicon(&root);
        let lex = load_lexicon(&root).expect("lexicon");
        let fp_list = crate::checks::false_positives::List::load(&root);
        let res = scan_target(&root, &root.join("zh/r/gone.md"), &lex, &fp_list, false);
        assert!(res.is_err(), "读失败不得按空文本扫描：{res:?}");
        assert!(res.unwrap_err().contains("读"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn init_report_write_failure_is_propagated() {
        let root = temp_root("init-write-fail");
        fs::create_dir_all(root.join("zh/r")).expect("zh dir");
        fs::write(root.join("zh/r/test.md"), "## 1. 节\n\n本文认为此说可行。\n").expect("write zh");
        write_list(&root, "");
        write_lexicon(&root);
        // 让 state/axis 无法作为目录创建
        fs::create_dir_all(root.join("state")).expect("state dir");
        fs::write(root.join("state/axis"), "blocker").expect("blocker file");
        let paths = ["zh/r/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), true, false, None);
        assert_eq!(
            env.exit_code, EXIT_DATA_ERROR,
            "写报告失败不得静默通过：{:?}",
            env.errors
        );
        assert!(env.errors.iter().any(|e| e.code == "E_DATA"), "{:?}", env.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn init_report_is_written_atomically_without_temp_residue() {
        let root = temp_root("init-ok");
        fs::create_dir_all(root.join("zh/r")).expect("zh dir");
        fs::write(root.join("zh/r/test.md"), "## 1. 节\n\n本文认为此说可行。\n").expect("write zh");
        write_list(&root, "");
        write_lexicon(&root);
        let paths = ["zh/r/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), true, false, None);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let report = root.join("state/axis/test.register.json");
        assert!(report.is_file());
        let leftovers: Vec<_> = fs::read_dir(root.join("state/axis"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "不得残留临时文件：{leftovers:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn out_write_failure_is_explicit_error() {
        // B-32 回归：--out 曾忽略写错误且非原子；指向目录时 rename 失败必须显式报错。
        let root = temp_root("out-fail");
        fs::create_dir_all(root.join("zh/r")).expect("zh dir");
        fs::write(root.join("zh/r/test.md"), "## 1. 节\n\n本文认为此说可行。\n").expect("write zh");
        write_list(&root, "");
        write_lexicon(&root);
        let paths = ["zh/r/test.md".to_string()];
        let env = run(&root, Some(&paths[..]), false, false, Some("zh"));
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{:?}", env.errors);
        assert!(
            env.errors
                .iter()
                .any(|e| e.code == "E_WRITE" && e.message.contains("写 zh 失败")),
            "{:?}",
            env.errors
        );
        let leftovers: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "不得残留临时文件：{leftovers:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_or_invalid_lexicon_is_data_error() {
        // B-33 回归：词表缺失／坏 JSON／结构非法曾静默回落内置词表。
        for (tag, content) in [
            ("lex-missing", None),
            ("lex-bad-json", Some("{not json")),
            ("lex-bad-shape", Some(r#"{"classical": "x"}"#)),
        ] {
            let root = temp_root(tag);
            fs::create_dir_all(root.join("zh/r")).expect("zh dir");
            fs::write(root.join("zh/r/test.md"), "## 1. 节\n\n本文认为此说可行。\n").expect("write zh");
            write_list(&root, "");
            if let Some(c) = content {
                fs::write(root.join("tools/data/register-lexicon.json"), c).expect("write lexicon");
            }
            let paths = ["zh/r/test.md".to_string()];
            let env = run(&root, Some(&paths[..]), false, false, None);
            assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{tag} 应报数据错误：{:?}", env.errors);
            assert!(
                env.errors
                    .iter()
                    .any(|e| e.code == "E_DATA" && e.message.contains("语域词表")),
                "{tag}: {:?}",
                env.errors
            );
            let _ = fs::remove_dir_all(&root);
        }
    }
}
