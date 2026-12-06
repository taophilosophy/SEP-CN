//! 1.3 阶段：任务状态机与建账交割（1.3.1 变更建账／1.3.2 置空）。
//!
//! 迁移自 `tools/task_ops.py` 的 show／clear／reopen 与 `tools/baseline_audit.py`
//! 的 gate。判据是与 Python 版**输出字节一致**（JSON indent=2、键序保序、
//! 时间戳 `%Y-%m-%dT%H:%M:%SZ`）。
//!
//! 硬约束：零 unsafe（crate 级 `forbid(unsafe_code)`）；写入走
//! 「序列化→临时文件→读回比对→原子替换→再读回比对」，不留半截文件。

use crate::journal::{self, Registry};
use crate::{EXIT_OK, checks};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// 任务命令错误分类（073-A2.5）：与 Python `task_ops.py` 退出码对齐。
///
/// Python 映射：`TaskNotFound`→1、`UsageError`→2、`PreconditionError`→3；
/// IO／序列化等内部错误归 `Internal`（3，与 Python 未捕获异常同档）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskErrorKind {
    NotFound,
    Usage,
    Precondition,
    Internal,
}

#[derive(Debug)]
pub struct TaskError {
    pub kind: TaskErrorKind,
    pub message: String,
}

impl TaskError {
    pub fn new(kind: TaskErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(TaskErrorKind::NotFound, message)
    }

    pub fn usage(message: impl Into<String>) -> Self {
        Self::new(TaskErrorKind::Usage, message)
    }

    pub fn precondition(message: impl Into<String>) -> Self {
        Self::new(TaskErrorKind::Precondition, message)
    }

    /// 与 Python main 的 `except` 分支同值。
    pub fn exit_code(&self) -> i32 {
        match self.kind {
            TaskErrorKind::NotFound => 1,
            TaskErrorKind::Usage => 2,
            TaskErrorKind::Precondition | TaskErrorKind::Internal => 3,
        }
    }
}

impl std::fmt::Display for TaskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TaskError {}

impl From<String> for TaskError {
    fn from(message: String) -> Self {
        Self::new(TaskErrorKind::Internal, message)
    }
}

impl From<&str> for TaskError {
    fn from(message: &str) -> Self {
        Self::new(TaskErrorKind::Internal, message)
    }
}

pub type TaskResult<T> = Result<T, TaskError>;

pub struct Ctx {
    pub root: PathBuf,
}

