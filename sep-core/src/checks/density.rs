//! 规则登记册密度硬门（spec 096；独立于 AI 味检测）。
//!
//! 读取 `rules/reference/translation-methodology/assets/rules/rule-registry.json` 中
//! `punct.dash.density`（破折号）与 `style.yige`（量词“一个”）的默认阈值（均 6.0/千 N 单位），
//! 按 `N = 汉字数 + 西文词数 + 数字串数`（与 `check_output.py` 同口径）统计正文密度；
//! 正文 `units ≥ min_units` 才判定，超过阈值为 error（`E_DASH_DENSITY`／`E_YIGE_DENSITY`），
//! 退出码 1。既有存量违规以 `rules/density-baseline.json` 棘轮登记（只允许持平或下降）。
//! 排除 5 个生成物与 `zh/qian-yan`／`zh/guan-yu`／`zh/fang-fa-lun` 非词条目录；不改文件。
#![forbid(unsafe_code)]

use crate::rule_registry::RuleRegistry;
use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const DASH_RULE: &str = "punct.dash.density";
const YIGE_RULE: &str = "style.yige";
const DEFAULT_THRESHOLD: f64 = 6.0;
const BASELINE_REL: &str = "rules/density-baseline.json";
const BASELINE_SCHEMA: &str = "sep-cn-density-baseline/1";
const EXEMPT: [&str; 5] = [
    "zh/SUMMARY.md",
    "zh/mu-lu-s.md",
    "zh/shu-yu-biao.md",
    "zh/ren-ming-biao.md",
    "zh/PROGRESS.md",
];
const EXEMPT_PREFIXES: [&str; 3] = ["zh/qian-yan/", "zh/guan-yu/", "zh/fang-fa-lun/"];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub dash2: usize,
    pub dash1: usize,
    pub han: usize,
    pub units: usize,
    pub yige: usize,
}

#[derive(Debug, Serialize)]
pub struct Metrics {
    pub path: String,
    pub dash2: usize,
    pub dash1: usize,
    pub han: usize,
    pub units: usize,
    pub per_1000: f64,
    pub yige: usize,
    pub yige_per_1000: f64,
    pub over_dash: bool,
    pub over_yige: bool,
    pub over_threshold: bool,
    pub suppressed: bool,
    #[serde(skip)]
    raw_dash_per_1000: f64,
    #[serde(skip)]
    raw_yige_per_1000: f64,
}

#[derive(Debug, Default, Clone, Copy)]
struct Baseline {
    dash: Option<f64>,
    yige: Option<f64>,
}

fn is_han(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

fn count_units(text: &str) -> (usize, usize) {
    let mut han = 0usize;
    let mut latin = 0usize;
    let mut in_token = false;
    for c in text.chars() {
        if is_han(c) {
            han += 1;
            in_token = false;
        } else if c.is_ascii_alphanumeric() {
            if !in_token {
                latin += 1;
                in_token = true;
            }
        } else if !(in_token && (c == '-' || c == '\'' || c == '’')) {
            in_token = false;
        }
    }
    (han, latin)
}

/// 与 `specs/015` 的 `dash_scan.py` 同口径的计数（分母改为方法论 N 单位）：
/// 返回 `——` 数、孤立 `—` 数、汉字数、N 单位数（汉字＋西文词＋数字串）、“一个”数。
pub fn measure_text(text: &str) -> Counts {
    let mut counts = Counts::default();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if line.starts_with('>') {
            continue;
        }
        if is_cut_heading(line) {
            break;
        }
        counts.dash2 += line.matches("——").count();
        let residue = line.replace("——", "");
        counts.dash1 += residue.matches('—').count();
        let (han, latin) = count_units(&residue);
        counts.han += han;
        counts.units += han + latin;
        counts.yige += line.matches("一个").count();
    }
    counts
}

