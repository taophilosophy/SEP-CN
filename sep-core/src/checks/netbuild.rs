//! 周净构连续绿周机检（089 SEP-004／R5.3／ADR-0147 §3）。
//!
//! 判据：R5.3 要求“每周一次净构复验……连续 4 周无‘缓存假绿’才可宣称稳定”。
//! 本模块只负责机器判定历史运行记录并给出可复算结论，不凭人工记忆宣称稳定：
//! - 仅统计 `main` 分支、`status=completed`、`event ∈ {schedule, workflow_dispatch}` 的 run；
//! - 按 UTC 周一（epoch day 锚点）分周；每周取该周**最新一次**完成的 run（按 `(时间戳, run id)` 最大者），
//!   防止“早些跑绿、后来重跑变红”仍被算作绿周；
//! - `consecutive_green_weeks` 为截至最近一个有完成 run 的周、逐周连续（相邻周起始日差恰 7 天）
//!   的最新 run 成功周数；缺周即断 streak，不跨缺口累计；
//! - `status`：
//!   * `no-runs`：尚无完成 run（`stable_4w=false`）；报告模式 exit 0 并告警，`--strict` exit 1；
//!   * `failing`：最近活跃周的最新 run 未成功；两种模式均 exit 1；
//!   * `stale`：存在历史 run，但最近一次完成时间距 `now` 超过 8 天（周节奏中断）；两种模式均 exit 1；
//!   * `accumulating`：连续绿周 `0 < n < weeks_required`（仍在累积期）；报告模式 exit 0 并告警，`--strict` exit 1；
//!   * `stable`：`consecutive_green_weeks >= weeks_required`；两种模式均 exit 0，`stable_4w=true`。

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

use crate::{Diagnostic, EXIT_DATA_ERROR, EXIT_OK, EXIT_VIOLATION, Envelope};

const DEFAULT_REPO: &str = "taophilosophy/SEP-CN";
const WORKFLOW_FILE: &str = "netbuild-weekly.yml";
const STALE_AFTER_SECS: i64 = 8 * 86_400;
const MAX_BODY_BYTES: u64 = 8 * 1024 * 1024;

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

/// ISO 周一锚点日（1970-01-01 为周四，加 3 后按 7 取模即周一=0）。
fn monday_day_number(days: i64) -> i64 {
    days - (days + 3).rem_euclid(7)
}

fn parse_iso8601_unix(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') || b.get(10) != Some(&b'T') {
        return None;
    }
    let num = |a: usize, z: usize| -> Option<i64> { std::str::from_utf8(b.get(a..z)?).ok()?.parse().ok() };
    let (y, m, d) = (num(0, 4)?, num(5, 7)? as u32, num(8, 10)? as u32);
    let (hh, mm, ss) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || hh > 23 || mm > 59 || ss > 60 {
        return None;
    }
    Some(days_from_civil(y, m, d) * 86_400 + hh * 3_600 + mm * 60 + ss)
}

