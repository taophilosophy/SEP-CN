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
        ("pairs", |root| crate::checks::pairs::run(root, true, true, &[])),
        ("summary", |root| crate::checks::summary::run(root)),
        ("catalog-network", |root| {
            crate::checks::catalog_network::run(root, true)
        }),
        ("taskfile", |root| crate::checks::taskfile::run(root, true)),
        ("term-anchor", |root| crate::checks::term_anchor::run(root, 2.0)),
    ]
}

struct Outcome {
    name: &'static str,
    envelope: Envelope,
    duration_ms: u128,
}

/// CI 门禁矩阵（与 `tools/check_all.py` 的 `GATES` 同集）。已迁门的 `run` 用
/// `./sep`（CI 把二进制放在仓库根）；未迁门暂留 Python，逐门迁移时只改本表。
pub fn gates() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("summary", "SUMMARY 结构审计", "state/sep check summary"),
        ("layout", "目录布局一致性", "state/sep check layout"),
        ("doc-shape", "文档形态三件套", "state/sep check doc-shape"),
        ("stages", "判据登记表一致性", "state/sep check stages"),
        ("mulu", "分类目录对应性", "state/sep check mulu"),
        ("docsize", "单体文件大小", "state/sep check doc-size"),
        ("junk", "垃圾与产物入库", "state/sep check junk"),
        ("clean", "缓存与临时物", "state/sep clean --check --strict"),
        ("images", "图片引用完整性", "state/sep check images --gate"),
        ("terms", "术语一致性", "state/sep check terms"),
        ("quotes", "直角引号总检", "state/sep check quotes"),
        ("academic", "哲学学术规范", "state/sep check academic"),
        ("mathzh", "公式体例总检", "state/sep check math-zh --strict"),
        ("divergence", "原始物分歧账", "state/sep check divergence"),
        (
            "fidelity",
            "转换保真（en≡html 基线）",
            "state/sep check fidelity --gate",
        ),
        (
            "en-integrity",
            "英文镜像完整性（引用闭包/游离件/补丁命中）",
            "state/sep check en-integrity --all",
        ),
        (
            "en-patches",
            "补丁池合法性（命中/准入/INDEX/公共性）",
            "state/sep check en-patches --strict",
        ),
        ("style", "中文体例归一", "state/sep check pairs --gate --all"),
        ("ledger", "账实一致性", "state/sep check taskfile --strict"),
        (
            "catalog-net",
            "目录四方重放网络",
            "state/sep check catalog-network --gate",
        ),
        ("standards", "规范登记册一致性", "state/sep check standards"),
        (
            "standards-table",
            "规范标准表同步",
            "state/sep check standards-table --check",
        ),
        ("v2-checks", "流程 v2 校验", "state/sep check v2"),
        (
            "term-concepts",
            "术语概念层（ADR-0084 D5=B）",
            "state/sep check term-concepts",
        ),
        (
            "term-anchor",
            "锚点零命中率（073-A1.9）",
            "state/sep check term-anchor --threshold 2.0",
        ),
        ("unittest", "管线单元测试", "python -m unittest discover -s tools/tests"),
    ]
}

/// `sep check --list-gates`：CI 矩阵清单（结构与 `check_all.py --list-gates` 兼容）。
pub fn list_gates() -> Envelope {
    let include: Vec<serde_json::Value> = gates()
        .iter()
        .map(|(key, name, run)| json!({"key": key, "name": name, "run": run}))
        .collect();
    Envelope::new("check.list-gates", EXIT_OK).with_data(json!({"include": include}))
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