impl Ctx {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn p(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    /// `tasks/<首字符>/<slug>.json`（与 task_ops._os_path 同构）。
    fn task_path(&self, slug: &str) -> PathBuf {
        let letter = slug.chars().next().map(|c| c.to_string()).unwrap_or_else(|| "0".into());
        self.p(&format!("tasks/{letter}/{slug}.json"))
    }

    fn load_task(&self, slug: &str) -> Result<Option<Value>, String> {
        let path = self.task_path(slug);
        if !path.exists() {
            return Ok(None);
        }
        let bytes = fs::read(&path).map_err(|e| format!("读任务失败 {}: {e}", path.display()))?;
        let v = serde_json::from_slice(&bytes).map_err(|e| format!("解析任务失败 {}: {e}", path.display()))?;
        Ok(Some(v))
    }

    /// 写 JSON 并自校验：临时文件→读回比对→原子替换→再读回比对。
    fn save_task(&self, task: &Value) -> Result<(), String> {
        let slug = task.get("slug").and_then(|v| v.as_str()).ok_or("任务缺 slug")?;
        let path = self.task_path(slug);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("建目录失败 {}: {e}", dir.display()))?;
        }
        let data = to_pretty(task)?;
        let tmp = path.with_extension("json.tmp");
        {
            let mut f = fs::File::create(&tmp).map_err(|e| format!("建临时文件失败: {e}"))?;
            f.write_all(&data).map_err(|e| format!("写临时文件失败: {e}"))?;
            f.sync_all().map_err(|e| format!("fsync 失败: {e}"))?;
        }
        let back = fs::read(&tmp).map_err(|e| format!("读回临时文件失败: {e}"))?;
        if back != data {
            let _ = fs::remove_file(&tmp);
            return Err("写入自校验失败：临时文件内容不符".into());
        }
        fs::rename(&tmp, &path).map_err(|e| format!("原子替换失败 {}: {e}", path.display()))?;
        let back = fs::read(&path).map_err(|e| format!("替换后读回失败: {e}"))?;
        if back != data {
            return Err("替换后自校验失败：文件内容不符".into());
        }
        Ok(())
    }

    /// `rules/naming.json` 的 identifier → state 映射（状态机唯一事实源）。
    fn node_states(&self) -> Result<Map<String, Value>, String> {
        let path = self.p("rules/naming.json");
        let bytes = fs::read(&path).map_err(|e| format!("读 naming.json 失败: {e}"))?;
        let v: Value = serde_json::from_slice(&bytes).map_err(|e| format!("解析 naming.json 失败: {e}"))?;
        let mut out = Map::new();
        if let Some(nodes) = v.get("nodes").and_then(|n| n.as_array()) {
            for n in nodes {
                if let (Some(id), Some(st)) = (
                    n.get("identifier").and_then(|x| x.as_str()),
                    n.get("state").and_then(|x| x.as_str()),
                ) {
                    out.insert(id.to_string(), Value::String(st.to_string()));
                }
            }
        }
        Ok(out)
    }

    fn registry(&self) -> Result<Registry, String> {
        Registry::load(&self.root)
    }

    fn pipeline(&self) -> Result<Value, String> {
        let path = self.p("rules/pipeline.json");
        let text = fs::read_to_string(&path).map_err(|e| format!("读 pipeline.json 失败: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("解析 pipeline.json 失败: {e}"))
    }

    /// ORDER：边界（pending／cleared／done）＋ pipeline 节点链中有状态映射的节点。
    fn order(&self) -> Result<Vec<String>, String> {
        let reg = self.registry()?;
        let pipe = self.pipeline()?;
        let nodes: Vec<&Value> = pipe["nodes"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
        let mut chain = Vec::new();
        let mut cur = nodes
            .iter()
            .find(|n| n["prev"].as_str().is_none())
            .and_then(|n| n["id"].as_str());
        while let Some(c) = cur {
            chain.push(c.to_string());
            let next: Vec<&str> = nodes
                .iter()
                .filter(|n| n["prev"].as_str() == Some(c))
                .filter_map(|n| n["id"].as_str())
                .collect();
            cur = if next.len() == 1 { Some(next[0]) } else { None };
        }
        let mut order = vec!["pending".to_string(), "cleared".to_string()];
        for n in &chain {
            if let Some(st) = reg.node_to_state.get(n) {
                order.push(st.clone());
            }
        }
        order.push("done".to_string());
        Ok(order)
    }

    /// STEPS：全部 aliases／name／identifier → 状态名，另加 done。
    fn steps(&self) -> Result<HashMap<String, String>, String> {
        let reg = self.registry()?;
        let mut out: HashMap<String, String> = reg
            .by_alias
            .iter()
            .filter_map(|(alias, id)| reg.node_to_state.get(id).map(|st| (alias.clone(), st.clone())))
            .collect();
        out.insert("done".to_string(), "done".to_string());
        Ok(out)
    }
}

/// Python `json.dumps(obj, ensure_ascii=False, indent=2)` 的等价序列化（无末换行）。
pub fn to_pretty(v: &Value) -> Result<Vec<u8>, String> {
    Ok(serde_json::to_string_pretty(v)
        .map_err(|e| format!("序列化失败: {e}"))?
        .into_bytes())
}

/// UTC 时间戳 `%Y-%m-%dT%H:%M:%SZ`（与 common.utcnow_iso 同格式）。
pub fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Howard Hinnant 的 civil_from_days（无外部依赖，避免引入 chrono）。
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 基线 gate：该词条已登记且全部文件哈希复算通过（ADR-0045 双账语义）。
pub fn gate_passes(ctx: &Ctx, slug: &str) -> Result<(bool, Value), String> {
    let path = ctx.p("baseline/entries.json");
    if !path.exists() {
        return Ok((false, json!({"audited": 0, "error": "baseline/entries.json 不存在"})));
    }
    let bytes = fs::read(&path).map_err(|e| format!("读 entries.json 失败: {e}"))?;
    let base: Value = serde_json::from_slice(&bytes).map_err(|e| format!("解析 entries.json 失败: {e}"))?;
    let recs: Vec<&Value> = base
        .get("entries")
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .filter(|r| r.get("slug").and_then(|s| s.as_str()) == Some(slug))
                .collect()
        })
        .unwrap_or_default();

    // 分歧账：path → 记录
    let mut div: Map<String, Value> = Map::new();
    let dp = ctx.p("baseline/en-errata/divergences.json");
    if dp.exists()
        && let Ok(b) = fs::read(&dp)
        && let Ok(v) = serde_json::from_slice::<Value>(&b)
        && let Some(arr) = v.get("divergences").and_then(|x| x.as_array())
    {
        for d in arr {
            if let Some(p) = d.get("path").and_then(|x| x.as_str()) {
                div.insert(p.to_string(), d.clone());
            }
        }
    }

    let mut ok = 0u32;
    let mut divergent = 0u32;
    let mut hash_fail: Vec<Value> = Vec::new();
    let mut missing: Vec<Value> = Vec::new();

    for r in &recs {
        let files = r.get("files").and_then(|f| f.as_array()).cloned().unwrap_or_default();
        for f in files {
            let rel = f.get("path").and_then(|p| p.as_str()).unwrap_or("");
            let want = f.get("sha256").and_then(|s| s.as_str()).unwrap_or("");
            let full = ctx.p(rel);
            if !full.exists() {
                missing.push(json!({"slug": slug, "path": rel}));
                continue;
            }
            let actual = sha256_file(&full)?;
            if actual == want {
                ok += 1;
            } else if let Some(d) = div.get(rel) {
                let l = d.get("local_sha256").and_then(|x| x.as_str()).unwrap_or("");
                let u = d.get("upstream_sha256").and_then(|x| x.as_str()).unwrap_or("");
                if l == actual && u == want {
                    divergent += 1;
                } else {
                    hash_fail.push(json!({"slug": slug, "path": rel, "recorded": want,
                        "actual": actual, "note": "已登记分歧但账目不符（须修账/搬运）"}));
                }
            } else {
                hash_fail.push(json!({"slug": slug, "path": rel, "recorded": want,
                    "actual": actual, "note": "与原始钉不符且未登记分歧（ADR-0045）"}));
            }
        }
    }

    let out = json!({
        "audited": recs.len(),
        "hash_ok": ok,
        "divergent_registered": divergent,
        "hash_fail": hash_fail,
        "missing_files": missing,
        "at": now_iso(),
    });
    let pass = !recs.is_empty() && hash_fail_is_empty(&out) && missing_is_empty(&out);
    Ok((pass, out))
}

