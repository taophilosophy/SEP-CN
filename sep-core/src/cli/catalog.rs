//! catalog 域：目录与规格索引、目录工具及转换器。
//!
//! 仅做参数分发；实现仍在 `catalog_snapshot`、`catalog_bundle`、
//! `rebuild_catalog`、`summary_sync`、`specs_index`、`yuanwen`、`convert_extract`。

use clap::Subcommand;
use std::path::Path;

use super::{Envelope, wrong_domain};
use crate::Command;

#[derive(Debug, Subcommand)]
pub enum CatalogCommand {
    /// 官方目录基线同步（默认只比对；--write 写回）
    Snapshot {
        /// contents.html 快照文件名（默认最新）
        #[arg(long)]
        snap: Option<String>,
        /// 写回基线
        #[arg(long)]
        write: bool,
    },
    /// 账⊕骨架⊕池重放并与快照 sha256 对比
    Rebuild {
        /// contents.html 快照文件名（默认最新）
        #[arg(long)]
        snap: Option<String>,
        /// 从快照生成骨架账＋残差池
        #[arg(long)]
        build: bool,
        /// 从快照产临时账（需 --out）
        #[arg(long = "build-account")]
        build_account: bool,
        /// --build-account 输出路径
        #[arg(long)]
        out: Option<String>,
        /// --build 骨架账输出（默认 baseline/catalog-skeleton.json）
        #[arg(long = "skeleton-out")]
        skeleton_out: Option<String>,
        /// --build 残差池输出（默认 baseline/catalog-residual.json）
        #[arg(long = "residual-out")]
        residual_out: Option<String>,
    },
    /// catalog `bundle`：包内文件＋sha256 有序清单（默认干跑；--write 写正本与投影）
    Bundle {
        /// 写回 catalog.json 并生成 baseline/bundles.json 投影（须全量）
        #[arg(long)]
        write: bool,
        /// 只比对现有 bundle 与盘面（有差异退出 1）
        #[arg(long)]
        check: bool,
        /// 限定 slug（只读；可与 --check 连用）
        #[arg(long = "slug")]
        slug: Vec<String>,
    },
    /// SUMMARY 全量对比 → catalog-verdict.json
    SummaryReport,
    /// 新增词条桩：SUMMARY 插入＋建桩＋baseline＋转换
    SummaryAdd {
        slug: String,
        #[arg(long = "title-zh")]
        title_zh: String,
        #[arg(long)]
        file: Option<String>,
        /// 1.1 门：转换后对受影响 en 件只读复检，红则退 1（073-A2.2b）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
    },
    /// 删除词条：SUMMARY 行＋stub＋baseline（默认 dry-run）
    SummaryRemove {
        slug: String,
        #[arg(long)]
        yes: bool,
    },
    /// 词条改名：git mv＋全库链接改写（默认 dry-run）
    SummaryRename {
        slug: String,
        #[arg(long = "new-slug")]
        new_slug: String,
        #[arg(long)]
        yes: bool,
    },
    /// mu-lu-s 去重
    MuLuSDedupe,
    /// mu-lu-s 归类账重建：从 zh/mu-lu-s.md 抽 rows＋骨架写 baseline/mulu-map.json
    BuildMulu,
    /// 存量文件名 → slug 改名计划（dry-run JSON）
    MigratePlan,
    /// mu-lu-s 全量评估（specs/091）：队列生成／切片校验／合并
    MuluAudit {
        #[command(subcommand)]
        command: MuluAuditCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum MuluAuditCommand {
    /// 生成逐条队列 TSV（按批）＋机械扫描
    Queue {
        /// 输出目录（默认 state/091）
        #[arg(long)]
        out: Option<String>,
        /// 每批条数
        #[arg(long = "batch-size", default_value_t = 100)]
        batch_size: usize,
    },
    /// 校验子代理切片产出 TSV
    Verify {
        /// 切片目录
        dir: String,
        /// 输入队列 TSV
        #[arg(long)]
        input: Option<String>,
    },
    /// 合并切片 → 台账与变动清单
    Merge {
        /// 切片根目录
        #[arg(long)]
        slices: String,
        /// 台账输出路径
        #[arg(long)]
        out: String,
    },
    /// 校验台账与当前 mu-lu-s 的 seq 闭合
    CheckLedger {
        /// 台账路径
        #[arg(long)]
        ledger: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum SpecsCommand {
    /// 生成或校验 specs/README.md 索引
    Index {
        /// 只校验，不写盘
        #[arg(long)]
        check: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConvertCommand {
    /// 原始 HTML → 带节号块序列文本
    Extract {
        slugs: Vec<String>,
        /// 单词条输出路径
        #[arg(long)]
        to: Option<String>,
    },
    /// 输出词条原始块序列（调试／对照）
    Blocks { slug: String },
    /// 对某块执行行内转换（调试／对照）
    Inline {
        slug: String,
        #[arg(long, default_value_t = 0)]
        index: usize,
    },
    /// 对全部块执行行内转换（调试／对照）
    InlineAll { slug: String },
    /// 块渲染为 Markdown（调试／对照，不写盘）
    Render { slug: String },
    /// notes.html → 脚注定义（调试／对照，不写盘）
    Notes { slug: String },
    /// 正文引用建键与链接（调试／对照，不写盘）
    Citations { slug: String },
    /// 完整词条转换（默认 dry-run；--write 写 `en/<letter>/<slug>.md`）
    Entry {
        slug: String,
        #[arg(long)]
        write: bool,
        /// 启用 ADR-0121 格式归一（默认关闭；试金石用）
        #[arg(long)]
        normalize: bool,
    },
    /// 全库转换（默认 dry-run；--write 单进程串行写 en 与 baseline）
    All {
        #[arg(long)]
        write: bool,
        /// 启用 ADR-0121 格式归一
        #[arg(long)]
        normalize: bool,
        /// 从该 slug 起续跑（含）
        #[arg(long)]
        from: Option<String>,
    },
    /// 全库重放：逐件与 en/ 现有镜像比对
    CheckAll {
        /// 与 en/ 的归一镜像（ADR-0121）比对（12-07 全量归一后的生产口径）
        #[arg(long)]
        normalize: bool,
        /// 显式允许 tasks/ 下无任务（默认拒绝零检查通过）
        #[arg(long = "allow-empty")]
        allow_empty: bool,
    },
    /// zh/SUMMARY.md → en/SUMMARY.md 镜像（默认 dry-run）
    Summary {
        #[arg(long)]
        write: bool,
    },
}

pub(super) fn dispatch(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Catalog { command } => match command {
            CatalogCommand::Snapshot { snap, write } => crate::catalog_snapshot::snapshot(root, snap.as_deref(), write),
            CatalogCommand::Bundle { write, check, slug } => crate::catalog_bundle::run(root, write, check, &slug),
            CatalogCommand::Rebuild {
                snap,
                build,
                build_account,
                out,
                skeleton_out,
                residual_out,
            } => {
                if build {
                    crate::rebuild_catalog::build(
                        root,
                        snap.as_deref(),
                        skeleton_out.as_deref(),
                        residual_out.as_deref(),
                    )
                } else if build_account {
                    crate::rebuild_catalog::build_catalog_ledger(root, snap.as_deref(), out.as_deref())
                } else {
                    crate::rebuild_catalog::check(root, snap.as_deref())
                }
            }
            CatalogCommand::SummaryReport => crate::summary_sync::report(root),
            CatalogCommand::SummaryAdd {
                slug,
                title_zh,
                file,
                en_lint_gate,
            } => crate::summary_sync::apply_add(root, &slug, &title_zh, file.as_deref(), en_lint_gate),
            CatalogCommand::SummaryRemove { slug, yes } => crate::summary_sync::apply_remove(root, &slug, yes),
            CatalogCommand::SummaryRename { slug, new_slug, yes } => {
                crate::summary_sync::apply_rename(root, &slug, &new_slug, yes)
            }
            CatalogCommand::MuLuSDedupe => crate::summary_sync::mu_lu_s_dedupe(root),
            CatalogCommand::BuildMulu => crate::summary_sync::build_mulu(root),
            CatalogCommand::MigratePlan => crate::summary_sync::migrate_plan(root),
            CatalogCommand::MuluAudit { command } => match command {
                MuluAuditCommand::Queue { out, batch_size } => {
                    crate::mulu_audit::queue(root, out.as_deref(), batch_size)
                }
                MuluAuditCommand::Verify { dir, input } => crate::mulu_audit::verify(root, &dir, input.as_deref()),
                MuluAuditCommand::Merge { slices, out } => crate::mulu_audit::merge(root, &slices, &out),
                MuluAuditCommand::CheckLedger { ledger } => crate::mulu_audit::check_ledger(root, &ledger),
            },
        },
        Command::Specs { command } => match command {
            SpecsCommand::Index { check } => crate::specs_index::index(root, check),
        },
        Command::Convert { command } => match command {
            ConvertCommand::Extract { slugs, to } => crate::convert_extract::extract(root, &slugs, to.as_deref()),
            ConvertCommand::Blocks { slug } => crate::yuanwen::blocks(root, &slug),
            ConvertCommand::Inline { slug, index } => crate::yuanwen::inline_block(root, &slug, index),
            ConvertCommand::InlineAll { slug } => crate::yuanwen::inline_all(root, &slug),
            ConvertCommand::Render { slug } => crate::yuanwen::render_slug(root, &slug),
            ConvertCommand::Notes { slug } => crate::yuanwen::notes_slug(root, &slug),
            ConvertCommand::Citations { slug } => crate::yuanwen::citations_slug(root, &slug),
            ConvertCommand::Entry { slug, write, normalize } => {
                crate::yuanwen::entry_slug(root, &slug, write, normalize)
            }
            ConvertCommand::All { write, normalize, from } => {
                crate::yuanwen::convert_all(root, write, normalize, from.as_deref())
            }
            ConvertCommand::CheckAll { normalize, allow_empty } => {
                crate::yuanwen::check_all_with(root, normalize, allow_empty)
            }
            ConvertCommand::Summary { write } => crate::yuanwen::write_summary(root, write),
        },
        other => wrong_domain("catalog", &other),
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
        let root = std::env::temp_dir().join(format!("sep-cli-catalog-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    fn run(args: &[&str], root: &Path) -> Envelope {
        let mut argv = vec!["sep", "--root", root.to_str().expect("path")];
        argv.extend_from_slice(args);
        let cli = Cli::try_parse_from(argv).expect("parse");
        dispatch(cli.command, &cli.root)
    }

    #[test]
    fn catalog_domains_dispatch_and_wrong_domain() {
        let root = empty_root("flow");
        // specs index --check：缺 specs → 违规
        let env = run(&["specs", "index", "--check"], &root);
        assert_eq!(env.command, "specs.index");
        assert_eq!(env.exit_code, 1);
        // catalog snapshot：缺快照 → 数据错误
        let env = run(&["catalog", "snapshot"], &root);
        assert_eq!(env.command, "catalog.snapshot");
        assert_eq!(env.exit_code, 3);
        // convert entry：缺 html → 输入缺失
        let env = run(&["convert", "entry", "demo"], &root);
        assert_eq!(env.command, "convert.entry");
        assert_eq!(env.exit_code, 2);
        // 非本域命令 → 内部错误
        let env = run(&["journal", "view"], &root);
        assert_eq!(env.command, "internal");
        assert!(env.errors.iter().any(|e| e.code == "E_DOMAIN"));
        std::fs::remove_dir_all(&root).ok();
    }
}
