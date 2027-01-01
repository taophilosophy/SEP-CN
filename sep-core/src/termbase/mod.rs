//! `sep termbase`：登记表 TBX 唯一载体（WP-01 起）。

pub mod fold;
pub mod md;
pub mod tbx;

mod analysis;
mod audit;
pub(crate) mod coverage;
mod export;
mod extract;
mod flow;
mod grade;
mod harvest;
mod inventory;
mod prescreen;
pub(crate) mod relations;
mod render;
mod repair;
mod tbx_export;
mod write;

use std::path::Path;

use clap::Subcommand;

use crate::Envelope;

#[derive(Debug, Subcommand)]
#[allow(
    clippy::large_enum_variant,
    reason = "clap derive 子命令枚举：变体大小由 CLI 参数面决定，无法安全 Box 化"
)]
pub enum TermbaseCommand {
    /// 一次性把两 MD 抽取为 TBX（跑完封存；日常编辑走 add/set/render）
    Extract {
        /// 术语 MD（默认 zh/shu-yu-biao.md）
        #[arg(long)]
        terms_md: Option<String>,
        /// 人名 MD（默认 zh/ren-ming-biao.md）
        #[arg(long)]
        persons_md: Option<String>,
        /// 概念层 MD（默认 baseline/term-concepts.md）
        #[arg(long)]
        concepts: Option<String>,
        /// 输出目录（默认 baseline/termbase）
        #[arg(long)]
        out_dir: Option<String>,
    },
    /// 校验 TBX（结构、必填、计数摘要；--idempotent 复验序列化）
    Check {
        /// terms 或 persons
        #[arg(long, default_value = "terms")]
        kind: String,
        /// 同内容重序列化字节一致
        #[arg(long)]
        idempotent: bool,
        /// 目录内 TBX 集合＝声明集合（FR-36；忽略 --kind）
        #[arg(long)]
        inventory: bool,
        /// 单文件 ≤20 MB 且 ≤50,000 条，越限须批准 manifest（FR-36）
        #[arg(long)]
        limits: bool,
    },
    /// 导出 DCA 投影（DCT 为 canonical；确定性输出；--check 只校验不写）
    Export {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long, default_value = "dca")]
        style: String,
        #[arg(long)]
        out: Option<String>,
        /// 只校验字段等价与确定性，不写文件
        #[arg(long)]
        check: bool,
    },
    /// 从 git 恢复 TBX 并重校验（FR-31；--dry-run 只报告）
    Repair {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// 由 TBX 全量重建两 MD（FR-31；--dry-run 只报告）
    Rebuild {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// 新增条目（六项必填：key／原文／译法／依据／日期／owner）
    Add {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long = "source-ref")]
        source_ref: Option<String>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        owner: Option<String>,
        #[arg(long)]
        section: Option<String>,
        #[arg(long)]
        first: Option<String>,
        #[arg(long)]
        definition: Option<String>,
        #[arg(long = "subject-field")]
        subject_field: Option<String>,
        #[arg(long)]
        relation: Option<String>,
        #[arg(long)]
        alias: Option<String>,
        #[arg(long)]
        nationality: Option<String>,
        #[arg(long)]
        life: Option<String>,
        /// Q-T 条目原句全文与出处（quotations 必填）
        #[arg(long)]
        context: Option<String>,
        /// 源语言标签（如 la；缺省按字符判定）
        #[arg(long = "source-lang")]
        source_lang: Option<String>,
    },
    /// profile 迁移：按当前序列化重写（仅版本升级时使用）
    Rewrite {
        #[arg(long, default_value = "terms")]
        kind: String,
    },
    /// 改字段（白名单；改 status 须 --reason 与 --date；写后自动 check）
    Set {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        field: String,
        #[arg(long)]
        value: String,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        reason: Option<String>,
    },
    /// 置 deprecated（保留原行）
    Deprecate {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        date: String,
    },
    /// 改键（同步改 @id，旧 id 入 formerId；撞形不合并）
    Rename {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long = "old")]
        old_key: String,
        #[arg(long = "new")]
        new_key: String,
        #[arg(long)]
        date: String,
    },
    /// 未用撤回：置 deprecated 并保留原行；逐键写审计日志（可重复 --key）
    Withdraw {
        #[arg(long, default_value = "terms")]
        kind: String,
        /// 要撤回的键，可重复
        #[arg(long = "key", required = true)]
        keys: Vec<String>,
        #[arg(long)]
        date: String,
        #[arg(long)]
        reason: String,
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// 并键：from 并入 to 后删除 from 行，旧 id 入 to 的 formerId；写审计日志
    Merge {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long = "from")]
        from: String,
        #[arg(long = "to")]
        to: String,
        #[arg(long)]
        date: String,
        #[arg(long)]
        reason: String,
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// 查询（只读全文解析；--exists 仅判存在）
    Query {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        section: Option<String>,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        field: Option<String>,
        #[arg(long)]
        value: Option<String>,
        #[arg(long)]
        exists: Option<String>,
    },
    /// 由 TBX 渲染两 MD（模板＋数据行注入；--check 只比对不写）
    Render {
        #[arg(long, default_value = "terms")]
        kind: String,
        #[arg(long)]
        check: bool,
    },
    /// 检查 MD 生成头与渲染一致性
    CheckMd {
        #[arg(long, default_value = "terms")]
        kind: String,
    },
    /// 术语落地全覆盖核验（英文源出现、中文零变体＝未落实；只报告）
    Coverage {
        /// 指定词条（默认全部非存根；接受 `zh/<letter>/<slug>.md` 或 `<letter>/<slug>.md`）
        docs: Vec<String>,
    },
    /// 三表术语关系审计（重名／别名／一词多义／匿名；只报告）
    Relations {
        docs: Vec<String>,
        #[arg(long)]
        out: Option<String>,
        /// 全量词条（含存根与点号次级页），不做 >10 非空行过滤
        #[arg(long)]
        all: bool,
        /// 以分节 TSV 写出（需 --out）
        #[arg(long)]
        tsv: bool,
    },
    /// 锚点重建：en/ 全文反查无有效首现的术语（只报告）
    Anchors {
        /// 锚点表输出（默认 results/anchor-map.tsv）
        #[arg(long)]
        out_map: Option<String>,
        /// 零命中表输出（默认 results/anchor-none.tsv）
        #[arg(long)]
        out_none: Option<String>,
        /// 附带 JSON 输出
        #[arg(long = "json-out")]
        json_out: Option<String>,
    },
    /// 域聚类：以主锚点在 zh/mu-lu-s.md 的二级分区赋初域（只报告）
    Domains {
        /// 锚点表输入（默认 specs/073-residual-consolidation/results/anchor-map.tsv）
        #[arg(long = "anchor-map")]
        anchor_map: Option<String>,
        /// 域草稿输出（默认 results/domain-draft.tsv）
        #[arg(long)]
        out: Option<String>,
    },
    /// 多语种候选提取与缓存（term_harvest 的 Rust 主实现；默认不写池）
    Harvest {
        /// 只跑一个字母批次
        #[arg(long)]
        letter: Option<String>,
        /// 忽略缓存重提
        #[arg(long)]
        refresh: bool,
        /// 语料目录（默认 en/）
        #[arg(long)]
        corpus: Option<String>,
        /// 候选池路径（默认 tasks/term-pool.json）
        #[arg(long)]
        pool: Option<String>,
        /// 缓存目录（默认 specs/008.../harvest-cache）
        #[arg(long)]
        cache: Option<String>,
        /// 只抽取指定 en 文件（相对 en/ 或仓库根）
        #[arg(long)]
        docs: Vec<String>,
        /// 写回候选池（默认干跑）
        #[arg(long)]
        write: bool,
    },
    /// 候选池自动预筛（默认实写，`--dry-run` 只报告）
    Prescreen {
        #[arg(long)]
        pool: Option<String>,
        #[arg(long)]
        out: Option<String>,
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// 候选池 A/B/C 分档提议（只给建议档位与理由）
    Grade {
        #[arg(long)]
        pool: Option<String>,
        #[arg(long)]
        out: Option<String>,
        /// 只报告不写盘（073-A3.1：golden 回放与 dry-run 用）
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// 两登记册凭证审阅（四态＋维基来源排查；只报告不修改）
    Audit {
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        registry2: Option<String>,
        #[arg(long)]
        queries: Option<String>,
        #[arg(long)]
        out: Option<String>,
        /// 只报告不写盘（073-A3.1：golden 回放与 dry-run 用）
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// rowspec 落册流水线（登记册插入＋池 publish；锚点缺失不写盘）
    Flow {
        #[arg(long)]
        spec: Option<String>,
        #[arg(long = "dry-run")]
        dry_run: bool,
    },
    /// 术语表导出／校验／迁移样本（TBX-Core；ADR-0086／ADR-0094）
    Tbx {
        #[arg(long)]
        registry: Option<String>,
        #[arg(long)]
        concepts: Option<String>,
        #[arg(long)]
        names: Option<String>,
        #[arg(long)]
        out: Option<String>,
        #[arg(long)]
        check: Option<String>,
        #[arg(long = "sample-out")]
        sample_out: Option<String>,
        #[arg(long = "sample-views")]
        sample_views: Option<String>,
        #[arg(long = "sample-n", default_value_t = 5)]
        sample_n: usize,
    },
}

/// 073-B3 T048：本地可选 TBX parity 档（`sep check termbase-parity`）。
///
/// 原 `check_all.py` 的 OPTIONAL parity 两项在 Python 退役后的 Rust 等价物：
/// 不入 `--list-gates`／27+1 门 CI 矩阵；TBX 未入库时显式 skipped（退出 0）；
/// 两表各自跑 `check --idempotent`、`render --check`、`check-md`，任一失败即违例。
pub fn local_parity(root: &Path) -> Envelope {
    use serde_json::json;

    let missing: Vec<&str> = ["terms", "persons"]
        .into_iter()
        .filter(|kind| {
            let file = if *kind == "terms" { "terms.tbx" } else { "persons.tbx" };
            !root.join("baseline/termbase").join(file).is_file()
        })
        .collect();
    if !missing.is_empty() {
        let reason = format!(
            "baseline/termbase/{} 未入库；本地 optional parity 显式 skip",
            missing
                .iter()
                .map(|k| format!("{k}.tbx"))
                .collect::<Vec<_>>()
                .join("、")
        );
        return Envelope::new("check.termbase-parity", crate::EXIT_OK).with_data(json!({
            "status": "skipped",
            "reason": reason,
            "checks": [],
        }));
    }
    let mut checks = Vec::new();
    let mut errors = Vec::new();
    let mut failed = false;
    for kind in ["terms", "persons"] {
        let results = [
            ("check-idempotent", extract::run_check(root, kind, true)),
            ("render-check", render::run(root, kind, true)),
            ("check-md", render::check_md(root, kind)),
        ];
        for (name, env) in results {
            let ok = env.is_ok();
            if !ok {
                failed = true;
                errors.push(crate::Diagnostic::error(
                    "E_TERMBASE_PARITY",
                    format!("{kind} {name} 失败（exit {}）", env.exit_code),
                ));
            }
            checks.push(json!({"kind": kind, "name": name, "ok": ok, "exit_code": env.exit_code}));
        }
    }
    let code = if failed { crate::EXIT_VIOLATION } else { crate::EXIT_OK };
    let mut env = Envelope::new("check.termbase-parity", code).with_data(json!({
        "status": if failed { "fail" } else { "ok" },
        "checks": checks,
    }));
    if !errors.is_empty() {
        env = env.with_errors(errors);
    }
    env
}

/// 门禁严格版：TBX 未入库时不再 skipped 绿，直接数据错误（089 SEP-021）。
pub fn local_parity_gate(root: &Path) -> Envelope {
    let env = local_parity(root);
    if env.data.get("status").and_then(|v| v.as_str()) == Some("skipped") {
        return Envelope::new("check.termbase-parity", crate::EXIT_DATA_ERROR).with_errors(vec![
            crate::Diagnostic::error(
                "E_TERMBASE_MISSING",
                env.data["reason"]
                    .as_str()
                    .unwrap_or("TBX 未入库；门禁不得 skip 绿")
                    .to_string(),
            ),
        ]);
    }
    env
}

pub fn run(root: &Path, command: TermbaseCommand) -> Envelope {
    match command {
        TermbaseCommand::Extract {
            terms_md,
            persons_md,
            concepts,
            out_dir,
        } => extract::run_extract(
            root,
            terms_md.as_deref(),
            persons_md.as_deref(),
            concepts.as_deref(),
            out_dir.as_deref(),
        ),
        TermbaseCommand::Check {
            kind,
            idempotent,
            inventory,
            limits,
        } => {
            if inventory || limits {
                inventory::run(root, inventory, limits)
            } else {
                extract::run_check(root, &kind, idempotent)
            }
        }
        TermbaseCommand::Export {
            kind,
            style,
            out,
            check,
        } => export::run(root, &kind, &style, out.as_deref(), check),
        TermbaseCommand::Repair { kind, dry_run } => repair::repair(root, &kind, dry_run),
        TermbaseCommand::Rebuild { kind, dry_run } => repair::rebuild(root, &kind, dry_run),
        TermbaseCommand::Add {
            kind,
            key,
            source,
            target,
            source_ref,
            date,
            owner,
            section,
            first,
            definition,
            subject_field,
            relation,
            alias,
            nationality,
            life,
            context,
            source_lang,
        } => write::add(
            root,
            &write::AddArgs {
                kind: &kind,
                key: key.as_deref().unwrap_or(""),
                source: source.as_deref().unwrap_or(""),
                target: target.as_deref().unwrap_or(""),
                source_ref: source_ref.as_deref().unwrap_or(""),
                date: date.as_deref().unwrap_or(""),
                owner: owner.as_deref().unwrap_or(""),
                section: section.as_deref(),
                first: first.as_deref(),
                definition: definition.as_deref(),
                field: subject_field.as_deref(),
                relation: relation.as_deref(),
                alias: alias.as_deref(),
                nationality: nationality.as_deref(),
                life: life.as_deref(),
                context: context.as_deref(),
                source_lang: source_lang.as_deref(),
            },
        ),
        TermbaseCommand::Rewrite { kind } => write::rewrite(root, &kind),
        TermbaseCommand::Set {
            kind,
            key,
            field,
            value,
            date,
            reason,
        } => write::set(
            root,
            &write::SetArgs {
                kind: &kind,
                key: &key,
                field: &field,
                value: &value,
                date: date.as_deref(),
                reason: reason.as_deref(),
            },
        ),
        TermbaseCommand::Deprecate { kind, key, date } => write::deprecate(root, &kind, &key, &date),
        TermbaseCommand::Rename {
            kind,
            old_key,
            new_key,
            date,
        } => write::rename(root, &kind, &old_key, &new_key, &date),
        TermbaseCommand::Withdraw {
            kind,
            keys,
            date,
            reason,
            dry_run,
        } => write::withdraw(root, &kind, &keys, &date, &reason, dry_run),
        TermbaseCommand::Merge {
            kind,
            from,
            to,
            date,
            reason,
            dry_run,
        } => write::merge(root, &kind, &from, &to, &date, &reason, dry_run),
        TermbaseCommand::Query {
            kind,
            key,
            section,
            status,
            field,
            value,
            exists,
        } => write::query(
            root,
            &write::QueryArgs {
                kind: &kind,
                key: key.as_deref(),
                section: section.as_deref(),
                status: status.as_deref(),
                field: field.as_deref(),
                value: value.as_deref(),
                exists: exists.as_deref(),
            },
        ),
        TermbaseCommand::Render { kind, check } => render::run(root, &kind, check),
        TermbaseCommand::CheckMd { kind } => render::check_md(root, &kind),
        TermbaseCommand::Coverage { docs } => coverage::run(root, &docs),
        TermbaseCommand::Relations { docs, out, all, tsv } => relations::run(root, &docs, out.as_deref(), all, tsv),
        TermbaseCommand::Anchors {
            out_map,
            out_none,
            json_out,
        } => analysis::anchors(
            root,
            &analysis::AnchorArgs {
                out_map: out_map
                    .as_deref()
                    .unwrap_or("specs/073-residual-consolidation/results/anchor-map.tsv"),
                out_none: out_none
                    .as_deref()
                    .unwrap_or("specs/073-residual-consolidation/results/anchor-none.tsv"),
                json_out: json_out.as_deref(),
            },
        ),
        TermbaseCommand::Domains { anchor_map, out } => analysis::domains(
            root,
            anchor_map
                .as_deref()
                .unwrap_or("specs/073-residual-consolidation/results/anchor-map.tsv"),
            out.as_deref()
                .unwrap_or("specs/073-residual-consolidation/results/domain-draft.tsv"),
        ),
        TermbaseCommand::Prescreen { pool, out, dry_run } => {
            prescreen::run(root, pool.as_deref(), out.as_deref(), dry_run)
        }
        TermbaseCommand::Grade { pool, out, dry_run } => grade::run(root, pool.as_deref(), out.as_deref(), dry_run),
        TermbaseCommand::Harvest {
            letter,
            refresh,
            corpus,
            pool,
            cache,
            docs,
            write,
        } => harvest::run(
            root,
            &harvest::HarvestArgs {
                letter,
                refresh,
                corpus,
                pool,
                cache,
                docs,
                write,
            },
        ),
        TermbaseCommand::Audit {
            registry,
            registry2,
            queries,
            out,
            dry_run,
        } => audit::run(
            root,
            registry.as_deref(),
            registry2.as_deref(),
            queries.as_deref(),
            out.as_deref(),
            dry_run,
        ),
        TermbaseCommand::Flow { spec, dry_run } => flow::run(root, spec.as_deref(), dry_run),
        TermbaseCommand::Tbx {
            registry,
            concepts,
            names,
            out,
            check,
            sample_out,
            sample_views,
            sample_n,
        } => tbx_export::run(
            root,
            registry.as_deref(),
            concepts.as_deref(),
            names.as_deref(),
            out.as_deref(),
            check.as_deref(),
            sample_out.as_deref(),
            sample_views.as_deref(),
            sample_n,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tbmod-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn dispatch_export_repair_and_inventory_errors() {
        let root = unique("errors");
        // Export：未知 style 立即拒绝（不读文件）
        let env = run(
            &root,
            TermbaseCommand::Export {
                kind: "terms".into(),
                style: "dct".into(),
                out: None,
                check: true,
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        // Repair：未知 kind
        let env = run(
            &root,
            TermbaseCommand::Repair {
                kind: "foo".into(),
                dry_run: true,
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        // Check inventory：缺目录
        let env = run(
            &root,
            TermbaseCommand::Check {
                kind: "terms".into(),
                idempotent: false,
                inventory: true,
                limits: false,
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        // Check 普通档：缺 TBX
        let env = run(
            &root,
            TermbaseCommand::Check {
                kind: "terms".into(),
                idempotent: false,
                inventory: false,
                limits: false,
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn dispatch_extract_missing_and_rebuild_missing() {
        let root = unique("extract");
        let env = run(
            &root,
            TermbaseCommand::Extract {
                terms_md: None,
                persons_md: None,
                concepts: None,
                out_dir: None,
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        let env = run(
            &root,
            TermbaseCommand::Rebuild {
                kind: "persons".into(),
                dry_run: true,
            },
        );
        assert_eq!(env.exit_code, crate::EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }
}