fn iso_date_of_day(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn run_ts(r: &Value) -> Option<i64> {
    r.get("run_started_at")
        .or_else(|| r.get("created_at"))
        .and_then(Value::as_str)
        .and_then(parse_iso8601_unix)
}

/// 校验并取出 `workflow_runs` 数组；支持 GitHub API 对象形态或直接数组（夹具形态）。
/// 对象缺 `workflow_runs` 数组即报错，绝不把畸形响应当成“0 次运行”。
pub(crate) fn extract_runs(doc: &Value) -> Result<Vec<Value>, String> {
    if let Some(arr) = doc.as_array() {
        return Ok(arr.clone());
    }
    if let Some(obj) = doc.as_object() {
        return match obj.get("workflow_runs").and_then(Value::as_array) {
            Some(arr) => Ok(arr.clone()),
            None => Err("API／夹具 JSON 对象缺少 workflow_runs 数组（拒绝按 0 次运行处理）".to_string()),
        };
    }
    Err("运行记录根节点须为对象或数组".to_string())
}

pub(crate) fn evaluate(runs: &[Value], now_unix: i64, weeks_required: u32, strict: bool) -> Value {
    let mut filtered: Vec<(i64, i64, i64, &Value)> = Vec::new();
    let mut skipped = 0usize;
    for r in runs {
        let branch_ok = r.get("head_branch").and_then(Value::as_str) == Some("main");
        let completed = r.get("status").and_then(Value::as_str) == Some("completed");
        let event = r.get("event").and_then(Value::as_str).unwrap_or("");
        let event_ok = event == "schedule" || event == "workflow_dispatch";
        let ts = run_ts(r);
        if !(branch_ok && completed && event_ok) || ts.is_none() {
            skipped += 1;
            continue;
        }
        let ts = ts.unwrap_or(0);
        let id = r.get("id").and_then(Value::as_i64).unwrap_or(0);
        filtered.push((monday_day_number(ts.div_euclid(86_400)), ts, id, r));
    }
    // 按 (周起始日, 时间戳, run id) 升序；每周组最后一条即该周最新完成的 run。
    filtered.sort_by_key(|(w, ts, id, _)| (*w, *ts, *id));
    let mut latest_by_week: Vec<(i64, &Value)> = Vec::new();
    for (w, _, _, r) in &filtered {
        match latest_by_week.last_mut() {
            Some(last) if last.0 == *w => last.1 = r,
            _ => latest_by_week.push((*w, r)),
        }
    }

    // 从最近一周往回累计：必须绿且周起始日连续（差 7 天），一旦中断立即停止。
    let mut streak = 0u32;
    let mut expected_prev: Option<i64> = None;
    let mut counted: BTreeMap<i64, bool> = BTreeMap::new();
    for (w, r) in latest_by_week.iter().rev() {
        let ok = r.get("conclusion").and_then(Value::as_str) == Some("success");
        let contiguous = expected_prev.is_none_or(|pw| pw - *w == 7);
        let hit = ok && contiguous;
        counted.insert(*w, hit);
        if hit {
            streak += 1;
            expected_prev = Some(*w);
        } else {
            break;
        }
    }

    let detail: Vec<Value> = latest_by_week
        .iter()
        .enumerate()
        .rev()
        .map(|(i, (w, r))| {
            let ok = r.get("conclusion").and_then(Value::as_str) == Some("success");
            let contiguous = if i + 1 < latest_by_week.len() {
                latest_by_week[i + 1].0 - *w == 7
            } else {
                true
            };
            json!({
                "week_start": iso_date_of_day(*w),
                "latest_run_id": r.get("id").cloned().unwrap_or(Value::Null),
                "latest_conclusion": r.get("conclusion").cloned().unwrap_or(Value::Null),
                "latest_html_url": r.get("html_url").cloned().unwrap_or(Value::Null),
                "latest_started_at": r.get("run_started_at").or_else(|| r.get("created_at")).cloned().unwrap_or(Value::Null),
                "green": ok,
                "contiguous_with_next_newer_week": contiguous,
                "counted_in_streak": counted.get(w).copied().unwrap_or(false),
            })
        })
        .collect();

    let (status, latest_ts, latest_run, stable_4w) = if let Some((_, r)) = latest_by_week.last() {
        let ok = r.get("conclusion").and_then(Value::as_str) == Some("success");
        let ts = run_ts(r).unwrap_or(0);
        let stable = weeks_required > 0 && streak >= weeks_required;
        let st = if !ok {
            "failing"
        } else if now_unix - ts > STALE_AFTER_SECS {
            "stale"
        } else if stable {
            "stable"
        } else {
            "accumulating"
        };
        (st, Some(ts), Some(*r), stable)
    } else {
        ("no-runs", None, None, false)
    };

    let report = json!({
        "schema": "sep-cn-netbuild-stability/1",
        "workflow": WORKFLOW_FILE,
        "status": status,
        "stable_4w": stable_4w,
        "weeks_required": weeks_required,
        "consecutive_green_weeks": streak,
        "latest_week_start": latest_by_week.last().map(|(w, _)| iso_date_of_day(*w)),
        "latest_run_id": latest_run.and_then(|r| r.get("id").cloned()),
        "latest_html_url": latest_run.and_then(|r| r.get("html_url").cloned()),
        "latest_conclusion": latest_run.and_then(|r| r.get("conclusion").cloned()),
        "latest_completed_unix": latest_ts,
        "weeks_detail": detail,
        "skipped_runs": skipped,
        "now_unix": now_unix,
    });
    apply_verdict(report, strict)
}

fn apply_verdict(mut report: Value, strict: bool) -> Value {
    let status = report
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("no-runs")
        .to_string();
    let (exit, code, msg) = match status.as_str() {
        "stable" => (EXIT_OK, None, "连续绿周已达要求，可宣称缓存治理稳定".to_string()),
        "accumulating" if !strict => (
            EXIT_OK,
            Some("W_NETBUILD_ACCUMULATING"),
            "连续绿周尚未达到要求周数，处于累积期（报告模式不阻断；认证用 --strict）".to_string(),
        ),
        "accumulating" => (
            EXIT_VIOLATION,
            Some("E_NETBUILD_WEEKS_INSUFFICIENT"),
            "连续绿周不足要求周数（--strict 认证未通过）".to_string(),
        ),
        "no-runs" if !strict => (
            EXIT_OK,
            Some("W_NETBUILD_NO_RUNS"),
            "尚无已完成的周净构运行记录（报告模式不阻断）".to_string(),
        ),
        "no-runs" => (
            EXIT_VIOLATION,
            Some("E_NETBUILD_NO_RUNS"),
            "尚无已完成的周净构运行记录，不能宣称稳定".to_string(),
        ),
        "stale" => (
            EXIT_VIOLATION,
            Some("E_NETBUILD_STALE"),
            "距最近一次完成的周净构已超过 8 天，周复验节奏中断".to_string(),
        ),
        _ => (
            EXIT_VIOLATION,
            Some("E_NETBUILD_FAILING"),
            "最近一周最新一次净构 run 未成功（重跑变红不作绿周）".to_string(),
        ),
    };
    if let Some(obj) = report.as_object_mut() {
        obj.insert("exit_code".into(), json!(exit));
        obj.insert("strict".into(), json!(strict));
        obj.insert(
            "diagnostic".into(),
            match code {
                Some(c) => json!({"code": c, "message": msg}),
                None => Value::Null,
            },
        );
    }
    report
}

fn now_system_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn valid_repo_name(repo: &str) -> bool {
    let parts: Vec<&str> = repo.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return false;
    }
    parts.iter().all(|p| {
        !p.contains("..")
            && p.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    })
}

