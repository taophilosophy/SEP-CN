use std::process::Command;

#[test]
fn json_selftest_is_green_and_has_contract_keys() {
    let exe = env!("CARGO_BIN_EXE_sep");
    let output = Command::new(exe)
        .args(["--json", "selftest"])
        .output()
        .expect("运行 sep 失败");
    assert!(output.status.success(), "退出码非 0：{output:?}");
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("stdout 非 JSON");
    assert_eq!(value["tool"], "sep");
    assert_eq!(value["exit_code"], 0);
    assert_eq!(value["ok"], true);
    assert_eq!(value["data"]["tokio"], 42);
    assert_eq!(value["data"]["rayon"], 55);
    assert_eq!(value["warnings"][0]["level"], "warn");
}

#[test]
fn unmigrated_command_is_exit_3() {
    let exe = env!("CARGO_BIN_EXE_sep");
    let output = Command::new(exe)
        .args(["--json", "check", "junk"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(3));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["exit_code"], 3);
    assert_eq!(value["ok"], false);
    assert_eq!(value["errors"][0]["code"], "E_NOT_MIGRATED");
}
