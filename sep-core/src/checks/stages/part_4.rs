//! `checks/stages.rs` 子模块 part_4（ADR-0147 拆分；行为不变）。
use super::*;

pub(crate) fn standard_keys(root: &Path) -> HashSet<String> {
    let mut keys = HashSet::new();
    if let Ok(v) = load_json(&root.join("rules").join("standards.json")) {
        for c in arr(&v, "cited") {
            for k in arr(c, "std_key").iter().filter_map(|x| x.as_str()) {
                keys.insert(std_base(k));
            }
            keys.insert(std_base(&s(c, "std")));
        }
    }
    keys
}

pub(crate) fn write_ban(root: &Path) -> Result<Vec<String>, String> {
    let stage_re = Regex::new(r"^[1-9]\.[0-9]{1,2}(\.[0-9]{1,2})?$").unwrap();
    let campaign_re = Regex::new(r"^(campaign\.[a-z][a-z0-9-]*|specs/[0-9]{3})$").unwrap();
    let mut task_files = Vec::new();
    walk_ext(&root.join("tasks"), "json", &mut task_files);
    let mut journal_files = Vec::new();
    walk_ext(&root.join("journal"), "ndjson", &mut journal_files);
    // 逐文件解析独立；按 walk 原序收集以保证 truncate(9) 与报告文本一致。
    // 不可读／非法 JSON 必须显式报错，不得静默当空而漏检阶段号写入（B-43）。
    let task_results: Vec<Result<Vec<String>, String>> = task_files
        .par_iter()
        .map(|p| {
            let text = fs::read_to_string(p).map_err(|e| format!("{} 不可读：{e}", p.display()))?;
            let v: Value = serde_json::from_str(&text).map_err(|e| format!("{} 非法 JSON：{e}", p.display()))?;
            let mut vals = Vec::new();
            if let Some(x) = v.get("state").and_then(|x| x.as_str()) {
                vals.push(x.to_string());
            }
            for st in arr(&v, "steps") {
                for key in ["step", "node", "state"] {
                    if let Some(x) = st.get(key).and_then(|x| x.as_str()) {
                        vals.push(x.to_string());
                    }
                }
            }
            Ok(vals)
        })
        .collect();
    let task_vals: Vec<Vec<String>> = task_results.into_iter().collect::<Result<_, _>>()?;
    let journal_results: Vec<Result<Vec<String>, String>> = journal_files
        .par_iter()
        .map(|p| {
            let text = fs::read_to_string(p).map_err(|e| format!("{} 不可读：{e}", p.display()))?;
            let mut vals = Vec::new();
            for (idx, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let v: Value = serde_json::from_str(line)
                    .map_err(|e| format!("{} 第 {} 行非法 JSON：{e}", p.display(), idx + 1))?;
                for key in ["node", "state", "step"] {
                    if let Some(x) = v.get(key).and_then(|x| x.as_str()) {
                        vals.push(x.to_string());
                    }
                }
            }
            Ok(vals)
        })
        .collect();
    let journal_vals: Vec<Vec<String>> = journal_results.into_iter().collect::<Result<_, _>>()?;
    let mut bad = Vec::new();
    for (kind, files, vals) in [
        ("tasks", &task_files, task_vals),
        ("journal", &journal_files, journal_vals),
    ] {
        for (p, values) in files.iter().zip(vals) {
            for x in values {
                if stage_re.is_match(&x) || campaign_re.is_match(&x) {
                    bad.push(format!("{kind}:{}={x}", p.display()));
                }
            }
        }
    }
    bad.truncate(9);
    Ok(bad)
}