fn fetch_github_runs(repo: &str) -> Result<Value, (i32, &'static str, String)> {
    if !valid_repo_name(repo) {
        return Err((
            crate::EXIT_INPUT_MISSING,
            "E_INPUT",
            format!("非法仓库名（须 owner/repo）：{repo}"),
        ));
    }
    let url = format!(
        "https://api.github.com/repos/{repo}/actions/workflows/{WORKFLOW_FILE}/runs?branch=main&status=completed&per_page=100"
    );
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_global(Some(std::time::Duration::from_secs(45)))
        .build()
        .new_agent();
    let mut req = agent
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "SEP-CN-netbuild-check");
    for key in ["GITHUB_TOKEN", "GH_TOKEN"] {
        if let Ok(tok) = std::env::var(key)
            && !tok.trim().is_empty()
        {
            req = req.header("Authorization", &format!("Bearer {tok}"));
            break;
        }
    }
    let mut resp = req.call().map_err(|e| {
        (
            EXIT_DATA_ERROR,
            "E_NETBUILD_NET",
            format!("请求 GitHub Actions runs API 失败：{e}"),
        )
    })?;
    let status = resp.status().as_u16();
    let body = resp
        .body_mut()
        .with_config()
        .limit(MAX_BODY_BYTES)
        .read_to_vec()
        .map_err(|e| (EXIT_DATA_ERROR, "E_READ", format!("读取 GitHub API 响应体失败：{e}")))?;
    if !(200..300).contains(&status) {
        return Err((
            EXIT_DATA_ERROR,
            "E_NETBUILD_API",
            format!("GitHub Actions runs API 返回 HTTP {status}（需 actions: read 权限或有效令牌）"),
        ));
    }
    let v: Value = serde_json::from_slice(&body)
        .map_err(|e| (EXIT_DATA_ERROR, "E_PARSE", format!("GitHub API 响应非合法 JSON：{e}")))?;
    Ok(v)
}

