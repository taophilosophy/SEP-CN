//! check 域：`sep check`（全部门禁与子命令）与 `sep audit`（六轴审计）。
//!
//! 仅做参数分发；判据实现仍在 `checks::*`。

use clap::Subcommand;
use std::path::Path;

use super::{Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope, wrong_domain};
use crate::Command;

#[derive(Debug, Subcommand)]
pub enum CheckCommand {
    DocSize {
        paths: Vec<String>,
    },
    DocShape,
    Images {
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Junk,
    Layout,
    Quotes,
    Stages,
    Standards,
    StandardsTable {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        write: bool,
    },
    /// 标准状态监测表校验（T176）
    StandardMonitor,
    /// 格式闭合检查（ex-05；T166／T281）
    FormatClosure {
        #[arg(num_args = 1..)]
        paths: Vec<String>,
    },
    /// en 侧 lint 门（073-A2.2b／A2.3b；ADR-0121／0122）
    EnLint {
        #[arg(num_args = 1..)]
        paths: Vec<String>,
        /// 缺失本地链接也判红（默认只报告）
        #[arg(long)]
        strict: bool,
    },
    Catalog,
    /// Q 台账与 TBX 双登记（073-F3）
    CitationOverlap,
    Pairs {
        #[arg(long)]
        all: bool,
        #[arg(long)]
        gate: bool,
        paths: Vec<String>,
    },
    Summary {
        /// 只以 H1 一致性定退出码（CI 用）
        #[arg(long)]
        headers: bool,
        /// 按 SUMMARY 条目文字同步 H1（本地用，写回后复算残差）
        #[arg(long = "sync-headers")]
        sync_headers: bool,
    },
    Taskfile {
        #[arg(long)]
        strict: bool,
    },
    Fidelity {
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        letter: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        deep: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long, hide = true)]
        dump: bool,
    },
    Style {
        #[arg(long)]
        connector_scan: bool,
        /// 门禁模式：扫描全部词条目录 `zh/<单字符>` 集合（089 SEP-012／ADR-0161）
        #[arg(long, conflicts_with = "paths")]
        all: bool,
        paths: Vec<String>,
    },
    Academic {
        #[arg(long, num_args = 1..)]
        docs: Option<Vec<String>>,
        #[arg(long)]
        strict: bool,
    },
    MathZh {
        #[arg(long)]
        strict: bool,
        paths: Vec<String>,
    },
    /// 数学保真门禁（公式逐字、占位符、$ 配对）
    Math {
        slugs: Vec<String>,
    },
    /// 候选池术语性门禁（I1 无回归／I2 可追溯；T068 自 check_term_pool.py 迁移）
    TermPool {
        #[arg(long)]
        pool: Option<String>,
        #[arg(long)]
        manifest: Option<String>,
    },
    /// 锚点零命中率门禁（073-A1.9；默认阈值 2.0%）
    TermAnchor {
        #[arg(long)]
        threshold: Option<f64>,
    },
    /// 撞形留痕两套事实源一致性（P0-2；ADR-0144 决策 2）
    CollisionParity,
    /// 快速真库测试三支（P2-1；闭 ADR-0135 未竟的「本地 --all 与 CI 同源」）
    RustLive,
    /// 反欧化语言质量预检（告警级；`--strict` 升硬；T068 自 check_prose.py 迁移）
    Prose {
        #[arg(num_args = 1..)]
        paths: Vec<String>,
        #[arg(long)]
        strict: bool,
    },
    /// 规则登记册密度独立硬门（破折号／“一个”各 6/千 units；spec 096）
    Density {
        /// 扫描 zh/ 下全部词条 Markdown（排除生成物与非词条目录）
        #[arg(long)]
        all: bool,
        /// 规则登记册路径（默认 rules/reference/translation-methodology/assets/rules/rule-registry.json）
        #[arg(long)]
        registry: Option<String>,
        /// 判定的最少 N 单位数（汉字＋西文词＋数字串；沿用参数名；默认 500）
        #[arg(long, default_value_t = 500)]
        min_han: usize,
        #[arg(num_args = 0..)]
        paths: Vec<String>,
    },
    /// 表格与图片预检（告警级；`--gate` 只升硬客观项；T068 自 check_tables_images.py 迁移）
    TablesImages {
        /// 扫 en 镜像（只查列数与图片解析）
        #[arg(long)]
        yuanwen: bool,
        /// 出表格/图片词条并集清单（020 台账）
        #[arg(long)]
        corpus: Option<String>,
        #[arg(long)]
        gate: bool,
    },
    /// 外部链接公网护栏（SSRF；默认只校验，`--fetch` 实际发起请求）
    NetGuard {
        urls: Vec<String>,
        /// 发起 HEAD 请求（405 降级 GET），重定向逐跳复核
        #[arg(long)]
        fetch: bool,
    },
    Mulu,
    /// 渲染残留物扫描（裸 `**`／`[^`／`](`／`@@M`）
    RenderArtifacts {
        /// 产物目录（必填；如壳仓 public）
        #[arg(long)]
        dir: Option<String>,
        /// 排除的相对子目录（可重复；如 --exclude en --exclude zh）
        #[arg(long)]
        exclude: Vec<String>,
    },
    /// 生成／校验 en/SUMMARY-en.md
    GenEnSummary {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        verbose: bool,
        #[arg(long = "no-groups")]
        no_groups: bool,
        /// 源 SUMMARY（默认 zh/SUMMARY.md）
        #[arg(long)]
        summary: Option<String>,
        /// 输出（默认 en/SUMMARY-en.md）
        #[arg(long)]
        out: Option<String>,
    },
    /// 原始物分歧账核验（ADR-0045/0062）
    Divergence {
        /// 加核 base_commit/base_snapshot 的原始字节
        #[arg(long)]
        deep: bool,
        #[command(subcommand)]
        command: Option<DivergenceCommand>,
    },
    /// 补丁池离线校验
    EnPatches {
        #[arg(long)]
        strict: bool,
        #[arg(long = "no-git-check")]
        no_git_check: bool,
        #[arg(long = "no-public")]
        no_public: bool,
        #[arg(long)]
        slug: Option<String>,
        #[arg(long)]
        dir: Option<String>,
        /// 先重生成 INDEX.json 再校验（维护用写操作）
        #[arg(long)]
        refresh: bool,
    },
    /// EN 互转漂移对比（只读报告）
    RoundtripDrift {
        #[arg(long)]
        fresh: String,
        #[arg(long)]
        baseline: String,
        #[arg(long)]
        divergence: Option<String>,
        #[arg(long, default_value = "")]
        fidelity: String,
        #[arg(long)]
        page: Option<String>,
        #[arg(long = "page-baseline")]
        page_baseline: Option<String>,
        #[arg(long = "json-out")]
        json_out: Option<String>,
        #[arg(long)]
        md: Option<String>,
        #[arg(long)]
        quiet: bool,
        /// 只报告不因 changed=true 退出非零（en-roundtrip 巡检沿用报告口径）
        #[arg(long = "report-only")]
        report_only: bool,
    },
    /// 多语种译本对照归档校验（083；ADR-0132）
    Xref,
    TermConcepts {
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        concepts: Option<String>,
        #[arg(long, default_value = "2026-12-01")]
        since: String,
        #[arg(long)]
        strict: bool,
    },
    Terms {
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        registry2: Option<String>,
        /// 定点核销：登记册“首现”驱动的正文核对（仅告警，恒 0）
        #[arg(long)]
        docs: Vec<String>,
        /// 定点核销判读台账（JSON，可选）
        #[arg(long)]
        ledger: Option<String>,
        /// 测试注入：审定配对索引路径
        #[arg(long = "pair-index")]
        pair_index: Option<String>,
        /// 测试注入：标准库配对索引路径
        #[arg(long = "std-index")]
        std_index: Option<String>,
        /// 台账闭合校验（D 类／三出口／证据／凭证／复核人）
        #[arg(long = "check-ledger")]
        check_ledger: Option<String>,
        /// 显式重写 8 个入库术语报告（默认只读；门禁与 --all 永不带此旗标）
        #[arg(long = "write-reports")]
        write_reports: bool,
    },
    /// 流程 v2 校验；`--score findings.json` 按 ISO 5060 评分卡计分
    V2 {
        #[arg(long)]
        score: Option<String>,
    },
    EnSource {
        #[arg(long)]
        all: bool,
        /// 外链活体检查（HEAD，405 降级 GET；逐跳公网护栏）
        #[arg(long)]
        net: bool,
        /// 忽略缓存重检
        #[arg(long = "net-refresh")]
        net_refresh: bool,
        slugs: Vec<String>,
    },
    EnIntegrity {
        #[arg(long)]
        all: bool,
        slugs: Vec<String>,
    },
    CatalogNetwork {
        #[arg(long)]
        gate: bool,
    },
    /// 零 Python 防复发门（073-A3.8；ADR-0126）
    PythonZero,
    /// 子代理策略一致性与到期门禁（ADR-0153）
    SubagentPolicy,
    /// 目录标题层独立复算（073-A3.6：P1–P8／P11／P13／P14）
    TocTitles,
    /// 黄金回放门禁（等价 `sep golden --all`；ADR-0135）
    Golden,
    /// 本地可选 TBX parity（073-B3 T048；不在 --list-gates／CI 矩阵）
    TermbaseParity,
    /// 周净构连续绿周机检（089 SEP-004／R5.3；独立子命令，不进 --list-gates）
    Netbuild {
        /// 要求连续绿周数（默认 4）
        #[arg(long, default_value_t = 4)]
        weeks: u32,
        /// 认证模式：累积期（<4 周）也返回非零；默认报告模式累积期只告警
        #[arg(long)]
        strict: bool,
        /// 离线运行记录 JSON（GitHub API 响应或数组），供本地复算与测试
        #[arg(long)]
        runs_file: Option<String>,
        /// 仓库 owner/repo（默认 taophilosophy/SEP-CN）
        #[arg(long)]
        repo: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum DivergenceCommand {
    /// 登记批准分歧
    Register {
        paths: Vec<String>,
        #[arg(long)]
        commit: Option<String>,
        #[arg(long)]
        reason: Option<String>,
    },
    /// 注销分歧登记（留 tombstone）
    Unregister {
        path: String,
        #[arg(long)]
        reason: Option<String>,
    },
    /// 概览
    List,
    /// 逆向补丁搬运（三方合并；快照归档、钉前移、账目更新）
    Carry {
        path: String,
        #[arg(long)]
        new: String,
        #[arg(long)]
        merged: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum AuditCommand {
    Cite {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        check_hash: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Grammar {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Measure {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Punct {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    Logic {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long, default_value_t = 30)]
        limit: usize,
        #[arg(long)]
        out: Option<String>,
    },
    Register {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        init: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    /// 基线完整性审计（宪法门 I；ADR-0045）
    Baseline { slugs: Vec<String> },
    /// 参考文献结构盘点与中文文献定位（T068 自 biblio_audit.py 迁移）
    Biblio {
        slugs: Vec<String>,
        #[arg(long)]
        all: bool,
    },
    /// Q 层引文台账管理（073-A3.6 自 citations_ledger.py 迁移）
    Citations {
        #[command(subcommand)]
        command: CitationsCommand,
    },
    /// 历史 specs .py 冻结清单生成与校验（073-A3.7）
    PyManifest {
        #[arg(long)]
        write: bool,
        #[arg(long)]
        out: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum CitationsCommand {
    /// 只读扫描并输出摘要
    Scan,
    /// 生成／更新正本（已有条目只刷新自动字段，保留人工字段；默认拒绝新条目）
    Build {
        /// 接纳扫描中新出现的条目（以 pending 写入；默认 fail-closed 拒绝）
        #[arg(long)]
        admit: bool,
    },
    /// 从正本生成 060 只读镜像
    Mirror,
    /// 校验字段、hash、枚举、count 与镜像 SHA
    Check,
}

fn audit_paths(all: bool, paths: &[String]) -> Option<Vec<String>> {
    if all {
        None
    } else if paths.is_empty() {
        Some(Vec::new())
    } else {
        Some(paths.to_vec())
    }
}

pub(super) fn dispatch(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Check {
            all,
            full,
            list_gates,
            command,
        } => {
            if list_gates {
                return crate::checks::all::list_gates();
            }
            match (all, command) {
                (true, None) => crate::checks::all::run(root, full),
                (true, Some(_)) => Envelope::new("check", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_CONFLICT", "--all 与具体子命令不可同时使用")]),
                (false, None) => Envelope::new("check", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_NO_COMMAND", "缺少子命令；全量用 --all")]),
                (false, Some(command)) => match command {
                    CheckCommand::DocSize { paths } => crate::checks::doc_size::run_with_paths(root, &paths),
                    CheckCommand::DocShape => crate::checks::doc_shape::run(root),
                    CheckCommand::Images { gate, out } => crate::checks::images::run(root, gate, out.as_deref()),
                    CheckCommand::Junk => crate::checks::junk::run(root),
                    CheckCommand::Layout => crate::checks::layout::run(root),
                    CheckCommand::Quotes => crate::checks::quotes::run(root),
                    CheckCommand::Stages => crate::checks::stages::run(root),
                    CheckCommand::Standards => crate::checks::standards::run(root),
                    CheckCommand::StandardsTable { check, write } => {
                        // `--check` 即默认只比对不写；与 `--write` 同时给出是用法冲突（089 SEP-039）。
                        if check && write {
                            Envelope::new("check.standards-table", EXIT_INPUT_MISSING)
                                .with_errors(vec![Diagnostic::error("E_CONFLICT", "--check 与 --write 不可同时使用")])
                        } else {
                            crate::checks::standards_table::run(root, write)
                        }
                    }
                    CheckCommand::StandardMonitor => crate::checks::standard_monitor::run(root),
                    CheckCommand::FormatClosure { paths } => crate::checks::format_closure::run(root, &paths),
                    CheckCommand::EnLint { paths, strict } => crate::checks::en_lint::run(root, &paths, strict),
                    CheckCommand::Catalog => crate::checks::catalog::run(root),
                    CheckCommand::Pairs { all, gate, paths } => crate::checks::pairs::run(root, all, gate, &paths),
                    CheckCommand::CitationOverlap => crate::checks::citation_overlap::run(root),
                    CheckCommand::Summary { headers, sync_headers } => {
                        crate::checks::summary::run_opts(root, sync_headers, headers)
                    }
                    CheckCommand::Taskfile { strict } => crate::checks::taskfile::run(root, strict),
                    CheckCommand::Fidelity {
                        slug,
                        letter,
                        limit,
                        deep,
                        gate,
                        dump,
                    } => {
                        crate::checks::fidelity::run(root, slug.as_deref(), letter.as_deref(), limit, deep, gate, dump)
                    }
                    CheckCommand::Style {
                        all,
                        connector_scan,
                        paths,
                    } => {
                        if all {
                            crate::checks::style::run_all(root)
                        } else {
                            crate::checks::style::run(root, &paths, connector_scan)
                        }
                    }
                    CheckCommand::Academic { docs, strict } => {
                        crate::checks::academic::run(root, docs.as_deref(), strict)
                    }
                    CheckCommand::MathZh { strict, paths } => crate::checks::math_zh::run(root, &paths, strict),
                    CheckCommand::Math { slugs } => crate::checks::math::run(root, &slugs),
                    CheckCommand::TermPool { pool, manifest } => {
                        crate::checks::term_pool::run(root, pool.as_deref(), manifest.as_deref())
                    }
                    CheckCommand::TermAnchor { threshold } => {
                        crate::checks::term_anchor::run(root, threshold.unwrap_or(2.0))
                    }
                    CheckCommand::CollisionParity => crate::checks::collision_parity::run(root),
                    CheckCommand::RustLive => crate::checks::rust_live::run(root),
                    CheckCommand::Prose { paths, strict } => crate::checks::prose::run(root, &paths, strict),
                    CheckCommand::Density {
                        paths,
                        all,
                        registry,
                        min_han,
                    } => crate::checks::density::run(root, &paths, all, registry.as_deref(), min_han),
                    CheckCommand::TablesImages { yuanwen, corpus, gate } => {
                        crate::checks::tables_images::run(root, yuanwen, corpus.as_deref(), gate)
                    }
                    CheckCommand::NetGuard { urls, fetch } => crate::checks::net_guard::run(root, &urls, fetch),
                    CheckCommand::Mulu => crate::checks::mulu::run(root),
                    CheckCommand::RenderArtifacts { dir, exclude } => {
                        crate::checks::render_artifacts::run(root, dir.as_deref(), &exclude)
                    }
                    CheckCommand::GenEnSummary {
                        check,
                        verbose,
                        no_groups,
                        summary,
                        out,
                    } => crate::checks::gen_en_summary::run(
                        root,
                        summary.as_deref(),
                        out.as_deref(),
                        check,
                        verbose,
                        no_groups,
                    ),
                    CheckCommand::Divergence { deep, command } => match command {
                        None => {
                            let (data, failures) = crate::checks::divergence::verify(root, deep);
                            let code = if failures > 0 { EXIT_VIOLATION } else { EXIT_OK };
                            Envelope::new("check.divergence", code).with_data(data)
                        }
                        Some(DivergenceCommand::List) => crate::checks::divergence::list(root),
                        Some(DivergenceCommand::Register { paths, commit, reason }) => {
                            crate::checks::divergence::register(root, &paths, commit.as_deref(), reason.as_deref())
                        }
                        Some(DivergenceCommand::Unregister { path, reason }) => {
                            crate::checks::divergence::unregister(root, &path, reason.as_deref())
                        }
                        Some(DivergenceCommand::Carry { path, new, merged }) => {
                            crate::checks::divergence::carry(root, &path, &new, merged.as_deref())
                        }
                    },
                    CheckCommand::EnPatches {
                        strict,
                        no_git_check,
                        no_public,
                        slug,
                        dir,
                        refresh,
                    } => crate::yuanwen::patches::check_with(
                        root,
                        dir.as_deref(),
                        slug.as_deref(),
                        strict,
                        !no_git_check,
                        no_public,
                        refresh,
                    ),
                    CheckCommand::TermConcepts {
                        registry,
                        concepts,
                        since,
                        strict,
                    } => crate::checks::term_concepts::run(
                        root,
                        registry.as_deref(),
                        concepts.as_deref(),
                        &since,
                        strict,
                    ),
                    CheckCommand::Terms {
                        registry,
                        registry2,
                        docs,
                        ledger,
                        pair_index,
                        std_index,
                        check_ledger,
                        write_reports,
                    } => {
                        if let Some(path) = check_ledger {
                            crate::checks::terms::check_ledger(root, &path)
                        } else {
                            crate::checks::terms::run_opts_with_write(
                                root,
                                &crate::checks::terms::Options {
                                    registry: registry.as_deref(),
                                    registry2: registry2.as_deref(),
                                    docs: &docs,
                                    ledger: ledger.as_deref(),
                                    pair_index: pair_index.as_deref(),
                                    std_index: std_index.as_deref(),
                                },
                                write_reports,
                            )
                        }
                    }
                    CheckCommand::V2 { score } => match score {
                        Some(p) => crate::checks::v2::score_file(root, &p),
                        None => crate::checks::v2::run(root),
                    },
                    CheckCommand::EnSource {
                        all,
                        net,
                        net_refresh,
                        slugs,
                    } => crate::checks::en_source::run(root, all, net, net_refresh, &slugs),
                    CheckCommand::EnIntegrity { all, slugs } => crate::checks::en_integrity::run(root, all, &slugs),
                    CheckCommand::RoundtripDrift {
                        fresh,
                        baseline,
                        divergence,
                        fidelity,
                        page,
                        page_baseline,
                        json_out,
                        md,
                        quiet,
                        report_only,
                    } => match crate::checks::roundtrip_drift::run(
                        &fresh,
                        &baseline,
                        divergence.as_deref(),
                        &fidelity,
                        page.as_deref(),
                        page_baseline.as_deref(),
                        json_out.as_deref(),
                        md.as_deref(),
                        quiet,
                    ) {
                        Ok(v) => {
                            let changed = v.get("changed").and_then(|x| x.as_bool()).unwrap_or(false);
                            if changed && !report_only {
                                Envelope::new("check.roundtrip-drift", EXIT_VIOLATION)
                                    .with_data(v)
                                    .with_errors(vec![Diagnostic::error(
                                        "E_DRIFT",
                                        "与基线存在互转漂移（changed=true；只读报告加 --report-only）",
                                    )])
                            } else {
                                Envelope::new("check.roundtrip-drift", EXIT_OK).with_data(v)
                            }
                        }
                        Err(e) => {
                            // ADR-0149／089 SEP-037：缺输入归 2（E_INPUT），与 summary 一致；
                            // JSON 损坏／读写失败归 3（E_PARSE／E_IO）。
                            let code = crate::checks::roundtrip_drift::error_exit_code(&e);
                            let diag = crate::checks::roundtrip_drift::error_diag_code(&e);
                            Envelope::new("check.roundtrip-drift", code).with_errors(vec![Diagnostic::error(diag, e)])
                        }
                    },
                    CheckCommand::CatalogNetwork { gate } => crate::checks::catalog_network::run(root, gate),
                    CheckCommand::PythonZero => crate::checks::python_zero::run(root),
                    CheckCommand::SubagentPolicy => crate::checks::subagent_policy::run(root),
                    CheckCommand::TocTitles => crate::checks::toc_titles::run(root),
                    CheckCommand::Golden => crate::golden::gate(root),
                    CheckCommand::Xref => crate::xref::run(root),
                    CheckCommand::TermbaseParity => crate::termbase::local_parity(root),
                    CheckCommand::Netbuild {
                        weeks,
                        strict,
                        runs_file,
                        repo,
                    } => {
                        let rf = runs_file.as_deref().map(|s| {
                            let p = Path::new(s);
                            if p.is_absolute() { p.to_path_buf() } else { root.join(p) }
                        });
                        crate::checks::netbuild::run(weeks, strict, rf.as_deref(), repo.as_deref(), None)
                    }
                },
            }
        }
        Command::Audit { axis, serial, command } => match (axis, command) {
            (Some(axis), None) => crate::checks::audit_chain::run(root, &axis, serial),
            (Some(_), Some(_)) => Envelope::new("audit", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_CONFLICT", "--axis 与子命令不可同时使用")]),
            (
                None,
                Some(AuditCommand::Grammar {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => crate::checks::grammar::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (
                None,
                Some(AuditCommand::Cite {
                    paths,
                    all,
                    init,
                    gate,
                    check_hash,
                    out,
                }),
            ) => crate::checks::cite::run(
                root,
                audit_paths(all, &paths).as_deref(),
                init,
                gate,
                check_hash,
                out.as_deref(),
            ),
            (
                None,
                Some(AuditCommand::Measure {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => crate::checks::measure::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (
                None,
                Some(AuditCommand::Punct {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => crate::checks::punct::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (
                None,
                Some(AuditCommand::Logic {
                    paths,
                    all,
                    init,
                    gate,
                    limit,
                    out,
                }),
            ) => crate::checks::logic::run(
                root,
                audit_paths(all, &paths).as_deref(),
                init,
                gate,
                limit,
                out.as_deref(),
            ),
            (
                None,
                Some(AuditCommand::Register {
                    paths,
                    all,
                    init,
                    gate,
                    out,
                }),
            ) => crate::checks::register::run(root, audit_paths(all, &paths).as_deref(), init, gate, out.as_deref()),
            (None, Some(AuditCommand::Baseline { slugs })) => crate::checks::baseline_audit::run(root, &slugs),
            (None, Some(AuditCommand::Biblio { slugs, all })) => crate::checks::biblio::run(root, &slugs, all),
            (None, Some(AuditCommand::Citations { command })) => match command {
                CitationsCommand::Scan => crate::checks::citations_ledger::run_scan(root),
                CitationsCommand::Build { admit } => crate::checks::citations_ledger::run_build_with_admit(root, admit),
                CitationsCommand::Mirror => crate::checks::citations_ledger::run_mirror(root),
                CitationsCommand::Check => crate::checks::citations_ledger::run_check(root),
            },
            (None, Some(AuditCommand::PyManifest { write, out })) => {
                crate::checks::py_manifest::run(root, write, out.as_deref())
            }
            (None, None) => Envelope::new("audit", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_NO_COMMAND", "缺少审计子命令或 --axis")]),
        },
        other => wrong_domain("check", &other),
    }
}

#[cfg(test)]
mod tests {
    use super::super::Cli;
    use super::*;
    use clap::Parser;

    fn empty_root(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cli-check-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("root dir");
        root
    }

    fn run(args: &[&str], root: &Path) -> Envelope {
        let mut argv = vec!["sep", "--root", root.to_str().expect("path")];
        argv.extend_from_slice(args);
        let cli = Cli::try_parse_from(argv).expect("parse");
        dispatch(cli.command, &cli.root)
    }

    #[test]
    fn check_domains_dispatch_and_wrong_domain() {
        let root = empty_root("flow");
        // summary：缺 SUMMARY → 输入缺失
        let env = run(&["check", "summary"], &root);
        assert_eq!(env.command, "check.summary");
        assert_eq!(env.exit_code, 2);
        // doc-size：空根无文档 → 通过
        let env = run(&["check", "doc-size"], &root);
        assert_eq!(env.command, "check.doc-size");
        assert_eq!(env.exit_code, 0);
        // audit 无子命令且无 --axis → 显式拒绝
        let env = run(&["audit"], &root);
        assert_eq!(env.command, "audit");
        assert_eq!(env.exit_code, 2);
        // 非本域命令 → 内部错误
        let env = run(&["termbase", "check", "--inventory"], &root);
        assert_eq!(env.command, "internal");
        assert!(env.errors.iter().any(|e| e.code == "E_DOMAIN"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn citations_subcommands_dispatch() {
        let root = empty_root("citations");
        let env = run(&["audit", "citations", "scan"], &root);
        assert_eq!(env.command, "audit.citations.scan");
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["files"].as_u64(), Some(0));
        assert_eq!(env.data["rows"].as_u64(), Some(0));

        let env = run(&["audit", "citations", "check"], &root);
        assert_eq!(env.command, "audit.citations.check");
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        assert_eq!(
            env.data["problems"],
            serde_json::json!(["缺少正本 baseline/citations/citations.json", "缺 060 镜像"])
        );

        let env = run(&["audit", "citations", "build"], &root);
        assert_eq!(env.command, "audit.citations.build");
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(root.join("baseline/citations/citations.json").exists());

        let env = run(&["audit", "citations", "mirror"], &root);
        assert_eq!(env.command, "audit.citations.mirror");
        assert_eq!(env.exit_code, EXIT_OK);
        assert!(
            root.join("specs/060-six-axis-quality-gates/results/q1-cite-ledger.md")
                .exists()
        );

        let env = run(&["audit", "citations", "check"], &root);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["count"].as_u64(), Some(0));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn termbase_parity_is_local_optional_and_skips_without_tbx() {
        let root = empty_root("termbase-parity");
        let env = run(&["check", "termbase-parity"], &root);
        assert_eq!(env.command, "check.termbase-parity");
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["status"], "skipped");
        assert!(env.data["reason"].as_str().is_some_and(|s| s.contains("未入库")));
        std::fs::remove_dir_all(&root).ok();
    }
}