fn hash_fail_is_empty(v: &Value) -> bool {
    v.get("hash_fail")
        .and_then(|x| x.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}

fn missing_is_empty(v: &Value) -> bool {
    v.get("missing_files")
        .and_then(|x| x.as_array())
        .map(|a| a.is_empty())
        .unwrap_or(false)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut f = fs::File::open(path).map_err(|e| format!("打开失败 {}: {e}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 1 << 16];
    loop {
        let n = f
            .read(&mut buf)
            .map_err(|e| format!("读失败 {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

// ---------- 命令 ----------

pub fn show(ctx: &Ctx, slug: &str) -> TaskResult<Value> {
    ctx.load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))
}

/// 1.3.2 置空：仅留 H1，state → cleared。
pub fn clear(ctx: &Ctx, slug: &str) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task.get("kind").and_then(|k| k.as_str()) != Some("retranslate") {
        return Err(TaskError::precondition("clear 仅适用于 retranslate 任务"));
    }
    if task.get("state").and_then(|s| s.as_str()) != Some("pending") {
        return Err(TaskError::precondition(format!(
            "clear 要求状态 pending，当前 {}",
            task.get("state").and_then(|s| s.as_str()).unwrap_or("?")
        )));
    }
    if let Some(b) = task.get("blockers").and_then(|x| x.as_array())
        && !b.is_empty()
    {
        return Err(TaskError::precondition(format!(
            "任务被阻塞: {}；先 advance --unblock",
            Value::Array(b.clone())
        )));
    }
    let (pass, report) = gate_passes(ctx, slug)?;
    if !pass {
        return Err(TaskError::precondition(format!("基线 gate 未通过: {report}")));
    }
    let zh = zh_doc(&task).ok_or_else(|| TaskError::precondition("中文文档未指定"))?;
    let full = if Path::new(&zh).is_absolute() {
        PathBuf::from(&zh)
    } else {
        ctx.p(&zh)
    };
    if !full.exists() {
        return Err(TaskError::precondition(format!("中文文档缺失: {zh:?}")));
    }
    let text = fs::read_to_string(&full).map_err(|e| format!("读中文文档失败: {e}"))?;
    let first = text.split('\n').next().unwrap_or("");
    if !first.starts_with("# ") {
        return Err(TaskError::precondition(format!(
            "首行不是 H1，拒绝清空: {}",
            full.display()
        )));
    }
    let new_text = format!("{}\n", first.trim_end());
    fs::write(&full, new_text).map_err(|e| format!("写中文文档失败: {e}"))?;

    set_state(&mut task, "cleared");
    push_step(
        &mut task,
        json!({"step": "clear", "status": "ok", "actor": "task_ops",
        "at": now_iso(), "evidence": "baseline gate: hash_ok"}),
    );
    ctx.save_task(&task)?;
    Ok(task)
}

/// 1.3.1 打回 pending：质量返工或上游同步（ADR-0033/0050/0051）。
pub fn reopen(ctx: &Ctx, slug: &str, reason: &str, actor: &str, upstream_sync: bool) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task.get("kind").and_then(|k| k.as_str()) != Some("retranslate") {
        return Err(TaskError::precondition("reopen 仅适用于 retranslate 任务"));
    }
    let state = task.get("state").and_then(|s| s.as_str()).unwrap_or("?").to_string();
    if reason.trim().is_empty() {
        return Err(TaskError::precondition("reopen 必须写明返工原因（--reason）"));
    }
    if upstream_sync {
        if matches!(state.as_str(), "pending" | "cleared" | "done") {
            return Err(TaskError::precondition(format!(
                "reopen --upstream-sync 适用于在途状态；当前 {state}"
            )));
        }
        if !is_known_state(ctx, &state)? {
            return Err(TaskError::precondition(format!(
                "未知状态 {state}（naming.json 未登记）"
            )));
        }
    } else if state != "done" {
        return Err(TaskError::precondition(format!(
            "reopen 要求状态 done，当前 {state}（在途件遇上游同步用 --upstream-sync，ADR-0051）"
        )));
    }
    if let Some(b) = task.get("blockers").and_then(|x| x.as_array())
        && !b.is_empty()
    {
        return Err(TaskError::precondition(format!(
            "任务被阻塞: {}；先 advance --unblock",
            Value::Array(b.clone())
        )));
    }
    set_state(&mut task, "pending");
    let mut step = json!({"step": "reopen", "status": "ok", "actor": actor,
        "at": now_iso(), "evidence": reason});
    if upstream_sync {
        step["bypass"] = json!("upstream-sync（ADR-0051 R3：在途吸收上游同步）");
    }
    push_step(&mut task, step);
    ctx.save_task(&task)?;
    journal_append(ctx, &task, "reopen", reason, actor)?;
    Ok(task)
}

fn is_known_state(ctx: &Ctx, state: &str) -> Result<bool, String> {
    let m = ctx.node_states()?;
    Ok(m.values().any(|v| v.as_str() == Some(state)))
}

fn set_state(task: &mut Value, s: &str) {
    if let Some(o) = task.as_object_mut() {
        o.insert("state".into(), Value::String(s.into()));
    }
}

fn push_step(task: &mut Value, step: Value) {
    if let Some(o) = task.as_object_mut() {
        match o.get_mut("steps").and_then(|v| v.as_array_mut()) {
            Some(a) => a.push(step),
            None => {
                o.insert("steps".into(), Value::Array(vec![step]));
            }
        }
    }
}

// ---------- task_ops 状态机扩展（advance／block／revert-state／source-audit／competence） ----------

fn gate_ok(env: crate::Envelope, label: &str) -> Result<(), String> {
    if env.exit_code == EXIT_OK {
        return Ok(());
    }
    let msg = env
        .errors
        .iter()
        .map(|e| e.message.clone())
        .collect::<Vec<_>>()
        .join("；");
    Err(format!("{label}门禁未通过：{msg}"))
}

/// 中文文档路径（073-A5.6 兼容层）：优先 `zh_docs[0]`，回落旧 `zh_doc`。
fn zh_doc(task: &Value) -> Option<String> {
    task["zh_docs"]
        .as_array()
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            task["zh_doc"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
        })
}

fn history_steps(task: &Value, reg: &Registry) -> HashSet<String> {
    let mut out = HashSet::new();
    for s in task["steps"].as_array().into_iter().flatten() {
        let v = s["step"].as_str().unwrap_or("");
        out.insert(reg.try_identifier(v).unwrap_or_else(|| v.to_string()));
    }
    out
}

fn expected_prev(
    order: &[String],
    steps: &HashMap<String, String>,
    kind: &str,
    step: &str,
) -> Result<Option<String>, String> {
    if kind != "retranslate" {
        return Err(format!("非法任务类型 {kind}（状态机仅 retranslate）"));
    }
    let Some(tgt) = steps.get(step) else {
        let mut keys: Vec<&str> = steps.keys().map(String::as_str).collect();
        keys.sort();
        return Err(format!("step 必须是 {}", keys.join("/")));
    };
    let Some(pos) = order.iter().position(|s| s == tgt) else {
        return Err(format!(
            "step {step} 的目标态 {tgt} 不属于 {kind} 状态序列（禁止跨 kind 推进，specs/040 F-01）"
        ));
    };
    Ok(if pos == 0 { None } else { Some(order[pos - 1].clone()) })
}

fn axis_gate(ctx: &Ctx, step: &str, zh: &str) -> Result<(), String> {
    let paths = vec![zh.to_string()];
    let env = match step {
        "rv-03" => checks::cite::run(&ctx.root, Some(&paths), false, true, false, None),
        "rv-04" => checks::logic::run(&ctx.root, Some(&paths), false, true, 0, None),
        "rv-05" => checks::grammar::run(&ctx.root, Some(&paths), false, true, None),
        "rv-06" => checks::register::run(&ctx.root, Some(&paths), false, true, None),
        "rv-07" => checks::measure::run(&ctx.root, Some(&paths), false, true, None),
        "rv-08" => checks::punct::run(&ctx.root, Some(&paths), false, true, None),
        _ => return Ok(()),
    };
    gate_ok(env, step)
}

fn term_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    // `check terms --docs` 定点核销（与 Python `_term_gate` 同参），不再全库跑。
    let docs = vec![zh.to_string()];
    gate_ok(
        checks::terms::run(&ctx.root, None, None, &docs, None),
        "术语一致性（s2.4 校次）",
    )
}

fn style_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    let paths = vec![zh.to_string()];
    gate_ok(checks::pairs::run(&ctx.root, false, true, &paths), "体例轴结构/勘误")?;
    gate_ok(checks::style::run(&ctx.root, &paths, false), "正文体例")
}

