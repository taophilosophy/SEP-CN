//! EN 互转漂移对比（自 `tools/roundtrip_drift.py` 迁移；specs/053 B3 运营化）。
//!
//! 只读报告：装配扫描、I2、页面判定、词条增删相对已提交基线的差集。

use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::Path;

const MAX_LIST: usize = 40;
const PAGE_BAD: [&str; 2] = ["gap", "stale"];

fn load(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("缺输入：{}", path.display())
        } else {
            format!("读取输入失败 {}：{e}", path.display())
        }
    })?;
    serde_json::from_str(&text).map_err(|e| format!("输入 JSON 非法 {}：{e}", path.display()))
}

/// ADR-0149 退出码映射：缺输入（文件不存在）→ `EXIT_INPUT_MISSING`（2）；
/// 数据损坏（JSON 非法）／读写失败／环境错误 → `EXIT_DATA_ERROR`（3）。
pub fn error_exit_code(msg: &str) -> i32 {
    if msg.starts_with("缺输入") {
        crate::EXIT_INPUT_MISSING
    } else {
        crate::EXIT_DATA_ERROR
    }
}

/// 与 [`error_exit_code`] 配套的诊断码：`E_INPUT`（2）／`E_PARSE`（JSON 损坏）／`E_IO`（读写失败）。
pub fn error_diag_code(msg: &str) -> &'static str {
    if msg.starts_with("缺输入") {
        "E_INPUT"
    } else if msg.contains("JSON 非法") {
        "E_PARSE"
    } else {
        "E_IO"
    }
}

fn scan_map(doc: &Value) -> HashMap<String, Option<bool>> {
    let mut out = HashMap::new();
    for e in doc.get("entries").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(slug) = e.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        let v = if e.get("skipped").and_then(|x| x.as_bool()).unwrap_or(false) {
            None
        } else {
            Some(e.get("ok").and_then(|x| x.as_bool()).unwrap_or(false))
        };
        out.insert(slug.to_string(), v);
    }
    out
}

fn page_map(doc: &Value) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for e in doc.get("entries").and_then(|x| x.as_array()).into_iter().flatten() {
        let Some(slug) = e.get("slug").and_then(|x| x.as_str()) else {
            continue;
        };
        out.insert(
            slug.to_string(),
            e.get("status").and_then(|x| x.as_str()).unwrap_or("gap").to_string(),
        );
    }
    out
}

fn lst(items: &[String]) -> String {
    if items.is_empty() {
        return "（无）".to_string();
    }
    let mut lines: Vec<String> = items.iter().take(MAX_LIST).map(|x| format!("- `{x}`")).collect();
    if items.len() > MAX_LIST {
        lines.push(format!("- …另 {} 件（完整清单见报告 JSON）", items.len() - MAX_LIST));
    }
    lines.join("\n")
}

static TMP_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 同目录临时文件＋rename 原子写；写临时件与替换前双回复核。
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("建 {} 失败：{e}", parent.display()))?;
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("路径缺文件名：{}", path.display()))?;
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = path.with_file_name(format!(".{name}.{}-{seq}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, text) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("写 {} 失败：{e}", tmp.display()));
    }
    let back = match std::fs::read_to_string(&tmp) {
        Ok(b) => b,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("回读 {} 失败：{e}", tmp.display()));
        }
    };
    if back != text {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("临时文件回读不一致：{}", tmp.display()));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("替换 {} 失败：{e}", path.display()));
    }
    Ok(())
}

fn sorted_set_diff(a: &HashMap<String, Option<bool>>, b: &HashMap<String, Option<bool>>) -> Vec<String> {
    let mut v: Vec<String> = a.keys().filter(|k| !b.contains_key(*k)).cloned().collect();
    v.sort();
    v
}

