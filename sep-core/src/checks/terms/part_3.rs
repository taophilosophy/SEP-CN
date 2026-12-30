//! `checks/terms.rs` 子模块 part_3（ADR-0147 拆分；行为不变）。
use super::*;

/// 写人名三清单：缺项报告、终态索引、首现悬空；返回（缺项数，终态数）。
pub(crate) fn write_person_reports(
    root: &Path,
    rows: &[PersonRow],
    keys: &HashMap<String, &'static str>,
) -> Result<(usize, usize), String> {
    let lacks = person_lack(rows, keys);
    let missing: Vec<&Lack> = lacks.iter().filter(|l| !l.terminal).collect();
    let terminal = lacks.len() - missing.len();
    let mut lines: Vec<String> = missing
        .iter()
        .map(|l| format!("{}\t{}\t{}", l.term, l.line, l.lack))
        .collect();
    lines.push(format!(
        "汇总\t{}\t人名缺籍属/生卒（已判终态 {} 条未计入）",
        missing.len(),
        terminal
    ));
    write_report(&root.join(TERM_PATHS.person_report), &lines)?;
    let index: Vec<String> = lacks
        .iter()
        .filter(|l| l.terminal)
        .map(|l| {
            format!(
                "{}\t{}\t{}\t{}",
                l.term,
                l.line,
                l.lack,
                l.source.clone().unwrap_or_default()
            )
        })
        .collect();
    let body = if index.is_empty() {
        String::new()
    } else {
        format!("{}\n", index.join("\n"))
    };
    atomic_write(&root.join(TERM_PATHS.person_terminal_index), &body)?;
    let (dangling, informal) = person_dangling_first(root, rows);
    let mut first: Vec<String> = dangling
        .iter()
        .map(|(t, v, n, canon)| format!("{t}\t{v}\t{n}\t{canon}"))
        .collect();
    first.push(format!("汇总\t{}\t人名首现悬空（ADR-0009 目录命名）", dangling.len()));
    first.extend(
        informal
            .iter()
            .map(|(t, v, n, canon)| format!("{t}\t{v}\t{n}\t应为 {canon}")),
    );
    first.push(format!(
        "汇总\t{}\t人名首现非规范形（<letter>/<slug>，宜归一裸 slug）",
        informal.len()
    ));
    write_report(&root.join(TERM_PATHS.person_first_report), &first)?;
    Ok((missing.len(), terminal))
}

/// 术语报告与台账落盘位置的单一配置源（路径随任务目录迁移时只改此表）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct TermPaths {
    pub(crate) pair_report: &'static str,
    pub(crate) std_pair_report: &'static str,
    pub(crate) lib_report: &'static str,
    pub(crate) orig_report: &'static str,
    pub(crate) term_first_report: &'static str,
    pub(crate) person_report: &'static str,
    pub(crate) person_first_report: &'static str,
    pub(crate) person_terminal_index: &'static str,
    pub(crate) person_results_dir: &'static str,
}

pub(crate) const TERM_PATHS: TermPaths = TermPaths {
    pair_report: "specs/058-term-full-reextraction/results/term-pairing-warnings.txt",
    std_pair_report: "specs/058-term-full-reextraction/results/std-pairing-warnings.txt",
    lib_report: "specs/058-term-full-reextraction/results/citation-lib-warnings.txt",
    orig_report: "specs/008-terminology-campaign/results/orig-missing.txt",
    term_first_report: "specs/058-term-full-reextraction/results/term-dangling-first.txt",
    person_report: "specs/013-person-attribution/results/person-missing.txt",
    person_first_report: "specs/013-person-attribution/results/person-dangling-first.txt",
    person_terminal_index: "specs/013-person-attribution/results/person-terminal-2026-11-26.tsv",
    person_results_dir: "specs/013-person-attribution/results",
};

pub(crate) const LEDGER_SCHEMA: &str = "sep-cn-term-ledger/1";

