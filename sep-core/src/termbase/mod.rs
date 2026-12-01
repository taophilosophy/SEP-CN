//! `sep termbase`：登记表 TBX 唯一载体（WP-01 起）。

pub mod fold;
pub mod md;
pub mod tbx;

mod extract;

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
        TermbaseCommand::Check { kind, idempotent } => {
            extract::run_check(root, &kind, idempotent)
        }
    }
}
