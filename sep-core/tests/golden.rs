//! 黄金回放器集成测试（070-5 T040）。
//!
//! 全部子进程都经 `CARGO_BIN_EXE_sep` 走真实 CLI；回放全量 31 例由
//! `sep golden --all` 在 T060 显式跑（依赖工作区状态，不宜进每次 cargo test）。
#![forbid(unsafe_code)]

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("sep-core 的父目录是仓库根")
        .to_path_buf()
}

fn sep(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sep"))
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("运行 sep 失败")
}

fn envelope(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).expect("stdout 不是合法 JSON")
}

#[test]
fn golden_cases_all_mapped() {
    let output = sep(&["golden", "--check-map", "--json"]);
    assert!(
        output.status.success(),
        "check-map 失败：{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = envelope(&output);
    let data = &value["data"];
    let cases = data["cases"].as_u64().expect("cases 应为数字");
    assert!(cases >= 31, "案例数少于 31：{cases}");
    // 退役案例仍占 `cases`（目录数量），但不进 `active`/`mapped`：
    // 映射完备性的判据是「每个 active 案例都已映射」，不是 mapped == cases。
    let active = data["active"].as_u64().expect("active 应为数字");
    let retired = data["retired"].as_u64().expect("retired 应为数字");
    assert_eq!(active + retired, cases, "active + retired 应等于 cases");
    assert_eq!(data["unmapped"].as_array().map(Vec::len), Some(0));
    assert_eq!(data["mapped"].as_u64(), Some(active));
}

#[test]
fn golden_metas_have_no_python_command() {
    let dir = repo_root().join("tools/golden/cases");
    let mut count = 0u64;
    let mut bad = Vec::new();
    for entry in fs::read_dir(&dir).expect("读案例目录失败") {
        let entry = entry.expect("读目录项失败");
        let meta_path = entry.path().join("meta.json");
        if !meta_path.is_file() {
            continue;
        }
        let raw = fs::read_to_string(&meta_path).expect("读 meta.json 失败");
        let meta: Value = serde_json::from_str(&raw).expect("解析 meta.json 失败");
        count += 1;
        if let Some(argv) = meta.get("command").and_then(Value::as_array)
            && argv
                .first()
                .and_then(Value::as_str)
                .is_some_and(|c| c == "python" || c == "python3")
        {
            bad.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    assert!(count >= 53, "案例数 {count}");
    assert!(bad.is_empty(), "残留 python 命令：{bad:?}");
}

#[test]
fn golden_replays_frozen_entry_parse() {
    let output = sep(&["golden", "fetch_entry_parse", "--json"]);
    assert!(
        output.status.success(),
        "回放失败：{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let value = envelope(&output);
    assert_eq!(value["data"]["passed"].as_u64(), Some(1));
    assert_eq!(value["data"]["failed"].as_u64(), Some(0));
}

#[test]
fn golden_unmapped_case_fails_explicitly() {
    let root = std::env::temp_dir().join(format!("sep-golden-{}", std::process::id()));
    let case = root.join("tools/golden/cases/unmapped");
    fs::create_dir_all(&case).expect("建临时案例目录失败");
    fs::write(case.join("meta.json"), "{\"name\": \"unmapped\"}").expect("写 meta.json 失败");
    fs::write(case.join("expected.json"), "{\"exit_code\": 0}").expect("写 expected.json 失败");
    let root_arg = root.to_string_lossy().into_owned();

    let check = sep(&["golden", "--check-map", "--json", "--root", &root_arg]);
    assert!(!check.status.success(), "未映射案例应使 check-map 失败");
    let value = envelope(&check);
    assert_eq!(value["data"]["unmapped"].as_array().map(Vec::len), Some(1));

    let replay = sep(&["golden", "unmapped", "--json", "--root", &root_arg]);
    assert!(!replay.status.success(), "未映射案例应回放失败");
    let value = envelope(&replay);
    assert_eq!(value["data"]["failed"].as_u64(), Some(1));
    assert_eq!(value["data"]["results"][0]["mapped"], Value::Bool(false));

    fs::remove_dir_all(&root).expect("清理临时目录失败");
}

#[test]
fn golden_without_target_is_usage_error() {
    let output = sep(&["golden", "--json"]);
    assert_eq!(output.status.code(), Some(2));
    let value = envelope(&output);
    assert_eq!(value["ok"], Value::Bool(false));
}
