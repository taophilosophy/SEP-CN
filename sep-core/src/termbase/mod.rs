//! `sep termbase`：登记表 TBX 唯一载体（WP-01 起）。

pub mod fold;
pub mod md;
pub mod tbx;

mod audit;
mod coverage;
mod extract;
mod flow;
mod grade;
mod prescreen;
mod relations;
mod render;
mod tbx_export;
mod write;

use std::path::Path;

use clap::Subcommand;

use crate::Envelope;

#[derive(Debug, Subcommand)]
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
        /// 指定词条（默认全部非存根；接受 zh/<letter>/<slug>.md 或 <letter>/<slug>.md）
        docs: Vec<String>,
    },
    /// 三表术语关系审计（重名／别名／一词多义／匿名；只报告）
    Relations {
        docs: Vec<String>,
        #[arg(long)]
        out: Option<String>,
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
        TermbaseCommand::Check { kind, idempotent } => extract::run_check(root, &kind, idempotent),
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
            },
        ),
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
        TermbaseCommand::Relations { docs, out } => relations::run(root, &docs, out.as_deref()),
        TermbaseCommand::Prescreen { pool, out, dry_run } => {
            prescreen::run(root, pool.as_deref(), out.as_deref(), dry_run)
        }
        TermbaseCommand::Grade { pool, out } => grade::run(root, pool.as_deref(), out.as_deref()),
        TermbaseCommand::Audit {
            registry,
            registry2,
            queries,
            out,
        } => audit::run(
            root,
            registry.as_deref(),
            registry2.as_deref(),
            queries.as_deref(),
            out.as_deref(),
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
