//! TBX 恢复工具（069 T089／FR-31）：repair＝git 恢复＋重校验；rebuild＝TBX→MD 全量重建。
//! 两者均支持 `--dry-run`（只报告，不写）。

use std::path::Path;
use std::process::Command;

use serde_json::json;

use crate::{Diagnostic, Envelope, EXIT_DATA_ERROR, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION};

use super::extract;
use super::render;

fn kind_file(kind_name: &str) -> Result<&'static str, Envelope> {
    match kind_name {
        "terms" => Ok("terms.tbx"),
        "persons" => Ok("persons.tbx"),
        "quotations" => Ok("quotations.tbx"),
        other => Err(Envelope::new("termbase repair", EXIT_INPUT_MISSING).with_errors(vec![
            Diagnostic::error(
                "E_KIND",
                format!("--kind 只接受 terms／persons／quotations，收到 {other}"),
            ),
        ])),
    }
}

pub fn repair(root: &Path, kind_name: &str, dry_run: bool) -> Envelope {
    let file = match kind_file(kind_name) {
        Ok(f) => f,
        Err(e) => return e,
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
            return Envelope::new("termbase repair", EXIT_DATA_ERROR).with_errors(vec![
                Diagnostic::error("E_GIT", format!("git checkout 失败：{msg}")),
            ]);
        }
        Err(e) => {
            return Envelope::new("termbase repair", EXIT_DATA_ERROR).with_errors(vec![
                Diagnostic::error("E_GIT", format!("无法执行 git：{e}")),
            ]);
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
        env = env.with_errors(vec![Diagnostic::error(
            "E_TBX_INVALID",
            "git 恢复后 check 仍失败",
        )]);
    }
    env
}

pub fn rebuild(root: &Path, kind_name: &str, dry_run: bool) -> Envelope {
    let file = match kind_file(kind_name) {
        Ok(f) => f,
        Err(e) => return e,
    };
    let rel = format!("baseline/termbase/{file}");
    let path = root.join(&rel);
    if !path.is_file() {
        return Envelope::new("termbase rebuild", EXIT_INPUT_MISSING).with_errors(vec![
            Diagnostic::error("E_INPUT_MISSING", format!("缺 {}", path.display())),
        ]);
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