fn audit_gate(ctx: &Ctx, zh: &str) -> Result<(), String> {
    let paths = vec![zh.to_string()];
    gate_ok(checks::math_zh::run(&ctx.root, &paths, false), "公式体例")?;
    gate_ok(checks::style::run(&ctx.root, &paths, false), "体例预检")
}

fn academic_gate(ctx: &Ctx, zh: &str, step: &str) -> Result<(), String> {
    let paths = vec![zh.to_string()];
    gate_ok(checks::academic::run(&ctx.root, Some(&paths), true), "学术规范")?;
    gate_ok(
        checks::math_zh::run(&ctx.root, &paths, true),
        &format!("公式体例（{step} 校次）"),
    )
}

fn source_gate(ctx: &Ctx, slug: &str) -> Result<(), String> {
    let slugs = vec![slug.to_string()];
    gate_ok(checks::en_integrity::run(&ctx.root, false, &slugs), "en 包完整性")?;
    gate_ok(
        checks::en_source::run(&ctx.root, false, false, false, &slugs),
        "HTML 本体审计",
    )
}

const PROJECT_SPEC_FIELDS: [&str; 16] = [
    "language_pair",
    "content_type",
    "audience",
    "purpose",
    "subject_field",
    "terminology_basis",
    "register",
    "workflow",
    "pe_level",
    "qa_level",
    "pre_edit",
    "risk_level",
    "confidentiality",
    "delivery",
    "communication",
    "qualifications",
];
const RISK_LEVELS: [&str; 3] = ["A 高", "B 中", "C 低／内部"];
const PE_LEVELS: [&str; 3] = ["full", "light", "n/a（人工翻译）"];

fn project_spec_gate(task: &Value) -> Result<(), String> {
    let spec = &task["project_spec"];
    let miss: Vec<&str> = PROJECT_SPEC_FIELDS
        .iter()
        .copied()
        .filter(|k| spec[*k].as_str().unwrap_or("").trim().is_empty())
        .collect();
    if !miss.is_empty() {
        return Err(format!(
            "project_spec 缺项 {}（ISO 11669:2024 项目规格，ADR-0093）：补齐后再进 tr-02",
            miss.join("/")
        ));
    }
    let risk = spec["risk_level"].as_str().unwrap_or("");
    if !RISK_LEVELS.contains(&risk) {
        return Err(format!(
            "project_spec.risk_level 须为 {}（ADR-0093）",
            RISK_LEVELS.join("／")
        ));
    }
    let pe_level = spec["pe_level"].as_str().unwrap_or("");
    if !PE_LEVELS.contains(&pe_level) {
        return Err(format!(
            "project_spec.pe_level 须为 {}（ADR-0093）",
            PE_LEVELS.join("／")
        ));
    }
    if task["translation_mode"].as_str() == Some("llm-pe") {
        if pe_level != task["pe"]["level"].as_str().unwrap_or("") {
            return Err("project_spec.pe_level 与 task.pe.level 不一致（ADR-0093）".into());
        }
    } else if pe_level != "n/a（人工翻译）" {
        return Err("human 任务的 project_spec.pe_level 须为 n/a（人工翻译）（ADR-0093）".into());
    }
    Ok(())
}

fn pe_gate(task: &Value, evidence: &str) -> Result<(), String> {
    if task["translation_mode"].as_str() != Some("llm-pe") {
        return Ok(());
    }
    let pe = &task["pe"];
    let level = pe["level"].as_str().unwrap_or("");
    if !matches!(level, "full" | "light") {
        return Err("llm-pe 任务须有 pe.level=full／light（ADR-0084 D2=B）".into());
    }
    if level == "light" && pe["light_basis"].as_str().unwrap_or("").trim().is_empty() {
        return Err("轻译后编辑须有用户逐件裁定记录（pe.light_basis）".into());
    }
    for (key, label) in [("system", "引擎与版本"), ("disclosure", "披露位置")] {
        if pe[key].as_str().unwrap_or("").trim().is_empty() {
            return Err(format!("llm-pe 任务缺 pe.{key}（{label}）"));
        }
    }
    if !evidence.contains("译后编辑") && !evidence.contains("PE") {
        return Err(
            "llm-pe 任务 tr-02 evidence 须写明译后编辑（含“译后编辑”或“PE”），以对应 ISO 18587／GB/T 40036 的过程留痕（ADR-0084 D2=B）"
                .into(),
        );
    }
    Ok(())
}

fn competence_gate(task: &Value, actor: &str) -> Result<(), String> {
    let rec = &task["competences"][actor];
    let miss: Vec<&str> = ["qualification", "experience", "domain", "training"]
        .iter()
        .copied()
        .filter(|k| rec[*k].as_str().unwrap_or("").trim().is_empty())
        .collect();
    if !miss.is_empty() {
        return Err(format!(
            "审校 actor {actor:?} 缺 competence 记录 {}（ISO 17100 3.1.3–3.1.7）：先 sep task competence {} --actor {actor:?} ...",
            miss.join("/"),
            task["slug"].as_str().unwrap_or("")
        ));
    }
    Ok(())
}

fn journal_append(ctx: &Ctx, task: &Value, step: &str, evidence: &str, actor: &str) -> Result<(), String> {
    let reg = ctx.registry()?;
    let Some(ev) = journal::step_to_event(&reg, step, evidence, &now_iso(), actor, "main") else {
        return Ok(());
    };
    let slug = task["slug"].as_str().ok_or("任务缺 slug")?;
    journal::append_event(&ctx.root, slug, ev)?;
    Ok(())
}

