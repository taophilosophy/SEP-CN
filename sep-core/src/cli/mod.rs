//! CLI 结构与按域分发（073-A4.1）。
//!
//! `Command` 保持原有 clap 结构、参数名与帮助文本；命令处理按域拆到
//! `check`／`fetch`／`term`／`catalog`／`journal`／`ops` 六个子模块。

use clap::{Parser, Subcommand};
use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

mod catalog;
mod check;
mod fetch;
mod journal;
mod ops;
mod term;

pub use catalog::{CatalogCommand, ConvertCommand, SpecsCommand};
pub use check::{AuditCommand, CheckCommand, CitationsCommand, DivergenceCommand};
pub use fetch::{FetchCommand, SyncCommand};
pub use journal::JournalCommand;
pub use ops::{AssembleCommand, TaskCommand};
pub use term::RegistryCommand;

pub const EXIT_OK: i32 = 0;
pub const EXIT_VIOLATION: i32 = 1;
pub const EXIT_INPUT_MISSING: i32 = 2;
pub const EXIT_DATA_ERROR: i32 = 3;

#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub level: &'static str,
    pub code: String,
    pub message: String,
}

impl Diagnostic {
    pub fn warn(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "warn",
            code: code.to_string(),
            message: message.into(),
        }
    }

    pub fn error(code: &str, message: impl Into<String>) -> Self {
        Self {
            level: "error",
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Envelope {
    pub tool: &'static str,
    pub command: String,
    pub ok: bool,
    pub exit_code: i32,
    pub warnings: Vec<Diagnostic>,
    pub errors: Vec<Diagnostic>,
    pub data: Value,
}

impl Envelope {
    pub fn new(command: impl Into<String>, exit_code: i32) -> Self {
        Self {
            tool: "sep",
            command: command.into(),
            ok: exit_code == EXIT_OK,
            exit_code,
            warnings: Vec::new(),
            errors: Vec::new(),
            data: Value::Null,
        }
    }

    pub fn with_warnings(mut self, warnings: Vec<Diagnostic>) -> Self {
        self.warnings = warnings;
        self
    }

    pub fn with_errors(mut self, errors: Vec<Diagnostic>) -> Self {
        self.errors = errors;
        self
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = data;
        self
    }

    /// 告警不得改变退出码；只有 errors 与 exit_code 自身决定成败。
    pub fn is_ok(&self) -> bool {
        self.exit_code == EXIT_OK && self.errors.is_empty()
    }
}

#[derive(Debug, Parser)]
#[command(name = "sep", version, about = "SEP-CN 稳态判据内核（064 迁移轨）")]
pub struct Cli {
    /// 结构化输出
    #[arg(long, global = true)]
    pub json: bool,
    /// 不打印 stdout（告警与错误仍走 stderr；退出码照旧）
    #[arg(long, global = true)]
    pub quiet: bool,
    /// 仓库根目录（默认当前目录）
    #[arg(long, global = true, default_value = ".")]
    pub root: PathBuf,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// 判据检查（R3–R4 迁移）
    Check {
        /// 并行运行全部已迁移判据（T065）
        #[arg(long)]
        all: bool,
        /// 与 --all 连用：内嵌各判据完整 data
        #[arg(long)]
        full: bool,
        /// 输出 CI 门禁矩阵清单（JSON）
        #[arg(long)]
        list_gates: bool,
        #[command(subcommand)]
        command: Option<CheckCommand>,
    },
    /// 抓取（R5 迁移）
    Fetch {
        /// 只抓单个词条
        #[arg(long)]
        only: Option<String>,
        /// 并发配置 A=16／B=64
        #[arg(long)]
        config: Option<String>,
        /// 全库
        #[arg(long)]
        all: bool,
        /// 只计数不抓取
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        resume: bool,
        #[arg(long)]
        no_convert: bool,
        #[command(subcommand)]
        command: Option<FetchCommand>,
    },
    /// 本地垃圾清理（R3 迁移）
    Clean {
        #[arg(long)]
        check: bool,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        go: bool,
        /// 缓存清理模式（默认干跑）
        #[arg(long)]
        cache: bool,
        /// 允许删除 sep-core/target（丢失增量编译与 release 二进制）
        #[arg(long)]
        include_target: bool,
        /// 允许删除 .mimosa 安全扫描缓存（约 90 万文件）
        #[arg(long)]
        include_mimosa: bool,
        /// 允许删除 state/ 运行报告（30 天保留）
        #[arg(long)]
        include_state: bool,
        /// 允许删除 script/ 会话草稿（7 天保留）
        #[arg(long)]
        include_script: bool,
        /// 允许删除站点产物（.vitepress/dist、public/mathjax）
        #[arg(long)]
        include_site: bool,
        /// 缓存模式下无视保留期，立即清理 rust-build 的 debug／incremental（仍保留 release）
        #[arg(long)]
        force: bool,
    },
    /// 六轴审计（R7 迁移）
    Audit {
        /// 轴名 q1–q6（T093 编排）
        #[arg(long)]
        axis: Option<String>,
        /// 强制串行（默认并行）
        #[arg(long)]
        serial: bool,
        #[command(subcommand)]
        command: Option<AuditCommand>,
    },
    /// 自检：启动 tokio multi-thread 与 rayon 线程池
    Selftest,
    /// B3 逆向装配（T056）：B3.1 往返判官与 B3.2 页面判定
    Assemble {
        #[command(subcommand)]
        command: AssembleCommand,
    },
    /// 任务状态机与建账交割（1.3 阶段迁移）
    Task {
        #[command(subcommand)]
        command: TaskCommand,
    },
    /// LLM 初译 JSONL 账本（ADR-0140）
    Ledger {
        #[command(subcommand)]
        command: crate::ledger::LedgerCommand,
    },
    /// 双机同步护栏（T068）
    Sync {
        #[command(subcommand)]
        command: SyncCommand,
    },
    /// 子代理切片校验与边界审计（ADR-0153）
    Slice {
        #[command(subcommand)]
        command: crate::slice::SliceCommand,
    },
    /// 全量回源 sha 核对（1.3 阶段迁移，批量只读审计）
    DriftScan {
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long, num_args = 1..)]
        only: Option<Vec<String>>,
        #[arg(long, default_value_t = 64)]
        channels: usize,
        #[arg(long)]
        report: bool,
    },
    /// 段落级变更比较（1.3 阶段迁移）
    Compare {
        slugs: Vec<String>,
        /// 指定新快照 HTML（跳过抓取，仅单 slug）
        #[arg(long)]
        html: Option<String>,
        /// 指定新包目录（含 index.html 与次级页；主件未变时按 bundle sha 判定）
        #[arg(long)]
        bundle: Option<String>,
        /// en lint 超限即红（compare 用 3；默认只报告）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
    },
    /// 阶段派生视图（1.3 阶段迁移）
    Stage {
        slug: Option<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        node: Option<String>,
    },
    /// 进度汇总，生成 zh/PROGRESS.md（1.3 阶段迁移）
    Progress {
        /// 输出路径（默认 zh/PROGRESS.md）
        #[arg(long)]
        out: Option<String>,
    },
    /// 批次调度与全局统计（specs/005）
    Campaign {
        #[command(subcommand)]
        command: crate::campaign::CampaignCommand,
    },
    /// ISO 5060 人工抽样计划（T038）
    QaSample {
        doc: String,
        #[arg(long = "min-ratio", default_value_t = 0.1)]
        min_ratio: f64,
        #[arg(long = "min-segments", default_value_t = 20)]
        min_segments: usize,
    },
    /// 六轴编排（只编排不裁判；T038）
    Qchain {
        paths: Vec<String>,
        #[arg(long)]
        all: bool,
        #[arg(long)]
        gate: bool,
        #[arg(long)]
        out: Option<String>,
    },
    /// 机械替换回溯审计（T038）
    MechAudit {
        slugs: Vec<String>,
        #[arg(long, default_value = "")]
        since: String,
        #[arg(long, default_value = "")]
        marker: String,
        #[arg(long)]
        out: Option<String>,
    },
    /// 上游变更检测（1.3 阶段迁移）
    DetectUpdates {
        #[arg(long = "new-html")]
        new_html: Option<String>,
        #[arg(long)]
        feed: Option<String>,
        #[arg(long, default_value_t = 3)]
        months: i64,
        #[arg(long)]
        archinfo: bool,
        #[arg(long = "archinfo-max", default_value_t = 60)]
        archinfo_max: usize,
        #[arg(long, num_args = 1..)]
        only: Option<Vec<String>>,
        #[arg(long)]
        out: Option<String>,
        #[arg(long)]
        md: Option<String>,
        #[arg(long = "verify-web")]
        verify_web: bool,
        #[arg(long = "no-write")]
        no_write: bool,
        /// en lint 超限即红（退出码 1；默认只报告）
        #[arg(long = "en-lint-gate")]
        en_lint_gate: bool,
        #[arg(long)]
        quiet: bool,
    },
    /// 多语种译本对照归档（083；ADR-0132）
    Xref {
        #[command(subcommand)]
        command: crate::xref::XrefCommand,
    },
    /// 目录与规格索引（1.1 阶段迁移）
    Specs {
        #[command(subcommand)]
        command: SpecsCommand,
    },
    /// 目录域工具（1.1 阶段迁移）
    Catalog {
        #[command(subcommand)]
        command: CatalogCommand,
    },
    /// 转换器（1.2 阶段迁移）
    Convert {
        #[command(subcommand)]
        command: ConvertCommand,
    },
    /// 黄金案例回放（070-5 T040）
    Golden {
        /// 单个案例名
        case: Option<String>,
        /// 回放全部案例
        #[arg(long)]
        all: bool,
        /// 列出案例与映射状态
        #[arg(long)]
        list: bool,
        /// 只校验映射覆盖，不执行
        #[arg(long)]
        check_map: bool,
    },
    /// journal 派生视图（1.3 阶段迁移）
    Journal {
        #[command(subcommand)]
        command: JournalCommand,
    },
    /// 登记表 TBX（069 WP-01 起）
    Termbase {
        #[command(subcommand)]
        command: crate::termbase::TermbaseCommand,
    },
    /// Merkle manifest（069 T099／T102：判据的定位层）
    Merkle {
        #[command(subcommand)]
        command: crate::merkle::MerkleCommand,
    },
    /// 登记册维护（T068）
    Registry {
        #[command(subcommand)]
        command: RegistryCommand,
    },
    /// 阶段 1.2 编排（062 SOP）：HTML 重抓·基线更新·补丁复核·转换进度
    Phase12 {
        /// 显式抓取（默认即抓取；--no-fetch 时跳过）
        #[arg(long)]
        fetch: bool,
        /// 只复核出报告，不抓取
        #[arg(long = "no-fetch")]
        no_fetch: bool,
        /// 并发配置 A=16／B=64
        #[arg(long, default_value = "A")]
        config: String,
        /// 限定抓取词条数
        #[arg(long)]
        limit: Option<usize>,
        /// 限定抓取词条（可多个）
        #[arg(long, num_args = 1..)]
        only: Vec<String>,
        /// 抓取后不转换
        #[arg(long = "no-convert")]
        no_convert: bool,
        /// en/ 变化后重建 B3.1／B3.2 账本与池
        #[arg(long = "rebuild-b3")]
        rebuild_b3: bool,
        /// 结果目录（默认 specs/062-phase12-recheck/results）
        #[arg(long = "out-dir")]
        out_dir: Option<PathBuf>,
        /// 干跑：不写任何文件（须与 --no-fetch 同用）
        #[arg(long = "no-write")]
        no_write: bool,
    },
}