/// 执行对比；`json_out`／`md_out` 可选写盘。
pub fn run(
    fresh: &str,
    baseline: &str,
    divergence: Option<&str>,
    fidelity: &str,
    page: Option<&str>,
    page_baseline: Option<&str>,
    json_out: Option<&str>,
    md_out: Option<&str>,
    quiet: bool,
) -> Result<Value, String> {
    let fresh_doc = load(Path::new(fresh))?;
    let base_doc = load(Path::new(baseline))?;
    let fresh_map = scan_map(&fresh_doc);
    let base_map = scan_map(&base_doc);

    let mut newly_failing: Vec<String> = fresh_map
        .iter()
        .filter(|(s, v)| **v == Some(false) && base_map.get(*s) == Some(&Some(true)))
        .map(|(s, _)| s.clone())
        .collect();
    let mut newly_passing: Vec<String> = fresh_map
        .iter()
        .filter(|(s, v)| **v == Some(true) && base_map.get(*s) == Some(&Some(false)))
        .map(|(s, _)| s.clone())
        .collect();
    let mut added = sorted_set_diff(&fresh_map, &base_map);
    let mut removed = sorted_set_diff(&base_map, &fresh_map);
    newly_failing.sort();
    newly_passing.sort();
    added.sort();
    removed.sort();

    let mut div_failures: Vec<Value> = Vec::new();
    if let Some(p) = divergence {
        let d = load(Path::new(p))?;
        match d.get("failures").and_then(|x| x.as_array()) {
            Some(arr) => div_failures = arr.clone(),
            None => div_failures.push(json!({"reason": "divergence 输出缺 failures 数组（拒绝当无漂移）"})),
        }
    }
    let i2_failed = !matches!(fidelity.trim(), "" | "0");

    let page_fresh = match page {
        Some(p) => Some(page_map(&load(Path::new(p))?)),
        None => None,
    };
    let page_base = match page_baseline {
        Some(p) => Some(page_map(&load(Path::new(p))?)),
        None => None,
    };
    let mut page_regressed: Vec<String> = Vec::new();
    let mut page_improved: Vec<String> = Vec::new();
    let mut page_added: Vec<String> = Vec::new();
    let mut page_removed: Vec<String> = Vec::new();
    if let (Some(pf), Some(pb)) = (&page_fresh, &page_base) {
        page_regressed = pb
            .iter()
            .filter(|(s, v)| {
                !PAGE_BAD.contains(&v.as_str()) && pf.get(*s).is_some_and(|x| PAGE_BAD.contains(&x.as_str()))
            })
            .map(|(s, _)| s.clone())
            .collect();
        page_improved = pf
            .iter()
            .filter(|(s, v)| {
                !PAGE_BAD.contains(&v.as_str()) && pb.get(*s).is_some_and(|x| PAGE_BAD.contains(&x.as_str()))
            })
            .map(|(s, _)| s.clone())
            .collect();
        page_added = pf.keys().filter(|k| !pb.contains_key(*k)).cloned().collect();
        page_removed = pb.keys().filter(|k| !pf.contains_key(*k)).cloned().collect();
        page_regressed.sort();
        page_improved.sort();
        page_added.sort();
        page_removed.sort();
    }

    let changed = !div_failures.is_empty()
        || i2_failed
        || !newly_failing.is_empty()
        || !newly_passing.is_empty()
        || !added.is_empty()
        || !removed.is_empty()
        || !page_regressed.is_empty()
        || !page_improved.is_empty()
        || !page_added.is_empty()
        || !page_removed.is_empty();

    let n_ok = fresh_map.values().filter(|v| **v == Some(true)).count();
    let n_fail = fresh_map.values().filter(|v| **v == Some(false)).count();
    let n_skip = fresh_map.values().filter(|v| v.is_none()).count();
    let p_bad = page_fresh
        .as_ref()
        .map_or(0, |m| m.values().filter(|v| PAGE_BAD.contains(&v.as_str())).count());
    let p_good = page_fresh.as_ref().map_or(0, |m| m.len()) - p_bad;

    let mut report = Map::new();
    report.insert("schema".into(), json!("sep-cn-roundtrip-drift/2"));
    report.insert("generated_by".into(), json!("sep check roundtrip-drift"));
    report.insert("changed".into(), json!(changed));
    report.insert("en_pin_drift".into(), json!(div_failures.len()));
    report.insert("i2_failed".into(), json!(i2_failed));
    report.insert(
        "assembly".into(),
        json!({"ok": n_ok, "fail": n_fail, "skipped": n_skip}),
    );
    report.insert(
        "page".into(),
        if page_fresh.is_some() {
            json!({"rule_pool": p_good, "bad": p_bad})
        } else {
            Value::Null
        },
    );
    report.insert("newly_failing".into(), json!(newly_failing));
    report.insert("newly_passing".into(), json!(newly_passing));
    report.insert("added_slugs".into(), json!(added));
    report.insert("removed_slugs".into(), json!(removed));
    report.insert("page_regressed".into(), json!(page_regressed));
    report.insert("page_improved".into(), json!(page_improved));
    report.insert("page_added".into(), json!(page_added));
    report.insert("page_removed".into(), json!(page_removed));
    report.insert(
        "divergence_failures".into(),
        json!(div_failures.iter().take(MAX_LIST).cloned().collect::<Vec<_>>()),
    );
    let report = Value::Object(report);

    if let Some(p) = json_out {
        let data = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
        write_atomic(Path::new(p), &format!("{data}\n"))?;
    }

    let mut md: Vec<String> = vec![
        "## EN 互转漂移巡检".into(),
        String::new(),
        "| 信号 | 结果 |".into(),
        "| ---- | ---- |".into(),
        format!("| 变动 | **{}** |", if changed { "有" } else { "无" }),
        format!("| ① en 钉漂移 | {} 件 |", div_failures.len()),
        format!(
            "| ② I2 重放（md≡convert(en)） | {} |",
            if i2_failed { "红灯" } else { "全绿" }
        ),
        format!("| ③ 装配转差（基线 ok→今 fail） | {} 件 |", newly_failing.len()),
        format!("| ④ 装配转好（基线 fail→今 ok） | {} 件 |", newly_passing.len()),
        format!("| ⑤ 词条增删 | +{} / −{} |", added.len(), removed.len()),
        format!("| 装配面 | ok {n_ok}／fail {n_fail}／skip {n_skip} |"),
    ];
    if page_fresh.is_some() {
        md.push(format!(
            "| ⑥⑦ B3.2 页面判定 | rule+pool {p_good}／gap+stale {p_bad}；转差 {}／转好 {} |",
            page_regressed.len(),
            page_improved.len()
        ));
        md.push(format!(
            "| ⑧ B3.2 词条增删 | +{} / −{} |",
            page_added.len(),
            page_removed.len()
        ));
    }
    md.push(String::new());
    if !div_failures.is_empty() {
        md.push("### ① en 钉漂移".into());
        md.push(String::new());
        let items: Vec<String> = div_failures
            .iter()
            .map(|x| {
                x.get("path")
                    .or_else(|| x.get("reason"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| x.to_string())
            })
            .collect();
        md.push(lst(&items));
        md.push(String::new());
    }
    if i2_failed {
        md.push("### ② I2 红灯".into());
        md.push(String::new());
        md.push("`sep check fidelity --gate` 非 0——`en/` 镜像与 convert(html) 不一致；先跑 `sep check fidelity --deep` 看逐件明细。".into());
        md.push(String::new());
    }
    if !newly_failing.is_empty() {
        md.push("### ③ 新残差（装配转差）".into());
        md.push(String::new());
        md.push(lst(&newly_failing));
        md.push(String::new());
    }
    if !newly_passing.is_empty() {
        md.push("### ④ 装配转好（基线可更新）".into());
        md.push(String::new());
        md.push(lst(&newly_passing));
        md.push(String::new());
    }
    if !added.is_empty() || !removed.is_empty() {
        md.push("### ⑤ 词条增删".into());
        md.push(String::new());
        if !added.is_empty() {
            md.push(format!("新增：\n\n{}", lst(&added)));
            md.push(String::new());
        }
        if !removed.is_empty() {
            md.push(format!("缺失：\n\n{}", lst(&removed)));
            md.push(String::new());
        }
    }
    if page_fresh.is_some()
        && (!page_regressed.is_empty()
            || !page_improved.is_empty()
            || !page_added.is_empty()
            || !page_removed.is_empty())
    {
        md.push("### ⑥⑦⑧ B3.2 页面判定变动".into());
        md.push(String::new());
        if !page_regressed.is_empty() {
            md.push(format!(
                "页面转差（rule/pool → gap/stale）：\n\n{}",
                lst(&page_regressed)
            ));
            md.push(String::new());
        }
        if !page_improved.is_empty() {
            md.push(format!("页面转好（基线可更新）：\n\n{}", lst(&page_improved)));
            md.push(String::new());
        }
        if !page_added.is_empty() || !page_removed.is_empty() {
            if !page_added.is_empty() {
                md.push(format!(
                    "新增：{}",
                    page_added
                        .iter()
                        .map(|s| format!("`{s}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            if !page_removed.is_empty() {
                md.push(format!(
                    "缺失：{}",
                    page_removed
                        .iter()
                        .map(|s| format!("`{s}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
            md.push(String::new());
        }
    }
    md.push("**落地方向**：③ 新残差 → 人审定四出口（勘误／补丁／转换器／例外登记）；④ 转好 → 重跑 `sep assemble roundtrip --all --out specs/053-en-template-audit/results/assembly-scan-all.json` 并提交基线；⑥ 转差 → 重跑 `sep assemble page --all --build` 复核池面，人审缺口族；⑦ 转好 → 重跑 B3.2 判定并提交 page-scan-all 基线；① → 走 update 任务（specs/001）；② → 查 `en/` 镜像是否被手改。".into());
    let md_text = format!("{}\n", md.join("\n"));
    if let Some(p) = md_out {
        write_atomic(Path::new(p), &md_text)?;
    }
    if !quiet {
        print!("{md_text}");
    }
    if let Ok(out) = std::env::var("GITHUB_OUTPUT") {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(out) {
            let _ = writeln!(f, "changed={}", if changed { "true" } else { "false" });
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_and_page_maps() {
        let d = json!({"entries":[{"slug":"a","ok":true},{"slug":"b","ok":false},{"slug":"c","skipped":true}]});
        let m = scan_map(&d);
        assert_eq!(m["a"], Some(true));
        assert_eq!(m["c"], None);
        let p = page_map(&json!({"entries":[{"slug":"x","status":"rule"},{"slug":"y"}]}));
        assert_eq!(p["x"], "rule");
        assert_eq!(p["y"], "gap");
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-rdrift-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).expect("mkdir");
        }
        std::fs::write(p, content).expect("write");
    }

    #[test]
    fn lst_lists_and_caps() {
        assert_eq!(lst(&[]), "（无）");
        let items: Vec<String> = (0..45).map(|i| format!("s{i}")).collect();
        let s = lst(&items);
        assert!(s.contains("- `s0`"));
        assert!(s.contains("另 5 件"));
    }

    #[test]
    fn run_detects_all_signal_kinds() {
        let root = unique("run");
        // fresh：a 由 ok→fail、b 由 fail→ok、c 新增、d 被删；
        write(
            &root,
            "fresh.json",
            &json!({"entries": [
                {"slug": "a", "ok": false},
                {"slug": "b", "ok": true},
                {"slug": "c", "ok": true},
                {"slug": "z", "skipped": true}
            ]})
            .to_string(),
        );
        write(
            &root,
            "base.json",
            &json!({"entries": [
                {"slug": "a", "ok": true},
                {"slug": "b", "ok": false},
                {"slug": "d", "ok": true}
            ]})
            .to_string(),
        );
        write(
            &root,
            "div.json",
            &json!({"failures": [{"path": "en/x/index.html"}]}).to_string(),
        );
        write(
            &root,
            "page.json",
            &json!({"entries": [
                {"slug": "p1", "status": "gap"},
                {"slug": "p2", "status": "rule"},
                {"slug": "p3", "status": "pool"}
            ]})
            .to_string(),
        );
        write(
            &root,
            "pagebase.json",
            &json!({"entries": [
                {"slug": "p1", "status": "rule"},
                {"slug": "p2", "status": "gap"},
                {"slug": "p4", "status": "rule"}
            ]})
            .to_string(),
        );
        let report = run(
            root.join("fresh.json").to_str().expect("p"),
            root.join("base.json").to_str().expect("p"),
            Some(root.join("div.json").to_str().expect("p")),
            "0",
            Some(root.join("page.json").to_str().expect("p")),
            Some(root.join("pagebase.json").to_str().expect("p")),
            Some(root.join("out/report.json").to_str().expect("p")),
            Some(root.join("out/report.md").to_str().expect("p")),
            true,
        )
        .expect("run");
        assert_eq!(report["changed"], true);
        assert_eq!(report["en_pin_drift"], 1);
        assert_eq!(report["i2_failed"], false);
        assert_eq!(report["newly_failing"], json!(["a"]));
        assert_eq!(report["newly_passing"], json!(["b"]));
        assert_eq!(report["added_slugs"], json!(["c", "z"]));
        assert_eq!(report["removed_slugs"], json!(["d"]));
        assert_eq!(report["page"]["bad"], 1);
        assert_eq!(report["page_regressed"], json!(["p1"]));
        assert_eq!(report["page_improved"], json!(["p2"]));
        assert_eq!(report["page_added"], json!(["p3"]));
        assert_eq!(report["page_removed"], json!(["p4"]));
        assert!(root.join("out/report.json").is_file());
        let md = std::fs::read_to_string(root.join("out/report.md")).expect("md");
        assert!(md.contains("### ① en 钉漂移"));
        // I2 红 → changed 且 md 提示
        let report = run(
            root.join("fresh.json").to_str().expect("p"),
            root.join("base.json").to_str().expect("p"),
            None,
            "3",
            None,
            None,
            None,
            Some(root.join("out/i2.md").to_str().expect("p")),
            true,
        )
        .expect("run");
        assert_eq!(report["i2_failed"], true);
        let md = std::fs::read_to_string(root.join("out/i2.md")).expect("md");
        assert!(md.contains("### ② I2 红灯"));
        std::fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_reports_missing_inputs() {
        let root = unique("missing");
        let err = run("nope.json", "nope2.json", None, "0", None, None, None, None, true).expect_err("missing");
        assert!(err.contains("缺输入"), "{err}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn missing_vs_corrupt_exit_codes_distinguished() {
        let root = unique("exit-kind");
        write(&root, "base.json", &json!({"entries": []}).to_string());
        write(&root, "bad.json", "{not-json");
        let base = root.join("base.json");
        let missing = root.join("missing.json");
        let bad = root.join("bad.json");
        let err_missing = run(
            missing.to_str().unwrap(),
            base.to_str().unwrap(),
            None,
            "0",
            None,
            None,
            None,
            None,
            true,
        )
        .expect_err("missing");
        assert_eq!(error_exit_code(&err_missing), crate::EXIT_INPUT_MISSING);
        assert_eq!(error_diag_code(&err_missing), "E_INPUT");
        let err_bad = run(
            bad.to_str().unwrap(),
            base.to_str().unwrap(),
            None,
            "0",
            None,
            None,
            None,
            None,
            true,
        )
        .expect_err("bad json");
        assert_eq!(error_exit_code(&err_bad), crate::EXIT_DATA_ERROR);
        assert_eq!(error_diag_code(&err_bad), "E_PARSE");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_rejects_missing_divergence_file() {
        let root = unique("div-missing");
        write(&root, "fresh.json", &json!({"entries": []}).to_string());
        write(&root, "base.json", &json!({"entries": []}).to_string());
        let missing = root.join("no-such-div.json");
        let err = run(
            root.join("fresh.json").to_str().expect("p"),
            root.join("base.json").to_str().expect("p"),
            Some(missing.to_str().expect("p")),
            "0",
            None,
            None,
            None,
            None,
            true,
        )
        .expect_err("缺失 divergence 应报错");
        assert!(err.contains("缺输入") && err.contains("no-such-div.json"), "{err}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_rejects_missing_or_invalid_page_inputs() {
        let root = unique("page-missing");
        write(&root, "fresh.json", &json!({"entries": []}).to_string());
        write(&root, "base.json", &json!({"entries": []}).to_string());
        write(&root, "page.json", &json!({"entries": []}).to_string());
        write(&root, "bad.json", "{not-json");
        let fresh = root.join("fresh.json");
        let base = root.join("base.json");
        let page = root.join("page.json");
        let bad = root.join("bad.json");
        let missing = root.join("no-such-page.json");
        let err = run(
            fresh.to_str().expect("p"),
            base.to_str().expect("p"),
            None,
            "0",
            Some(missing.to_str().expect("p")),
            Some(page.to_str().expect("p")),
            None,
            None,
            true,
        )
        .expect_err("缺失 page 应报错");
        assert!(err.contains("缺输入") && err.contains("no-such-page.json"), "{err}");
        let err = run(
            fresh.to_str().expect("p"),
            base.to_str().expect("p"),
            None,
            "0",
            Some(bad.to_str().expect("p")),
            Some(page.to_str().expect("p")),
            None,
            None,
            true,
        )
        .expect_err("非法 page JSON 应报错");
        assert!(err.contains("JSON 非法") && err.contains("bad.json"), "{err}");
        let err = run(
            fresh.to_str().expect("p"),
            base.to_str().expect("p"),
            None,
            "0",
            Some(page.to_str().expect("p")),
            Some(missing.to_str().expect("p")),
            None,
            None,
            true,
        )
        .expect_err("缺失 page-baseline 应报错");
        assert!(err.contains("缺输入") && err.contains("no-such-page.json"), "{err}");
        let err = run(
            fresh.to_str().expect("p"),
            base.to_str().expect("p"),
            None,
            "0",
            Some(page.to_str().expect("p")),
            Some(bad.to_str().expect("p")),
            None,
            None,
            true,
        )
        .expect_err("非法 page-baseline JSON 应报错");
        assert!(err.contains("JSON 非法") && err.contains("bad.json"), "{err}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn write_atomic_replaces_existing_file_without_tmp_residue() {
        let root = unique("atomic");
        let p = root.join("out/report.json");
        write_atomic(&p, "first\n").expect("write");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "first\n");
        write_atomic(&p, "second\n").expect("rewrite");
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "second\n");
        let leftovers: Vec<String> = std::fs::read_dir(root.join("out"))
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn run_cleans_tmp_and_errors_when_output_is_a_directory() {
        let root = unique("atomic-fail");
        write(&root, "fresh.json", &json!({"entries": []}).to_string());
        write(&root, "base.json", &json!({"entries": []}).to_string());
        std::fs::create_dir_all(root.join("out/report.json")).expect("blocker dir");
        let err = run(
            root.join("fresh.json").to_str().expect("p"),
            root.join("base.json").to_str().expect("p"),
            None,
            "0",
            None,
            None,
            Some(root.join("out/report.json").to_str().expect("p")),
            Some(root.join("out/report.md").to_str().expect("p")),
            true,
        )
        .expect_err("输出落点是目录应报错");
        assert!(err.contains("report.json"), "{err}");
        let leftovers: Vec<String> = std::fs::read_dir(root.join("out"))
            .expect("read dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
        assert!(!root.join("out/report.md").exists(), "JSON 写失败后不得写出 MD");
        std::fs::remove_dir_all(&root).ok();
    }
}
