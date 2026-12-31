//! `term-anchor` 门禁：锚点零命中率（073-A1.9）。
//!
//! 阈值由 A1.5 实测确定（当前 96/9,244≈1.04%，默认 2.0%）。只统计
//! `anchor-none.tsv` 的零命中行，不误伤有效／可解析锚点；锚点表缺失即硬错误，
//! 不以“没看见”代“合规”。

use crate::termbase::tbx;
use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::json;
use std::path::{Path, PathBuf};

/// 锚点零命中表的长期位置；旧位置见 [`LEGACY_NONE`]，迁移完成后自动让位。
const DEFAULT_NONE: &str = "baseline/termbase/anchor-none.tsv";
/// 073 任务期旧路径；保留读取兼容，避免任务收口前后门禁读不到同一张表。
const LEGACY_NONE: &str = "specs/073-residual-consolidation/results/anchor-none.tsv";
/// 运行时覆写锚点表路径的环境变量（相对仓库根；绝对路径直接使用）。
const NONE_ENV: &str = "SEP_TERM_ANCHOR_NONE";

pub fn run(root: &Path, threshold_pct: f64) -> Envelope {
    run_with_anchor_none(root, threshold_pct, None)
}

/// 可配置入口：显式 `anchor_none` 优先于默认候选（新位置 → 073 旧位置）。
/// 门禁路径不再读取环境变量；`SEP_TERM_ANCHOR_NONE` 若被设置仅告警忽略。
pub fn run_with_anchor_none(root: &Path, threshold_pct: f64, anchor_none: Option<&str>) -> Envelope {
    if !threshold_pct.is_finite() || threshold_pct < 0.0 {
        return Envelope::new("check.term-anchor", crate::EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT",
            format!("--threshold 必须是 ≥0 的有限数，实际：{threshold_pct}"),
        )]);
    }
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
    let explicit = anchor_none.map(str::to_string);
    let (anchor_none_display, path) = resolve_anchor_none(root, explicit.as_deref());
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "term-anchor",
                format!(
                    "锚点表缺失（先跑 sep termbase anchors）：{} 或 {}: {e}",
                    root.join(DEFAULT_NONE).display(),
                    root.join(LEGACY_NONE).display()
                ),
            )]);
        }
    };
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("");
    let header_cols: Vec<&str> = header.split('\t').collect();
    if header.trim().is_empty() {
        return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "term-anchor",
            "锚点表为空（缺表头），拒绝空集假绿",
        )]);
    }
    if header_cols.len() < 4 || header_cols[0] != "key" || header_cols[1] != "target" {
        return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "term-anchor",
            format!("锚点表表头非法（应为 key/target/current_first/reason 四列）：{header}"),
        )]);
    }
    let mut zero = 0usize;
    for (idx, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        if line.split('\t').count() != header_cols.len() {
            return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "term-anchor",
                format!("锚点表第 {} 行列数与表头不符", idx + 2),
            )]);
        }
        zero += 1;
    }
    if zero == 0 {
        return Envelope::new("check.term-anchor", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "term-anchor",
            "锚点表无数据行（仅表头），拒绝空集假绿",
        )]);
    }
    let rate = zero as f64 * 100.0 / total as f64;
    let threshold = threshold_pct;
    let ok = rate <= threshold;
    let mut env = Envelope::new("check.term-anchor", if ok { EXIT_OK } else { EXIT_VIOLATION }).with_data(json!({
        "total": total,
        "zero_hit": zero,
        "rate_pct": rate,
        "threshold_pct": threshold,
        "anchor_none": anchor_none_display,
        "valid_parsed_not_penalized": total.saturating_sub(zero) > 0,
    }));
    if let Ok(raw) = std::env::var(NONE_ENV)
        && !raw.trim().is_empty()
    {
        env = env.with_warnings(vec![Diagnostic::warn(
            "W_ANCHOR_ENV_IGNORED",
            format!("门禁路径忽略环境变量 {NONE_ENV}={raw}；仅显式调用参数可覆写锚点表"),
        )]);
    }
    if !ok {
        env = env.with_errors(vec![Diagnostic::error(
            "term-anchor",
            format!("锚点零命中率 {rate:.2}% 超阈值 {threshold:.2}%（{zero}/{total}）"),
        )]);
    }
    env
}

fn resolve_anchor_none(root: &Path, explicit: Option<&str>) -> (String, PathBuf) {
    if let Some(p) = explicit {
        let path = if Path::new(p).is_absolute() {
            PathBuf::from(p)
        } else {
            root.join(p)
        };
        return (p.to_string(), path);
    }
    let canonical = root.join(DEFAULT_NONE);
    if canonical.is_file() {
        return (DEFAULT_NONE.to_string(), canonical);
    }
    let legacy = root.join(LEGACY_NONE);
    if legacy.is_file() {
        return (LEGACY_NONE.to_string(), legacy);
    }
    (DEFAULT_NONE.to_string(), canonical)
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
        write(
            &root,
            DEFAULT_NONE,
            "key\ttarget\tcurrent_first\treason\n锚\tdemo\tx\ty\n",
        );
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
        write(&root, DEFAULT_NONE, "key\ttarget\tcurrent_first\treason\n");
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, crate::EXIT_DATA_ERROR, "仅表头不得假绿");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn anchor_none_path_is_configurable_and_migratable() {
        // B-60 回归：路径不再只认 073 任务书旧位置；新位置优先、旧位置兼容、显式可覆盖。
        let root = unique("canonical");
        terms_fixture(&root, 100);
        write(
            &root,
            DEFAULT_NONE,
            "key\ttarget\tcurrent_first\treason\n锚\tdemo\tx\ty\n",
        );
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["anchor_none"], DEFAULT_NONE);
        fs::remove_dir_all(&root).expect("cleanup");

        let root = unique("legacy");
        terms_fixture(&root, 100);
        write(
            &root,
            LEGACY_NONE,
            "key\ttarget\tcurrent_first\treason\n锚\tdemo\tx\ty\n",
        );
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["anchor_none"], LEGACY_NONE);
        fs::remove_dir_all(&root).expect("cleanup");

        let root = unique("override");
        terms_fixture(&root, 100);
        write(
            &root,
            "custom/none.tsv",
            "key\ttarget\tcurrent_first\treason\n锚\tdemo\tx\ty\n",
        );
        let env = run_with_anchor_none(&root, 2.0, Some("custom/none.tsv"));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["anchor_none"], "custom/none.tsv");
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn run_threshold_pass_and_fail() {
        let root = unique("rate");
        terms_fixture(&root, 100);
        // 1 行零命中（表头 + 1 行）
        write(
            &root,
            DEFAULT_NONE,
            "key\ttarget\tcurrent_first\treason\n锚\tdemo\tx\ty\n",
        );
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.data);
        assert_eq!(env.data["zero_hit"], 1);
        assert!((env.data["rate_pct"].as_f64().expect("rate") - 1.0).abs() < 1e-9);
        assert_eq!(env.data["threshold_pct"], 2.0);
        // 超阈值：3/100 = 3%
        write(
            &root,
            DEFAULT_NONE,
            "key\ttarget\tcurrent_first\treason\na\td\tx\ty\nb\te\tx\ty\nc\tf\tx\ty\n",
        );
        let env = run(&root, 2.0);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(env.data["zero_hit"], 3);
        // 阈值 0 合法（仅拒负值）；1/100=1% 超 0 即违例。
        let env = run(&root, 0.0);
        assert_eq!(env.data["threshold_pct"], 0.0);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let env = run(&root, -0.1);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        let env = run(&root, f64::NAN);
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
