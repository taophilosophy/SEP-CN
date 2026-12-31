//! 黄金案例回放（070-5 T040）。
//!
//! 契约来源：每个案例 `meta.json` 的 `sep_command`（argv，不含 `--json`）
//! 与 `expected.json` 的 `stdout_json`。回放经 `Cli::try_parse_from` 走与 CLI
//! 相同的调度，把 envelope `data` 按 canonical-json 口径与期望比对；未映射
//! 或未支持的模式显式失败，不静默跳过（`results/070-5/golden-map.md` §4）。
//!
//! 与 Python 回放器的两处显式差异（见 golden-map §2）：
//! - 进程内调度没有进程退出码，比对 `envelope.exit_code`（`main` 直接以它
//!   作为进程退出码，clamp 0–255）；
//! - 不比对 stderr：Python 工具的进度行属展示层，Rust 的结构化告警在
//!   `warnings`，数据契约由 `data` 承担。`timeout` 只能事后判定，不能中断。

use crate::{CheckCommand, Cli, Command, Diagnostic, EXIT_INPUT_MISSING, EXIT_OK, EXIT_VIOLATION, Envelope};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

thread_local! {
    /// 回放中标志：检查器据此跳过会污染工作树的清单写盘（只验 stdout 视图）。
    /// 须线程局部：`check --all` 并行时，黄金作业不得让同进程其他线程上的门禁误判“回放中”。
    static REPLAYING: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn replaying() -> bool {
    REPLAYING.with(|flag| flag.get())
}

/// `sep check golden`（门禁形态，ADR-0135）：等价 `golden --all`，并入 `check --all`
/// 与 CI 矩阵，使本地门禁与 CI 同源。失败案例列成错误诊断，让 `--all` 的红灯条目
/// 自解释；退役案例不计失败（见 [`run`]）。
pub fn gate(root: &Path) -> Envelope {
    let mut envelope = run(root, None, true, false, false);
    envelope.command = "check.golden".to_string();
    let failed: Vec<&str> = envelope.data["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["ok"] == json!(false))
        .filter_map(|r| r["case"].as_str())
        .collect();
    if !failed.is_empty() {
        let message = format!("{} 例黄金案例失败：{}", failed.len(), failed.join("、"));
        envelope = envelope.with_errors(vec![Diagnostic::error("E_GOLDEN_FAILED", message)]);
    }
    envelope
}

#[derive(Debug, Deserialize)]
struct Meta {
    name: String,
    #[serde(default)]
    sep_command: Option<Vec<String>>,
    #[serde(default)]
    compare_mode: Option<String>,
    #[serde(default)]
    dynamic_fields: Option<Vec<String>>,
    #[serde(default)]
    float_tolerance: Option<f64>,
    #[serde(default)]
    timeout: Option<u64>,
    #[serde(default)]
    env: Option<BTreeMap<String, String>>,
    /// 显式退役：案例录制的活数据／历史基线已不可复现，回放不再执行；
    /// 退役须附理由（R4.3 逐项登记），由 `--all` 报告与 `--list` 显式列出。
    #[serde(default)]
    retired: bool,
    #[serde(default)]
    retire_reason: Option<String>,
    /// `compare_mode=shape` 的判据清单，语义见 `ShapeRules`。
    #[serde(default)]
    shape_rules: Option<ShapeRules>,
    /// 当 `shape_rules.sum_paths` 之和须相等的总量路径。
    #[serde(default)]
    shape_total: Option<String>,
    /// 人读注释（如说明为何从精确比对改为结构判据）；不参与判定。
    #[serde(default)]
    #[allow(dead_code, reason = "仅人读元数据，serde 需保留字段以免被静默丢弃")]
    note: Option<String>,
}

/// `compare_mode=shape` 的结构判据配置。
///
/// 动机（2026-12-30，用户裁定）：`term_grade` 一类案例录制的是**活数据快照**
/// （池 `new` 状态的分档计数）。任何合法数据变动（如 I 组写库回写 614 条离开
/// `new`）都会使精确计数失配，导致“数据一动即 CI 红”。这类案例要检的是
/// **解析器／分级器没退化**，不是“数据没变过”。故判据改为：
/// `present`（路径必须存在且为数值）、`sum_paths`（各项之和须等于 `shape_total`）、
/// `non_zero`（数值须大于 0）。
/// 任一不满足即红——仍能捕获“某档变 0／键缺失／合计不等”这类真实退化。
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct ShapeRules {
    #[serde(default)]
    present: Vec<String>,
    #[serde(default)]
    sum_paths: Vec<String>,
    #[serde(default)]
    non_zero: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Expected {
    exit_code: i64,
    #[serde(default)]
    stdout_json: Option<Value>,
    /// 可选：期望的顶层 envelope warnings（序列化后的 Diagnostic 数组）；缺省不比对。
    #[serde(default)]
    warnings: Option<Vec<Value>>,
    /// 人读注释（如说明该快照为何不再参与判定）；不参与比对。
    #[serde(default)]
    #[allow(dead_code, reason = "仅人读元数据，serde 需保留字段以免被静默丢弃")]
    snapshot_note: Option<String>,
}

#[derive(Debug, Serialize)]
struct CaseResult {
    case: String,
    ok: bool,
    mapped: bool,
    failures: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Report {
    cases: usize,
    active: usize,
    passed: usize,
    failed: usize,
    retired: Vec<Value>,
    results: Vec<CaseResult>,
}

#[derive(Debug, Serialize)]
struct ListEntry {
    case: String,
    mapped: bool,
    retired: bool,
}

/// `sep golden` 入口：`--list`／`--check-map`／`--all`／单案例四选一。
pub fn run(root: &Path, case: Option<&str>, all: bool, list: bool, check_map: bool) -> Envelope {
    let cases = match case_dirs(root) {
        Ok(cases) => cases,
        Err(err) => {
            return Envelope::new("golden", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_GOLDEN_CASES", err)]);
        }
    };

    // 退役案例不进回放：显式列出理由，不计入 failed；单案例点名运行直接报退役，
    // 不得静默成功（R4.3：`sep golden --all` 31 例，或逐项登记退役）。
    let mut active: Vec<(String, PathBuf)> = Vec::new();
    let mut retired: Vec<Value> = Vec::new();
    let mut missing_retire_reason: Vec<String> = Vec::new();
    for (name, dir) in &cases {
        let meta = read_meta(dir);
        if meta.as_ref().is_ok_and(|m| m.retired) {
            let reason = meta.ok().and_then(|m| m.retire_reason).filter(|r| !r.trim().is_empty());
            if reason.is_none() {
                missing_retire_reason.push(name.clone());
            }
            retired.push(json!({
                "case": name,
                "reason": reason.unwrap_or_else(|| "未登记退役理由".to_string()),
            }));
        } else {
            active.push((name.clone(), dir.clone()));
        }
    }
    if !missing_retire_reason.is_empty() {
        return Envelope::new("golden", EXIT_VIOLATION).with_errors(vec![Diagnostic::error(
            "E_GOLDEN_RETIRE_REASON",
            format!(
                "退役案例缺 retire_reason（R4.3 须逐项登记理由）：{}",
                missing_retire_reason.join("、")
            ),
        )]);
    }

    if list {
        let entries: Vec<ListEntry> = cases
            .iter()
            .map(|(name, dir)| {
                let meta = read_meta(dir);
                ListEntry {
                    case: name.clone(),
                    mapped: meta.as_ref().ok().is_some_and(has_mapping),
                    retired: meta.as_ref().is_ok_and(|m| m.retired),
                }
            })
            .collect();
        let data = json!({
            "count": entries.len(),
            "active": active.len(),
            "retired": retired.len(),
            "cases": entries,
        });
        return Envelope::new("golden", EXIT_OK).with_data(data);
    }

    if check_map {
        let mut unmapped = Vec::new();
        for (name, dir) in &active {
            match read_meta(dir) {
                Ok(meta) => {
                    if !has_mapping(&meta) {
                        unmapped.push(name.clone());
                    }
                }
                Err(err) => unmapped.push(format!("{name}（meta 读取失败：{err}）")),
            }
        }
        let exit = if unmapped.is_empty() { EXIT_OK } else { EXIT_VIOLATION };
        let data = json!({
            "cases": cases.len(),
            "active": active.len(),
            "mapped": active.len() - unmapped.len(),
            "unmapped": unmapped,
            "retired": retired.len(),
        });
        return Envelope::new("golden", exit).with_data(data);
    }

    if all && case.is_none() && active.is_empty() {
        return Envelope::new("golden", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_GOLDEN_EMPTY",
            format!(
                "没有可回放的黄金案例（共 {} 例，全部退役或案例目录为空）：{}",
                cases.len(),
                root.join("tools/golden/cases").display()
            ),
        )]);
    }

    let selected: Vec<(String, PathBuf)> = if let Some(name) = case {
        if !valid_case_name(name) {
            return Envelope::new("golden", EXIT_INPUT_MISSING)
                .with_errors(vec![Diagnostic::error("E_GOLDEN_NAME", format!("非法案例名：{name}"))]);
        }
        if let Some(r) = retired.iter().find(|r| r["case"] == json!(name)) {
            let reason = r["reason"].as_str().unwrap_or("");
            return Envelope::new("golden", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
                "E_GOLDEN_RETIRED",
                format!("案例已退役：{name}；{reason}"),
            )]);
        }
        match active.iter().find(|(n, _)| n == name) {
            Some((n, dir)) => vec![(n.clone(), dir.clone())],
            None => {
                return Envelope::new("golden", EXIT_INPUT_MISSING)
                    .with_errors(vec![Diagnostic::error("E_GOLDEN_CASE", format!("案例不存在：{name}"))]);
            }
        }
    } else if all {
        active.clone()
    } else {
        return Envelope::new("golden", EXIT_INPUT_MISSING).with_errors(vec![Diagnostic::error(
            "E_GOLDEN_ARG",
            "缺少案例名或 --all；列案例用 --list，校验映射用 --check-map",
        )]);
    };

    let results: Vec<CaseResult> = selected.iter().map(|(name, dir)| replay(root, name, dir)).collect();
    let failed = results.iter().filter(|r| !r.ok).count();
    let report = Report {
        cases: cases.len(),
        active: active.len(),
        passed: results.len() - failed,
        failed,
        retired,
        results,
    };
    let exit = if failed == 0 { EXIT_OK } else { EXIT_VIOLATION };
    Envelope::new("golden", exit).with_data(json!(report))
}

fn case_dirs(root: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let dir = root.join("tools/golden/cases");
    if !dir.is_dir() {
        return Err(format!("缺案例目录：{}", dir.display()));
    }
    let mut out = Vec::new();
    let entries = fs::read_dir(&dir).map_err(|e| format!("读案例目录失败：{e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("读案例目录失败：{e}"))?;
        let path = entry.path();
        if path.is_dir() && path.join("meta.json").is_file() {
            out.push((entry.file_name().to_string_lossy().into_owned(), path));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

fn read_meta(dir: &Path) -> Result<Meta, String> {
    let raw = fs::read_to_string(dir.join("meta.json")).map_err(|e| format!("读 meta.json 失败：{e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("解析 meta.json 失败：{e}"))
}

fn has_mapping(meta: &Meta) -> bool {
    meta.sep_command.as_ref().is_some_and(|argv| !argv.is_empty())
}

fn valid_case_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 128
        && bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

fn replay(root: &Path, name: &str, dir: &Path) -> CaseResult {
    let mut failures = Vec::new();
    let meta = match read_meta(dir) {
        Ok(meta) => meta,
        Err(err) => return fail(name, false, vec![err]),
    };
    if meta.name != name {
        failures.push(format!("meta.name={} 与目录名不一致", meta.name));
    }
    if !has_mapping(&meta) {
        return fail(name, false, vec!["meta.json 缺 sep_command（未映射）".into()]);
    }
    let mode = meta.compare_mode.as_deref().unwrap_or("canonical-json");
    // Rust 回放器已实现 `canonical-json`（精确比对）与 `shape`（结构判据）两种模式；
    // `byte`／`artifacts` 尚未实现，沿用既有红。
    if !matches!(mode, "canonical-json" | "shape") {
        return fail(name, true, vec![format!("compare_mode={mode} 尚未在 Rust 回放器实现")]);
    }
    let argv = meta.sep_command.clone().unwrap_or_default();
    if argv.iter().any(|a| a == "--json") {
        failures.push("sep_command 不得包含 --json（回放器统一追加）".into());
    }
    if argv.iter().any(|a| a == "--root" || a.starts_with("--root=")) {
        failures.push("sep_command 不得包含 --root（回放器以仓库根为准）".into());
        return fail(name, true, failures);
    }
    let cli = match parse_cli(&argv) {
        Ok(cli) => cli,
        Err(err) => return fail(name, true, vec![err]),
    };
    if let Some(message) = recursion_violation(&cli.command) {
        return fail(name, true, vec![message.to_string()]);
    }
    if !replay_command_allowed(&argv) {
        return fail(
            name,
            true,
            vec![format!(
                "sep_command 不在回放白名单（拒绝写命令／网络命令）：{}",
                argv.join(" ")
            )],
        );
    }
    if meta.env.as_ref().is_some_and(|env| !env.is_empty()) {
        return fail(name, true, vec!["sep_command 带 env，进程内回放不支持".into()]);
    }
    let expected: Expected = match fs::read_to_string(dir.join("expected.json"))
        .map_err(|e| format!("读 expected.json 失败：{e}"))
        .and_then(|raw| serde_json::from_str(&raw).map_err(|e| format!("解析 expected.json 失败：{e}")))
    {
        Ok(expected) => expected,
        Err(err) => return fail(name, true, vec![err]),
    };
    let timeout = Duration::from_secs(meta.timeout.unwrap_or(600));
    let start = Instant::now();
    let envelope = run_cli(root, cli);
    if start.elapsed() > timeout {
        failures.push(format!(
            "超时（{}s）：实际 {:.1}s（进程内回放只能事后判定）",
            timeout.as_secs(),
            start.elapsed().as_secs_f64()
        ));
    }
    if i64::from(envelope.exit_code) != expected.exit_code {
        failures.push(format!(
            "退出码不同：期望 {} vs 实际 {}",
            expected.exit_code, envelope.exit_code
        ));
    }
    if let Some(want_warnings) = &expected.warnings {
        let got_warnings = serde_json::to_value(&envelope.warnings).unwrap_or(Value::Null);
        let want_warnings_json = Value::Array(want_warnings.clone());
        if got_warnings != want_warnings_json {
            failures.push(format!(
                "warnings 不同：期望 {} vs 实际 {}",
                want_warnings_json, got_warnings
            ));
        }
    }
    // `shape` 模式：只检结构判据，不比对数值（见 `ShapeRules` 注释）。
    // 该模式下 `expected.stdout_json` 可缺省，`shape_rules` 必填。
    if mode == "shape" {
        let Some(rules) = meta.shape_rules.clone() else {
            failures.push("compare_mode=shape 须在 meta.json 配 shape_rules".into());
            return fail(name, true, failures);
        };
        check_shape(&envelope.data, &rules, meta.shape_total.as_deref(), &mut failures);
        return CaseResult {
            case: name.to_string(),
            ok: failures.is_empty(),
            mapped: true,
            failures,
        };
    }
    let Some(mut want) = expected.stdout_json else {
        failures.push("expected.json 缺 stdout_json".into());
        return fail(name, true, failures);
    };
    let mut got = envelope.data;
    for path in meta.dynamic_fields.unwrap_or_default() {
        drop_dynamic(&mut want, &path);
        drop_dynamic(&mut got, &path);
    }
    diff(&want, &got, meta.float_tolerance.unwrap_or(0.0), "$", &mut failures);
    CaseResult {
        case: name.to_string(),
        ok: failures.is_empty(),
        mapped: true,
        failures,
    }
}

/// 以与 CLI 相同的 clap 解析执行 `sep_command`。
fn parse_cli(argv: &[String]) -> Result<Cli, String> {
    let mut args = Vec::with_capacity(argv.len() + 2);
    args.push("sep".to_string());
    args.extend(argv.iter().cloned());
    args.push("--json".to_string());
    Cli::try_parse_from(&args).map_err(|e| format!("sep_command 解析失败：{e}"))
}

/// 解析后判定递归入口：全局参数（如 `--quiet`）不得绕过 `golden` 与 `check --all` 守卫。
fn recursion_violation(command: &Command) -> Option<&'static str> {
    match command {
        Command::Golden { .. } => Some("sep_command 不得递归调用 golden"),
        Command::Check { all: true, .. } => Some("sep_command 不得经 check 回调 golden 或 --all（递归）"),
        Command::Check {
            command: Some(CheckCommand::Golden),
            ..
        } => Some("sep_command 不得经 check 回调 golden 或 --all（递归）"),
        _ => None,
    }
}

/// 回放白名单：只允许只读判据类命令；写库、同步、清理（非 --check）与网络抓取不得回放。
fn replay_command_allowed(argv: &[String]) -> bool {
    let Some(top) = argv.first().map(String::as_str) else {
        return false;
    };
    match top {
        "check" | "audit" | "mech-audit" | "qa-sample" | "qchain" | "stage" => true,
        "clean" => argv.iter().any(|a| a == "--check"),
        "fetch" => argv
            .iter()
            .any(|a| matches!(a.as_str(), "--dry-run" | "--parse-only" | "--latest" | "--no-fix")),
        "termbase" => {
            let sub = argv.get(1).map(String::as_str).unwrap_or("");
            matches!(sub, "audit" | "flow" | "grade") && argv.iter().any(|a| a == "--dry-run")
        }
        _ => false,
    }
}

fn run_cli(root: &Path, cli: Cli) -> Envelope {
    let _guard = ReplayGuard::enter();
    crate::run(cli.command, root)
}

/// RAII：回放标志在线程 panic 时也会复位（089 SEP-015）。
struct ReplayGuard;

impl ReplayGuard {
    fn enter() -> Self {
        REPLAYING.with(|flag| flag.set(true));
        Self
    }
}

impl Drop for ReplayGuard {
    fn drop(&mut self) {
        REPLAYING.with(|flag| flag.set(false));
    }
}

fn fail(name: &str, mapped: bool, failures: Vec<String>) -> CaseResult {
    CaseResult {
        case: name.to_string(),
        ok: false,
        mapped,
        failures,
    }
}

/// 按点路径取全部匹配值（支持对象与数组下标；`a[].b` 校验数组所有元素，空数组返回空集）。
fn values_at_path<'a>(value: &'a Value, path: &str) -> Vec<&'a Value> {
    let mut cur = vec![value];
    for token in tokens(path) {
        let mut next: Vec<&Value> = Vec::new();
        if token == "[]" {
            for v in cur {
                if let Some(items) = v.as_array() {
                    next.extend(items.iter());
                }
            }
        } else {
            for v in cur {
                if let Some(child) = v.get(&token) {
                    next.push(child);
                }
            }
        }
        cur = next;
    }
    cur
}

/// `compare_mode=shape`：只检结构判据（存在／非零／合计相等），不比数值。
///
/// 见 `ShapeRules` 文档注释：这类案例录的是活数据，数值必随合法数据变动而变；
/// 要检的是「解析器／分级器没退化」，故判据是形状而不是快照。
/// `a[].b` 形态对数组全部元素生效；空数组视为缺路径。
fn check_shape(got: &Value, rules: &ShapeRules, total_path: Option<&str>, failures: &mut Vec<String>) {
    for path in &rules.present {
        let vals = values_at_path(got, path);
        if vals.is_empty() {
            failures.push(format!("shape：缺路径 {path}"));
            continue;
        }
        for v in vals {
            if !v.is_number() {
                failures.push(format!("shape：路径 {path} 非数值（{v}）"));
            }
        }
    }
    for path in &rules.non_zero {
        let vals = values_at_path(got, path);
        if vals.is_empty() {
            failures.push(format!("shape：路径 {path} 缺失或非数值"));
            continue;
        }
        for v in vals {
            match v.as_f64() {
                Some(n) if n > 0.0 => {}
                Some(n) => failures.push(format!("shape：路径 {path} 应为正数，实为 {n}")),
                None => failures.push(format!("shape：路径 {path} 缺失或非数值")),
            }
        }
    }
    if !rules.sum_paths.is_empty() {
        let mut parts = 0.0f64;
        let mut ok_parts = true;
        for path in &rules.sum_paths {
            let vals = values_at_path(got, path);
            if vals.is_empty() {
                failures.push(format!("shape：求和项 {path} 缺失或非数值"));
                ok_parts = false;
                continue;
            }
            for v in vals {
                match v.as_f64() {
                    Some(n) => parts += n,
                    None => {
                        failures.push(format!("shape：求和项 {path} 缺失或非数值"));
                        ok_parts = false;
                    }
                }
            }
        }
        let Some(total_path) = total_path else {
            failures.push("shape：配了 shape_rules.sum_paths 但缺 shape_total".into());
            return;
        };
        let totals = values_at_path(got, total_path);
        if totals.is_empty() || totals.iter().any(|v| !v.is_number()) {
            failures.push(format!("shape：总量路径 {total_path} 缺失或非数值"));
            return;
        }
        let total: f64 = totals.iter().filter_map(|v| v.as_f64()).sum();
        if ok_parts && (parts - total).abs() > f64::EPSILON * total.abs().max(1.0) {
            failures.push(format!(
                "shape：sum({}) = {parts} 与总量 {total_path} = {total} 不等",
                rules.sum_paths.join(" + ")
            ));
        }
    }
}
/// Python `_tokens` 等价：`a[].b` → `["a", "[]", "b"]`。
fn tokens(path: &str) -> Vec<String> {
    let mut parts = Vec::new();
    for mut seg in path.split('.') {
        let mut depth = 0;
        while let Some(trimmed) = seg.strip_suffix("[]") {
            seg = trimmed;
            depth += 1;
        }
        if !seg.is_empty() {
            parts.push(seg.to_string());
        }
        for _ in 0..depth {
            parts.push("[]".to_string());
        }
    }
    parts
}

fn drop_dynamic(value: &mut Value, path: &str) {
    drop_parts(value, &tokens(path));
}

fn drop_parts(node: &mut Value, parts: &[String]) {
    let Some(head) = parts.first() else {
        return;
    };
    let rest = &parts[1..];
    if head == "[]" {
        if let Value::Array(items) = node {
            for item in items {
                drop_parts(item, rest);
            }
        }
        return;
    }
    if let Value::Object(map) = node {
        if rest.is_empty() {
            map.remove(head);
        } else if let Some(child) = map.get_mut(head) {
            drop_parts(child, rest);
        }
    }
}

fn diff(expected: &Value, actual: &Value, tolerance: f64, path: &str, out: &mut Vec<String>) {
    match (expected, actual) {
        (Value::Object(want), Value::Object(got)) => {
            let keys: BTreeSet<&String> = want.keys().chain(got.keys()).collect();
            for key in keys {
                match (want.get(key), got.get(key)) {
                    (Some(w), Some(g)) => diff(w, g, tolerance, &format!("{path}.{key}"), out),
                    (Some(_), None) => out.push(format!("{path}.{key} 缺失")),
                    (None, Some(_)) => out.push(format!("{path}.{key} 多出")),
                    (None, None) => {}
                }
            }
        }
        (Value::Array(want), Value::Array(got)) => {
            if want.len() != got.len() {
                out.push(format!("{path} 长度不同：{} vs {}", want.len(), got.len()));
            }
            for (index, (w, g)) in want.iter().zip(got).enumerate() {
                diff(w, g, tolerance, &format!("{path}[{index}]"), out);
            }
        }
        (Value::Number(want), Value::Number(got)) => {
            if !num_eq(want, got, tolerance) {
                out.push(format!("{path} 值不同：{want} vs {got}"));
            }
        }
        (Value::String(want), Value::String(got)) => {
            if want != got {
                out.push(format!("{path} 值不同：{want:?} vs {got:?}"));
            }
        }
        (Value::Bool(want), Value::Bool(got)) => {
            if want != got {
                out.push(format!("{path} 值不同：{want} vs {got}"));
            }
        }
        (Value::Null, Value::Null) => {}
        _ => out.push(format!(
            "{path} 类型不同：{} vs {}",
            type_name(expected),
            type_name(actual)
        )),
    }
}

fn num_eq(want: &serde_json::Number, got: &serde_json::Number, tolerance: f64) -> bool {
    if let (Some(w), Some(g)) = (want.as_i64(), got.as_i64()) {
        return w == g;
    }
    if let (Some(w), Some(g)) = (want.as_u64(), got.as_u64()) {
        return w == g;
    }
    match (want.as_f64(), got.as_f64()) {
        (Some(w), Some(g)) => (w - g).abs() <= tolerance,
        _ => want == got,
    }
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "布尔",
        Value::Number(_) => "数字",
        Value::String(_) => "字符串",
        Value::Array(_) => "数组",
        Value::Object(_) => "对象",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_expand_array_markers() {
        assert_eq!(tokens("reports.[].checked_at"), vec!["reports", "[]", "checked_at"]);
        assert_eq!(tokens("a[].b[]"), vec!["a", "[]", "b", "[]"]);
        assert!(tokens("").is_empty());
    }

    #[test]
    fn drop_dynamic_removes_per_item_field() {
        let mut value = json!({
            "reports": [
                {"checked_at": "t1", "slug": "a"},
                {"checked_at": "t2", "slug": "b"}
            ]
        });
        drop_dynamic(&mut value, "reports.[].checked_at");
        assert_eq!(value, json!({"reports": [{"slug": "a"}, {"slug": "b"}]}));
    }

    #[test]
    fn drop_dynamic_removes_top_level_field() {
        let mut value = json!({"scanned": 9, "violations": []});
        drop_dynamic(&mut value, "scanned");
        assert_eq!(value, json!({"violations": []}));
    }

    #[test]
    fn diff_reports_missing_and_extra_keys() {
        let mut failures = Vec::new();
        diff(
            &json!({"a": 1, "b": 2}),
            &json!({"a": 1, "c": 3}),
            0.0,
            "$",
            &mut failures,
        );
        assert_eq!(failures.len(), 2);
        assert!(failures.iter().any(|f| f.contains("$.b 缺失")));
        assert!(failures.iter().any(|f| f.contains("$.c 多出")));
    }

    #[test]
    fn diff_allows_number_tolerance_only_when_declared() {
        let mut strict = Vec::new();
        diff(&json!(1.0), &json!(1.5), 0.0, "$", &mut strict);
        assert_eq!(strict.len(), 1);
        let mut loose = Vec::new();
        diff(&json!(1.0), &json!(1.5), 0.5, "$", &mut loose);
        assert!(loose.is_empty());
    }

    #[test]
    fn diff_keeps_int_and_float_equality() {
        let mut failures = Vec::new();
        diff(&json!(1), &json!(1.0), 0.0, "$", &mut failures);
        assert!(failures.is_empty());
    }

    #[test]
    fn diff_rejects_bool_number_confusion() {
        let mut failures = Vec::new();
        diff(&json!(true), &json!(1), 0.0, "$", &mut failures);
        assert_eq!(failures.len(), 1);
        assert!(failures[0].contains("类型不同"));
    }

    #[test]
    fn case_name_whitelist() {
        assert!(valid_case_name("check_doc_size"));
        assert!(valid_case_name("fetch_entry_parse"));
        assert!(!valid_case_name("../etc/passwd"));
        assert!(!valid_case_name(""));
        assert!(!valid_case_name("a/b"));
    }

    fn temp_root(label: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("sep-{label}-{}-{seq}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("建临时目录");
        dir
    }

    struct TempDirGuard(std::path::PathBuf);

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// 写一个在空临时根上稳定通过的活跃案例（`check doc-size`：无文档即 scanned=0）。
    fn write_doc_size_case(root: &Path, name: &str) {
        let case_dir = root.join("tools/golden/cases").join(name);
        std::fs::create_dir_all(&case_dir).expect("建案例目录");
        let meta = json!({"name": name, "sep_command": ["check", "doc-size"]});
        std::fs::write(case_dir.join("meta.json"), serde_json::to_string(&meta).expect("meta")).expect("写 meta");
        let expected = json!({
            "exit_code": 0,
            "stdout_json": {
                "scanned": 0,
                "limits": {"lines": 1000, "bytes": 102400, "rule_lines": 300, "rule_bytes": 30720},
                "violations": []
            }
        });
        std::fs::write(
            case_dir.join("expected.json"),
            serde_json::to_string(&expected).expect("expected"),
        )
        .expect("写 expected");
    }

    #[test]
    fn retired_case_is_reported_not_replayed() {
        // 退役案例：`--all` 不执行、不计 failed，但必须显式列出理由；
        // 单案例点名运行直接报 E_GOLDEN_RETIRED，杜绝“静默成功”。
        let guard = TempDirGuard(temp_root("golden-retired"));
        let case_dir = guard.0.join("tools/golden/cases/gone");
        std::fs::create_dir_all(&case_dir).expect("建案例目录");
        let meta = json!({
            "name": "gone",
            "sep_command": ["check", "doc-size"],
            "retired": true,
            "retire_reason": "活数据基线不可复现（单测夹具）",
        });
        std::fs::write(case_dir.join("meta.json"), serde_json::to_string(&meta).expect("meta")).expect("写 meta");

        // active 为空（全部退役）：`--all` 不得假绿。
        let empty = run(&guard.0, None, true, false, false);
        assert_eq!(empty.exit_code, EXIT_INPUT_MISSING, "{empty:?}");
        assert!(empty.errors.iter().any(|e| e.code == "E_GOLDEN_EMPTY"), "{empty:?}");

        // 有活跃案例时：退役案例仍显式列出理由、不执行、不计 failed。
        write_doc_size_case(&guard.0, "alive");
        let all = run(&guard.0, None, true, false, false);
        assert_eq!(all.exit_code, EXIT_OK, "退役不应计为失败：{all:?}");
        assert_eq!(all.data["cases"], json!(2));
        assert_eq!(all.data["active"], json!(1));
        assert_eq!(all.data["passed"], json!(1));
        assert_eq!(all.data["failed"], json!(0));
        assert_eq!(all.data["retired"][0]["case"], json!("gone"));
        assert!(
            all.data["retired"][0]["reason"]
                .as_str()
                .is_some_and(|r| r.contains("不可复现"))
        );

        let one = run(&guard.0, Some("gone"), false, false, false);
        assert_eq!(one.exit_code, EXIT_INPUT_MISSING);
        assert!(one.errors.iter().any(|e| e.code == "E_GOLDEN_RETIRED"), "{one:?}");
    }

    #[test]
    fn golden_all_with_empty_cases_dir_is_not_green() {
        let guard = TempDirGuard(temp_root("golden-empty"));
        std::fs::create_dir_all(guard.0.join("tools/golden/cases")).expect("建案例目录");
        let env = run(&guard.0, None, true, false, false);
        assert_eq!(env.exit_code, EXIT_INPUT_MISSING, "{env:?}");
        assert!(env.errors.iter().any(|e| e.code == "E_GOLDEN_EMPTY"), "{env:?}");
        let gate_env = gate(&guard.0);
        assert_eq!(gate_env.exit_code, EXIT_INPUT_MISSING, "{gate_env:?}");
        assert_eq!(gate_env.command, "check.golden");
        assert!(
            gate_env.errors.iter().any(|e| e.code == "E_GOLDEN_EMPTY"),
            "{gate_env:?}"
        );
    }

    #[test]
    fn replay_rejects_root_equals_and_parsed_recursion() {
        // 全局参数位置/写法不得绕过守卫：`--root=/x` 与 `--quiet` 插在子命令前/中。
        let guard = TempDirGuard(temp_root("golden-guard"));
        let cases = [
            ("root-eq", vec!["check", "doc-size", "--root=/elsewhere"], "--root"),
            ("quiet-all", vec!["check", "--quiet", "--all"], "递归"),
            ("global-golden", vec!["--quiet", "golden", "--all"], "递归"),
        ];
        for (name, argv, _) in &cases {
            let case_dir = guard.0.join("tools/golden/cases").join(*name);
            std::fs::create_dir_all(&case_dir).expect("建案例目录");
            let meta = json!({"name": *name, "sep_command": argv});
            std::fs::write(case_dir.join("meta.json"), serde_json::to_string(&meta).expect("meta")).expect("写 meta");
        }
        let env = run(&guard.0, None, true, false, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{env:?}");
        let results = env.data["results"].as_array().expect("results 数组");
        assert_eq!(results.len(), cases.len());
        for (name, _, needle) in &cases {
            let result = results
                .iter()
                .find(|r| r["case"] == json!(*name))
                .unwrap_or_else(|| panic!("缺案例结果：{name}"));
            assert_eq!(result["ok"], json!(false), "{result}");
            let failures = result["failures"].as_array().expect("failures 数组");
            assert!(
                failures.iter().filter_map(Value::as_str).any(|f| f.contains(needle)),
                "{name} 的失败应含 `{needle}`：{result}"
            );
        }
    }

    #[test]
    fn replaying_flag_is_thread_local() {
        // `check --all` 并行时，黄金作业置位的标志不得让其他线程上的门禁误判“回放中”
        // （否则 `check terms` 会随调度时机漏写报表）。
        REPLAYING.with(|flag| flag.set(true));
        let other_thread = std::thread::spawn(replaying).join().unwrap();
        assert!(replaying(), "本线程应读到已置位");
        REPLAYING.with(|flag| flag.set(false));
        assert!(!other_thread, "其他线程不应读到置位");
        assert!(!replaying());
    }

    #[test]
    fn gate_is_red_on_failed_case_and_green_when_retired() {
        // 升门四件套的红→绿演练：未映射案例使门禁红；显式退役不计失败、门禁绿。
        let guard = TempDirGuard(temp_root("golden-gate"));
        let case_dir = guard.0.join("tools/golden/cases/unmapped");
        std::fs::create_dir_all(&case_dir).expect("建案例目录");
        let mut meta = json!({"name": "unmapped"});
        std::fs::write(case_dir.join("meta.json"), serde_json::to_string(&meta).expect("meta")).expect("写 meta");
        // 保留一个活跃案例：全部退役时 active 为空，门禁按新契约报 E_GOLDEN_EMPTY。
        write_doc_size_case(&guard.0, "alive");

        let red = gate(&guard.0);
        assert_eq!(red.exit_code, EXIT_VIOLATION, "{red:?}");
        assert_eq!(red.command, "check.golden");
        assert!(
            red.errors
                .iter()
                .any(|e| e.code == "E_GOLDEN_FAILED" && e.message.contains("unmapped")),
            "{red:?}"
        );

        meta["retired"] = json!(true);
        meta["retire_reason"] = json!("单测夹具：未映射案例");
        std::fs::write(case_dir.join("meta.json"), serde_json::to_string(&meta).expect("meta")).expect("写 meta");
        let green = gate(&guard.0);
        assert_eq!(green.exit_code, EXIT_OK, "{green:?}");
        assert!(green.errors.is_empty(), "{green:?}");
    }

    #[test]
    fn replay_rejects_check_golden_and_check_all_recursion() {
        // 黄金进门禁后，案例若回调 `check golden` 或 `check --all` 会无限递归；
        // 回放器须显式失败，不得静默跳过。
        let guard = TempDirGuard(temp_root("golden-recursion"));
        for (name, argv) in [
            ("via-gate", vec!["check", "golden"]),
            ("via-all", vec!["check", "--all"]),
        ] {
            let case_dir = guard.0.join("tools/golden/cases").join(name);
            std::fs::create_dir_all(&case_dir).expect("建案例目录");
            let meta = json!({"name": name, "sep_command": argv});
            std::fs::write(case_dir.join("meta.json"), serde_json::to_string(&meta).expect("meta")).expect("写 meta");
        }
        let env = run(&guard.0, None, true, false, false);
        assert_eq!(env.exit_code, EXIT_VIOLATION, "{env:?}");
        let results = env.data["results"].as_array().expect("results 数组");
        assert_eq!(results.len(), 2);
        for r in results {
            assert_eq!(r["ok"], json!(false), "{r}");
            assert!(r["failures"][0].as_str().unwrap().contains("递归"), "{r}");
        }
    }

    /// `compare_mode=shape`（2026-12-30）：结构判据的四种判定路径。
    ///
    /// 动机：活数据案例（如 `term_grade` 的池分档计数）不该用精确快照当契约。
    /// 本测试固定判据语义：形状合规即绿、任一结构退化即红、数值本身可变。
    #[test]
    fn shape_mode_checks_structure_not_values() {
        let rules = ShapeRules {
            present: vec!["total".into(), "c.A".into(), "c.B".into()],
            non_zero: vec!["total".into(), "c.A".into(), "c.B".into()],
            sum_paths: vec!["c.A".into(), "c.B".into()],
        };

        // 合规：数值与录制快照不同也须绿（这正是改 shape 的目的）。
        let mut fails = Vec::new();
        check_shape(
            &json!({"total": 100, "c": {"A": 40, "B": 60}}),
            &rules,
            Some("total"),
            &mut fails,
        );
        assert!(fails.is_empty(), "{fails:?}");

        // 合计不闭合：A+B=90 ≠ total=100。
        let mut fails = Vec::new();
        check_shape(
            &json!({"total": 100, "c": {"A": 40, "B": 50}}),
            &rules,
            Some("total"),
            &mut fails,
        );
        assert!(fails.iter().any(|f| f.contains("不等")), "{fails:?}");

        // 某档为 0：分级器退化的典型形态。
        let mut fails = Vec::new();
        check_shape(
            &json!({"total": 100, "c": {"A": 0, "B": 100}}),
            &rules,
            Some("total"),
            &mut fails,
        );
        assert!(fails.iter().any(|f| f.contains("应为正数")), "{fails:?}");

        // 键缺失：解析器断链的典型形态。
        let mut fails = Vec::new();
        check_shape(
            &json!({"total": 100, "c": {"A": 40}}),
            &rules,
            Some("total"),
            &mut fails,
        );
        assert!(
            fails.iter().any(|f| f.contains("缺路径") || f.contains("缺失")),
            "{fails:?}"
        );
    }
}
