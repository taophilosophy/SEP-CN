//! journal 域：journal 派生视图与状态重放。
//!
//! 仅做参数分发；实现仍在 `journal_view`、`replay_state`、`journal_migrate`。

use clap::Subcommand;
use std::path::Path;

use super::{Envelope, wrong_domain};
use crate::Command;

#[derive(Debug, Subcommand)]
pub enum JournalCommand {
    /// 折叠 journal 的 pass 集合，输出派生计数
    View,
    /// 从 journal 重放状态，与 tasks.state 逐条对照（诊断）
    Replay,
    /// 一次性迁移：tasks.steps → journal（默认干跑，--go 才写）
    Migrate {
        #[arg(long)]
        go: bool,
        /// 报告输出路径
        #[arg(long)]
        report: Option<String>,
    },
}

pub(super) fn dispatch(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Journal { command } => match command {
            JournalCommand::View => crate::journal_view::run(root),
            JournalCommand::Replay => crate::replay_state::run(root),
            JournalCommand::Migrate { go, report } => crate::journal_migrate::run(root, go, report.as_deref()),
        },
        other => wrong_domain("journal", &other),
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
        let root = std::env::temp_dir().join(format!("sep-cli-journal-{}-{tag}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn view_replay_migrate_parse_and_dispatch_on_empty_root() {
        let root = empty_root("flow");
        let base = root.to_str().expect("path").to_string();
        for (args, want_command, want_exit) in [
            (
                vec!["sep", "--root", base.as_str(), "journal", "view"],
                "journal.view",
                2,
            ),
            (
                vec!["sep", "--root", base.as_str(), "journal", "replay"],
                "journal.replay",
                2,
            ),
            (
                vec!["sep", "--root", base.as_str(), "journal", "migrate"],
                "journal.migrate",
                2,
            ),
        ] {
            let cli = Cli::try_parse_from(args).expect("parse");
            let env = dispatch(cli.command, &cli.root);
            assert_eq!(env.command, want_command);
            assert_eq!(env.exit_code, want_exit);
            assert!(!env.errors.is_empty());
        }
        let cli = Cli::try_parse_from([
            "sep",
            "--root",
            base.as_str(),
            "journal",
            "migrate",
            "--go",
            "--report",
            "out/r.json",
        ])
        .expect("parse migrate --go");
        assert!(matches!(
            cli.command,
            Command::Journal {
                command: JournalCommand::Migrate { go: true, .. }
            }
        ));
        std::fs::remove_dir_all(&root).ok();
    }
}