/// 域路由不应命中的兜底：保持可诊断的内部错误，而非 panic。
pub(super) fn wrong_domain(domain: &str, command: &Command) -> Envelope {
    Envelope::new("internal", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
        "E_DOMAIN",
        format!("{domain} 域收到非本域命令：{command:?}"),
    )])
}

pub(crate) fn dispatch(command: Command, root: &Path) -> Envelope {
    match &command {
        Command::Check { .. } | Command::Audit { .. } => check::dispatch(command, root),
        Command::Fetch { .. }
        | Command::Sync { .. }
        | Command::DriftScan { .. }
        | Command::Compare { .. }
        | Command::DetectUpdates { .. } => fetch::dispatch(command, root),
        Command::Termbase { .. } | Command::Merkle { .. } | Command::Registry { .. } => term::dispatch(command, root),
        Command::Catalog { .. } | Command::Specs { .. } | Command::Convert { .. } => catalog::dispatch(command, root),
        Command::Xref { .. } => crate::xref::dispatch(&command, root),
        Command::Slice { command } => crate::slice::run(root, command.clone()),
        Command::Journal { .. } => journal::dispatch(command, root),
        Command::Ledger { command } => crate::ledger::run(root, command.clone()),
        Command::Clean { .. }
        | Command::Selftest
        | Command::Assemble { .. }
        | Command::Task { .. }
        | Command::Stage { .. }
        | Command::Progress { .. }
        | Command::Campaign { .. }
        | Command::QaSample { .. }
        | Command::Qchain { .. }
        | Command::MechAudit { .. }
        | Command::Golden { .. }
        | Command::Phase12 { .. } => ops::dispatch(command, root),
    }
}