/// CLI 入口：`sep check netbuild [--weeks N] [--strict] [--runs-file <路径>] [--repo owner/repo]`。
pub fn run(weeks: u32, strict: bool, runs_file: Option<&Path>, repo: Option<&str>, now_unix: Option<i64>) -> Envelope {
    if weeks == 0 {
        return Envelope::new("check.netbuild", crate::EXIT_INPUT_MISSING)
            .with_errors(vec![Diagnostic::error("E_INPUT", "--weeks 必须为正整数（默认 4）")]);
    }
    let doc = match runs_file {
        Some(p) => {
            let text = match std::fs::read_to_string(p) {
                Ok(t) => t,
                Err(e) => {
                    return Envelope::new("check.netbuild", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                        "E_READ",
                        format!("读取 --runs-file 失败 {}：{e}", p.display()),
                    )]);
                }
            };
            match serde_json::from_str::<Value>(&text) {
                Ok(v) => v,
                Err(e) => {
                    return Envelope::new("check.netbuild", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error(
                        "E_PARSE",
                        format!("--runs-file 非法 JSON：{e}"),
                    )]);
                }
            }
        }
        None => match fetch_github_runs(repo.unwrap_or(DEFAULT_REPO)) {
            Ok(v) => v,
            Err((code, dcode, msg)) => {
                return Envelope::new("check.netbuild", code).with_errors(vec![Diagnostic::error(dcode, msg)]);
            }
        },
    };
    let runs = match extract_runs(&doc) {
        Ok(r) => r,
        Err(e) => {
            return Envelope::new("check.netbuild", EXIT_DATA_ERROR).with_errors(vec![Diagnostic::error("E_PARSE", e)]);
        }
    };
    let now = now_unix.unwrap_or_else(now_system_unix);
    let report = evaluate(&runs, now, weeks, strict);
    let exit = report.get("exit_code").and_then(Value::as_i64).unwrap_or(3) as i32;
    let mut env = Envelope::new("check.netbuild", exit).with_data(report.clone());
    if let Some(d) = report.get("diagnostic").filter(|d| !d.is_null()) {
        let dcode = d.get("code").and_then(Value::as_str).unwrap_or("E_NETBUILD");
        let msg = d.get("message").and_then(Value::as_str).unwrap_or("周净构检查未通过");
        if exit == EXIT_OK {
            env = env.with_warnings(vec![Diagnostic::warn(dcode, msg)]);
        } else {
            env = env.with_errors(vec![Diagnostic::error(dcode, msg)]);
        }
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2027-01-04 是周一。
    fn monday_ts(week_offset_from_2027_01_04: i64, hour: i64) -> i64 {
        let base_day = days_from_civil(2027, 1, 4);
        (base_day + week_offset_from_2027_01_04 * 7) * 86_400 + hour * 3_600
    }

    fn mk_run(id: i64, ts: i64, conclusion: &str, event: &str, branch: &str, status: &str) -> Value {
        let (y, m, d) = civil_from_days(ts.div_euclid(86_400));
        let sec_of_day = ts.rem_euclid(86_400);
        let (hh, mm, ss) = (sec_of_day / 3600, (sec_of_day % 3600) / 60, sec_of_day % 60);
        let iso = format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z");
        json!({
            "id": id,
            "html_url": format!("https://github.com/taophilosophy/SEP-CN/actions/runs/{id}"),
            "event": event,
            "status": status,
            "conclusion": conclusion,
            "head_branch": branch,
            "created_at": iso,
            "run_started_at": iso,
        })
    }

    fn wrap(runs: Vec<Value>) -> Value {
        json!({"total_count": runs.len(), "workflow_runs": runs})
    }

    #[test]
    fn civil_and_iso_parsing_roundtrip() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        let d = days_from_civil(2027, 1, 4);
        assert_eq!(monday_day_number(d), d, "2027-01-04 应为周一");
        assert_eq!(iso_date_of_day(d), "2027-01-04");
        assert_eq!(parse_iso8601_unix("2027-01-04T03:00:00Z"), Some(monday_ts(0, 3)));
        assert_eq!(parse_iso8601_unix("bad"), None);
    }

    #[test]
    fn four_green_weeks_stable_and_strict_pass() {
        let runs = vec![
            mk_run(1, monday_ts(-3, 4), "success", "schedule", "main", "completed"),
            mk_run(2, monday_ts(-2, 4), "success", "schedule", "main", "completed"),
            mk_run(3, monday_ts(-1, 4), "success", "schedule", "main", "completed"),
            mk_run(4, monday_ts(0, 4), "success", "workflow_dispatch", "main", "completed"),
        ];
        let now = monday_ts(0, 5);
        let rep = evaluate(&runs, now, 4, true);
        assert_eq!(rep["status"], "stable");
        assert_eq!(rep["stable_4w"], true);
        assert_eq!(rep["consecutive_green_weeks"], 4);
        assert_eq!(rep["exit_code"], EXIT_OK);
        assert!(rep["diagnostic"].is_null());
    }

    #[test]
    fn two_green_weeks_accumulating_and_strict_fails() {
        let runs = vec![
            mk_run(1, monday_ts(-1, 4), "success", "schedule", "main", "completed"),
            mk_run(2, monday_ts(0, 4), "success", "schedule", "main", "completed"),
        ];
        let now = monday_ts(0, 5);
        let rep = evaluate(&runs, now, 4, false);
        assert_eq!(rep["status"], "accumulating");
        assert_eq!(rep["stable_4w"], false);
        assert_eq!(rep["consecutive_green_weeks"], 2);
        assert_eq!(rep["exit_code"], EXIT_OK, "累积期报告模式不阻断");
        assert_eq!(evaluate(&runs, now, 4, true)["exit_code"], EXIT_VIOLATION);
    }

    #[test]
    fn later_failure_in_same_week_breaks_streak_and_cannot_cherry_pick() {
        let runs = vec![
            mk_run(10, monday_ts(-2, 4), "success", "schedule", "main", "completed"),
            mk_run(30, monday_ts(0, 4), "success", "schedule", "main", "completed"),
            mk_run(31, monday_ts(0, 6), "failure", "schedule", "main", "completed"),
        ];
        let now = monday_ts(0, 7);
        let rep = evaluate(&runs, now, 4, false);
        assert_eq!(rep["status"], "failing");
        assert_eq!(rep["consecutive_green_weeks"], 0);
        assert_eq!(rep["exit_code"], EXIT_VIOLATION);
        let runs2 = vec![
            mk_run(50, monday_ts(0, 4), "success", "schedule", "main", "completed"),
            mk_run(40, monday_ts(0, 6), "failure", "workflow_dispatch", "main", "completed"),
        ];
        assert_eq!(evaluate(&runs2, now, 4, false)["status"], "failing");
    }

    #[test]
    fn gap_week_resets_streak_to_recent_contiguous_run() {
        let runs = vec![
            mk_run(1, monday_ts(-4, 4), "success", "schedule", "main", "completed"),
            mk_run(2, monday_ts(-3, 4), "success", "schedule", "main", "completed"),
            mk_run(4, monday_ts(-1, 4), "success", "schedule", "main", "completed"),
            mk_run(5, monday_ts(0, 4), "success", "schedule", "main", "completed"),
        ];
        let rep = evaluate(&runs, monday_ts(0, 5), 4, false);
        assert_eq!(rep["consecutive_green_weeks"], 2, "缺一周不得把更早绿周跨缺口累计");
        assert_eq!(rep["status"], "accumulating");
    }

    #[test]
    fn non_main_pr_and_in_progress_runs_are_ignored() {
        let runs = vec![
            mk_run(1, monday_ts(0, 4), "success", "schedule", "main", "completed"),
            mk_run(2, monday_ts(0, 4), "failure", "pull_request", "main", "completed"),
            mk_run(3, monday_ts(0, 4), "failure", "schedule", "feature", "completed"),
            mk_run(4, monday_ts(0, 4), "failure", "schedule", "main", "in_progress"),
        ];
        let rep = evaluate(&runs, monday_ts(0, 5), 4, false);
        assert_eq!(rep["consecutive_green_weeks"], 1);
        assert_eq!(rep["status"], "accumulating");
        assert_eq!(rep["skipped_runs"], 3);
    }

    #[test]
    fn stale_run_and_no_runs_modes() {
        let runs = vec![mk_run(1, monday_ts(-4, 4), "success", "schedule", "main", "completed")];
        let rep = evaluate(&runs, monday_ts(0, 5), 4, false);
        assert_eq!(rep["status"], "stale", "超过 8 天无完成 run 判节奏中断");
        assert_eq!(rep["exit_code"], EXIT_VIOLATION);
        let empty = evaluate(&[], monday_ts(0, 5), 4, false);
        assert_eq!(empty["status"], "no-runs");
        assert_eq!(empty["exit_code"], EXIT_OK);
        assert_eq!(evaluate(&[], monday_ts(0, 5), 4, true)["exit_code"], EXIT_VIOLATION);
    }

    #[test]
    fn extract_runs_rejects_missing_workflow_runs_key() {
        assert!(extract_runs(&json!({"total_count": 3})).is_err());
        assert!(extract_runs(&json!(42)).is_err());
        assert!(extract_runs(&wrap(Vec::new())).is_ok());
        assert!(extract_runs(&json!([])).is_ok());
    }

    #[test]
    fn run_with_runs_file_and_error_envelopes() {
        let dir = std::env::temp_dir().join(format!(
            "sep-netbuild-test-{}-{}",
            std::process::id(),
            now_system_unix()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("runs.json");
        let runs = vec![
            mk_run(1, monday_ts(-3, 4), "success", "schedule", "main", "completed"),
            mk_run(2, monday_ts(-2, 4), "success", "schedule", "main", "completed"),
            mk_run(3, monday_ts(-1, 4), "success", "schedule", "main", "completed"),
            mk_run(4, monday_ts(0, 4), "success", "schedule", "main", "completed"),
        ];
        std::fs::write(&p, serde_json::to_string(&wrap(runs)).unwrap()).unwrap();
        let env = run(4, true, Some(&p), None, Some(monday_ts(0, 5)));
        assert_eq!(env.exit_code, EXIT_OK, "{:?}", env.errors);
        assert_eq!(env.data["stable_4w"], true);

        std::fs::write(&p, "{\"no_runs\": 1}").unwrap();
        let bad = run(4, false, Some(&p), None, Some(monday_ts(0, 5)));
        assert_eq!(bad.exit_code, EXIT_DATA_ERROR);
        assert!(bad.errors.iter().any(|e| e.code == "E_PARSE"));

        let missing = run(4, false, Some(&dir.join("nope.json")), None, Some(monday_ts(0, 5)));
        assert_eq!(missing.exit_code, EXIT_DATA_ERROR);
        assert!(!missing.errors.is_empty());

        let zero_w = run(0, false, Some(&p), None, None);
        assert_eq!(zero_w.exit_code, crate::EXIT_INPUT_MISSING);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
