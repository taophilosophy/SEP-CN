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
        let root = std::env::temp_dir().join(format!("sep-cli-term-{}-{tag}-{nanos}", std::process::id()));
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
    fn term_domains_dispatch_and_wrong_domain() {
        let root = empty_root("flow");
        // termbase：缺 baseline/termbase → 输入缺失
        let env = run(&["termbase", "check", "--inventory"], &root);
        assert_eq!(env.command, "termbase check");
        assert_eq!(env.exit_code, 2);
        // merkle：manifest 不存在 → 输入缺失
        let env = run(&["merkle", "verify", "--manifest", "nope.json"], &root);
        assert_eq!(env.command, "merkle verify");
        assert_eq!(env.exit_code, 2);
        // registry azsort：空根无路径 → 正常
        let env = run(&["registry", "azsort"], &root);
        assert_eq!(env.command, "registry.azsort");
        // 非本域命令 → 内部错误而非 panic
        let env = run(&["check", "doc-size"], &root);
        assert_eq!(env.command, "internal");
        assert_eq!(env.exit_code, 3);
        assert!(env.errors.iter().any(|e| e.code == "E_DOMAIN"));
        std::fs::remove_dir_all(&root).ok();
    }
}
