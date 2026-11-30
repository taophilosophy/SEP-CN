#![allow(clippy::collapsible_if)]
//! q1–q6 六轴链编排（064 T093）。
//!
//! `sep audit --axis q3` 单轴；`--axis q1,q2,q3,q4,q5,q6` 或 `--axis all` 全链。
//! 默认串行；`--serial` 显式串行，省略即并行（rayon）。各轴独立运行 `--gate --all`，
//! 结果按 q1…q6 固定顺序收集；串行与并行的 axes 数组与退出码必须一致。

use crate::checks::{cite, grammar, logic, measure, punct, register};
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Debug, Serialize)]
struct AxisResult {
    axis: String,
    exit_code: i32,
    problems: Vec<String>,
    data: Value,
}

#[derive(Debug, Serialize)]
struct Report {
    axes: Vec<AxisResult>,
    total: usize,
    failed: usize,
    mode: &'static str,
}

const ALL_AXES: [&str; 6] = ["q1", "q2", "q3", "q4", "q5", "q6"];

fn run_axis(root: &Path, axis: &str) -> Option<AxisResult> {
    let envelope = match axis {
        "q1" => cite::run(root, None, false, true, false, None),
        "q2" => logic::run(root, None, false, true, 30, None),
        "q3" => grammar::run(root, None, false, true, None),
        "q4" => register::run(root, None, false, true, None),
        "q5" => measure::run(root, None, false, true, None),
        "q6" => punct::run(root, None, false, true, None),
        _ => return None,
    };
    let problems: Vec<String> = envelope
        .data
        .get("problems")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    Some(AxisResult {
        axis: axis.to_string(),
        exit_code: envelope.exit_code,
        problems,
        data: envelope.data,
    })
}

fn parse_axes(spec: &str) -> Result<Vec<&'static str>, String> {
    let mut out = Vec::new();
    for part in spec.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if p == "all" {
            out.extend(ALL_AXES);
            continue;
        }
        match ALL_AXES.iter().find(|a| **a == p) {
            Some(a) => out.push(*a),
            None => return Err(format!("未知轴：{p}（可选 q1–q6 或 all）")),
        }
    }
    if out.is_empty() {
        return Err("--axis 不能为空".to_string());
    }
    Ok(out)
}

pub fn run(root: &Path, spec: &str, serial: bool) -> Envelope {
    let axes = match parse_axes(spec) {
        Ok(a) => a,
        Err(err) => {
            return Envelope::new("audit --axis", 2)
                .with_errors(vec![Diagnostic::error("E_INPUT", err)]);
        }
    };
    let results: Vec<Option<AxisResult>> = if serial {
        axes.iter().map(|a| run_axis(root, a)).collect()
    } else {
        axes.par_iter().map(|a| run_axis(root, a)).collect()
    };
    let mut out = Vec::new();
    for (axis, res) in axes.iter().zip(results) {
        match res {
            Some(r) => out.push(r),
            None => {
                return Envelope::new("audit --axis", 3).with_errors(vec![Diagnostic::error(
                    "E_AXIS",
                    format!("轴 {axis} 无迁移实现"),
                )]);
            }
        }
    }
    let failed = out.iter().filter(|r| r.exit_code != EXIT_OK).count();
    let exit = if failed > 0 { EXIT_VIOLATION } else { EXIT_OK };
    let report = Report {
        total: out.len(),
        failed,
        mode: if serial { "serial" } else { "parallel" },
        axes: out,
    };
    let mut envelope = Envelope::new("audit --axis", exit)
        .with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_AXIS_GATE",
            format!("{failed} 个轴未通过"),
        )]);
    }
    envelope
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_and_parallel_axes_agree() {
        let root = Path::new("..");
        let serial = run(root, "all", true);
        let parallel = run(root, "all", false);
        assert_eq!(serial.exit_code, parallel.exit_code);
        let sa = serial.data.get("axes").cloned().unwrap_or_default();
        let pa = parallel.data.get("axes").cloned().unwrap_or_default();
        assert_eq!(sa, pa, "串行与并行的 axes 数组必须一致");
    }
}