/// 状态推进（step 门禁＋tasks 写回＋journal 只追加）。
pub fn advance(
    ctx: &Ctx,
    slug: &str,
    step: &str,
    actor: &str,
    evidence: &str,
    unblock: bool,
    mandate: &str,
) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if evidence.trim().is_empty() {
        return Err(TaskError::usage(
            "evidence 必填（FR-017：哈希/diff/对照记录/检查输出）",
        ));
    }
    if unblock {
        task["blockers"] = json!([]);
        push_step(
            &mut task,
            json!({"step": "unblock", "status": "ok", "actor": actor, "at": now_iso(), "evidence": evidence}),
        );
        ctx.save_task(&task)?;
        return Ok(task);
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let reg = ctx.registry()?;
    let steps = ctx.steps()?;
    if !steps.contains_key(step) {
        let mut keys: Vec<&str> = steps.keys().map(String::as_str).collect();
        keys.sort();
        return Err(TaskError::usage(format!("step 必须是 {}", keys.join("/"))));
    }
    let step = reg.try_identifier(step).unwrap_or_else(|| step.to_string());
    let kind = task["kind"].as_str().unwrap_or("");
    let order = ctx.order()?;
    let cur = task["state"].as_str().unwrap_or("").to_string();
    let prev = expected_prev(&order, &steps, kind, &step).map_err(TaskError::precondition)?;
    if let Some(p) = prev
        && cur != p
    {
        return Err(TaskError::precondition(format!(
            "step {step} 要求状态 {p}，当前 {cur}（禁止跳步）"
        )));
    }
    if !order.contains(&cur) {
        return Err(TaskError::precondition(format!("非法状态 {cur}")));
    }
    let zh = zh_doc(&task);
    if matches!(step.as_str(), "sg-01" | "sg-02" | "sg-03") {
        if step == "sg-03" && mandate.trim().is_empty() {
            return Err(TaskError::precondition(
                "终审须用户显式指定会话（ADR-0054）：advance --step sg-03 --mandate \"<用户指定记录：何时/何范围>\"（旧短名 r3 仍可用）；未指定时不进行终审，条目停 sg-02_checked",
            ));
        }
        competence_gate(&task, actor)?;
    }
    if matches!(step.as_str(), "rv-09" | "sg-03")
        && let Some(z) = &zh
    {
        academic_gate(ctx, z, &step)?;
    }
    if step == "rv-01"
        && let Some(z) = &zh
    {
        term_gate(ctx, z)?;
        style_gate(ctx, z)?;
    }
    if step == "ex-04" {
        source_gate(ctx, slug)?;
    }
    if step == "rv-09" && !history_steps(&task, &reg).contains("ex-04") {
        return Err(TaskError::precondition(
            "进三校前必须已有源审计记录（ex-04，原 s0，ADR-0052）：在途件先跑 sep task source-audit 补课（specs/036），新件先 advance --step ex-04",
        ));
    }
    if let Some(z) = &zh {
        axis_gate(ctx, &step, z)?;
    }
    if step == "tr-02" {
        project_spec_gate(&task)?;
        pe_gate(&task, evidence)?;
    }
    if step == "rv-02"
        && let Some(z) = &zh
    {
        term_gate(ctx, z)?;
        style_gate(ctx, z)?;
        audit_gate(ctx, z)?;
    }
    let target = steps
        .get(&step)
        .cloned()
        .ok_or_else(|| TaskError::precondition(format!("step {step} 无目标状态")))?;
    set_state(&mut task, &target);
    let mut rec = json!({"step": step, "status": "ok", "actor": actor, "at": now_iso(), "evidence": evidence});
    if step == "sg-03" {
        rec["mandate"] = json!(mandate);
    }
    push_step(&mut task, rec);
    ctx.save_task(&task)?;
    journal_append(ctx, &task, &step, evidence, actor)?;
    Ok(task)
}

/// 调度侧阻塞登记。
pub fn block(ctx: &Ctx, slug: &str, reason: &str) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if !task["blockers"].is_array() {
        task["blockers"] = json!([]);
    }
    if let Some(a) = task["blockers"].as_array_mut() {
        a.push(json!(reason));
    }
    push_step(
        &mut task,
        json!({"step": "block", "status": "ok", "actor": "task_ops", "at": now_iso(), "evidence": reason}),
    );
    ctx.save_task(&task)?;
    Ok(task)
}

