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
    if total == 0 {
        return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "term-anchor",
            "terms.tbx 解析出 0 条记录，拒绝空集假绿",
        )]);
    }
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
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("");
    if header.trim().is_empty() {
        return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "term-anchor",
            "锚点表为空（缺表头），拒绝空集假绿",
        )]);
    }
    let zero = lines.filter(|l| !l.trim().is_empty()).count();
    if zero == 0 {
        return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "term-anchor",
            "锚点表无数据行（仅表头），拒绝空集假绿",
        )]);
    }
    let rate = zero as f64 * 100.0 / total as f64;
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
    use super::*;
    use crate::termbase::tbx::{Kind, Record};
    use std::fs;

    #[test]
    fn rate_math() {
        assert!((96.0_f64 * 100.0 / 9244.0 - 1.038).abs() < 0.01);
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tanchor-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).expect("mkdir");
        }
        fs::write(p, content).expect("write");
    }

    fn terms_fixture(root: &Path, n: usize) {
        let recs: Vec<Record> = (0..n)
            .map(|i| {
                let mut r = Record::base(Kind::Terms, &format!("键{i}"), "src", "译");
                r.date = "2026-12-01".to_string();
                r
            })
            .collect();
        let c = tbx::counts(&recs);
        write(
            root,
            "baseline/termbase/terms.tbx",
            &tbx::serialize(Kind::Terms, &recs, &c),
        );
    }

    #[test]
    fn run_reports_missing_tbx_or_anchor_table() {
        let root = unique("missing");
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR);
        terms_fixture(&root, 2);
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "缺锚点表应数据错误");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_rejects_zero_records_and_empty_anchor_table() {
        let root = unique("empty");
        terms_fixture(&root, 0);
        write(&root, DEFAULT_NONE, "key\tslug\n锚\tdemo\n");
        let env = run(&root, 2.0);
        assert_eq!(
            env.exit_code,
            crate::EXIT_DATA_ERROR,
            "零记录 tbx 不得假绿: {:?}",
            env.data
        );
        terms_fixture(&root, 10);
        write(&root, DEFAULT_NONE, "");
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "空锚点表不得假绿");
        write(&root, DEFAULT_NONE, "key\tslug\n");
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "仅表头不得假绿");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_threshold_pass_and_fail() {
        let root = unique("rate");
        terms_fixture(&root, 100);
        // 1 行零命中（表头 + 1 行）
        write(&root, DEFAULT_NONE, "key\tslug\n锚\tdemo\n");
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["zero_hit"], 1);
        assert!((env.data["rate_pct"].as_f64().expect("rate") - 1.0).abs() < 1e-9);
        assert_eq!(env.data["threshold_pct"], 2.0);
        // 超阈值：3/100 = 3%
        write(&root, DEFAULT_NONE, "key\tslug\na\td\nb\te\nc\tf\n");
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["zero_hit"], 3);
        // 阈值 <=0 回落 2.0
        let env = run(&root, 0.0);
        assert_eq!(env.data["threshold_pct"], 2.0);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