pub(crate) const D_CLASSES: [&str; 6] = ["D1", "D2", "D3", "D4", "D5", "n/a"];

pub(crate) const LEDGER_EXITS: [&str; 3] = ["fix", "register", "exempt"];

/// 原子写报告（并发回补时目标句柄瞬时占用会失败，重试 60 次）；失败返回错误由调用方报出。
pub(crate) fn atomic_write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("建 {} 失败：{e}", parent.display()))?;
    }
    let tmp = PathBuf::from(format!("{}.{}.tmp", path.display(), std::process::id()));
    if let Err(e) = fs::write(&tmp, text) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("写 {} 失败：{e}", tmp.display()));
    }
    let mut last_err = None;
    for _ in 0..60 {
        match fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    let _ = fs::remove_file(&tmp);
    Err(format!(
        "替换 {} 失败（已重试 60 次）：{}",
        path.display(),
        last_err.map(|e| e.to_string()).unwrap_or_default()
    ))
}

pub(crate) fn write_report(path: &Path, lines: &[String]) -> Result<(), String> {
    atomic_write(path, &format!("{}\n", lines.join("\n")))
}

/// ADR-0088：审定／标准库引用配对与库名如实（告警级，索引缺失即跳过）。
/// 返回（配对清单，库名清单，标准库清单），写盘由调用方按注入／回放状态决定。
pub(crate) fn audit_pairs(
    rows: &[Row],
    report: &mut Report,
    pair_path: &Path,
    std_path: &Path,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut pair_lines: Vec<String> = Vec::new();
    let mut lib_lines: Vec<String> = Vec::new();
    let mut std_lines: Vec<String> = Vec::new();
    if pair_path.is_file() {
        match crate::term_pairing::load_index(pair_path) {
            Ok(index) => {
                let mut pair_bad: Vec<(String, String, &'static str, usize)> = Vec::new();
                for row in rows {
                    if crate::term_pairing::explicit_citation(&row.trans) {
                        continue;
                    }
                    let claim = crate::term_pairing::claim_text(&row.trans, &row.basis);
                    if !crate::term_pairing::needs_pairing(&claim) {
                        continue;
                    }
                    let v = crate::term_pairing::classify_row(&row.term, &row.trans, &row.basis, &index);
                    if v != "pair" {
                        pair_bad.push((row.term.clone(), row.trans.clone(), v, row.line));
                    }
                }
                for (term, trans, v, line) in pair_bad.iter().take(10) {
                    report
                        .warnings
                        .push(format!("审定引用无配对（告警）: {term}「{trans}」档 {v}（行 {line}）"));
                }
                if pair_bad.len() > 10 {
                    report
                        .warnings
                        .push(format!("…（其余 {} 条见清单）", pair_bad.len() - 10));
                }
                let mut lib_bad: Vec<(String, usize)> = Vec::new();
                for row in rows {
                    for msg in crate::term_pairing::audit_citation_libs(&index, &row.term, &row.basis) {
                        lib_bad.push((msg, row.line));
                    }
                }
                for (msg, line) in lib_bad.iter().take(10) {
                    report
                        .warnings
                        .push(format!("引证库名失实（告警）: {msg}（行 {line}）"));
                }
                if lib_bad.len() > 10 {
                    report
                        .warnings
                        .push(format!("…（其余 {} 条见清单）", lib_bad.len() - 10));
                }
                pair_lines = pair_bad
                    .iter()
                    .map(|(t, tr, v, n)| format!("{t}\t{tr}\t{v}\t{n}"))
                    .collect();
                pair_lines.push(format!("汇总\t{}\t审定引用无配对（ADR-0088）", pair_bad.len()));
                lib_lines = lib_bad.iter().map(|(m, n)| format!("{m}\t{n}")).collect();
                lib_lines.push(format!("汇总\t{}\t引证库名失实（ADR-0088 第 2 条）", lib_bad.len()));
            }
            Err(err) => report.warnings.push(format!("审定引用配对索引读取失败（跳过）：{err}")),
        }
    }
    if std_path.is_file() {
        match crate::term_pairing::load_index(std_path) {
            Ok(index) => {
                let mut std_bad: Vec<(String, String, &'static str, usize)> = Vec::new();
                for row in rows {
                    let claim = crate::term_pairing::claim_text(&row.trans, &row.basis);
                    if !crate::term_pairing::needs_std_pairing(&claim) {
                        continue;
                    }
                    let v = crate::term_pairing::classify_std_row(&row.term, &row.trans, &row.basis, &index);
                    if v != "pair" {
                        std_bad.push((row.term.clone(), row.trans.clone(), v, row.line));
                    }
                }
                for (term, trans, v, line) in std_bad.iter().take(10) {
                    report.warnings.push(format!(
                        "标准库引用无配对（告警）: {term}「{trans}」档 {v}（行 {line}）"
                    ));
                }
                if std_bad.len() > 10 {
                    report
                        .warnings
                        .push(format!("…（其余 {} 条见清单）", std_bad.len() - 10));
                }
                std_lines = std_bad
                    .iter()
                    .map(|(t, tr, v, n)| format!("{t}\t{tr}\t{v}\t{n}"))
                    .collect();
                std_lines.push(format!("汇总\t{}\t审定引用无配对（ADR-0088）", std_bad.len()));
            }
            Err(err) => report
                .warnings
                .push(format!("标准库引用配对索引读取失败（跳过）：{err}")),
        }
    }
    (pair_lines, lib_lines, std_lines)
}

pub(crate) fn write_pair_reports(
    root: &Path,
    pair: &[String],
    lib: &[String],
    std: &[String],
    pair_index: bool,
    std_index: bool,
) -> Result<(), String> {
    if pair_index || pair.len() > 1 {
        write_report(&root.join(TERM_PATHS.pair_report), pair)?;
        write_report(&root.join(TERM_PATHS.lib_report), lib)?;
    }
    if std_index || std.len() > 1 {
        write_report(&root.join(TERM_PATHS.std_pair_report), std)?;
    }
    Ok(())
}

/// 非英语术语缺原文与术语首现悬空清单（Python 人读模式同格式）。
pub(crate) fn write_reports(root: &Path, report: &Report) -> Result<(), String> {
    let mut orig: Vec<String> = report
        .orig_missing
        .iter()
        .map(|e| format!("{}\t{}\t{}", e.table, e.term, e.line))
        .collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for e in &report.orig_missing {
        *counts.entry(e.table).or_insert(0) += 1;
    }
    let detail = counts
        .iter()
        .map(|(k, v)| format!("{k} {v}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let suffix = if detail.is_empty() {
        String::new()
    } else {
        format!("（{detail}）")
    };
    orig.push(format!("汇总\t{}\t非英语术语缺原文{suffix}", report.orig_missing.len()));
    write_report(&root.join(TERM_PATHS.orig_report), &orig)?;
    let mut dangling: Vec<String> = report
        .dangling
        .iter()
        .map(|d| format!("{}\t{}\t{}", d.term, d.reference, d.line))
        .collect();
    dangling.push(format!(
        "汇总\t{}\t术语首现悬空（ADR-0009 目录命名／补编落 supplement.html）",
        report.dangling.len()
    ));
    write_report(&root.join(TERM_PATHS.term_first_report), &dangling)?;
    Ok(())
}

/// 显式请求写入那 8 个已入库术语报告的环境变量。
pub(crate) const WRITE_REPORTS_ENV: &str = "SEP_TERMS_WRITE_REPORTS";

pub(crate) fn write_reports_flag_value(value: Option<&str>) -> bool {
    value.is_some_and(|v| v.trim() == "1")
}

/// 默认只读：`sep check terms` 与 `sep check --all` 不得覆写/重生成 specs 下已跟踪的
/// 8 个入库报告文件（历史门禁每次跑都会重写这 8 件，污染工作区并触发 diff 噪音）。
/// 仅当 `SEP_TERMS_WRITE_REPORTS=1` 时显式写报告。
///
/// 后续接线建议（`cli/check.rs` 当前为 WIP，本提交不动它）：为 `sep check terms` 增加
/// 显式 `--write` 旗标，由 `cli/check.rs` 在设置该环境变量（或以后给 `Options` 增字段——
/// 但必须先与 WIP `cli/check.rs` 字面量构造点同步改，否则编译失败）时打开写报告路径。
pub(crate) fn reports_write_enabled() -> bool {
    write_reports_flag_value(std::env::var(WRITE_REPORTS_ENV).ok().as_deref())
}

/// 写齐全部术语清单；任一件落盘失败即返回错误（调用方转 EXIT_DATA_ERROR 并输出诊断）。
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_all_reports(
    root: &Path,
    report: &Report,
    pair: &[String],
    lib: &[String],
    std: &[String],
    pair_index: bool,
    std_index: bool,
    person_rows: Option<&[PersonRow]>,
) -> Result<(), String> {
    write_reports(root, report)?;
    write_pair_reports(root, pair, lib, std, pair_index, std_index)?;
    if let Some(rows) = person_rows {
        let keys = load_terminal_keys(&default_terminal_ledgers(root));
        write_person_reports(root, rows, &keys)?;
    }
    Ok(())
}

/// 命令行选项（`registry` 注入即密闭模式：不写清单、不读默认索引之外的人名报表）。
pub(crate) struct Options<'a> {
    pub registry: Option<&'a str>,
    pub registry2: Option<&'a str>,
    pub docs: &'a [String],
    pub ledger: Option<&'a str>,
    pub pair_index: Option<&'a str>,
    pub std_index: Option<&'a str>,
}

pub(crate) fn run(
    root: &Path,
    registry: Option<&str>,
    registry2: Option<&str>,
    docs: &[String],
    ledger: Option<&str>,
) -> Envelope {
    run_opts(
        root,
        &Options {
            registry,
            registry2,
            docs,
            ledger,
            pair_index: None,
            std_index: None,
        },
    )
}

pub(crate) fn run_opts(root: &Path, opts: &Options) -> Envelope {
    if opts.ledger.is_some() && opts.docs.is_empty() {
        return Envelope::new("check.terms", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_USAGE",
            "--ledger 仅在 --docs 模式可用（先给台账路径，再给 --docs <词条>…）",
        )]);
    }
    let injected = opts.registry.is_some();
    let reg_path = match opts.registry {
        Some(p) => root.join(p),
        None => root.join("zh").join("shu-yu-biao.md"),
    };
    let person_path = if injected && opts.registry2.is_none() {
        None
    } else {
        Some(match opts.registry2 {
            Some(p) => root.join(p),
            None => root.join("zh").join("ren-ming-biao.md"),
        })
    };
    let mut tables: Vec<(&'static str, PathBuf, bool)> = vec![("登记册", reg_path, true)];
    if let Some(p) = person_path {
        tables.push(("人名表", p, false));
    }
    let mut report = Report {
        registry_rows: 0,
        person_rows: 0,
        parse_warnings: Vec::new(),
        hard: Vec::new(),
        warnings: Vec::new(),
        orig_missing: Vec::new(),
        dangling: Vec::new(),
        exit: 0,
    };
    let mut reg_rows: Vec<Row> = Vec::new();
    let mut person_rows: Vec<PersonRow> = Vec::new();
    let mut person_loaded = false;
    for (label, path, warn_orig) in tables {
        let (rows, parse_warns) = match parse_registry(&path) {
            Ok(parsed) => parsed,
            Err(err) => {
                return Envelope::new("check.terms", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                    "E_INPUT_MISSING",
                    format!("{label}缺失或不可读：{err}"),
                )]);
            }
        };
        if rows.is_empty() {
            return Envelope::new("check.terms", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_EMPTY_REGISTRY",
                format!("{label}无有效数据行（拒绝空集假绿；表头或表格结构可能已损坏）"),
            )]);
        }
        if warn_orig {
            report.registry_rows = rows.len();
        } else {
            report.person_rows = rows.len();
            person_loaded = true;
            person_rows = match parse_person(&path) {
                Ok(parsed) => parsed,
                Err(err) => {
                    return Envelope::new("check.terms", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                        "E_INPUT_MISSING",
                        format!("{label}缺失或不可读：{err}"),
                    )]);
                }
            };
        }
        report
            .parse_warnings
            .extend(parse_warns.into_iter().map(|x| format!("{label} {x}")));
        let (errors, warns) = check_registry_self(&rows);
        report.hard.extend(errors.into_iter().map(|x| format!("{label} {x}")));
        report
            .warnings
            .extend(warns.into_iter().map(|x| format!("{label} {x}")));
        if warn_orig {
            for (term, line) in orig_missing(&rows) {
                report
                    .warnings
                    .push(format!("非英语术语缺原文（提醒）: {label} {term}（行 {line}）"));
                report.orig_missing.push(OrigMissing {
                    table: label,
                    term,
                    line,
                });
            }
            let dangling = term_dangling_first(root, &rows);
            report.dangling = dangling
                .into_iter()
                .map(|(term, reference, line)| Dangling { term, reference, line })
                .collect();
            reg_rows = rows.clone();
        }
    }
    if !opts.docs.is_empty() {
        // 定点档仍须保留登记册自洽硬错误：硬错误退出 1，定点缺译法等只告警不拦。
        let mut envelope = run_docs(root, &reg_rows, opts.docs, opts.ledger);
        if let Some(data) = envelope.data.as_object_mut() {
            data.insert("hard".into(), json!(report.hard.len()));
        }
        if !report.hard.is_empty() {
            envelope.exit_code = EXIT_VIOLATION;
            envelope = envelope.with_errors(vec![Diagnostic::error(
                "E_TERMS",
                format!("{} 处登记册硬错误", report.hard.len()),
            )]);
        }
        return envelope;
    }
    // ADR-0088 审定／标准库引用配对与库名如实（告警级；索引缺失即跳过）。
    let pair_path = match opts.pair_index {
        Some(p) => root.join(p),
        None => root.join(crate::term_pairing::INDEX_PATH),
    };
    let std_path = match opts.std_index {
        Some(p) => root.join(p),
        None => root.join(crate::term_pairing::STD_INDEX_PATH),
    };
    let (pair_lines, lib_lines, std_lines) = audit_pairs(&reg_rows, &mut report, &pair_path, &std_path);
    // 注入模式与 golden 回放不写清单（Python `injected` 同判；回放只验 stdout 视图）；
    // 默认只读：仅 `SEP_TERMS_WRITE_REPORTS=1` 显式开启时才写这 8 个入库报告。
    if !injected && !crate::golden::replaying() && reports_write_enabled() {
        let person = person_loaded.then_some(person_rows.as_slice());
        if let Err(err) = write_all_reports(
            root,
            &report,
            &pair_lines,
            &lib_lines,
            &std_lines,
            pair_path.is_file(),
            std_path.is_file(),
            person,
        ) {
            return Envelope::new("check.terms", crate::EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                "E_TERMS_WRITE",
                format!("写术语报告失败：{err}"),
            )]);
        }
    }
    report.exit = if report.hard.is_empty() { 0 } else { 1 };
    let exit = if report.hard.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATION
    };
    let mut envelope = Envelope::new("check.terms", exit).with_data(serde_json::to_value(&report).unwrap_or(json!({})));
    if exit != EXIT_OK {
        envelope = envelope.with_errors(vec![Diagnostic::error(
            "E_TERMS",
            format!("{} 处登记册硬错误", report.hard.len()),
        )]);
    }
    envelope
}
