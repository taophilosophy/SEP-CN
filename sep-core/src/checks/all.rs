//! `sep check --all`：并行编排全部门禁（073-A2.6）。
//!
//! 分工判断：各判据都是「遍历文件 + 解析文本」的 CPU／页缓存混合负载，没有
//! 网络等待，故用 rayon 工作窃取线程池；tokio 留给 R5 抓取（真正的 I/O 并发）。
//! 结果按固定作业表顺序收集，避免线程完成顺序影响输出。
//!
//! 作业表键集合必须与 [`gates`] 完全一致（单测断言）；`clean` 是清理动词，
//! 本编排按 `--check --strict` 干跑等价接入；T041 后全部门禁由 Rust 承担（`unittest` 过渡门已随 ADR-0126 退役移除）。

use rayon::prelude::*;
use serde_json::json;
use std::path::Path;
use std::time::Instant;

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};

type Job = (&'static str, fn(&Path) -> Envelope);

fn divergence_job(root: &Path) -> Envelope {
    let (data, failures) = crate::checks::divergence::verify(root, false);
    let code = if failures > 0 { EXIT_VIOLATION } else { EXIT_OK };
    Envelope::new("check.divergence", code).with_data(data)
}

fn jobs() -> Vec<Job> {
    vec![
        ("summary", |root| crate::checks::summary::run(root)),
        ("layout", |root| crate::checks::layout::run(root)),
        ("doc-shape", |root| crate::checks::doc_shape::run(root)),
        ("stages", |root| crate::checks::stages::run(root)),
        ("mulu", |root| crate::checks::mulu::run(root)),
        ("docsize", |root| crate::checks::doc_size::run(root)),
        ("density", |root| {
            crate::checks::density::run(root, &[], true, None, 500)
        }),
        ("junk", |root| crate::checks::junk::run(root)),
        ("clean", |root| crate::checks::clean::run(root, true, true, false)),
        ("images", |root| crate::checks::images::run(root, true, None)),
        ("terms", |root| crate::checks::terms::run(root, None, None, &[], None)),
        ("quotes", |root| crate::checks::quotes::run(root)),
        ("academic", |root| crate::checks::academic::run(root, None, true)),
        ("mathzh", |root| crate::checks::math_zh::run(root, &[], true)),
        ("divergence", divergence_job),
        ("fidelity", |root| {
            crate::checks::fidelity::run(root, None, None, None, false, true, false)
        }),
        ("en-integrity", |root| crate::checks::en_integrity::run(root, true, &[])),
        ("en-patches", |root| {
            crate::yuanwen::patches::check(root, None, None, true, true, false)
        }),
        ("pairs", |root| crate::checks::pairs::run(root, true, true, &[])),
        ("style", |root| crate::checks::style::run_all(root)),
        ("ledger", |root| crate::checks::taskfile::run(root, true)),
        ("catalog-net", |root| crate::checks::catalog_network::run(root, true)),
        ("standards", |root| crate::checks::standards::run(root)),
        ("standards-table", |root| {
            crate::checks::standards_table::run(root, false)
        }),
        ("v2-checks", |root| crate::checks::v2::run(root)),
        ("term-concepts", |root| {
            crate::checks::term_concepts::run(root, None, None, "2026-12-01", true)
        }),
        ("term-anchor", |root| crate::checks::term_anchor::run(root, 2.0)),
        ("termbase-parity", crate::termbase::local_parity_gate),
        ("collision-parity", crate::checks::collision_parity::run),
        ("citation-overlap", |root| crate::checks::citation_overlap::run(root)),
        ("python-zero", |root| crate::checks::python_zero::run(root)),
        ("subagent-policy", crate::checks::subagent_policy::run),
        ("toc-titles", |root| crate::checks::toc_titles::run(root)),
        ("xref", crate::xref::run),
        ("golden", crate::golden::gate),
    ]
}

struct Outcome {
    name: &'static str,
    envelope: Envelope,
    duration_ms: u128,
}

/// CI 门禁矩阵（单源：`gates()` 即 `sep check --list-gates` 的唯一事实源；与 [`jobs`] 键集一致）。
/// `run` 字段适配 CI 作业布局：二进制放在 `state/`，故全部门禁写作 `state/sep ...`；
/// 本地请直接运行 `sep check <key>`（或 `sep check --all`），不要把 `run` 当本地 shell 命令。
/// 089 SEP-043：旧注释中的 `tools/check_all.py` 与 `./sep` 均已退役，不再存在。
pub fn gates() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("summary", "SUMMARY 结构审计", "state/sep check summary"),
        ("layout", "目录布局一致性", "state/sep check layout"),
        ("doc-shape", "文档形态三件套", "state/sep check doc-shape"),
        ("stages", "判据登记表一致性", "state/sep check stages"),
        ("mulu", "分类目录对应性", "state/sep check mulu"),
        ("docsize", "单体文件大小", "state/sep check doc-size"),
        (
            "density",
            "密度独立硬上限（破折号／一个）",
            "state/sep check density --all",
        ),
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
        (
            "pairs",
            "中文体例归一（pairs，不含 style）",
            "state/sep check pairs --gate --all",
        ),
        (
            "style",
            "译文体例（curly-quotes／空格／斜体／HTML；zh 词条集合）",
            "state/sep check style --all",
        ),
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
            "state/sep check term-concepts --strict",
        ),
        (
            "term-anchor",
            "锚点零命中率（073-A1.9）",
            "state/sep check term-anchor --threshold 2.0",
        ),
        (
            "termbase-parity",
            "TBX 与渲染 MD parity（089 SEP-021）",
            "state/sep check termbase-parity",
        ),
        (
            "collision-parity",
            "撞形留痕两源一致（P0-2；ADR-0144）",
            "state/sep check collision-parity",
        ),
        (
            "citation-overlap",
            "Q 台账与 TBX 双登记（073-F3）",
            "state/sep check citation-overlap",
        ),
        (
            "python-zero",
            "零 Python 防复发（073-A3.8；ADR-0126）",
            "state/sep check python-zero",
        ),
        (
            "subagent-policy",
            "子代理策略一致性与到期（ADR-0153）",
            "state/sep check subagent-policy",
        ),
        ("toc-titles", "目录标题与 P11 影子", "state/sep check toc-titles"),
        ("xref", "多语种译本对照归档", "state/sep check xref"),
        ("golden", "黄金回放（--all）", "state/sep check golden"),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted_keys<'a>(pairs: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
        let mut keys: Vec<&str> = pairs.collect();
        keys.sort_unstable();
        keys
    }

    #[test]
    fn jobs_match_gates_exactly() {
        // 073-A2.6 验收：`--all` 作业表与 `--list-gates` 键集合一致。
        //
        // 2026-12-30：删除「30 门方案」两处精确断言。门数随门禁增删而变
        // （本轮新增 collision-parity 即 30→31），断言具体数字等于要求
        // 「门禁集不得扩充」；要检的是两表**同集同序**，不是门数固定。
        let job_keys = sorted_keys(jobs().iter().map(|(name, _)| *name));
        let gate_keys = sorted_keys(gates().iter().map(|(key, _, _)| *key));
        assert!(!job_keys.is_empty(), "作业表为空");
        assert!(!gate_keys.is_empty(), "门禁表为空");
        assert_eq!(job_keys, gate_keys, "作业表与门禁表键集不一致");
        // 键非重复（同集同序前提下重复会被上面的等长比较放过，故单列一检）。
        let unique: std::collections::BTreeSet<&&str> = job_keys.iter().collect();
        assert_eq!(unique.len(), job_keys.len(), "作业表存在重复键");
    }

    #[test]
    fn golden_gate_is_registered() {
        // ADR-0135：黄金回放入门禁矩阵，本地 `--all` 与 CI 同源。
        let env = list_gates();
        let items = env.data["include"].as_array().expect("include 数组");
        let gate = items.iter().find(|it| it["key"] == "golden").expect("含 golden 门");
        assert_eq!(gate["name"], "黄金回放（--all）");
        assert_eq!(gate["run"], "state/sep check golden");
    }

    #[test]
    fn gate_run_arguments_match_job_parameters() {
        // 089 SEP-009／SEP-039：敏感门的 CI 运行字符串必须与本地 jobs() 参数同口径。
        let items = list_gates();
        let items = items.data["include"].as_array().expect("include 数组");
        let find = |key: &str| {
            items
                .iter()
                .find(|it| it["key"] == key)
                .unwrap_or_else(|| panic!("缺门 {key}"))
        };
        assert_eq!(find("term-concepts")["run"], "state/sep check term-concepts --strict");
        assert_eq!(find("pairs")["run"], "state/sep check pairs --gate --all");
        assert_eq!(find("style")["run"], "state/sep check style --all");
        assert_eq!(
            find("term-anchor")["run"],
            "state/sep check term-anchor --threshold 2.0"
        );
        assert!(find("fidelity")["run"].as_str().unwrap_or("").ends_with("--gate"));
        assert!(
            items
                .iter()
                .all(|it| it["run"].as_str().unwrap_or("").starts_with("state/sep "))
        );
    }

    #[test]
    fn toc_titles_gate_is_registered() {
        let env = list_gates();
        let items = env.data["include"].as_array().expect("include 数组");
        let gate = items
            .iter()
            .find(|it| it["key"] == "toc-titles")
            .expect("含 toc-titles 门");
        assert_eq!(gate["name"], "目录标题与 P11 影子");
        assert_eq!(gate["run"], "state/sep check toc-titles");
    }

    #[test]
    fn keys_are_unique() {
        let job_keys = sorted_keys(jobs().iter().map(|(name, _)| *name));
        let mut deduped = job_keys.clone();
        deduped.dedup();
        assert_eq!(job_keys.len(), deduped.len(), "作业表键重复");
        let gate_keys = sorted_keys(gates().iter().map(|(key, _, _)| *key));
        let mut deduped = gate_keys.clone();
        deduped.dedup();
        assert_eq!(gate_keys.len(), deduped.len(), "门禁清单键重复");
    }

    // ---- 073-A3.1：对齐 test_check_all.py 四例 ----

    #[test]
    fn list_gates_data_is_compact_single_line_json() {
        let env = list_gates();
        let compact = serde_json::to_string(&env.data).unwrap();
        assert!(!compact.contains('\n'));
        assert!(compact.starts_with('{'));
    }

    #[test]
    fn gate_entries_shape_and_commands_point_to_sep() {
        let env = list_gates();
        let items = env.data["include"].as_array().expect("include 数组");
        assert!(!items.is_empty());
        let mut keys = Vec::new();
        let mut non_unittest = 0usize;
        for it in items {
            let obj = it.as_object().expect("条目对象");
            assert_eq!(obj.len(), 3, "{it}");
            for k in ["key", "name", "run"] {
                assert!(obj.contains_key(k), "缺键 {k}：{it}");
            }
            let key = it["key"].as_str().unwrap();
            let name = it["name"].as_str().unwrap();
            let run = it["run"].as_str().unwrap();
            assert!(!name.is_empty(), "{key}");
            assert_eq!(key, key.to_lowercase(), "{key}");
            assert!(key.replace('-', "").chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(run.starts_with("state/sep "), "{run}");
            non_unittest += 1;
            keys.push(key.to_string());
        }
        assert!(non_unittest > 0);
        assert!(!keys.iter().any(|k| k == "unittest"), "unittest 过渡门应已移除");
        let dedup: std::collections::BTreeSet<_> = keys.iter().collect();
        assert_eq!(keys.len(), dedup.len());
    }
}
