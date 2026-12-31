//! `rust-live` 门禁：指定三支**快速真库测试**（2026-12-30 用户裁定）。
//!
//! 背景：`sep check --all` 此前不含任何 `cargo test`，导致「本地 31/31 全绿」与
//! 「CI Rust 内核红」长期可同时成立（P0-1 的 fmt 漏跑即此结构缺口的实例）。完整
//! 套件（1,600+ 项 lib 测试）跑起来约 120 秒，放进门禁会让本地迭代过慢；故只挑
//! **直接读真库、最易被数据变动打红**的三支：
//!
//!   · `d7_closure`          — D1／D3／D5／D6 四本账与 `relations --all` 的闭环；
//!   · `p02_collision_parity` — 撞形留痕两源（basis ↔ 判例表）一致；
//!   · `term_collision_notes` — 登记册撞形句式与受控理由集。
//!
//! 三支合计实测约 20–30 秒。完整套件仍由 CI 的「Rust 内核」腿跑（`cargo test --locked`）。
//!
//! 实现：`cargo test --locked --test <name>`，任一非零即本门禁红；输出尾部作为诊断附上。
//! **不接入 `sep check --all` 与 CI 门禁矩阵**（矩阵作业只下载 `sep` 二进制，不装 Rust
//! 工具链；接入会与 `rules/06-governance.md` 的 `--all` 纯只读约定冲突）。作为独立子命令
//! `sep check rust-live` 供本地按需运行；无 cargo 时显式返回 `E_INPUT`（exit 3），不静默跳过。

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::json;
use std::path::Path;
use std::process::Command;

/// 快速真库测试集（顺序稳定；新增须同时更新本表与 `all.rs` 的 `gates()` 描述）。
const SUITES: [&str; 3] = ["d7_closure", "p02_collision_parity", "term_collision_notes"];

pub fn run(root: &Path) -> Envelope {
    let core = root.join("sep-core");
    if !core.join("Cargo.toml").is_file() {
        return Envelope::new("check.rust-live", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
            "rust-live",
            format!("缺 {}/Cargo.toml", core.display()),
        )]);
    }
    let mut passed = Vec::new();
    let mut failed: Vec<(String, String)> = Vec::new();
    for suite in SUITES {
        let out = Command::new("cargo")
            .current_dir(&core)
            .args(["test", "--locked", "--test", suite, "--", "--test-threads=1"])
            .output();
        match out {
            Ok(o) if o.status.success() => passed.push(suite.to_string()),
            Ok(o) => {
                // 失败诊断：取 stderr 尾部（cargo 把 panic 写 stderr），截 400 行防爆量。
                let err = String::from_utf8_lossy(&o.stderr);
                let tail: Vec<&str> = err
                    .lines()
                    .rev()
                    .take(400)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                failed.push((suite.to_string(), tail.join("\n")));
            }
            Err(e) => {
                return Envelope::new("check.rust-live", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                    "rust-live",
                    format!("无法执行 cargo（{e}）：本门禁需要 Rust 工具链"),
                )]);
            }
        }
    }

    let mut errors: Vec<Diagnostic> = Vec::new();
    for (suite, tail) in &failed {
        errors.push(Diagnostic::error(
            "E_RUST_LIVE_FAILED",
            format!("真库测试 `{suite}` 失败；stderr 尾部：\n{tail}"),
        ));
    }
    let code = if errors.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("check.rust-live", code)
        .with_errors(errors)
        .with_data(json!({
            "suites": SUITES,
            "passed": passed,
            "failed": failed.iter().map(|(s, _)| s).collect::<Vec<_>>(),
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_list_is_non_empty_and_unique() {
        assert!(!SUITES.is_empty(), "快速真库测试集不得为空");
        let unique: std::collections::BTreeSet<&&str> = SUITES.iter().collect();
        assert_eq!(unique.len(), SUITES.len(), "测试集有重复项");
    }

    #[test]
    fn missing_cargo_manifest_is_hard_error() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("sep-rustlive-{}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("建临时根");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_DATA_ERROR, "{env:?}");
    }
}
