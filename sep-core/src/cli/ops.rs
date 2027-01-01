//! ops 域：任务状态机、装配、阶段／进度／批次、清理、自检与 golden。
//!
//! 仅做参数分发；实现仍在 `task`、`backfill`、`assembly`、`stage_of`、
//! `progress`、`campaign`、`qa_sample`、`qchain`、`mech_audit`、
//! `checks::clean`、`golden`。

use clap::Subcommand;
use serde_json::json;
use std::path::Path;

use super::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, Envelope, wrong_domain};
use crate::Command;

#[derive(Debug, Subcommand)]
#[allow(
    clippy::large_enum_variant,
    reason = "clap derive 子命令枚举：变体大小由 CLI 参数面决定，无法安全 Box 化"
)]
pub enum TaskCommand {
    /// 输出任务 JSON
    Show { slug: String },
    /// 置空：仅留 H1，state → cleared（1.3.2）
    Clear { slug: String },
    /// 打回 pending：质量返工或上游同步（1.3.1）
    Reopen {
        slug: String,
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long = "upstream-sync")]
        upstream_sync: bool,
        /// en lint 超限即红（退出码 3；默认只报告；仅 `--upstream-sync` 生效）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
    },
    /// 局部修订登记（ADR-0151 T3／T4／T5；轻量 revise 事件，不改状态）
    Revise {
        slug: String,
        #[arg(long)]
        tier: String,
        #[arg(long)]
        scope: String,
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long)]
        evidence: String,
    },
    /// 建账（1.3.1；kind 仅 retranslate）
    Create {
        slug: String,
        #[arg(long)]
        kind: String,
        #[arg(long = "zh-doc")]
        zh_doc: Option<String>,
        /// 兼容位：Python `create --from` 解析后从未使用；保留参数名以免脚本迁移报错
        #[arg(long = "from")]
        from_task: Option<String>,
        #[arg(long = "translation-mode", default_value = "human")]
        translation_mode: String,
        /// 启用 JSONL 账本门禁（ADR-0140；LLM 初译新任务应启用）
        #[arg(long)]
        ledger: bool,
        #[arg(long = "pe-level", default_value = "full")]
        pe_level: String,
        #[arg(long = "pe-system", default_value = "")]
        pe_system: String,
        #[arg(long = "pe-disclosure", default_value = "")]
        pe_disclosure: String,
        /// 项目规格覆盖（ISO 11669:2024；与 Python `--spec-*` 同名同义）
        #[arg(long = "spec-audience")]
        spec_audience: Option<String>,
        #[arg(long = "spec-purpose")]
        spec_purpose: Option<String>,
        #[arg(long = "spec-register")]
        spec_register: Option<String>,
        #[arg(long = "spec-basis")]
        spec_basis: Option<String>,
        #[arg(long = "spec-delivery")]
        spec_delivery: Option<String>,
        #[arg(long = "spec-qa")]
        spec_qa: Option<String>,
        #[arg(long = "spec-content-type")]
        spec_content_type: Option<String>,
        #[arg(long = "spec-subject-field")]
        spec_subject_field: Option<String>,
        #[arg(long = "spec-pe-level")]
        spec_pe_level: Option<String>,
        #[arg(long = "spec-risk-level")]
        spec_risk_level: Option<String>,
        #[arg(long = "spec-confidentiality")]
        spec_confidentiality: Option<String>,
        #[arg(long = "spec-qualifications")]
        spec_qualifications: Option<String>,
    },
    /// task_plan 只读决策面（ORDER／STEPS／expected_prev）
    Plan,
    /// 状态推进（ORDER／STEPS 由 pipeline＋naming 派生）
    Advance {
        slug: String,
        #[arg(long)]
        step: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long)]
        evidence: String,
        #[arg(long)]
        unblock: bool,
        #[arg(long, default_value = "")]
        mandate: String,
    },
    /// 调度侧阻塞登记
    Block {
        slug: String,
        #[arg(long)]
        reason: String,
    },
    /// 受控状态回退（ADR-0043／0063）
    RevertState {
        slug: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "?")]
        actor: String,
    },
    /// 存量源审计补课（ADR-0052）
    SourceAudit {
        slug: String,
        #[arg(long, default_value = "?")]
        actor: String,
        #[arg(long)]
        evidence: String,
    },
    /// 审校能力记录（ISO 17100）
    Competence {
        slug: String,
        #[arg(long)]
        actor: String,
        #[arg(long)]
        qualification: String,
        #[arg(long)]
        experience: String,
        #[arg(long)]
        domain: String,
        #[arg(long)]
        training: String,
    },
    /// 强制集存量回补（ADR-0075；073-A2.9）
    Backfill {
        #[arg(long)]
        all: bool,
        #[arg(long)]
        slugs: Vec<String>,
        #[arg(long, default_value_t = 0)]
        limit: usize,
        #[arg(long)]
        apply: bool,
        #[arg(long)]
        recheck: bool,
        #[arg(long, default_value_t = 6)]
        jobs: usize,
    },
    /// 任务账字段回填与旧字段清理（073-A5.6：zh_docs／scope_files；默认干跑）
    BackfillFields {
        #[arg(long)]
        go: bool,
        #[arg(long = "drop-legacy")]
        drop_legacy: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum AssembleCommand {
    /// B3.1 往返不动点判官（reassemble.py --all）
    Roundtrip {
        /// 词条 slug（缺省 15 件校准集）
        slugs: Vec<String>,
        /// 全库
        #[arg(long)]
        all: bool,
        /// 负向证伪（篡改 leucippus 一段必须破坏不动点）
        #[arg(long)]
        selftest: bool,
        /// 结果 JSON 路径（缺省 specs/053-en-template-audit/results/assembly-trial.json）
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
    /// B3.2 页面级判定（page_assemble.py）
    Page {
        slugs: Vec<String>,
        /// 全库
        #[arg(long)]
        all: bool,
        /// 抽取/更新补集池
        #[arg(long)]
        build: bool,
        /// --build 时不落盘
        #[arg(long)]
        dry: bool,
        /// 结果 JSON 路径（缺省 specs/053-en-template-audit/results/page-scan.json）
        #[arg(long)]
        out: Option<std::path::PathBuf>,
    },
    /// B3.2 版式账／结构账抽取（page_layout.py／article_ledger.py 迁 Rust）
    Ledger {
        /// 只抽结构账时的词条 slug（增量合并）；缺省全量
        slugs: Vec<String>,
        /// 增量刷新时删除的陈旧 slug（结构账）
        #[arg(long)]
        drop: Vec<String>,
        /// 只抽版式账
        #[arg(long = "layout-only")]
        layout_only: bool,
        /// 只抽结构账
        #[arg(long = "article-only")]
        article_only: bool,
    },
    /// 补集池重打包：重建字典并把 v4 暂存件收口为紧凑列式 col/1
    Repack,
}

pub(super) fn dispatch(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Clean {
            check,
            strict,
            go,
            cache,
            include_target,
            include_mimosa,
            include_state,
            include_script,
            include_site,
            force,
        } => {
            if cache {
                crate::checks::clean::run_cache_checked(
                    root,
                    go,
                    include_target,
                    include_mimosa,
                    include_state,
                    include_script,
                    include_site,
                    check,
                    strict,
                    force,
                )
            } else {
                let _ = force;
                crate::checks::clean::run(root, check, strict, go)
            }
        }
        Command::Selftest => selftest(),
        Command::Ledger { command } => crate::ledger::run(root, command),
        Command::Assemble { command } => match command {
            AssembleCommand::Roundtrip {
                slugs,
                all,
                selftest,
                out,
            } => crate::assembly::cli::roundtrip(root, &slugs, all, selftest, out.as_deref()),
            AssembleCommand::Page {
                slugs,
                all,
                build,
                dry,
                out,
            } => crate::assembly::cli::page(root, &slugs, all, build, dry, out.as_deref()),
            AssembleCommand::Ledger {
                slugs,
                drop,
                layout_only,
                article_only,
            } => crate::assembly::cli::ledger_build(root, &slugs, &drop, layout_only, article_only),
            AssembleCommand::Repack => match crate::assembly::codec::repack_pools(root) {
                Ok(n) => Envelope::new("assemble.repack", EXIT_OK).with_data(json!({"repacked": n})),
                Err(e) => Envelope::new("assemble.repack", EXIT_DATA_ERROR)
                    .with_errors(vec![Diagnostic::error("E_ASSEMBLE", e)]),
            },
        },
        Command::Task { command } => {
            let ctx = crate::task::Ctx::new(root);
            // 1.3 门（073-A2.5b）：reopen 仅上游同步分支复检 en 件。
            // 073-K3 D-10：门禁前移到状态变更之前；红时零副作用返回并保留 gate 明细。
            let mut reopen_gate_report: Option<serde_json::Value> = None;
            if let TaskCommand::Reopen {
                slug,
                upstream_sync: true,
                en_lint_gate,
                ..
            } = &command
            {
                let gate = crate::checks::en_lint::lint_slugs(root, std::slice::from_ref(slug), *en_lint_gate);
                let gate_failed = *en_lint_gate && gate.get("status").and_then(|x| x.as_str()) == Some("fail");
                if gate_failed {
                    return Envelope::new("task", crate::EXIT_DATA_ERROR)
                        .with_errors(vec![Diagnostic::error("E_EN_LINT", "en lint 未通过（--en-lint-gate）")])
                        .with_data(json!({"en_gate": gate}));
                }
                reopen_gate_report = Some(gate);
            }
            let mut out = match command {
                TaskCommand::Show { slug } => crate::task::show(&ctx, &slug),
                TaskCommand::Plan => crate::task::plan(&ctx),
                TaskCommand::Create {
                    slug,
                    kind,
                    zh_doc,
                    from_task,
                    translation_mode,
                    ledger,
                    pe_level,
                    pe_system,
                    pe_disclosure,
                    spec_audience,
                    spec_purpose,
                    spec_register,
                    spec_basis,
                    spec_delivery,
                    spec_qa,
                    spec_content_type,
                    spec_subject_field,
                    spec_pe_level,
                    spec_risk_level,
                    spec_confidentiality,
                    spec_qualifications,
                } => {
                    // Python `create --from` 为死参数（传给 change_file 后从未使用），
                    // 这里只接受参数名以保证命令面兼容，不改变任务内容。
                    let _ = from_task;
                    let mut overrides = serde_json::Map::new();
                    for (key, value) in [
                        ("audience", spec_audience),
                        ("purpose", spec_purpose),
                        ("register", spec_register),
                        ("terminology_basis", spec_basis),
                        ("delivery", spec_delivery),
                        ("qa_level", spec_qa),
                        ("content_type", spec_content_type),
                        ("subject_field", spec_subject_field),
                        ("pe_level", spec_pe_level),
                        ("risk_level", spec_risk_level),
                        ("confidentiality", spec_confidentiality),
                        ("qualifications", spec_qualifications),
                    ] {
                        if let Some(text) = value {
                            overrides.insert(key.to_string(), serde_json::Value::String(text));
                        }
                    }
                    crate::task::create(
                        &ctx,
                        &slug,
                        &kind,
                        zh_doc.as_deref(),
                        &translation_mode,
                        &pe_level,
                        &pe_system,
                        &pe_disclosure,
                        &overrides,
                        ledger,
                    )
                }
                TaskCommand::Clear { slug } => crate::task::clear(&ctx, &slug),
                TaskCommand::Reopen {
                    slug,
                    reason,
                    actor,
                    upstream_sync,
                    ..
                } => crate::task::reopen(&ctx, &slug, &reason, &actor, upstream_sync),
                TaskCommand::Revise {
                    slug,
                    tier,
                    scope,
                    reason,
                    actor,
                    evidence,
                } => crate::task::revise(&ctx, &slug, &tier, &scope, &reason, &actor, &evidence),
                TaskCommand::Advance {
                    slug,
                    step,
                    actor,
                    evidence,
                    unblock,
                    mandate,
                } => crate::task::advance(&ctx, &slug, &step, &actor, &evidence, unblock, &mandate),
                TaskCommand::Block { slug, reason } => crate::task::block(&ctx, &slug, &reason),
                TaskCommand::RevertState {
                    slug,
                    to,
                    reason,
                    actor,
                } => crate::task::revert_state(&ctx, &slug, &to, &reason, &actor),
                TaskCommand::SourceAudit { slug, actor, evidence } => {
                    crate::task::source_audit(&ctx, &slug, &actor, &evidence)
                }
                TaskCommand::Competence {
                    slug,
                    actor,
                    qualification,
                    experience,
                    domain,
                    training,
                } => crate::task::competence(&ctx, &slug, &actor, &qualification, &experience, &domain, &training),
                TaskCommand::Backfill {
                    all,
                    slugs,
                    limit,
                    apply,
                    recheck,
                    jobs,
                } => {
                    return crate::backfill::run(root, all, &slugs, limit, apply, recheck, jobs);
                }
                TaskCommand::BackfillFields { go, drop_legacy } => crate::task::backfill_fields(root, go, drop_legacy),
            };
            if let (Some(gate), Ok(v)) = (reopen_gate_report, out.as_mut())
                && let Some(obj) = v.as_object_mut()
            {
                obj.insert("en_gate".to_string(), gate);
            }
            match out {
                Ok(v) => Envelope::new("task", EXIT_OK).with_data(v),
                Err(e) => {
                    Envelope::new("task", e.exit_code()).with_errors(vec![Diagnostic::error("E_TASK", e.message)])
                }
            }
        }
        Command::Stage { slug, all, node } => crate::stage_of::run(root, slug.as_deref(), all, node.as_deref()),
        Command::Progress { out } => crate::progress::run(root, out.as_deref()),
        Command::Campaign { command } => crate::campaign::run(root, command),
        Command::QaSample {
            doc,
            min_ratio,
            min_segments,
        } => crate::qa_sample::run(root, &doc, min_ratio, min_segments),
        Command::Qchain { paths, all, gate, out } => crate::qchain::run(root, &paths, all, gate, out.as_deref()),
        Command::MechAudit {
            slugs,
            since,
            marker,
            out,
        } => crate::mech_audit::run(root, &slugs, &since, &marker, out.as_deref()),
        Command::Golden {
            case,
            all,
            list,
            check_map,
        } => crate::golden::run(root, case.as_deref(), all, list, check_map),
        Command::Phase12 {
            fetch: _,
            no_fetch,
            config,
            limit,
            only,
            no_convert,
            rebuild_b3,
            out_dir,
            no_write,
        } => crate::phase12::run(
            root,
            crate::phase12::Phase12Args {
                fetch: !no_fetch,
                config,
                limit,
                only,
                no_convert,
                rebuild_b3,
                out_dir,
                no_write,
            },
        ),
        other => wrong_domain("ops", &other),
    }
}

fn selftest() -> Envelope {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            return Envelope::new("selftest", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_TOKIO", err.to_string())]);
        }
    };
    let tokio_value: u64 = runtime.block_on(async { tokio::spawn(async { 42_u64 }).await.unwrap_or(0) });

    let pool = match rayon::ThreadPoolBuilder::new().num_threads(2).build() {
        Ok(pool) => pool,
        Err(err) => {
            return Envelope::new("selftest", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_RAYON", err.to_string())]);
        }
    };
    let rayon_sum: u64 = pool.install(|| (1..=10_u64).sum());

    Envelope::new("selftest", EXIT_OK)
        .with_data(json!({"tokio": tokio_value, "rayon": rayon_sum}))
        .with_warnings(vec![Diagnostic::warn("W_SKELETON", "R2 骨架；判据迁移尚未开始")])
}

#[cfg(test)]
mod tests {
    use super::super::Cli;
    use super::*;
    use clap::Parser;

    #[test]
    fn selftest_starts_both_runtimes() {
        let env = selftest();
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["tokio"], 42);
        assert_eq!(env.data["rayon"], 55);
    }

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cli-ops-{}-{tag}-{nanos}", std::process::id()));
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
    fn ops_domains_dispatch_and_wrong_domain() {
        let root = unique("flow");
        // selftest 经解析分发
        let env = run(&["selftest"], &root);
        assert_eq!(env.command, "selftest");
        assert_eq!(env.exit_code, 0);
        // clean --check：临时目录非 git 仓库 → 非 0，显式错误
        let env = run(&["clean", "--check"], &root);
        assert_eq!(env.command, "clean");
        assert_ne!(env.exit_code, 0);
        // task show：缺任务 JSON
        let env = run(&["task", "show", "demo"], &root);
        assert_eq!(env.command, "task");
        assert_ne!(env.exit_code, 0);
        // progress：缺输入
        let env = run(&["progress"], &root);
        assert_eq!(env.command, "progress");
        assert_ne!(env.exit_code, 0);
        // 非本域命令 → 内部错误
        let env = run(&["check", "summary"], &root);
        assert_eq!(env.command, "internal");
        assert!(env.errors.iter().any(|e| e.code == "E_DOMAIN"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn reopen_en_lint_gate_fails_before_task_mutation() {
        let root = unique("reopen-gate");
        std::fs::create_dir_all(root.join("rules")).unwrap();
        std::fs::create_dir_all(root.join("en/a")).unwrap();
        std::fs::create_dir_all(root.join("tasks/x")).unwrap();
        std::fs::write(
            root.join("rules/naming.json"),
            r#"{"nodes":[{"identifier":"rv-01","state":"rv-01_checked"}],"state_aliases":{}}"#,
        )
        .unwrap();
        // 脏 en 件（MD004 短横列表 + MD022 标题下无空行）→ en lint 红
        std::fs::write(root.join("en/a/x.md"), "# X\n\n- 甲\n").unwrap();
        let task = json!({
            "slug": "x",
            "kind": "retranslate",
            "state": "rv-01_checked",
            "steps": [],
            "blockers": []
        });
        std::fs::write(
            root.join("tasks/x/x.json"),
            serde_json::to_string_pretty(&task).unwrap() + "\n",
        )
        .unwrap();
        let env = run(
            &[
                "task",
                "reopen",
                "x",
                "--reason",
                "上游修订",
                "--upstream-sync",
                "--en-lint-gate",
            ],
            &root,
        );
        assert_eq!(env.exit_code, 3, "{:?}", env.data);
        assert_eq!(env.data["en_gate"]["status"], "fail", "{:?}", env.data);
        let after: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(root.join("tasks/x/x.json")).unwrap()).unwrap();
        assert_eq!(after["state"], "rv-01_checked", "门禁红不得改状态: {after}");
        assert!(
            after["steps"].as_array().is_some_and(|a| a.is_empty()),
            "门禁红不得追加 steps: {after}"
        );
        assert!(!root.join("journal/x/x.ndjson").exists(), "门禁红不得写 journal");
        std::fs::remove_dir_all(&root).ok();
    }
}
