//! term 域：登记表 TBX、登记册维护与 Merkle manifest。
//!
//! 仅做参数分发；实现仍在 `termbase::*`、`merkle`、`registry_azsort`、
//! `term_pairing`。

use clap::Subcommand;
use std::path::Path;

use super::{Envelope, wrong_domain};
use crate::Command;

#[derive(Debug, Subcommand)]
pub enum RegistryCommand {
    /// A–Z 分节重排（默认干跑；`--apply` 写回）
    Azsort {
        paths: Vec<String>,
        #[arg(long)]
        apply: bool,
        #[arg(long = "allow-dirty")]
        allow_dirty: bool,
    },
    /// 预建审定条目配对索引（ADR-0088；gzip 落盘）
    PairIndex {
        #[arg(long)]
        out: Option<String>,
        #[arg(long = "std-out")]
        std_out: Option<String>,
    },
}

pub(super) fn dispatch(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Termbase { command } => crate::termbase::run(root, command),
        Command::Merkle { command } => match command {
            crate::merkle::MerkleCommand::Build { dir, form, out } => {
                crate::merkle::build(root, &dir, &form, out.as_deref())
            }
            crate::merkle::MerkleCommand::Verify { manifest } => crate::merkle::verify(root, &manifest),
        },
        Command::Registry { command } => match command {
            RegistryCommand::Azsort {
                paths,
                apply,
                allow_dirty,
            } => crate::registry_azsort::run(root, &paths, apply, allow_dirty),
            RegistryCommand::PairIndex { out, std_out } => {
                crate::term_pairing::run_build(root, out.as_deref(), std_out.as_deref())
            }
        },
        other => wrong_domain("term", &other),
    }
}
