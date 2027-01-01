//! 规则登记册密度只读检查（spec 092；info-only，不入门禁矩阵）。
//!
//! 读取 `rules/reference/translation-methodology/assets/rules/rule-registry.json` 中
//! `punct.dash.density` 的默认阈值（`dash_per_1000` 默认 6.0），按 SEP-CN 既有
//! `dash-scan` 口径（排除围栏代码、`>` 引块与 `## References（引用注释）`／`## 参考文献`
//! 起头的照录区；`——` 与孤立 `—` 均计；分母为汉字＋中文标点）统计破折号密度，
//! 同时统计量词“一个”密度（M-42，只测不判）。只报告候选，不改文件、不判错。
#![forbid(unsafe_code)]

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, Envelope};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

const REGISTRY_REL: &str = "rules/reference/translation-methodology/assets/rules/rule-registry.json";
const DEFAULT_RULE: &str = "punct.dash.density";
const DEFAULT_METRIC: &str = "dash_per_1000";
const DEFAULT_THRESHOLD: f64 = 6.0;
const HAN_PUNCT: &str = "，。；：？！“”‘’（）《》";
const EXEMPT: [&str; 5] = [
    "zh/SUMMARY.md",
    "zh/mu-lu-s.md",
    "zh/shu-yu-biao.md",
    "zh/ren-ming-biao.md",
    "zh/PROGRESS.md",
];

#[derive(Debug, Serialize)]
pub struct Metrics {
    pub path: String,
    pub dash2: usize,
    pub dash1: usize,
    pub han: usize,
    pub per_1000: f64,
    pub yige: usize,
    pub yige_per_1000: f64,
    pub over_threshold: bool,
}

/// 与 `specs/015` 的 `dash_scan.py` 同口径的计数：返回 `(—— 数, 孤立 — 数, 汉字＋中文标点数, “一个”数)`。
pub fn measure_text(text: &str) -> (usize, usize, usize, usize) {
    let mut dash2 = 0usize;
    let mut dash1 = 0usize;
    let mut han = 0usize;
    let mut yige = 0usize;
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
        dash2 += line.matches("——").count();
        let residue = line.replace("——", "");
        dash1 += residue.matches('—').count();
        han += residue
            .chars()
            .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c) || HAN_PUNCT.contains(*c))
            .count();
        yige += line.matches("一个").count();
    }
    (dash2, dash1, han, yige)
}

