//! `term-anchor` 门禁：锚点零命中率（073-A1.9）。
//!
//! 阈值由 A1.5 实测确定（当前 96/9,244≈1.04%，默认 2.0%）。只统计
//! `anchor-none.tsv` 的零命中行，不误伤有效／可解析锚点；锚点表缺失即硬错误，
//! 不以“没看见”代“合规”。

use crate::termbase::tbx;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::json;
use std::path::Path;

const DEFAULT_NONE: &str = "specs/073-residual-consolidation/results/anchor-none.tsv";

pub fn run(root: &Path, threshold_pct: f64) -> Envelope {
    let parsed = match tbx::parse(&root.join("baseline/termbase/terms.tbx")) {
        Ok(p) => p,
        Err(e) => {
            return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("term-anchor", e)]);
        }
    };
    let total = parsed.records.len();
    let path = root.join(DEFAULT_NONE);
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "term-anchor",
                format!("锚点表缺失（先跑 sep termbase anchors）: {}: {e}", path.display()),
            )]);
        }
    };
    let zero = text.lines().skip(1).filter(|l| !l.trim().is_empty()).count();
    let rate = if total == 0 {
        0.0
    } else {
        zero as f64 * 100.0 / total as f64
    };
    let threshold = if threshold_pct <= 0.0 { 2.0 } else { threshold_pct };
    let ok = rate <= threshold;
    let mut env = Envelope::new("check.term-anchor", if ok { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "total": total,
        "zero_hit": zero,
        "rate_pct": rate,
        "threshold_pct": threshold,
        "anchor_none": DEFAULT_NONE,
        "valid_parsed_not_penalized": true,
    }));
    if !ok {
        env = env.with_errors(vec![Diagnostic::error(
            "term-anchor",
            format!("锚点零命中率 {rate:.2}% 超阈值 {threshold:.2}%（{zero}/{total}）"),
        )]);
    }
    env
}

#[cfg(test)]
mod tests {
    #[test]
    fn rate_math() {
        assert!((96.0_f64 * 100.0 / 9244.0 - 1.038).abs() < 0.01);
    }
}