/// 受控状态回退（ADR-0043／0063）。
pub fn revert_state(ctx: &Ctx, slug: &str, to_state: &str, reason: &str, actor: &str) -> TaskResult<Value> {
    let reg = ctx.registry()?;
    let to_state = reg.normalize_state(to_state);
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    let naming: Value =
        serde_json::from_str(&fs::read_to_string(ctx.p("rules/naming.json")).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let targets: Vec<String> = naming["revert_checkpoints"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c.as_str())
        .filter_map(|c| reg.node_to_state.get(c).cloned())
        .collect();
    if !targets.contains(&to_state) {
        return Err(TaskError::precondition(format!(
            "revert-state 仅支持 --to {}（由 pipeline checkpoint 推导，ADR-0068 W5；旧状态名亦作别名接受）",
            targets.join(" 或 ")
        )));
    }
    if task["kind"].as_str() != Some("retranslate") {
        return Err(TaskError::precondition("revert-state 不适用于非词条任务"));
    }
    if reason.trim().is_empty() {
        return Err(TaskError::usage("revert-state 必须写明回退依据（--reason）"));
    }
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let cur = task["state"].as_str().unwrap_or("");
    if !matches!(
        cur,
        "rv-02_checked" | "rv-09_checked" | "sg-01_checked" | "sg-02_checked" | "sg-03_checked" | "done"
    ) {
        return Err(TaskError::precondition(format!(
            "revert-state 要求状态 rv-02/rv-09/sg-01/sg-02/sg-03/done，当前 {cur}（更早的任务未经回退点，按新状态机自然推进）"
        )));
    }
    let hist = history_steps(&task, &reg);
    if to_state == "rv-01_checked" && !hist.contains("tr-04") && !hist.contains("rv-01") {
        return Err(TaskError::precondition(
            "该任务历史无 tr-04/rv-01 记录（原 s2/s24），无法定位 rv-01 回退点（先补链，禁跳步）",
        ));
    }
    let evidence = format!("回退到 {to_state}；依据：{reason}");
    push_step(
        &mut task,
        json!({"step": "revert-state", "status": "ok", "actor": actor, "at": now_iso(), "evidence": evidence}),
    );
    set_state(&mut task, &to_state);
    ctx.save_task(&task)?;
    journal_append(ctx, &task, "revert-state", &evidence, actor)?;
    Ok(task)
}

/// 存量源审计补课（ADR-0052 决策 5）。
pub fn source_audit(ctx: &Ctx, slug: &str, actor: &str, evidence: &str) -> TaskResult<Value> {
    let reg = ctx.registry()?;
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if task["kind"].as_str() != Some("retranslate") {
        return Err(TaskError::precondition("source-audit 不适用于非词条任务"));
    }
    if actor.trim().is_empty() {
        return Err(TaskError::usage("actor 必填（写入路径追责字段）"));
    }
    if evidence.trim().is_empty() {
        return Err(TaskError::usage("evidence 必填（FR-017）"));
    }
    if task["blockers"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err(TaskError::precondition("任务被阻塞；先 advance --unblock"));
    }
    let state = task["state"].as_str().unwrap_or("");
    if matches!(state, "pending" | "cleared") {
        return Err(TaskError::precondition(format!(
            "状态 {state} 用 advance --step ex-04（旧名 s0）正常推进，source-audit 仅补在途/done 存量"
        )));
    }
    if history_steps(&task, &reg).contains("ex-04") {
        return Err(TaskError::precondition(
            "任务历史已有源审计记录（ex-04，原 s0），勿重复补课",
        ));
    }
    source_gate(ctx, slug)?;
    push_step(
        &mut task,
        json!({"step": "ex-04", "status": "ok", "actor": actor, "at": now_iso(), "evidence": format!("补课（ADR-0052，状态不迁移）：{evidence}")}),
    );
    ctx.save_task(&task)?;
    journal_append(ctx, &task, "ex-04", &format!("补课（ADR-0052）：{evidence}"), actor)?;
    Ok(task)
}

/// task_plan 只读决策面：ORDER／STEPS／expected_prev（T034 验收对拍用）。
pub fn plan(ctx: &Ctx) -> TaskResult<Value> {
    let order = ctx.order()?;
    let steps = ctx.steps()?;
    let mut keys: Vec<&String> = steps.keys().collect();
    keys.sort();
    let mut steps_obj = Map::new();
    let mut prev_obj = Map::new();
    for k in keys {
        steps_obj.insert(k.clone(), json!(steps[k]));
        prev_obj.insert(k.clone(), json!(expected_prev(&order, &steps, "retranslate", k)?));
    }
    Ok(json!({
        "order": order,
        "steps": steps_obj,
        "expected_prev": prev_obj,
    }))
}

/// 审校能力记录（ISO 17100 3.1.3–3.1.7）。
pub fn competence(
    ctx: &Ctx,
    slug: &str,
    actor: &str,
    qualification: &str,
    experience: &str,
    domain: &str,
    training: &str,
) -> TaskResult<Value> {
    let mut task = ctx
        .load_task(slug)?
        .ok_or_else(|| TaskError::not_found(format!("任务不存在: {slug}")))?;
    if actor.trim().is_empty() {
        return Err(TaskError::usage("competence 须给 --actor"));
    }
    let rec = json!({
        "qualification": qualification.trim(),
        "experience": experience.trim(),
        "domain": domain.trim(),
        "training": training.trim(),
    });
    let miss: Vec<&str> = ["qualification", "experience", "domain", "training"]
        .iter()
        .copied()
        .filter(|k| rec[*k].as_str().unwrap_or("").is_empty())
        .collect();
    if !miss.is_empty() {
        return Err(TaskError::precondition(format!(
            "competence 缺项 {}（ISO 17100 3.1.3–3.1.7）",
            miss.join("/")
        )));
    }
    if !task["competences"].is_object() {
        task["competences"] = json!({});
    }
    task["competences"][actor] = rec;
    ctx.save_task(&task)?;
    Ok(task)
}

fn build_project_spec(pe_level: &str, overrides: &Map<String, Value>) -> Value {
    let mut spec = json!({
        "language_pair": "en → zh-Hans",
        "content_type": "学术百科词条（SEP）",
        "audience": "中文哲学读者（研究者与研究生为主）",
        "purpose": "学术阅读与引用（SEP 词条简体中文译本）",
        "subject_field": "哲学（按词条分支）",
        "terminology_basis": "shu-yu-biao.md／ren-ming-biao.md／baseline/term-concepts.md",
        "register": "现代汉语学术书面语",
        "workflow": "retranslate 22 节点（rules/04）",
        "pe_level": pe_level,
        "qa_level": "CY/T 266＋ISO 5060（六轴机检＋人工复核）",
        "pre_edit": "源审计后按 tr-01 术语摘录与提示词准备",
        "risk_level": "B 中",
        "confidentiality": "公开源；未公开草稿与审稿意见不入模型",
        "delivery": "GitBook Markdown＋VitePress 双语站",
        "communication": "任务 evidence＋journal",
        "qualifications": "见 task.competences（ISO 17100 3.1.3–3.1.7）",
    });
    // `--spec-*` 覆盖：非空才覆盖默认（与 Python `_build_project_spec` 同判）。
    for (key, value) in overrides {
        if let Some(text) = value.as_str()
            && !text.trim().is_empty()
        {
            spec[key.as_str()] = json!(text);
        }
    }
    // pe_level 由 translation_mode 决定，覆盖后强制回填（Python 同序）。
    spec["pe_level"] = json!(pe_level);
    spec
}

fn version_pin(ctx: &Ctx, slug: &str) -> Result<Value, String> {
    let path = ctx.p("baseline/entries.json");
    let text = fs::read_to_string(&path).map_err(|_| "baseline/entries.json 不存在，先建立基线".to_string())?;
    let base: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let rec = base["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|e| e["slug"].as_str() == Some(slug))
        .ok_or_else(|| format!("词条 {slug} 不在基线中（先 fetch_entry）"))?;
    let date = rec["pubinfo"]["substantive_revision"]
        .as_str()
        .or_else(|| rec["pubinfo"]["first_published"].as_str());
    let sha = rec["files"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|f| f["kind"].as_str() == Some("main"))
        .and_then(|f| f["sha256"].as_str());
    Ok(json!({
        "pubinfo_date": date,
        "archive_edition": rec["archive_edition"],
        "sha256": sha,
    }))
}

/// SUMMARY → zh 相对路径；一、二级匹配（三级英文标题匹配见 T034 余项）。
fn find_zh_doc(ctx: &Ctx, slug: &str, title_en: Option<&str>) -> Option<String> {
    let text = fs::read_to_string(ctx.p("zh/SUMMARY.md")).ok()?;
    let esc = regex::escape(slug);
    let re = regex::Regex::new(&format!(r"\]\(([a-z0-9]/{esc}\.md)\)")).ok()?;
    if let Some(c) = re.captures(&text) {
        let p = c[1].to_string();
        if !p.to_lowercase().contains("-see-") {
            return Some(p);
        }
    }
    let basename = format!("{}.md", slug.to_lowercase());
    let link_re = regex::Regex::new(r"\]\(([^)]+)\)").ok()?;
    let mut cands: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(m) = link_re.captures(line) else {
            continue;
        };
        let path = &m[1];
        let link_text = &line[..m.get(0).map_or(0, |x| x.start())];
        if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
            continue;
        }
        let base = path.rsplit('/').next().unwrap_or(path).to_lowercase();
        if base == basename {
            cands.push(path.to_string());
        }
    }
    cands.sort_by_key(String::len);
    if let Some(hit) = cands.into_iter().next() {
        return Some(hit);
    }
    // 三级：英文标题整短语、词边界、全 SUMMARY 唯一命中（Python `common.find_zh_doc` 同判）。
    // 单词标题不参与；多命中视为歧义返回 None。
    let words: Vec<String> = regex::Regex::new(r"[A-Za-z]+")
        .ok()?
        .find_iter(title_en?)
        .map(|m| m.as_str().to_lowercase())
        .filter(|w| w.len() > 1)
        .collect();
    if words.len() < 2 {
        return None;
    }
    let pattern = format!(
        r"\b{}\b",
        words
            .iter()
            .map(|w| regex::escape(w))
            .collect::<Vec<_>>()
            .join(r"\s+")
    );
    let phrase = regex::Regex::new(&pattern).ok()?;
    let mut hits: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(m) = link_re.captures(line) else {
            continue;
        };
        let path = &m[1];
        let link_text = &line[..m.get(0).map_or(0, |x| x.start())];
        if path.to_lowercase().contains("-see-") || link_text.to_lowercase().contains("-see-") {
            continue;
        }
        let hay = format!("{} {}", link_text, path.replace('/', " ")).to_lowercase();
        if phrase.is_match(&hay) {
            hits.push(path.to_string());
        }
    }
    hits.sort();
    hits.dedup();
    if hits.len() == 1 { hits.pop() } else { None }
}

