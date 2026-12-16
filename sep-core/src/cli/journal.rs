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