fn is_cut_heading(line: &str) -> bool {
    let t = line.trim_end();
    t == "## References（引用注释）" || t == "## 参考文献"
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("读取目录失败：{}：{e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_md(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

fn is_exempt(rel: &str) -> bool {
    EXEMPT.contains(&rel) || EXEMPT_PREFIXES.iter().any(|prefix| rel.starts_with(prefix))
}

fn measure_file(root: &Path, path: &Path) -> Result<Metrics, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读文件失败：{}：{e}", path.display()))?;
    let counts = measure_text(&text);
    let total_dash = counts.dash2 + counts.dash1;
    let raw_dash_per_1000 = if counts.units > 0 {
        total_dash as f64 * 1000.0 / counts.units as f64
    } else {
        0.0
    };
    let raw_yige_per_1000 = if counts.units > 0 {
        counts.yige as f64 * 1000.0 / counts.units as f64
    } else {
        0.0
    };
    let per_1000 = round2(raw_dash_per_1000);
    let yige_per_1000 = round2(raw_yige_per_1000);
    let rel = path
        .strip_prefix(root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"));
    Ok(Metrics {
        path: rel,
        dash2: counts.dash2,
        dash1: counts.dash1,
        han: counts.han,
        units: counts.units,
        per_1000,
        yige: counts.yige,
        yige_per_1000,
        over_dash: false,
        over_yige: false,
        over_threshold: false,
        suppressed: false,
        raw_dash_per_1000,
        raw_yige_per_1000,
    })
}

fn load_baseline(root: &Path) -> Result<BTreeMap<String, Baseline>, String> {
    let path = root.join(BASELINE_REL);
    if !path.is_file() {
        return Ok(BTreeMap::new());
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("无法读取密度基线 {}：{e}", path.display()))?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("密度基线 JSON 解析失败：{e}"))?;
    if value.get("schema").and_then(Value::as_str) != Some(BASELINE_SCHEMA) {
        return Err(format!("密度基线 schema 须为 {BASELINE_SCHEMA}"));
    }
    let mut out = BTreeMap::new();
    if let Some(entries) = value.get("entries").and_then(Value::as_array) {
        for item in entries {
            let Some(rel) = item.get("path").and_then(Value::as_str) else {
                return Err("密度基线条目缺 path".to_string());
            };
            let baseline = Baseline {
                dash: item.get("dash_per_1000").and_then(Value::as_f64),
                yige: item.get("yige_per_1000").and_then(Value::as_f64),
            };
            out.insert(rel.to_string(), baseline);
        }
    }
    Ok(out)
}

fn threshold_or_default(registry: &RuleRegistry, id: &str) -> f64 {
    registry
        .threshold_default(id)
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(DEFAULT_THRESHOLD)
}

/// `sep check density [--all] [--registry <路径>] [--min-han N] [路径...]`：
/// 独立硬门，超线退出码 1；只读，不改文件。
pub fn run(root: &Path, paths: &[String], all: bool, registry: Option<&str>, min_units: usize) -> Envelope {
    if paths.is_empty() && !all {
        return Envelope::new("check.density", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let registry_path = match registry {
        Some(raw) if Path::new(raw).is_absolute() => PathBuf::from(raw),
        Some(raw) => root.join(raw),
        None => root.join(crate::rule_registry::REGISTRY_REL),
    };
    let registry = match RuleRegistry::load_path(&registry_path) {
        Ok(registry) => registry,
        Err(message) => {
            return Envelope::new("check.density", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_REGISTRY", message)])
                .with_data(serde_json::json!({
                    "mode": "hard-gate",
                    "registry": registry_path.display().to_string(),
                }));
        }
    };
    let dash_threshold = threshold_or_default(&registry, DASH_RULE);
    let yige_threshold = threshold_or_default(&registry, YIGE_RULE);
    let registry_found = registry.find(DASH_RULE).is_some() && registry.find(YIGE_RULE).is_some();
    let baseline = match load_baseline(root) {
        Ok(baseline) => baseline,
        Err(message) => {
            return Envelope::new("check.density", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_BASELINE_DATA", message)]);
        }
    };
    let mut targets: Vec<PathBuf> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    if all {
        let zh = root.join("zh");
        if let Err(message) = collect_md(&zh, &mut targets) {
            return Envelope::new("check.density", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_INPUT_DIR", message)]);
        }
        targets.retain(|p| {
            let rel = p
                .strip_prefix(root)
                .map(|r| r.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            !is_exempt(rel.as_str())
        });
    } else {
        for raw in paths {
            let abs = if Path::new(raw).is_absolute() {
                PathBuf::from(raw)
            } else {
                root.join(raw)
            };
            if abs.is_file() {
                targets.push(abs);
            } else {
                missing.push(raw.clone());
            }
        }
    }
    let mut files: Vec<Metrics> = Vec::new();
    let mut read_errors: Vec<String> = Vec::new();
    for target in &targets {
        match measure_file(root, target) {
            Ok(mut metrics) => {
                metrics.over_dash = metrics.units >= min_units && metrics.raw_dash_per_1000 > dash_threshold;
                metrics.over_yige = metrics.units >= min_units && metrics.raw_yige_per_1000 > yige_threshold;
                metrics.over_threshold = metrics.over_dash || metrics.over_yige;
                files.push(metrics);
            }
            Err(message) => read_errors.push(message),
        }
    }
    let mut errors: Vec<Diagnostic> = missing
        .iter()
        .map(|p| Diagnostic::error("E_INPUT_MISSING", format!("找不到文件：{p}")))
        .collect();
    errors.extend(read_errors.into_iter().map(|m| Diagnostic::error("E_INPUT_MISSING", m)));
    let input_failed = !errors.is_empty();
    let mut violations: Vec<Value> = Vec::new();
    let mut suppressed: Vec<Value> = Vec::new();
    for metrics in &mut files {
        if !metrics.over_threshold {
            continue;
        }
        let entry = baseline.get(&metrics.path);
        let dash_suppressed = metrics.over_dash
            && entry
                .and_then(|b| b.dash)
                .is_some_and(|ceiling| metrics.raw_dash_per_1000 <= ceiling);
        let yige_suppressed = metrics.over_yige
            && entry
                .and_then(|b| b.yige)
                .is_some_and(|ceiling| metrics.raw_yige_per_1000 <= ceiling);
        metrics.suppressed = metrics.over_threshold
            && (!metrics.over_dash || dash_suppressed)
            && (!metrics.over_yige || yige_suppressed);
        if metrics.over_dash {
            if dash_suppressed {
                suppressed.push(serde_json::json!({
                    "path": metrics.path,
                    "metric": "dash_per_1000",
                    "value": metrics.per_1000,
                    "baseline": entry.and_then(|b| b.dash),
                    "rule": DASH_RULE,
                }));
            } else {
                violations.push(serde_json::json!({
                    "path": metrics.path,
                    "metric": "dash_per_1000",
                    "value": metrics.per_1000,
                    "threshold": dash_threshold,
                    "rule": DASH_RULE,
                }));
                errors.push(Diagnostic::error(
                    "E_DASH_DENSITY",
                    format!(
                        "{} 破折号密度 {:.3}/千 units 超过硬上限 {:.3}（规则 {DASH_RULE}）",
                        metrics.path, metrics.raw_dash_per_1000, dash_threshold
                    ),
                ));
            }
        }
        if metrics.over_yige {
            if yige_suppressed {
                suppressed.push(serde_json::json!({
                    "path": metrics.path,
                    "metric": "yige_per_1000",
                    "value": metrics.yige_per_1000,
                    "baseline": entry.and_then(|b| b.yige),
                    "rule": YIGE_RULE,
                }));
            } else {
                violations.push(serde_json::json!({
                    "path": metrics.path,
                    "metric": "yige_per_1000",
                    "value": metrics.yige_per_1000,
                    "threshold": yige_threshold,
                    "rule": YIGE_RULE,
                }));
                errors.push(Diagnostic::error(
                    "E_YIGE_DENSITY",
                    format!(
                        "{} 量词“一个”密度 {:.3}/千 units 超过硬上限 {:.3}（规则 {YIGE_RULE}）",
                        metrics.path, metrics.raw_yige_per_1000, yige_threshold
                    ),
                ));
            }
        }
    }
    let code = if input_failed {
        EXIT_INPUT_MISSING
    } else if !violations.is_empty() {
        EXIT_VIOLATION
    } else {
        EXIT_OK
    };
    let candidates: Vec<Value> = files
        .iter()
        .filter(|m| m.over_threshold)
        .map(|m| {
            serde_json::json!({
                "path": m.path,
                "per_1000": m.per_1000,
                "yige_per_1000": m.yige_per_1000,
                "suppressed": m.suppressed,
            })
        })
        .collect();
    Envelope::new("check.density", code)
        .with_errors(errors)
        .with_data(serde_json::json!({
            "mode": "hard-gate",
            "registry": registry.path.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_else(|_| registry.path.display().to_string()),
            "registry_found": registry_found,
            "rule": DASH_RULE,
            "metric": "dash_per_1000",
            "threshold": dash_threshold,
            "yige_rule": YIGE_RULE,
            "yige_metric": "yige_per_1000",
            "yige_threshold": yige_threshold,
            "min_units": min_units,
            "counting": "N = 汉字数 + 西文词数 + 数字串数；破折号计 —— 与孤立 —；排除围栏代码、引块与 References 照录区；排除 qian-yan／guan-yu／fang-fa-lun 与 5 个生成物",
            "baseline": BASELINE_REL,
            "files_scanned": files.len(),
            "files": files,
            "candidates": candidates,
            "violations": violations,
            "baseline_suppressed": suppressed,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_excludes_fence_quote_and_references() {
        let text = "# 标题\n\n这是——插入——又一个例子，一个也好。\n\n> 引文——不算，一个也不算。\n\n```text\n代码——不算，一个也不算。\n```\n\n## 参考文献\n\n文献——不算一个。\n";
        let counts = measure_text(text);
        assert_eq!(counts.dash2, 2);
        assert_eq!(counts.dash1, 0);
        assert_eq!(counts.yige, 2);
        assert!(counts.han > 0);
        assert!(counts.units >= counts.han);
    }

    #[test]
    fn measure_counts_single_em_dash_as_dash1() {
        let counts = measure_text("北京—上海。\n还有——一个。\n");
        assert_eq!(counts.dash2, 1);
        assert_eq!(counts.dash1, 1);
    }

    #[test]
    fn units_counts_han_and_latin_tokens() {
        let counts = measure_text("中文 English words 123，中文。\n");
        assert_eq!(counts.han, 4);
        assert_eq!(counts.units, 4 + 3);
    }

    fn fixture(tag: &str, body: &str, registry_json: &str, baseline_json: Option<&str>) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-density-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("zh/a")).expect("建临时目录失败");
        fs::create_dir_all(root.join("rules/reference/translation-methodology/assets/rules")).expect("建规则目录失败");
        fs::write(root.join("zh/a/sample.md"), body).expect("写样本失败");
        fs::write(root.join(crate::rule_registry::REGISTRY_REL), registry_json).expect("写登记册失败");
        if let Some(text) = baseline_json {
            fs::write(root.join(BASELINE_REL), text).expect("写基线失败");
        }
        root
    }

    const REGISTRY: &str = r#"{"rules":[
        {"id":"punct.dash.density","family":"punct","title":"dash","mode":"density","level":"error","codes":["E_DASH_DENSITY"],"metric":"dash_per_1000","threshold":{"default":6.0,"unit":"per_1000_N","min_units":500,"basis":"test"}},
        {"id":"style.yige","family":"language","title":"yige","mode":"density","level":"error","codes":["E_YIGE_DENSITY"],"metric":"yige_per_1000","threshold":{"default":6.0,"unit":"per_1000_N","min_units":500,"basis":"test"}}
    ]}"#;

    #[test]
    fn hard_gate_fails_over_both_limits() {
        let body = format!("# 标题\n\n{}", "这是一个例子——测试。".repeat(120));
        let root = fixture("over", &body, REGISTRY, None);
        let env = run(&root, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{:?}", env.errors);
        let codes: Vec<String> = env.errors.iter().map(|e| e.code.clone()).collect();
        assert!(codes.iter().any(|c| c == "E_DASH_DENSITY"), "{codes:?}");
        assert!(codes.iter().any(|c| c == "E_YIGE_DENSITY"), "{codes:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn below_min_units_and_within_limit_passes() {
        let root = fixture("short", "# 标题\n\n这是一——个例子。\n", REGISTRY, None);
        let env = run(&root, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);

        let body = format!("# 标题\n\n{}", "这是普通中文段落内容没有任何密度问题。".repeat(30));
        let root2 = fixture("ok", &body, REGISTRY, None);
        let env = run(&root2, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&root2);
    }

    #[test]
    fn baseline_ratchet_suppresses_legacy_value_only() {
        let body = format!("# 标题\n\n{}", "这是一个例子——测试。".repeat(120));
        let root = fixture(
            "baseline",
            &body,
            REGISTRY,
            Some(
                r#"{"schema":"sep-cn-density-baseline/1","entries":[{"path":"zh/a/sample.md","dash_per_1000":9999.0,"yige_per_1000":9999.0}]}"#,
            ),
        );
        let env = run(&root, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert!(
            env.data["baseline_suppressed"]
                .as_array()
                .is_some_and(|a| !a.is_empty())
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn all_excludes_non_entry_dirs() {
        let root = fixture("all", "# 标题\n\n正文。\n", REGISTRY, None);
        fs::create_dir_all(root.join("zh/qian-yan")).expect("建日志目录失败");
        fs::write(
            root.join("zh/qian-yan/log.md"),
            format!("# 日志\n\n{}", "这是一个例子——测试。".repeat(120)),
        )
        .expect("写日志失败");
        let env = run(&root, &[], true, None, 1);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["files_scanned"], serde_json::json!(1));
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn threshold_and_ratchet_use_unrounded_ratio() {
        // 12 个“——”配到恰好 units=1999：原始密度=12000/1999≈6.003，round2 显示为 6.0。
        let mut body = String::from("# 标题\n\n");
        for _ in 0..12 {
            body.push_str("——汉");
        }
        while measure_text(&body).units < 1999 {
            body.push('汉');
        }
        body.push('\n');
        assert_eq!(measure_text(&body).dash2, 12);
        assert_eq!(measure_text(&body).units, 1999);
        let root = fixture("raw-over", &body, REGISTRY, None);
        let env = run(&root, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env.data["files"][0]["per_1000"], serde_json::json!(6.0));
        assert_eq!(
            env.exit_code, EXIT_VIOLATION,
            "原始密度超 6.0 不得因四舍五入放行：{env:?}"
        );
        assert!(env.errors.iter().any(|e| e.code == "E_DASH_DENSITY"));

        // 恰为 6.0（12000/2000）按 > 阈值规则放行。
        let mut exact_eq = String::from("# 标题\n\n");
        for _ in 0..12 {
            exact_eq.push_str("——汉");
        }
        while measure_text(&exact_eq).units < 2000 {
            exact_eq.push('汉');
        }
        exact_eq.push('\n');
        assert_eq!(measure_text(&exact_eq).dash2, 12);
        assert_eq!(measure_text(&exact_eq).units, 2000);
        let root_eq = fixture("raw-eq", &exact_eq, REGISTRY, None);
        let env_eq = run(&root_eq, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env_eq.data["files"][0]["dash2"], serde_json::json!(12));
        assert_eq!(env_eq.exit_code, EXIT_OK, "恰等于 6.0 应放行：{env_eq:?}");

        // 棘轮比较同样按未舍入值：上限写 6.001，原值 6.003 不应被压制。
        let root_ratchet = fixture(
            "raw-ratchet",
            &body,
            REGISTRY,
            Some(
                r#"{"schema":"sep-cn-density-baseline/1","entries":[{"path":"zh/a/sample.md","dash_per_1000":6.001}]}"#,
            ),
        );
        let env_r = run(&root_ratchet, &["zh/a/sample.md".to_string()], false, None, 500);
        assert_eq!(env_r.exit_code, EXIT_VIOLATION, "超过棘轮原值上限不得压制：{env_r:?}");
        assert!(env_r.data["baseline_suppressed"].as_array().is_some_and(Vec::is_empty));

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&root_eq);
        let _ = fs::remove_dir_all(&root_ratchet);
    }
}