/// 从基线取英文标题（Python `_baseline_title` 同源）。
fn baseline_title(ctx: &Ctx, slug: &str) -> Option<String> {
    let text = fs::read_to_string(ctx.p("baseline/entries.json")).ok()?;
    let base: Value = serde_json::from_str(&text).ok()?;
    base["entries"]
        .as_array()?
        .iter()
        .find(|e| e["slug"].as_str() == Some(slug))
        .and_then(|e| e["title"].as_str())
        .map(str::to_string)
}

/// 建账（1.3.1）。kind 仅 retranslate（ADR-0068 W5）。
#[allow(clippy::too_many_arguments)]
pub fn create(
    ctx: &Ctx,
    slug: &str,
    kind: &str,
    zh_doc: Option<&str>,
    translation_mode: &str,
    pe_level: &str,
    pe_system: &str,
    pe_disclosure: &str,
    spec_overrides: &Map<String, Value>,
) -> TaskResult<Value> {
    if kind != "retranslate" {
        return Err(TaskError::usage(
            "kind 仅支持 retranslate（update 死序列已删，ADR-0068 W5；上游修订走 reopen --upstream-sync，ADR-0051）",
        ));
    }
    if !matches!(translation_mode, "human" | "llm-pe") {
        return Err(TaskError::usage(
            "translation_mode 仅支持 human／llm-pe（ADR-0084 D2=B）",
        ));
    }
    if translation_mode == "llm-pe" && pe_system.trim().is_empty() {
        return Err(TaskError::usage(
            "llm-pe 任务须给 --pe-system（引擎与版本，ADR-0084 D2=B）",
        ));
    }
    if ctx.load_task(slug)?.is_some() {
        return Err(TaskError::precondition(format!("任务已存在: {slug}")));
    }
    let want_pe = if translation_mode == "llm-pe" {
        pe_level
    } else {
        "n/a（人工翻译）"
    };
    if let Some(v) = spec_overrides.get("pe_level").and_then(|v| v.as_str())
        && !v.trim().is_empty()
        && v != want_pe
    {
        return Err(TaskError::usage(
            "project_spec.pe_level 须与 --pe-level／translation_mode 一致（ADR-0093）",
        ));
    }
    let spec = build_project_spec(want_pe, spec_overrides);
    let mut task = json!({
        "slug": slug,
        "kind": kind,
        "zh_doc": zh_doc,
        "state": "pending",
        "translation_mode": translation_mode,
        "project_spec": spec,
        "steps": [],
        "blockers": [],
        "created_at": now_iso(),
    });
    if translation_mode == "llm-pe" {
        task["pe"] = json!({
            "level": pe_level,
            "system": pe_system,
            "disclosure": if pe_disclosure.trim().is_empty() { "tr-02 evidence" } else { pe_disclosure },
        });
    }
    task["version_pin"] = version_pin(ctx, slug).map_err(TaskError::precondition)?;
    if task["zh_doc"].is_null()
        && let Some(z) = find_zh_doc(ctx, slug, baseline_title(ctx, slug).as_deref())
    {
        task["zh_doc"] = json!(format!("zh/{z}"));
    }
    // 073-A5.6：兼容期双写 `zh_docs`（主文在首）；`zh_doc` 待验证后移除。
    task["zh_docs"] = match task["zh_doc"].as_str() {
        Some(z) if !z.trim().is_empty() => json!([z]),
        _ => json!([]),
    };
    ctx.save_task(&task)?;
    Ok(task)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("sep-task-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("rules")).unwrap();
        fs::create_dir_all(root.join("tasks").join("a")).unwrap();
        fs::create_dir_all(root.join("zh").join("a")).unwrap();
        fs::create_dir_all(root.join("journal").join("a")).unwrap();
        fs::write(root.join("zh").join("a").join("a.md"), "# A\n").unwrap();
        let naming = json!({
            "nodes": [
                {"identifier": "x1", "name": "step.one", "aliases": ["s1"], "state": "x1_checked"}
            ],
            "state_aliases": {"old": "x1_checked"},
            "revert_checkpoints": ["x1"]
        });
        let pipe = json!({"nodes": [{"id": "x1", "prev": null}]});
        fs::write(
            root.join("rules").join("naming.json"),
            serde_json::to_string(&naming).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("rules").join("pipeline.json"),
            serde_json::to_string(&pipe).unwrap(),
        )
        .unwrap();
        let task = json!({
            "slug": "a",
            "kind": "retranslate",
            "zh_doc": "zh/a/a.md",
            "state": "cleared",
            "translation_mode": "human",
            "steps": [],
            "blockers": [],
            "created_at": "2026-01-01T00:00:00Z"
        });
        fs::write(
            root.join("tasks").join("a").join("a.json"),
            serde_json::to_string_pretty(&task).unwrap() + "\n",
        )
        .unwrap();
        root
    }

    #[test]
    fn order_and_steps_derive_from_pipeline_and_naming() {
        let root = setup("order");
        let ctx = Ctx::new(&root);
        assert_eq!(ctx.order().unwrap(), vec!["pending", "cleared", "x1_checked", "done"]);
        let steps = ctx.steps().unwrap();
        assert_eq!(steps.get("s1").map(String::as_str), Some("x1_checked"));
        assert_eq!(steps.get("x1").map(String::as_str), Some("x1_checked"));
        assert_eq!(steps.get("done").map(String::as_str), Some("done"));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn advance_rejects_skip_and_accepts_cleared() {
        let root = setup("advance");
        let ctx = Ctx::new(&root);
        let mut task: Value = serde_json::from_str(&fs::read_to_string(root.join("tasks/a/a.json")).unwrap()).unwrap();
        task["state"] = json!("pending");
        ctx.save_task(&task).unwrap();
        let err = advance(&ctx, "a", "s1", "tester", "evidence", false, "").unwrap_err();
        assert!(err.message.contains("要求状态 cleared"), "{err}");
        task["state"] = json!("cleared");
        ctx.save_task(&task).unwrap();
        let out = advance(&ctx, "a", "s1", "tester", "evidence", false, "").unwrap();
        assert_eq!(out["state"], "x1_checked");
        assert_eq!(out["steps"][0]["step"], "x1");
        let journal = fs::read_to_string(root.join("journal/a/a.ndjson")).unwrap();
        assert!(journal.contains("\"type\":\"pass\""));
        assert!(journal.contains("\"node\":\"x1\""));
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn block_and_competence_roundtrip() {
        let root = setup("misc");
        let ctx = Ctx::new(&root);
        let out = block(&ctx, "a", "waiting").unwrap();
        assert_eq!(out["blockers"][0], "waiting");
        let out = competence(&ctx, "a", "tester", "q", "e", "d", "t").unwrap();
        assert_eq!(out["competences"]["tester"]["qualification"], "q");
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn source_audit_requires_non_entry_state() {
        let root = setup("source");
        let ctx = Ctx::new(&root);
        let err = source_audit(&ctx, "a", "tester", "evidence").unwrap_err();
        assert!(
            err.message.contains("pending/cleared") || err.message.contains("状态 cleared"),
            "{err}"
        );
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn to_pretty_matches_python_indent2_without_trailing_newline() {
        let v = json!({"a": 1, "b": ["x"]});
        let got = String::from_utf8(to_pretty(&v).unwrap()).unwrap();
        assert_eq!(got, "{\n  \"a\": 1,\n  \"b\": [\n    \"x\"\n  ]\n}");
        assert!(!got.ends_with('\n'));
    }

    #[test]
    fn create_builds_spec_and_version_pin() {
        let root = setup("create");
        fs::remove_file(root.join("tasks/a/a.json")).unwrap();
        fs::write(root.join("zh/SUMMARY.md"), "* [A](a/a.md)\n").unwrap();
        fs::create_dir_all(root.join("baseline")).unwrap();
        fs::write(
            root.join("baseline/entries.json"),
            serde_json::to_string(&json!({"entries": [{
                "slug": "a",
                "pubinfo": {"substantive_revision": "2024-01-01", "first_published": "2023-01-01"},
                "archive_edition": "e1",
                "files": [{"kind": "main", "sha256": "abc"}]
            }]}))
            .unwrap(),
        )
        .unwrap();
        let ctx = Ctx::new(&root);
        let empty = Map::new();
        let out = create(&ctx, "a", "retranslate", None, "human", "full", "", "", &empty).unwrap();
        assert_eq!(out["state"], "pending");
        assert_eq!(out["zh_doc"], "zh/a/a.md");
        assert_eq!(out["project_spec"]["pe_level"], "n/a（人工翻译）");
        assert_eq!(out["version_pin"]["sha256"], "abc");
        assert_eq!(out["version_pin"]["archive_edition"], "e1");
        let err = create(&ctx, "a", "retranslate", None, "human", "full", "", "", &empty).unwrap_err();
        assert!(err.message.contains("任务已存在"), "{err}");
        fs::remove_dir_all(&root).ok();
    }

    // 073-A3.1：对齐 `test_task_ops.py` 的门禁函数组。

    fn spec_task(pe_level: &str) -> Value {
        json!({
            "slug": "a",
            "translation_mode": "human",
            "project_spec": {
                "language_pair": "en → zh-Hans", "content_type": "x", "audience": "a",
                "purpose": "p", "subject_field": "s", "terminology_basis": "t",
                "register": "r", "workflow": "w", "pe_level": pe_level, "qa_level": "q",
                "pre_edit": "e", "risk_level": "B 中", "confidentiality": "c",
                "delivery": "d", "communication": "m", "qualifications": "q"
            }
        })
    }

    #[test]
    fn project_spec_gate_blocks_missing_field() {
        let mut task = spec_task("n/a（人工翻译）");
        task["project_spec"]["audience"] = json!("");
        let err = project_spec_gate(&task).unwrap_err();
        assert!(err.contains("缺项 audience"), "{err}");
    }

    #[test]
    fn project_spec_gate_rejects_bad_risk_level() {
        let mut task = spec_task("n/a（人工翻译）");
        task["project_spec"]["risk_level"] = json!("X 未知");
        let err = project_spec_gate(&task).unwrap_err();
        assert!(err.contains("risk_level"), "{err}");
    }

    #[test]
    fn pe_gate_requires_system_and_evidence_keyword() {
        let mut task = json!({
            "slug": "a",
            "translation_mode": "llm-pe",
            "pe": {"level": "full", "system": "", "disclosure": "tr-02"}
        });
        let err = pe_gate(&task, "evidence").unwrap_err();
        assert!(err.contains("engine") || err.contains("引擎"), "{err}");
        task["pe"]["system"] = json!("model-x");
        let err = pe_gate(&task, "evidence").unwrap_err();
        assert!(err.contains("译后编辑") || err.contains("PE"), "{err}");
        assert!(pe_gate(&task, "译后编辑 evidence").is_ok());
    }

    #[test]
    fn pe_gate_light_requires_basis() {
        let task = json!({
            "slug": "a",
            "translation_mode": "llm-pe",
            "pe": {"level": "light", "system": "m", "disclosure": "d"}
        });
        let err = pe_gate(&task, "PE evidence").unwrap_err();
        assert!(err.contains("light_basis"), "{err}");
    }

    #[test]
    fn competence_gate_requires_four_fields() {
        let task = json!({
            "slug": "a",
            "competences": {"tester": {"qualification": "q", "experience": "", "domain": "d", "training": "t"}}
        });
        let err = competence_gate(&task, "tester").unwrap_err();
        assert!(err.contains("experience"), "{err}");
        let ok = json!({
            "slug": "a",
            "competences": {"tester": {"qualification": "q", "experience": "e", "domain": "d", "training": "t"}}
        });
        assert!(competence_gate(&ok, "tester").is_ok());
    }
}