fn is_cut_heading(line: &str) -> bool {
    let t = line.trim_end();
    t == "## References（引用注释）" || t == "## 参考文献"
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// 从规则登记册 JSON 文本读出 `punct.dash.density` 的默认阈值与规则 ID；
/// 找不到时回退到内置默认（6.0／`punct.dash.density`），并返回是否命中登记册。
pub fn parse_threshold(registry: &Value) -> (String, f64, bool) {
    if let Some(rules) = registry.get("rules").and_then(|r| r.as_array()) {
        for item in rules {
            let metric = item.get("metric").and_then(|m| m.as_str()).unwrap_or("");
            let id = item.get("id").and_then(|i| i.as_str()).unwrap_or("");
            if metric != DEFAULT_METRIC && id != DEFAULT_RULE {
                continue;
            }
            let Some(v) = item
                .get("threshold")
                .and_then(|t| t.get("default"))
                .and_then(|d| d.as_f64())
            else {
                continue;
            };
            let rid = if id.is_empty() { DEFAULT_RULE } else { id };
            return (rid.to_string(), v, true);
        }
    }
    (DEFAULT_RULE.to_string(), DEFAULT_THRESHOLD, false)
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

fn measure_file(root: &Path, path: &Path, threshold: f64, min_han: usize) -> Result<Metrics, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("读文件失败：{}：{e}", path.display()))?;
    let (dash2, dash1, han, yige) = measure_text(&text);
    let total = dash2 + dash1;
    let per_1000 = if han > 0 {
        round2(total as f64 * 1000.0 / han as f64)
    } else {
        0.0
    };
    let yige_per_1000 = if han > 0 {
        round2(yige as f64 * 1000.0 / han as f64)
    } else {
        0.0
    };
    let rel = path
        .strip_prefix(root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"));
    Ok(Metrics {
        path: rel,
        dash2,
        dash1,
        han,
        per_1000,
        yige,
        yige_per_1000,
        over_threshold: han >= min_han && per_1000 >= threshold,
    })
}

/// `sep check density [--all] [--registry <路径>] [路径...]`：只读、info-only，退出码 0（输入缺失除外）。
pub fn run(root: &Path, paths: &[String], all: bool, registry: Option<&str>, min_han: usize) -> Envelope {
    if paths.is_empty() && !all {
        return Envelope::new("check.density", EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "需要路径或 --all")]);
    }
    let registry_path = match registry {
        Some(rel) => root.join(rel),
        None => root.join(REGISTRY_REL),
    };
    let (rule_id, threshold, from_registry) = match fs::read_to_string(&registry_path)
        .map_err(|e| format!("无法读取规则登记册 {}：{e}", registry_path.display()))
        .and_then(|text| serde_json::from_str::<Value>(&text).map_err(|e| format!("规则登记册 JSON 解析失败：{e}")))
    {
        Ok(value) => parse_threshold(&value),
        Err(message) => {
            return Envelope::new("check.density", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_REGISTRY", message)])
                .with_data(serde_json::json!({"mode": "info-only", "registry": registry_path.display().to_string()}));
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
            !EXEMPT.contains(&rel.as_str())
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
        match measure_file(root, target, threshold, min_han) {
            Ok(metrics) => files.push(metrics),
            Err(message) => read_errors.push(message),
        }
    }
    let candidates: Vec<&Metrics> = files.iter().filter(|m| m.over_threshold).collect();
    let code = if !missing.is_empty() || !read_errors.is_empty() {
        EXIT_INPUT_MISSING
    } else {
        EXIT_OK
    };
    let mut errors: Vec<Diagnostic> = missing
        .iter()
        .map(|p| Diagnostic::error("E_INPUT_MISSING", format!("找不到文件：{p}")))
        .collect();
    errors.extend(read_errors.into_iter().map(|m| Diagnostic::error("E_INPUT_MISSING", m)));
    Envelope::new("check.density", code)
        .with_errors(errors)
        .with_data(serde_json::json!({
            "mode": "info-only",
            "registry": registry_path.strip_prefix(root).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_else(|_| registry_path.display().to_string()),
            "registry_found": from_registry,
            "rule": rule_id,
            "metric": DEFAULT_METRIC,
            "threshold": threshold,
            "min_han": min_han,
            "counting": "dash_scan parity: (—— 与孤立 —)/（汉字＋中文标点）*1000；排除围栏代码、引块与 References 照录区",
            "files_scanned": files.len(),
            "files": files,
            "candidates": candidates.iter().map(|m| serde_json::json!({"path": m.path, "per_1000": m.per_1000, "rule": rule_id})).collect::<Vec<_>>(),
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_excludes_fence_quote_and_references() {
        let text = "# 标题\n\n这是——插入——又一个例子，一个也好。\n\n> 引文——不算，一个也不算。\n\n```text\n代码——不算，一个也不算。\n```\n\n## 参考文献\n\n文献——不算一个。\n";
        let (dash2, dash1, han, yige) = measure_text(text);
        assert_eq!(dash2, 2);
        assert_eq!(dash1, 0);
        assert_eq!(yige, 2);
        assert!(han > 0);
    }

    #[test]
    fn measure_counts_single_em_dash_as_dash1() {
        let (dash2, dash1, _han, _yige) = measure_text("北京—上海。\n还有——一个。\n");
        assert_eq!(dash2, 1);
        assert_eq!(dash1, 1);
    }

    #[test]
    fn threshold_prefers_registry_value() {
        let v: Value = serde_json::from_str(
            r#"{"rules":[{"id":"punct.dash.density","metric":"dash_per_1000","threshold":{"default":6.0}}]}"#,
        )
        .expect("json");
        let (rule, threshold, found) = parse_threshold(&v);
        assert_eq!(rule, "punct.dash.density");
        assert_eq!(threshold, 6.0);
        assert!(found);
    }

    #[test]
    fn threshold_falls_back_when_missing() {
        let v: Value = serde_json::from_str("{}").expect("json");
        let (rule, threshold, found) = parse_threshold(&v);
        assert_eq!(rule, DEFAULT_RULE);
        assert_eq!(threshold, DEFAULT_THRESHOLD);
        assert!(!found);
    }
}
