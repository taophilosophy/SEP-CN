//! fetch 域：抓取、上游变更检测、比较、漂移扫描与双机同步护栏。
//!
//! 仅做参数分发；实现仍在 `fetch::*`、`compare`、`detect_updates`、
//! `drift_scan`、`sync_guard`。

use clap::Subcommand;
use std::path::Path;

use super::{Envelope, wrong_domain};
use crate::Command;

#[derive(Debug, Subcommand)]
pub enum FetchCommand {
    Entry {
        slugs: Vec<String>,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        archive_edition: Option<String>,
        #[arg(long)]
        parse_only: Option<String>,
    },
    Catalog {
        #[arg(long)]
        parse_only: Option<String>,
        #[arg(long)]
        snapshot_only: bool,
    },
    Audit {
        slugs: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        no_fix: bool,
    },
    Drift {
        #[arg(long)]
        latest: bool,
        #[arg(long)]
        fetched: Option<String>,
        #[arg(long)]
        assembly: bool,
        /// 裸报告 JSON 输出路径（非信封）
        #[arg(long = "json-out")]
        json_out: Option<String>,
        /// 报告 Markdown 输出路径
        #[arg(long)]
        md: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum SyncCommand {
    /// fetch + rebase origin/main，拉后核对判弃
    Pull,
    /// 显示未推送提交（收工自查）
    Status,
}

pub(super) fn dispatch(command: Command, root: &Path) -> Envelope {
    match command {
        Command::Fetch {
            only,
            config,
            all,
            dry_run,
            limit,
            resume,
            no_convert,
            command,
        } => match command {
            Some(FetchCommand::Entry {
                parse_only: Some(path), ..
            }) => crate::fetch::parse_entry_file(root, &path),
            Some(FetchCommand::Entry {
                slugs,
                force,
                archive_edition,
                parse_only: None,
            }) => crate::fetch::entry::fetch_slugs(root, &slugs, force, archive_edition.as_deref()),
            Some(FetchCommand::Catalog {
                parse_only: Some(path), ..
            }) => crate::fetch::parse_catalog_file(root, &path),
            Some(FetchCommand::Catalog {
                parse_only: None,
                snapshot_only,
            }) => crate::fetch::fetch_catalog_live(root, snapshot_only),
            Some(FetchCommand::Audit { slugs, all, no_fix }) => crate::fetch::fetch_audit(root, &slugs, all, no_fix),
            Some(FetchCommand::Drift {
                latest,
                fetched,
                assembly,
                json_out,
                md,
            }) => crate::fetch::catalog_drift(
                root,
                latest,
                fetched.as_deref(),
                assembly,
                json_out.as_deref(),
                md.as_deref(),
            ),
            None => crate::fetch::fetch_all(
                root,
                only.as_deref(),
                config.as_deref(),
                all,
                dry_run,
                limit,
                resume,
                no_convert,
            ),
        },
        Command::Sync { command } => match command {
            SyncCommand::Pull => crate::sync_guard::pull(root),
            SyncCommand::Status => crate::sync_guard::status(root),
        },
        Command::DriftScan {
            limit,
            only,
            channels,
            report,
        } => crate::drift_scan::run(root, limit, only.as_deref(), channels, report),
        Command::Compare {
            slugs,
            html,
            bundle,
            en_lint_gate,
        } => crate::compare::run(root, &slugs, html.as_deref(), bundle.as_deref(), en_lint_gate),
        Command::DetectUpdates {
            new_html,
            feed,
            months,
            archinfo,
            archinfo_max,
            only,
            out,
            md,
            verify_web,
            no_write,
            en_lint_gate,
            quiet,
        } => crate::detect_updates::run(
            root,
            crate::detect_updates::RunArgs {
                new_html: new_html.as_deref(),
                feed: feed.as_deref(),
                months,
                archinfo,
                archinfo_max,
                only: only.as_deref(),
                out: out.as_deref(),
                md: md.as_deref(),
                verify_web,
                no_write,
                en_lint_gate,
                quiet,
            },
        ),
        other => wrong_domain("fetch", &other),
    }
}

#[cfg(test)]
mod tests {
    use super::super::Cli;
    use super::*;
    use clap::Parser;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-cli-fetch-{}-{tag}-{nanos}", std::process::id()));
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
    fn fetch_domains_dispatch_and_wrong_domain() {
        let root = unique("flow");
        // sync status：临时目录非 git 仓库 → 非 0，但不 panic
        let env = run(&["sync", "status"], &root);
        assert_eq!(env.command, "sync");
        assert_ne!(env.exit_code, 0);
        // 抓取子命令解析（不触发网络：仅解析后断言结构）
        let cli = Cli::try_parse_from([
            "sep",
            "--root",
            root.to_str().expect("path"),
            "fetch",
            "entry",
            "demo",
            "--force",
        ])
        .expect("parse fetch entry");
        assert!(matches!(
            cli.command,
            Command::Fetch {
                command: Some(FetchCommand::Entry { force: true, .. }),
                ..
            }
        ));
        // 非本域命令 → 内部错误
        let env = run(&["journal", "view"], &root);
        assert_eq!(env.command, "internal");
        assert!(env.errors.iter().any(|e| e.code == "E_DOMAIN"));
        std::fs::remove_dir_all(&root).ok();
    }
}
