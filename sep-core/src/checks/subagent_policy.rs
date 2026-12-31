//! 子代理策略一致性与到期门禁（ADR-0153）。
//!
//! 校验：
//! 1. `rules/06-governance.md` §子代理禁用 为唯一现行正文，含约定标记与要点；
//! 2. 各指针文件（AGENTS、`rules/README.md`、ADR-0034／0136／0138、073 两件、083 spec）
//!    指向 ADR-0153，三份 ADR 文末注记存在；ADR 索引收录 0153；切片契约文件存在；
//! 3. 073 关闭（`tasks.md` 的 Z8 已勾选）时，06 不得仍宣称活跃常设例外，且须写明
//!    “常设例外已失效”；未关闭时相反。
//!
//! 判官只读。

use crate::{Diagnostic, EXIT_OK, EXIT_VIOLATION, Envelope};
use serde_json::json;
use std::fs;
use std::path::Path;

const SOURCE: &str = "rules/06-governance.md";
const CONTRACT: &str = "rules/05/subagent-slice-contract.md";
const ADR_INDEX: &str = "rules/adr/README.md";
const TASKS_073: &str = "specs/073-residual-consolidation/tasks.md";

const POINTERS: [&str; 7] = [
    "AGENTS.md",
    "rules/README.md",
    "rules/adr/0034-主代理单干禁调子代理.md",
    "rules/adr/0136-I组并行只读裁定常设授权.md",
    "rules/adr/0138-083J组只读通读切片常设授权.md",
    "specs/073-residual-consolidation/i-az-sweep.md",
    "specs/073-residual-consolidation/ren-wu-shu-073.md",
];

const SOURCE_NEEDLES: [&str; 6] = [
    "### 子代理禁用",
    "ADR-0153",
    "不设子代理总数与同时运行数的硬上限",
    "子代理派发登记",
    "sep slice verify-az",
    "sep slice verify-xref",
];

const EXPIRED_MARKER: &str = "状态：常设例外已失效";

fn has_expired_status_line(text: &str) -> bool {
    text.lines().any(|line| {
        let t = line.trim();
        let t = t.trim_start_matches(['*', '-', ' ', '#']).trim();
        let t = t.trim_matches('*').trim();
        t.starts_with(EXPIRED_MARKER)
    })
}

fn read_text(root: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(root.join(rel)).map_err(|e| format!("缺或不可读 {rel}：{e}"))
}

fn find_adr_0153(root: &Path) -> Option<String> {
    let dir = root.join("rules/adr");
    let rd = fs::read_dir(dir).ok()?;
    let mut hits: Vec<String> = rd
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("0153-") && n.ends_with(".md"))
        .collect();
    hits.sort();
    hits.into_iter().next()
}

