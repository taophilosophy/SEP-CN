#![forbid(unsafe_code)]
//! `sep`：阶段轨迁移的 Rust 内核入口（064 R2）。
//!
//! 本文件只留库入口与公共导出；CLI 结构与命令分发按域拆在 `cli/`：
//! `check`／`fetch`／`term`／`catalog`／`journal`／`ops`（073-A4.1）。
//! 具体判据在 R3–R7 逐项迁移，未迁移项显式返回数据错误（exit 3），不静默成功。
//! 契约：
//! - 退出码：0 成功／1 违例／2 输入缺失／3 数据错误；
//! - `--json` 输出 `{tool,command,ok,exit_code,warnings,errors,data}`；
//! - 告警只进 `warnings`，不改变退出码。

pub mod assembly;
pub mod atomic_file;
mod axis;
mod backfill;
mod campaign;
mod catalog_bundle;
mod catalog_snapshot;
mod checks;
mod clean_policy;
mod cli;
mod compare;
mod convert_extract;
mod detect_updates;
mod drift_scan;
mod fetch;
mod golden;
mod html_entities;
mod http;
mod journal;
mod journal_migrate;
mod journal_view;
mod ledger;
mod mech_audit;
pub mod merkle;
mod mulu_audit;
mod parser;
mod patch_pool;
pub mod phase12;
mod progress;
mod qa_sample;
mod qchain;
mod rebuild_catalog;
mod registry_azsort;
mod replay_state;
mod rule_registry;
pub mod slice;
mod slug;
mod specs_index;
mod stage_of;
mod summary_sync;
mod sync_guard;
mod task;
mod term_hood;
mod term_pairing;
pub mod termbase;
pub mod xref;
mod yuanwen;

pub use cli::{
    AssembleCommand, AuditCommand, CatalogCommand, CheckCommand, CitationsCommand, Cli, Command, ConvertCommand,
    Diagnostic, DivergenceCommand, Envelope, FetchCommand, JournalCommand, RegistryCommand, SpecsCommand, SyncCommand,
    TaskCommand, print_envelope,
};
pub use cli::{EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};

use std::path::Path;

/// 摘要字节转小写十六进制（digest 0.11 的 `finalize()` 返回 hybrid-array `Array`，不再实现 `LowerHex`）。
pub fn hex_lower<T: AsRef<[u8]>>(bytes: T) -> String {
    use std::fmt::Write as _;
    let bytes = bytes.as_ref();
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// 以已解析的命令调用对应域；CLI 与 golden 回放共用同一调度。
pub fn run(command: Command, root: &Path) -> Envelope {
    cli::dispatch(command, root)
}
