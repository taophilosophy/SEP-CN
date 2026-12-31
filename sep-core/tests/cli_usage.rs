//! CLI 非法参数与 `--json` envelope 契约回归（089 SEP-038）。
#![forbid(unsafe_code)]

use std::process::Command;

fn sep() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sep"))
}

#[test]
fn invalid_flag_with_json_prints_envelope_and_exit_2() {
    let out = sep()
        .args(["--root", ".", "check", "--nonexistent-flag", "--json"])
        .output()
        .expect("运行 sep 失败");
    assert_eq!(out.status.code(), Some(2), "用法错误退出码应为 2");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("stdout 必须是可解析 JSON envelope");
    assert_eq!(v["tool"], "sep");
    assert_eq!(v["ok"], false);
    assert_eq!(v["exit_code"], 2);
    assert_eq!(v["errors"][0]["code"], "E_USAGE");
}

#[test]
fn invalid_flag_without_json_still_exit_2() {
    let out = sep()
        .args(["--root", ".", "check", "--nonexistent-flag"])
        .output()
        .expect("运行 sep 失败");
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "非 JSON 模式 stdout 为空");
}

#[test]
fn help_and_version_exit_zero() {
    let help = sep().arg("--help").output().expect("运行 sep --help 失败");
    assert_eq!(help.status.code(), Some(0));
    let version = sep().arg("--version").output().expect("运行 sep --version 失败");
    assert_eq!(version.status.code(), Some(0));
}