pub fn run(root: &Path) -> Envelope {
    let mut violations: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let source = match read_text(root, SOURCE) {
        Ok(t) => Some(t),
        Err(e) => {
            violations.push(e);
            None
        }
    };

    if let Some(text) = &source {
        for needle in SOURCE_NEEDLES {
            if !text.contains(needle) {
                violations.push(format!("{SOURCE}: 缺少子代理规则要点“{needle}”"));
            }
        }
    }

    if let Some(text) = &source {
        let tasks = read_text(root, TASKS_073).unwrap_or_default();
        let closed = tasks
            .lines()
            .any(|l| l.trim_start().starts_with("- [x] Z8") && l.contains("最终提交"));
        let active_0136 = text.contains("常设例外（ADR-0136");
        let active_0138 = text.contains("常设例外（ADR-0138");
        let expired = has_expired_status_line(text);
        if closed {
            if active_0136 || active_0138 {
                violations.push(format!(
                    "{SOURCE}: 073 已关闭（Z8 已勾选），仍宣称活跃常设例外；须按 ADR-0153 更新例外条并写明“{EXPIRED_MARKER}”"
                ));
            }
            if !expired {
                violations.push(format!("{SOURCE}: 073 已关闭（Z8 已勾选），缺少“{EXPIRED_MARKER}”"));
            }
        } else {
            if !active_0136 || !active_0138 {
                violations.push(format!(
                    "{SOURCE}: 073 存续期须保留 ADR-0136 与 ADR-0138 两处常设例外条"
                ));
            }
            if expired {
                violations.push(format!(
                    "{SOURCE}: 073 尚未关闭（Z8 未勾选），不得宣称“{EXPIRED_MARKER}”"
                ));
            }
        }
    }

    match find_adr_0153(root) {
        Some(name) => {
            let rel = format!("rules/adr/{name}");
            match read_text(root, &rel) {
                Ok(text) => {
                    if !text.contains("accepted") {
                        violations.push(format!("{rel}: 未见 accepted 状态行"));
                    }
                }
                Err(e) => violations.push(e),
            }
            if let Ok(index) = read_text(root, ADR_INDEX) {
                if !index.contains("(0153-") || !index.contains("0153-子代理授权治理") {
                    violations.push(format!("{ADR_INDEX}: 未收录 0153 条目"));
                }
            } else {
                violations.push(format!("{ADR_INDEX}: 缺失或不可读"));
            }
        }
        None => violations.push("rules/adr/ 缺 0153-*.md（ADR-0153）".to_string()),
    }

    for rel in POINTERS {
        match read_text(root, rel) {
            Ok(text) => {
                if !text.contains("ADR-0153") {
                    violations.push(format!("{rel}: 未指向 ADR-0153（规则单一事实源指针）"));
                }
            }
            Err(e) => violations.push(e),
        }
    }
    // 083 spec 是最新加入的指针，纳同一原则。
    match read_text(root, "specs/083-multilingual-xref-archive/spec.md") {
        Ok(text) => {
            if !text.contains("ADR-0153") {
                violations.push("specs/083-multilingual-xref-archive/spec.md: 未指向 ADR-0153".to_string());
            }
        }
        Err(e) => violations.push(e),
    }

    match read_text(root, CONTRACT) {
        Ok(text) => {
            for needle in ["verify-az", "verify-xref", "snapshot", "audit"] {
                if !text.contains(needle) {
                    violations.push(format!("{CONTRACT}: 缺少“{needle}”契约说明"));
                }
            }
        }
        Err(e) => violations.push(e),
    }

    if violations.is_empty() {
        warnings.push("子代理策略一致性与到期检查通过".to_string());
    }

    let exit = if violations.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
    let data = json!({
        "source": SOURCE,
        "contract": CONTRACT,
        "pointers": POINTERS,
        "violations": violations,
        "warnings": warnings,
    });
    let env = Envelope::new("check.subagent-policy", exit).with_data(data);
    if violations.is_empty() {
        env.with_warnings(
            warnings
                .iter()
                .map(|w| Diagnostic::warn("W_SUBAGENT_POLICY", w.clone()))
                .collect(),
        )
    } else {
        env.with_errors(
            violations
                .iter()
                .map(|v| Diagnostic::error("E_SUBAGENT_POLICY", v.clone()))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-subagent-policy-{}-{tag}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(p, text).unwrap();
    }

    fn fixture(tag: &str, closed: bool, expired: bool, active: bool) -> std::path::PathBuf {
        let root = temp_root(tag);
        let source = format!(
            "### 子代理禁用\nADR-0153 不设子代理总数与同时运行数的硬上限 子代理派发登记 sep slice verify-az sep slice verify-xref\n{}{}{}\n",
            if active {
                "常设例外（ADR-0136）\n常设例外（ADR-0138）\n"
            } else {
                ""
            },
            if expired {
                "* **状态：常设例外已失效**\n"
            } else {
                ""
            },
            "ADR-0136 ADR-0138",
        );
        write(&root, SOURCE, &source);
        write(&root, CONTRACT, "verify-az verify-xref snapshot audit");
        write(
            &root,
            "rules/adr/0153-子代理授权治理与切片校验修订.md",
            "# 0153\naccepted | 2026-12-31\n",
        );
        write(
            &root,
            ADR_INDEX,
            "| [0153](0153-子代理授权治理与切片校验修订.md) | x | accepted |",
        );
        for rel in POINTERS {
            write(&root, rel, "ADR-0153");
        }
        write(&root, "specs/083-multilingual-xref-archive/spec.md", "ADR-0153");
        write(
            &root,
            TASKS_073,
            if closed {
                "- [x] Z8 最终提交推送\n"
            } else {
                "- [ ] Z8 最终提交推送\n"
            },
        );
        root
    }

    #[test]
    fn passes_when_active_rules_consistent() {
        let root = fixture("ok", false, false, true);
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn fails_when_source_missing_key_clause() {
        let root = fixture("missing", false, false, true);
        write(&root, SOURCE, "### 子代理禁用\nADR-0153\n");
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn fails_when_closed_but_exceptions_still_active() {
        let root = fixture("closed-active", true, false, true);
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn passes_when_closed_and_exceptions_marked_expired() {
        let root = fixture("closed-expired", true, true, false);
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn fails_when_active_but_marked_expired() {
        let root = fixture("active-expired", false, true, true);
        let env = run(&root);
        assert_eq!(env.exit_code, EXIT_VIOLATION);
        let _ = fs::remove_dir_all(root);
    }
}
