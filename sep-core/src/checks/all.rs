//! `sep check --all`：并行编排已迁移判据（064 T065）。
//!
//! 分工判断：八项判据都是「遍历文件 + 解析文本」的 CPU／页缓存混合负载，没有
//! 网络等待，故用 rayon 工作窃取线程池；tokio 留给 R5 抓取（真正的 I/O 并发）。
//! 结果按固定作业表顺序收集，避免线程完成顺序影响输出。
//!
//! 范围只含 `check` 子命令；`clean` 是清理动词（且会全盘遍历工具缓存），
//! 仍由 `sep clean --check --strict` 单独执行，不并入本编排。

use rayon::prelude::*;
use serde_json::json;
use std::path::Path;
use std::time::Instant;

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};

type Job = (&'static str, fn(&Path) -> Envelope);

fn jobs() -> Vec<Job> {
    vec![
        ("doc-size", |root| crate::checks::doc_size::run(root)),
        ("junk", |root| crate::checks::junk::run(root)),
        ("quotes", |root| crate::checks::quotes::run(root)),
        ("stages", |root| crate::checks::stages::run(root)),
        ("catalog", |root| crate::checks::catalog::run(root)),
        ("pairs", |root| {
            crate::checks::pairs::run(root, true, true, &[])
        }),
        ("summary", |root| crate::checks::summary::run(root)),
        ("catalog-network", |root| {
            crate::checks::catalog_network::run(root, true)
        }),
        ("taskfile", |root| crate::checks::taskfile::run(root, true)),
    ]
}

struct Outcome {
    name: &'static str,
    envelope: Envelope,
    duration_ms: u128,
}

pub fn run(root: &Path, full: bool) -> Envelope {
    let started = Instant::now();
    let outcomes: Vec<Outcome> = jobs()
        .par_iter()
        .map(|(name, job)| {
            let t0 = Instant::now();
            Outcome {
                name,
                envelope: job(root),
                duration_ms: t0.elapsed().as_millis(),
            }
        })
        .collect();

    let mut checks = Vec::with_capacity(outcomes.len());
    let mut failed = 0_usize;
    let mut worst = EXIT_OK;
    for outcome in &outcomes {
        let exit = outcome.envelope.exit_code;
        let ok = exit == EXIT_OK;
        if !ok {
            failed += 1;
            // 数据错误优先于违例：调用方需先修输入，再谈判据。
            if exit == EXIT_DATA_ERROR || worst == EXIT_DATA_ERROR {
                worst = EXIT_DATA_ERROR;
            } else {
                worst = EXIT_VIOLATION;
            }
        }
        let mut entry = json!({
            "name": outcome.name,
            "ok": ok,
            "exit_code": exit,
            "duration_ms": outcome.duration_ms,
            "warnings": outcome.envelope.warnings,
            "errors": outcome.envelope.errors,
        });
        if full {
            entry["data"] = outcome.envelope.data.clone();
        }
        checks.push(entry);
    }

    let envelope = Envelope::new("check all", worst).with_data(json!({
        "checks": checks,
        "total": outcomes.len(),
        "passed": outcomes.len() - failed,
        "failed": failed,
        "elapsed_ms": started.elapsed().as_millis(),
        "parallel": "rayon",
    }));
    if failed > 0 {
        let names: Vec<&str> = outcomes
            .iter()
            .filter(|o| o.envelope.exit_code != EXIT_OK)
            .map(|o| o.name)
            .collect();
        envelope.with_errors(vec![Diagnostic::error(
            "E_CHECK_FAILED",
            format!("{} 项判据未通过：{}", failed, names.join("、")),
        )])
    } else {
        envelope
    }
}