pub fn print_envelope(envelope: &Envelope, json_mode: bool, quiet: bool) {
    if !quiet {
        if json_mode {
            match serde_json::to_string_pretty(envelope) {
                Ok(text) => println!("{text}"),
                Err(err) => {
                    eprintln!("sep: 序列化失败：{err}");
                }
            }
            return;
        }
        if !envelope.data.is_null() {
            println!("{}", serde_json::to_string_pretty(&envelope.data).unwrap_or_default());
        }
    }
    for warning in &envelope.warnings {
        eprintln!("warning[{}]: {}", warning.code, warning.message);
    }
    for error in &envelope.errors {
        eprintln!("error[{}]: {}", error.code, error.message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warning_does_not_change_exit_code() {
        let env = Envelope::new("test", EXIT_OK).with_warnings(vec![Diagnostic::warn("W", "w")]);
        assert!(env.is_ok());
        assert_eq!(env.exit_code, EXIT_OK);
    }

    #[test]
    fn error_fails_even_with_zero_exit() {
        let env = Envelope::new("test", EXIT_OK).with_errors(vec![Diagnostic::error("E", "e")]);
        assert!(!env.is_ok());
    }

    #[test]
    fn parse_selftest_tokens_does_not_overflow() {
        let cli = Cli::try_parse_from(["sep", "selftest", "--json"]).unwrap();
        assert!(matches!(cli.command, Command::Selftest));
    }

    #[test]
    fn fetch_without_catalog_is_input_missing() {
        let env = crate::run(
            Command::Fetch {
                only: None,
                config: None,
                all: false,
                dry_run: false,
                limit: None,
                resume: false,
                no_convert: false,
                command: None,
            },
            std::path::Path::new("."),
        );
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert!(!env.is_ok());
    }

    #[test]
    fn check_without_subcommand_is_input_missing() {
        let env = crate::run(
            Command::Check {
                all: false,
                full: false,
                list_gates: false,
                command: None,
            },
            std::path::Path::new("."),
        );
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
    }

    #[test]
    fn envelope_serializes_expected_keys() {
        let env = Envelope::new("selftest", EXIT_OK).with_data(serde_json::json!({"a": 1}));
        let value: serde_json::Value = serde_json::from_str(&serde_json::to_string(&env).unwrap()).unwrap();
        for key in ["tool", "command", "ok", "exit_code", "warnings", "errors", "data"] {
            assert!(value.get(key).is_some(), "缺键 {key}");
        }
    }
}
