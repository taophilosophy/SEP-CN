//! TBX 恢复工具（069 T089／FR-31）：repair＝git 恢复＋重校验；rebuild＝TBX→MD 全量重建。
//! 两者均支持 `--dry-run`（只报告，不写）。

use std::path::Path;
use std::process::Command;

use serde_json::json;

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};

use super::extract;
use super::render;

fn kind_file(kind_name: &str) -> Option<&'static str> {
    match kind_name {
        "terms" => Some("terms.tbx"),
        "persons" => Some("persons.tbx"),
        "quotations" => Some("quotations.tbx"),
        _ => None,
    }
}

fn kind_error(kind_name: &str) -> Envelope {
    Envelope::new("termbase repair", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
        "E_KIND",
        format!("--kind 只接受 terms／persons／quotations，收到 {kind_name}"),
    )])
}

pub fn repair(root: &Path, kind_name: &str, dry_run: bool) -> Envelope {
    let Some(file) = kind_file(kind_name) else {
        return kind_error(kind_name);
    };
    let rel = format!("baseline/termbase/{file}");
    let path = root.join(&rel);

    if dry_run {
        let check = extract::run_check(root, kind_name, false);
        return Envelope::new("termbase repair", EXIT_OK).with_data(json!({
            "action": "repair",
            "file": rel,
            "dry_run": true,
            "present": path.is_file(),
            "would": format!("git checkout HEAD -- {rel}"),
            "current_check_ok": check.exit_code == EXIT_OK,
        }));
    }

    let out = Command::new("git")
        .arg("checkout")
        .arg("HEAD")
        .arg("--")
        .arg(&rel)
        .current_dir(root)
        .output();
    let git_ok = match out {
        Ok(o) if o.status.success() => true,
        Ok(o) => {
            let msg = String::from_utf8_lossy(&o.stderr).trim().to_string();
            return Envelope::new("termbase repair", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_GIT", format!("git checkout 失败：{msg}"))]);
        }
        Err(e) => {
            return Envelope::new("termbase repair", EXIT_DATA_ERROR)
                .with_errors(vec![Diagnostic::error("E_GIT", format!("无法执行 git：{e}"))]);
        }
    };

    let check = extract::run_check(root, kind_name, false);
    let check_ok = check.exit_code == EXIT_OK;
    let exit = if check_ok { EXIT_OK } else { EXIT_VIOLATION };
    let mut env = Envelope::new("termbase repair", exit).with_data(json!({
        "action": "repair",
        "file": rel,
        "dry_run": false,
        "git_ok": git_ok,
        "check_ok": check_ok,
        "check": check.data,
    }));
    if !check_ok {
        env = env.with_errors(vec![Diagnostic::error("E_TBX_INVALID", "git 恢复后 check 仍失败")]);
    }
    env
}

pub fn rebuild(root: &Path, kind_name: &str, dry_run: bool) -> Envelope {
    let Some(file) = kind_file(kind_name) else {
        return kind_error(kind_name);
    };
    let rel = format!("baseline/termbase/{file}");
    let path = root.join(&rel);
    if !path.is_file() {
        return Envelope::new("termbase rebuild", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_INPUT_MISSING",
            format!("缺 {}", path.display()),
        )]);
    }
    if dry_run {
        return Envelope::new("termbase rebuild", EXIT_OK).with_data(json!({
            "action": "rebuild",
            "file": rel,
            "dry_run": true,
            "would": "render TBX -> zh/{shu-yu|ren-ming}-biao.md（--check 可先验）",
        }));
    }
    let rendered = render::run(root, kind_name, false);
    if rendered.exit_code != EXIT_OK {
        return rendered;
    }
    Envelope::new("termbase rebuild", EXIT_OK).with_data(json!({
        "action": "rebuild",
        "file": rel,
        "dry_run": false,
        "rendered": rendered.data,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn unique(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sep-tbrep-{}-{tag}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn repair_rejects_unknown_kind() {
        let root = unique("kind");
        let env = repair(&root, "foo", true);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        assert_eq!(env.errors[0].code, "E_KIND");
        let env2 = rebuild(&root, "foo", true);
        assert_eq!(env2.exit_code, EXIT_INPUT_MISSING);
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn repair_dry_run_reports_would_without_writing() {
        let root = unique("dry");
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        let env = repair(&root, "terms", true);
        assert_eq!(env.exit_code, EXIT_OK);
        assert_eq!(env.data["action"], "repair");
        assert_eq!(env.data["dry_run"], true);
        assert_eq!(env.data["present"], false);
        assert!(
            env.data["would"]
                .as_str()
                .expect("would")
                .contains("git checkout HEAD -- baseline/termbase/terms.tbx")
        );
        assert_eq!(env.data["current_check_ok"], false);
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn rebuild_reports_missing_tbx_and_dry_run() {
        let root = unique("rebuild");
        let env = rebuild(&root, "persons", true);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING);
        fs::create_dir_all(root.join("baseline/termbase")).expect("dir");
        fs::write(root.join("baseline/termbase/persons.tbx"), "x").expect("write");
        let env2 = rebuild(&root, "persons", true);
        assert_eq!(env2.exit_code, EXIT_OK);
        assert_eq!(env2.data["action"], "rebuild");
        assert_eq!(env2.data["dry_run"], true);
        assert!(env2.data["would"].as_str().expect("would").contains("render TBX"));
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
